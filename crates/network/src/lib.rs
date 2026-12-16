use bytes::{Buf, BytesMut};
use std::collections::HashSet;
use std::net::SocketAddr;
use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicI64, AtomicU32, AtomicU8, AtomicUsize, Ordering,
};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tracing::{debug, error, info, warn};
use windy_authentication::{AuthError, GameProfile};
use windy_blocks::BlockStateId;
use windy_commands::{
    broadcast_chat_message, broadcast_system_chat, execute_command, handle_command_suggestions,
    CommandContext, CommandSource,
};
use windy_config::ServerConfig;
use windy_entities::{OutboundPacket, PlayerRegistry, PlayerSession, ServerMetrics};
use windy_protocol::codec::{
    decode_compressed_frame, frame_packet, try_decode_varint_prefix, PacketRead,
};
use windy_protocol::error::ProtocolError;
use windy_protocol::packets::{
    build_minimal_registries, encode_block_changed_ack, encode_block_update,
    encode_chunk_batch_finished, encode_clientbound_known_packs, encode_command_tree,
    encode_entity_animation, encode_entity_equipment_all, encode_entity_metadata,
    encode_entity_position_sync, encode_game_event, encode_keep_alive, encode_login_disconnect,
    encode_login_success, encode_play_disconnect, encode_play_login, encode_player_abilities,
    encode_player_info_add, encode_player_info_remove, encode_player_position,
    encode_pong_response, encode_remove_entities, encode_rotate_head, encode_set_center_chunk,
    encode_set_compression, encode_set_player_inventory, encode_spawn_player_entity,
    encode_status_response, HandshakePacket, LoginStartPacket, NextState, StatusDescription,
    StatusPlayers, StatusResponsePayload, StatusVersion,
};
use windy_protocol::ConnectionState;
use windy_world::World;

const MAX_PACKET_SIZE: usize = 2_097_152;
const CLIENTBOUND_PLAY_SPAWN_ENTITY_ID: i32 = 0x01;
const CLIENTBOUND_PLAY_ENTITY_ANIMATION_ID: i32 = 0x02;
const CLIENTBOUND_PLAY_BLOCK_CHANGED_ACK_ID: i32 = 0x04;
const CLIENTBOUND_PLAY_BLOCK_UPDATE_ID: i32 = 0x08;
const CLIENTBOUND_PLAY_CHUNK_BATCH_FINISHED_ID: i32 = 0x0B;
const CLIENTBOUND_PLAY_CHUNK_BATCH_START_ID: i32 = 0x0C;
const CLIENTBOUND_PLAY_COMMANDS_ID: i32 = 0x10;
const CLIENTBOUND_PLAY_DISCONNECT_ID: i32 = 0x20;
const CLIENTBOUND_PLAY_ENTITY_POS_SYNC_ID: i32 = 0x7B;
const CLIENTBOUND_PLAY_GAME_EVENT_ID: i32 = 0x26;
const CLIENTBOUND_PLAY_KEEP_ALIVE_ID: i32 = 0x2B;
const CLIENTBOUND_PLAY_CHUNK_DATA_ID: i32 = 0x2C;
const CLIENTBOUND_PLAY_LOGIN_ID: i32 = 0x30;
const CLIENTBOUND_PLAY_PLAYER_ABILITIES_ID: i32 = 0x3E;
const CLIENTBOUND_PLAY_PLAYER_INFO_REMOVE_ID: i32 = 0x43;
const CLIENTBOUND_PLAY_PLAYER_INFO_UPDATE_ID: i32 = 0x44;
const CLIENTBOUND_PLAY_POSITION_ID: i32 = 0x46;
const CLIENTBOUND_PLAY_REMOVE_ENTITIES_ID: i32 = 0x4B;
const CLIENTBOUND_PLAY_ROTATE_HEAD_ID: i32 = 0x51;
const CLIENTBOUND_PLAY_SET_CENTER_CHUNK_ID: i32 = 0x5C;
const CLIENTBOUND_PLAY_SET_ENTITY_DATA_ID: i32 = 0x61;
const CLIENTBOUND_PLAY_SET_EQUIPMENT_ID: i32 = 0x64;
const CLIENTBOUND_PLAY_SET_PLAYER_INVENTORY_ID: i32 = 0x77;

#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("protocol error: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("authentication error: {0}")]
    Auth(#[from] AuthError),
    #[error("connection closed by peer")]
    ConnectionClosed,
}

pub struct NetworkServer {
    config: Arc<ServerConfig>,
    online_count: Arc<AtomicUsize>,
    next_entity_id: Arc<AtomicI32>,
    world: Arc<World>,
    players: Arc<PlayerRegistry>,
    metrics: Arc<ServerMetrics>,
    shutdown_tx: watch::Sender<bool>,
    boot_time: Instant,
}

impl NetworkServer {
    pub fn new(
        config: Arc<ServerConfig>,
        online_count: Arc<AtomicUsize>,
        world: Arc<World>,
        players: Arc<PlayerRegistry>,
        metrics: Arc<ServerMetrics>,
        shutdown_tx: watch::Sender<bool>,
        boot_time: Instant,
    ) -> Self {
        Self {
            config,
            online_count,
            next_entity_id: Arc::new(AtomicI32::new(1)),
            world,
            players,
            metrics,
            shutdown_tx,
            boot_time,
        }
    }

    pub async fn run(&self, mut shutdown_rx: watch::Receiver<bool>) -> Result<(), NetworkError> {
        let addr = format!(
            "{}:{}",
            self.config.network.bind_address, self.config.network.port
        );
        let listener = TcpListener::bind(&addr).await?;
        info!("Windy-Core network listener active on {}", addr);

        loop {
            tokio::select! {
                accept_result = listener.accept() => {
                    match accept_result {
                        Ok((stream, peer_addr)) => {
                            let cfg = Arc::clone(&self.config);
                            let online = Arc::clone(&self.online_count);
                            let world = Arc::clone(&self.world);
                            let players = Arc::clone(&self.players);
                            let metrics = Arc::clone(&self.metrics);
                            let shutdown_tx = self.shutdown_tx.clone();
                            let boot_time = self.boot_time;
                            let entity_id = self.next_entity_id.fetch_add(1, Ordering::Relaxed);
                            tokio::spawn(async move {
                                if let Err(err) = handle_connection(
                                    stream,
                                    peer_addr,
                                    cfg,
                                    online,
                                    world,
                                    players,
                                    metrics,
                                    shutdown_tx,
                                    boot_time,
                                    entity_id,
                                ).await {
                                    debug!("Session {} ended: {}", peer_addr, err);
                                }
                            });
                        }
                        Err(err) => {
                            error!("TCP accept failure: {}", err);
                        }
                    }
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        info!("Network listener shutting down");
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}

struct SessionCleanup {
    online_count: Arc<AtomicUsize>,
    players: Arc<PlayerRegistry>,
    entity_id: i32,
    active: bool,
}

impl SessionCleanup {
    fn new(online_count: Arc<AtomicUsize>, players: Arc<PlayerRegistry>, entity_id: i32) -> Self {
        Self {
            online_count,
            players,
            entity_id,
            active: false,
        }
    }

    fn activate(&mut self) {
        if !self.active {
            self.online_count.fetch_add(1, Ordering::Relaxed);
            self.active = true;
        }
    }
}

impl Drop for SessionCleanup {
    fn drop(&mut self) {
        if self.active {
            self.online_count.fetch_sub(1, Ordering::Relaxed);
            if let Some(removed) = self.players.remove(self.entity_id) {
                let mut remove_info = BytesMut::with_capacity(32);
                encode_player_info_remove(&[removed.profile.uuid], &mut remove_info);
                self.players
                    .broadcast_all(CLIENTBOUND_PLAY_PLAYER_INFO_REMOVE_ID, remove_info.freeze());

                let mut remove_ent = BytesMut::with_capacity(16);
                encode_remove_entities(&[self.entity_id], &mut remove_ent);
                self.players
                    .broadcast_all(CLIENTBOUND_PLAY_REMOVE_ENTITIES_ID, remove_ent.freeze());

                broadcast_system_chat(
                    &self.players,
                    &format!("&e{} вышел из игры", removed.profile.username),
                );
            }
        }
    }
}

async fn send_packet(
    stream: &mut TcpStream,
    packet_id: i32,
    payload: &BytesMut,
    compression: Option<i32>,
    write_buf: &mut BytesMut,
) -> Result<(), NetworkError> {
    write_buf.clear();
    frame_packet(packet_id, payload, compression, write_buf)?;
    stream.write_all(write_buf).await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn stream_chunks_around(
    stream: &mut TcpStream,
    world: &World,
    center_x: i32,
    center_z: i32,
    radius: i32,
    sent_chunks: &mut HashSet<(i32, i32)>,
    compression: Option<i32>,
    payload_buf: &mut BytesMut,
    write_buf: &mut BytesMut,
) -> Result<(), NetworkError> {
    let mut coords = Vec::new();
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let cx = center_x + dx;
            let cz = center_z + dz;
            if !sent_chunks.contains(&(cx, cz)) {
                coords.push((dx * dx + dz * dz, cx, cz));
            }
        }
    }

    if coords.is_empty() {
        return Ok(());
    }

    coords.sort_by_key(|item| item.0);

    payload_buf.clear();
    encode_set_center_chunk(center_x, center_z, payload_buf);
    send_packet(
        stream,
        CLIENTBOUND_PLAY_SET_CENTER_CHUNK_ID,
        payload_buf,
        compression,
        write_buf,
    )
    .await?;

    payload_buf.clear();
    send_packet(
        stream,
        CLIENTBOUND_PLAY_CHUNK_BATCH_START_ID,
        payload_buf,
        compression,
        write_buf,
    )
    .await?;

    let mut batch_count = 0i32;
    for (_, cx, cz) in coords {
        let chunk = world.get_or_generate_chunk(cx, cz);
        payload_buf.clear();
        chunk.encode_chunk_and_light_packet(payload_buf);
        send_packet(
            stream,
            CLIENTBOUND_PLAY_CHUNK_DATA_ID,
            payload_buf,
            compression,
            write_buf,
        )
        .await?;
        sent_chunks.insert((cx, cz));
        batch_count += 1;
    }

    payload_buf.clear();
    encode_chunk_batch_finished(batch_count, payload_buf);
    send_packet(
        stream,
        CLIENTBOUND_PLAY_CHUNK_BATCH_FINISHED_ID,
        payload_buf,
        compression,
        write_buf,
    )
    .await?;

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn handle_connection(
    mut stream: TcpStream,
    peer_addr: SocketAddr,
    config: Arc<ServerConfig>,
    online_count: Arc<AtomicUsize>,
    world: Arc<World>,
    players: Arc<PlayerRegistry>,
    metrics: Arc<ServerMetrics>,
    shutdown_tx: watch::Sender<bool>,
    boot_time: Instant,
    entity_id: i32,
) -> Result<(), NetworkError> {
    stream.set_nodelay(true)?;
    let mut read_buf = BytesMut::with_capacity(config.network.read_buffer_size);
    let mut write_buf = BytesMut::with_capacity(65536);
    let mut payload_buf = BytesMut::with_capacity(65536);
    let mut state = ConnectionState::Handshaking;
    let mut compression: Option<i32> = None;
    let mut profile: Option<GameProfile> = None;
    let mut session: Option<Arc<PlayerSession>> = None;
    let mut cleanup =
        SessionCleanup::new(Arc::clone(&online_count), Arc::clone(&players), entity_id);
    let (outbound_tx, mut outbound_rx) = mpsc::unbounded_channel::<OutboundPacket>();
    let mut sent_chunks: HashSet<(i32, i32)> = HashSet::new();
    let mut last_chunk_pos: (i32, i32) = (0, 0);
    let mut keep_alive_interval = tokio::time::interval(Duration::from_secs(15));
    keep_alive_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let mut packet_window_start = Instant::now();
    let mut packets_in_window: u32 = 0;

    loop {
        while let Some(mut packet_data) = extract_frame(&mut read_buf, compression.is_some())? {
            if packet_window_start.elapsed() >= Duration::from_secs(1) {
                packet_window_start = Instant::now();
                packets_in_window = 0;
            }
            packets_in_window += 1;
            if packets_in_window > config.network.max_packets_per_sec {
                metrics.rate_limited_kicks.fetch_add(1, Ordering::Relaxed);
                warn!(
                    "Rate limit exceeded by {} ({} pkt/s)",
                    peer_addr, packets_in_window
                );
                if state == ConnectionState::Play {
                    payload_buf.clear();
                    encode_play_disconnect(
                        "&cПревышен лимит пакетов (Packet Flood)",
                        &mut payload_buf,
                    );
                    let _ = send_packet(
                        &mut stream,
                        CLIENTBOUND_PLAY_DISCONNECT_ID,
                        &payload_buf,
                        compression,
                        &mut write_buf,
                    )
                    .await;
                    let _ = stream.flush().await;
                }
                return Ok(());
            }

            let packet_id = packet_data.read_varint()?;

            match state {
                ConnectionState::Handshaking => {
                    if packet_id != 0x00 {
                        return Err(NetworkError::Protocol(ProtocolError::UnknownPacket(
                            packet_id, state,
                        )));
                    }
                    let handshake = HandshakePacket::decode(&mut packet_data)?;
                    state = match handshake.next_state {
                        NextState::Status => ConnectionState::Status,
                        NextState::Login | NextState::Transfer => {
                            if handshake.protocol_version != config.status.protocol_version {
                                payload_buf.clear();
                                let msg = format!(
                                    "Outdated client/server! Client protocol {}, required {} ({})",
                                    handshake.protocol_version,
                                    config.status.protocol_version,
                                    config.status.version_name
                                );
                                encode_login_disconnect(&msg, &mut payload_buf);
                                send_packet(&mut stream, 0x00, &payload_buf, None, &mut write_buf)
                                    .await?;
                                stream.flush().await?;
                                return Ok(());
                            }
                            ConnectionState::Login
                        }
                    };
                }
                ConnectionState::Status => match packet_id {
                    0x00 => {
                        payload_buf.clear();
                        let response = StatusResponsePayload {
                            version: StatusVersion {
                                name: &config.status.version_name,
                                protocol: config.status.protocol_version,
                            },
                            players: StatusPlayers {
                                max: config.network.max_players,
                                online: online_count.load(Ordering::Relaxed),
                            },
                            description: StatusDescription {
                                text: &config.status.motd,
                            },
                            enforces_secure_chat: false,
                        };
                        encode_status_response(&response, &mut payload_buf)?;
                        send_packet(&mut stream, 0x00, &payload_buf, None, &mut write_buf).await?;
                        stream.flush().await?;
                    }
                    0x01 => {
                        let timestamp = packet_data.read_i64_be()?;
                        payload_buf.clear();
                        encode_pong_response(timestamp, &mut payload_buf);
                        send_packet(&mut stream, 0x01, &payload_buf, None, &mut write_buf).await?;
                        stream.flush().await?;
                        return Ok(());
                    }
                    _ => {
                        return Err(NetworkError::Protocol(ProtocolError::UnknownPacket(
                            packet_id, state,
                        )));
                    }
                },
                ConnectionState::Login => match packet_id {
                    0x00 => {
                        let login_start = LoginStartPacket::decode(&mut packet_data)?;
                        let game_profile = GameProfile::offline(&login_start.username)?;
                        info!(
                            "Authenticating player {} ({}) from {}",
                            game_profile.username, game_profile.uuid, peer_addr
                        );

                        let threshold = config.network.compression_threshold;
                        if threshold >= 0 {
                            payload_buf.clear();
                            encode_set_compression(threshold, &mut payload_buf);
                            send_packet(&mut stream, 0x03, &payload_buf, None, &mut write_buf)
                                .await?;
                            compression = Some(threshold);
                        }

                        payload_buf.clear();
                        encode_login_success(&game_profile, &mut payload_buf);
                        send_packet(&mut stream, 0x02, &payload_buf, compression, &mut write_buf)
                            .await?;
                        stream.flush().await?;
                        profile = Some(game_profile);
                    }
                    0x03 => {
                        state = ConnectionState::Configuration;
                        payload_buf.clear();
                        encode_clientbound_known_packs(
                            &config.status.version_name,
                            &mut payload_buf,
                        );
                        send_packet(&mut stream, 0x0E, &payload_buf, compression, &mut write_buf)
                            .await?;
                        stream.flush().await?;
                    }
                    _ => {
                        return Err(NetworkError::Protocol(ProtocolError::UnknownPacket(
                            packet_id, state,
                        )));
                    }
                },
                ConnectionState::Configuration => match packet_id {
                    0x00 | 0x01 | 0x02 => {}
                    0x07 => {
                        let mut registries = Vec::new();
                        build_minimal_registries(&mut registries);
                        for (reg_pkt_id, reg_payload) in registries {
                            send_packet(
                                &mut stream,
                                reg_pkt_id,
                                &reg_payload,
                                compression,
                                &mut write_buf,
                            )
                            .await?;
                        }
                        payload_buf.clear();
                        send_packet(&mut stream, 0x03, &payload_buf, compression, &mut write_buf)
                            .await?;
                        stream.flush().await?;
                    }
                    0x03 => {
                        state = ConnectionState::Play;
                        cleanup.activate();
                        let active_profile = profile
                            .clone()
                            .unwrap_or_else(|| GameProfile::offline("Player").unwrap());
                        info!(
                            "{} ({}) joined the game (entity_id={})",
                            active_profile.username, active_profile.uuid, entity_id
                        );

                        let new_session = Arc::new(PlayerSession {
                            entity_id,
                            profile: active_profile.clone(),
                            transform: Default::default(),
                            equipment: Default::default(),
                            hotbar_items: Default::default(),
                            held_slot: AtomicU8::new(0),
                            gamemode: AtomicU8::new(1),
                            sneaking: AtomicBool::new(false),
                            sprinting: AtomicBool::new(false),
                            fall_flying: AtomicBool::new(false),
                            swimming: AtomicBool::new(false),
                            ping_ms: AtomicU32::new(1),
                            last_keep_alive_id: AtomicI64::new(0),
                            kick_flag: AtomicBool::new(false),
                            tx: outbound_tx.clone(),
                        });
                        players.insert(Arc::clone(&new_session));
                        session = Some(Arc::clone(&new_session));

                        let view_dist = config.gameplay.view_distance as i32;
                        payload_buf.clear();
                        encode_play_login(
                            entity_id,
                            view_dist,
                            config.gameplay.simulation_distance as i32,
                            &mut payload_buf,
                        );
                        send_packet(
                            &mut stream,
                            CLIENTBOUND_PLAY_LOGIN_ID,
                            &payload_buf,
                            compression,
                            &mut write_buf,
                        )
                        .await?;

                        payload_buf.clear();
                        encode_command_tree(&mut payload_buf);
                        send_packet(
                            &mut stream,
                            CLIENTBOUND_PLAY_COMMANDS_ID,
                            &payload_buf,
                            compression,
                            &mut write_buf,
                        )
                        .await?;

                        payload_buf.clear();
                        encode_player_abilities(1, &mut payload_buf);
                        send_packet(
                            &mut stream,
                            CLIENTBOUND_PLAY_PLAYER_ABILITIES_ID,
                            &payload_buf,
                            compression,
                            &mut write_buf,
                        )
                        .await?;

                        payload_buf.clear();
                        encode_player_position(1, 8.5, -59.0, 8.5, 0.0, 0.0, &mut payload_buf);
                        send_packet(
                            &mut stream,
                            CLIENTBOUND_PLAY_POSITION_ID,
                            &payload_buf,
                            compression,
                            &mut write_buf,
                        )
                        .await?;

                        payload_buf.clear();
                        encode_game_event(13, 0.0, &mut payload_buf);
                        send_packet(
                            &mut stream,
                            CLIENTBOUND_PLAY_GAME_EVENT_ID,
                            &payload_buf,
                            compression,
                            &mut write_buf,
                        )
                        .await?;

                        let adaptive_dist =
                            metrics.effective_view_distance.load(Ordering::Relaxed) as i32;
                        let spawn_radius = adaptive_dist.min(6);
                        stream_chunks_around(
                            &mut stream,
                            &world,
                            0,
                            0,
                            spawn_radius,
                            &mut sent_chunks,
                            compression,
                            &mut payload_buf,
                            &mut write_buf,
                        )
                        .await?;

                        let all_sessions = players.all();
                        let tab_entries: Vec<(&GameProfile, u8, i32)> = all_sessions
                            .iter()
                            .map(|s| {
                                (
                                    &s.profile,
                                    s.get_gamemode(),
                                    s.ping_ms.load(Ordering::Relaxed) as i32,
                                )
                            })
                            .collect();
                        payload_buf.clear();
                        encode_player_info_add(&tab_entries, &mut payload_buf);
                        send_packet(
                            &mut stream,
                            CLIENTBOUND_PLAY_PLAYER_INFO_UPDATE_ID,
                            &payload_buf,
                            compression,
                            &mut write_buf,
                        )
                        .await?;

                        for other in &all_sessions {
                            if other.entity_id != entity_id && !other.is_spectator() {
                                let t = *other.transform.read();
                                payload_buf.clear();
                                encode_spawn_player_entity(
                                    other.entity_id,
                                    other.profile.uuid,
                                    t.x,
                                    t.y,
                                    t.z,
                                    t.yaw,
                                    t.pitch,
                                    &mut payload_buf,
                                );
                                send_packet(
                                    &mut stream,
                                    CLIENTBOUND_PLAY_SPAWN_ENTITY_ID,
                                    &payload_buf,
                                    compression,
                                    &mut write_buf,
                                )
                                .await?;

                                payload_buf.clear();
                                encode_entity_metadata(
                                    other.entity_id,
                                    other.entity_flags(),
                                    other.entity_pose(),
                                    &mut payload_buf,
                                );
                                send_packet(
                                    &mut stream,
                                    CLIENTBOUND_PLAY_SET_ENTITY_DATA_ID,
                                    &payload_buf,
                                    compression,
                                    &mut write_buf,
                                )
                                .await?;

                                let pairs = other.equipment.read().as_slot_pairs();
                                payload_buf.clear();
                                encode_entity_equipment_all(
                                    other.entity_id,
                                    &pairs,
                                    &mut payload_buf,
                                );
                                send_packet(
                                    &mut stream,
                                    CLIENTBOUND_PLAY_SET_EQUIPMENT_ID,
                                    &payload_buf,
                                    compression,
                                    &mut write_buf,
                                )
                                .await?;
                            }
                        }

                        let mut new_info_buf = BytesMut::with_capacity(128);
                        encode_player_info_add(&[(&active_profile, 1, 1)], &mut new_info_buf);
                        players.broadcast_except(
                            entity_id,
                            CLIENTBOUND_PLAY_PLAYER_INFO_UPDATE_ID,
                            new_info_buf.freeze(),
                        );

                        let mut new_spawn_buf = BytesMut::with_capacity(128);
                        encode_spawn_player_entity(
                            entity_id,
                            active_profile.uuid,
                            8.5,
                            -59.0,
                            8.5,
                            0.0,
                            0.0,
                            &mut new_spawn_buf,
                        );
                        players.broadcast_except(
                            entity_id,
                            CLIENTBOUND_PLAY_SPAWN_ENTITY_ID,
                            new_spawn_buf.freeze(),
                        );

                        let mut self_meta_buf = BytesMut::with_capacity(32);
                        encode_entity_metadata(entity_id, 0, 0, &mut self_meta_buf);
                        players.broadcast_except(
                            entity_id,
                            CLIENTBOUND_PLAY_SET_ENTITY_DATA_ID,
                            self_meta_buf.freeze(),
                        );

                        broadcast_system_chat(
                            &players,
                            &format!("&e{} присоединился к игре", active_profile.username),
                        );

                        stream.flush().await?;
                    }
                    _ => {
                        debug!("Ignoring configuration packet {:#04x}", packet_id);
                    }
                },
                ConnectionState::Play => {
                    if let Some(ref active_session) = session {
                        match packet_id {
                            0x06 => {
                                if let Ok(cmd) = packet_data.read_string(32767) {
                                    execute_command(
                                        &cmd,
                                        CommandContext {
                                            source: CommandSource::Player(active_session),
                                            players: &players,
                                            world: &world,
                                            config: &config,
                                            metrics: &metrics,
                                            boot_time,
                                            shutdown_tx: &shutdown_tx,
                                        },
                                    );
                                }
                            }
                            0x08 => {
                                if let Ok(msg) = packet_data.read_string(256) {
                                    broadcast_chat_message(active_session, &msg, &players);
                                }
                            }
                            0x0E => {
                                if let (Ok(tx_id), Ok(text)) =
                                    (packet_data.read_varint(), packet_data.read_string(32500))
                                {
                                    handle_command_suggestions(
                                        tx_id,
                                        &text,
                                        active_session,
                                        &players,
                                    );
                                }
                            }
                            0x1B => {
                                if let Ok(sent_ms) = packet_data.read_i64_be() {
                                    let now_ms = SystemTime::now()
                                        .duration_since(UNIX_EPOCH)
                                        .map(|d| d.as_millis() as i64)
                                        .unwrap_or(sent_ms);
                                    let rtt = now_ms.saturating_sub(sent_ms).clamp(1, 9999) as u32;
                                    active_session.ping_ms.store(rtt, Ordering::Relaxed);
                                }
                            }
                            0x1D => {
                                if let (Ok(x), Ok(y), Ok(z), Ok(flags)) = (
                                    packet_data.read_f64_be(),
                                    packet_data.read_f64_be(),
                                    packet_data.read_f64_be(),
                                    packet_data.read_u8_val(),
                                ) {
                                    let mut current = *active_session.transform.read();
                                    current.x = x;
                                    current.y = y;
                                    current.z = z;
                                    current.on_ground = (flags & 0x01) != 0;
                                    *active_session.transform.write() = current;

                                    if current.on_ground
                                        && active_session.fall_flying.swap(false, Ordering::Relaxed)
                                    {
                                        broadcast_metadata(entity_id, active_session, &players);
                                    }

                                    if !active_session.is_spectator() {
                                        broadcast_movement(entity_id, current, &players);
                                    }
                                    maybe_stream_new_chunks(
                                        &mut stream,
                                        &world,
                                        &config,
                                        &metrics,
                                        current.x,
                                        current.z,
                                        &mut last_chunk_pos,
                                        &mut sent_chunks,
                                        compression,
                                        &mut payload_buf,
                                        &mut write_buf,
                                    )
                                    .await?;
                                }
                            }
                            0x1E => {
                                if let (Ok(x), Ok(y), Ok(z), Ok(yaw), Ok(pitch), Ok(flags)) = (
                                    packet_data.read_f64_be(),
                                    packet_data.read_f64_be(),
                                    packet_data.read_f64_be(),
                                    packet_data.read_f32_be(),
                                    packet_data.read_f32_be(),
                                    packet_data.read_u8_val(),
                                ) {
                                    let current = windy_entities::EntityTransform {
                                        x,
                                        y,
                                        z,
                                        yaw,
                                        pitch,
                                        on_ground: (flags & 0x01) != 0,
                                    };
                                    *active_session.transform.write() = current;

                                    if current.on_ground
                                        && active_session.fall_flying.swap(false, Ordering::Relaxed)
                                    {
                                        broadcast_metadata(entity_id, active_session, &players);
                                    }

                                    if !active_session.is_spectator() {
                                        broadcast_movement(entity_id, current, &players);
                                    }
                                    maybe_stream_new_chunks(
                                        &mut stream,
                                        &world,
                                        &config,
                                        &metrics,
                                        current.x,
                                        current.z,
                                        &mut last_chunk_pos,
                                        &mut sent_chunks,
                                        compression,
                                        &mut payload_buf,
                                        &mut write_buf,
                                    )
                                    .await?;
                                }
                            }
                            0x1F => {
                                if let (Ok(yaw), Ok(pitch), Ok(flags)) = (
                                    packet_data.read_f32_be(),
                                    packet_data.read_f32_be(),
                                    packet_data.read_u8_val(),
                                ) {
                                    let mut current = *active_session.transform.read();
                                    current.yaw = yaw;
                                    current.pitch = pitch;
                                    current.on_ground = (flags & 0x01) != 0;
                                    *active_session.transform.write() = current;
                                    if !active_session.is_spectator() {
                                        broadcast_movement(entity_id, current, &players);
                                    }
                                }
                            }
                            0x28 => {
                                if let (Ok(status), Ok((bx, by, bz)), Ok(_face), Ok(sequence)) = (
                                    packet_data.read_varint(),
                                    packet_data.read_position(),
                                    packet_data.read_u8_val(),
                                    packet_data.read_varint(),
                                ) {
                                    if status == 6 {
                                        let mut eq = active_session.equipment.write();
                                        let eq_ref = &mut *eq;
                                        std::mem::swap(&mut eq_ref.mainhand, &mut eq_ref.offhand);
                                        let pairs = eq.as_slot_pairs();
                                        drop(eq);
                                        broadcast_equipment(entity_id, &pairs, &players);
                                    } else if !active_session.is_spectator()
                                        && (status == 0 || status == 2)
                                        && world.set_block_world(bx, by, bz, BlockStateId::AIR)
                                    {
                                        let mut upd_buf = BytesMut::with_capacity(16);
                                        encode_block_update(bx, by, bz, 0, &mut upd_buf);
                                        players.broadcast_all(
                                            CLIENTBOUND_PLAY_BLOCK_UPDATE_ID,
                                            upd_buf.freeze(),
                                        );
                                    }
                                    payload_buf.clear();
                                    encode_block_changed_ack(sequence, &mut payload_buf);
                                    send_packet(
                                        &mut stream,
                                        CLIENTBOUND_PLAY_BLOCK_CHANGED_ACK_ID,
                                        &payload_buf,
                                        compression,
                                        &mut write_buf,
                                    )
                                    .await?;
                                    stream.flush().await?;
                                }
                            }
                            0x29 => {
                                if let (Ok(_eid), Ok(action), Ok(_jump_boost)) = (
                                    packet_data.read_varint(),
                                    packet_data.read_varint(),
                                    packet_data.read_varint(),
                                ) {
                                    match action {
                                        0 => active_session.sneaking.store(true, Ordering::Relaxed),
                                        1 => {
                                            active_session.sneaking.store(false, Ordering::Relaxed)
                                        }
                                        3 => {
                                            active_session.sprinting.store(true, Ordering::Relaxed)
                                        }
                                        4 => {
                                            active_session.sprinting.store(false, Ordering::Relaxed)
                                        }
                                        8 => active_session
                                            .fall_flying
                                            .store(true, Ordering::Relaxed),
                                        _ => {}
                                    }
                                    if !active_session.is_spectator() {
                                        broadcast_metadata(entity_id, active_session, &players);
                                    }
                                }
                            }
                            0x2A => {
                                if let Ok(flags) = packet_data.read_u8_val() {
                                    let is_sneak = (flags & 0x20) != 0;
                                    let is_sprint = (flags & 0x10) != 0;
                                    active_session.sneaking.store(is_sneak, Ordering::Relaxed);
                                    active_session.sprinting.store(is_sprint, Ordering::Relaxed);
                                    if !active_session.is_spectator() {
                                        broadcast_metadata(entity_id, active_session, &players);
                                    }
                                }
                            }
                            0x34 => {
                                if let Ok(slot) = packet_data.read_u16_be() {
                                    active_session.set_held_slot((slot & 0xFF) as u8);
                                    if !active_session.is_spectator() {
                                        let pairs = active_session.equipment.read().as_slot_pairs();
                                        broadcast_equipment(entity_id, &pairs, &players);
                                    }
                                }
                            }
                            0x37 => {
                                if let Ok(slot_num) = packet_data.read_u16_be() {
                                    let slot_idx = slot_num as i16;
                                    let item_count = packet_data.read_varint().unwrap_or(0);
                                    let item_id = if item_count > 0 {
                                        packet_data.read_varint().unwrap_or(0)
                                    } else {
                                        0
                                    };

                                    match slot_idx {
                                        5 => active_session.equipment.write().helmet = item_id,
                                        6 => active_session.equipment.write().chestplate = item_id,
                                        7 => active_session.equipment.write().leggings = item_id,
                                        8 => active_session.equipment.write().boots = item_id,
                                        45 => active_session.equipment.write().offhand = item_id,
                                        36..=44 => {
                                            let hb_idx = (slot_idx - 36) as usize;
                                            active_session.hotbar_items.write()[hb_idx] = item_id;
                                            if hb_idx as u8 == active_session.get_held_slot() {
                                                active_session.equipment.write().mainhand = item_id;
                                            }
                                        }
                                        _ => {}
                                    }

                                    if !active_session.is_spectator() {
                                        let pairs = active_session.equipment.read().as_slot_pairs();
                                        broadcast_equipment(entity_id, &pairs, &players);
                                    }
                                }
                            }
                            0x3C => {
                                if let Ok(hand) = packet_data.read_varint() {
                                    if !active_session.is_spectator() {
                                        let anim_id = if hand == 0 { 0u8 } else { 3u8 };
                                        let mut anim_buf = BytesMut::with_capacity(8);
                                        encode_entity_animation(entity_id, anim_id, &mut anim_buf);
                                        players.broadcast_except(
                                            entity_id,
                                            CLIENTBOUND_PLAY_ENTITY_ANIMATION_ID,
                                            anim_buf.freeze(),
                                        );
                                    }
                                }
                            }
                            0x3F => {
                                if let (
                                    Ok(_hand),
                                    Ok((bx, by, bz)),
                                    Ok(face),
                                    Ok(_cx),
                                    Ok(_cy),
                                    Ok(_cz),
                                    Ok(_inside),
                                    Ok(_world_border),
                                    Ok(sequence),
                                ) = (
                                    packet_data.read_varint(),
                                    packet_data.read_position(),
                                    packet_data.read_varint(),
                                    packet_data.read_f32_be(),
                                    packet_data.read_f32_be(),
                                    packet_data.read_f32_be(),
                                    packet_data.read_bool(),
                                    packet_data.read_bool(),
                                    packet_data.read_varint(),
                                ) {
                                    if !active_session.is_spectator() {
                                        let (dx, dy, dz) = match face {
                                            0 => (0, -1, 0),
                                            1 => (0, 1, 0),
                                            2 => (0, 0, -1),
                                            3 => (0, 0, 1),
                                            4 => (-1, 0, 0),
                                            5 => (1, 0, 0),
                                            _ => (0, 0, 0),
                                        };
                                        let tx = bx + dx;
                                        let ty = by + dy;
                                        let tz = bz + dz;
                                        let block_state = BlockStateId::from_hotbar_slot(
                                            active_session.get_held_slot(),
                                        );
                                        if world.set_block_world(tx, ty, tz, block_state) {
                                            let mut upd_buf = BytesMut::with_capacity(16);
                                            encode_block_update(
                                                tx,
                                                ty,
                                                tz,
                                                block_state.0,
                                                &mut upd_buf,
                                            );
                                            players.broadcast_all(
                                                CLIENTBOUND_PLAY_BLOCK_UPDATE_ID,
                                                upd_buf.freeze(),
                                            );
                                        }
                                    }
                                    payload_buf.clear();
                                    encode_block_changed_ack(sequence, &mut payload_buf);
                                    send_packet(
                                        &mut stream,
                                        CLIENTBOUND_PLAY_BLOCK_CHANGED_ACK_ID,
                                        &payload_buf,
                                        compression,
                                        &mut write_buf,
                                    )
                                    .await?;
                                    stream.flush().await?;
                                }
                            }
                            0x40 => {
                                if let (Ok(_hand), Ok(_seq), Ok(_yaw), Ok(_pitch)) = (
                                    packet_data.read_varint(),
                                    packet_data.read_varint(),
                                    packet_data.read_f32_be(),
                                    packet_data.read_f32_be(),
                                ) {
                                    let held = active_session.get_held_slot() as usize;
                                    let held_item = active_session.hotbar_items.read()[held];
                                    let armor_target = match held_item {
                                        862 | 870 | 874 | 882 => Some((5u8, 39i32)),
                                        759 | 863 | 871 | 875 | 883 => Some((4u8, 38i32)),
                                        864 | 872 | 876 | 884 => Some((3u8, 37i32)),
                                        865 | 873 | 877 | 885 => Some((2u8, 36i32)),
                                        _ => None,
                                    };
                                    if let Some((eq_slot, inv_slot)) = armor_target {
                                        let prev_armor = {
                                            let mut eq = active_session.equipment.write();
                                            let old = match eq_slot {
                                                2 => std::mem::replace(&mut eq.boots, held_item),
                                                3 => std::mem::replace(&mut eq.leggings, held_item),
                                                4 => {
                                                    std::mem::replace(&mut eq.chestplate, held_item)
                                                }
                                                5 => std::mem::replace(&mut eq.helmet, held_item),
                                                _ => 0,
                                            };
                                            eq.mainhand = old;
                                            old
                                        };
                                        active_session.hotbar_items.write()[held] = prev_armor;

                                        let mut armor_pkt = BytesMut::with_capacity(24);
                                        encode_set_player_inventory(
                                            inv_slot,
                                            held_item,
                                            1,
                                            &mut armor_pkt,
                                        );
                                        send_packet(
                                            &mut stream,
                                            CLIENTBOUND_PLAY_SET_PLAYER_INVENTORY_ID,
                                            &armor_pkt,
                                            compression,
                                            &mut write_buf,
                                        )
                                        .await?;

                                        let mut hand_pkt = BytesMut::with_capacity(24);
                                        encode_set_player_inventory(
                                            held as i32,
                                            prev_armor,
                                            if prev_armor > 0 { 1 } else { 0 },
                                            &mut hand_pkt,
                                        );
                                        send_packet(
                                            &mut stream,
                                            CLIENTBOUND_PLAY_SET_PLAYER_INVENTORY_ID,
                                            &hand_pkt,
                                            compression,
                                            &mut write_buf,
                                        )
                                        .await?;
                                        stream.flush().await?;

                                        if !active_session.is_spectator() {
                                            let pairs =
                                                active_session.equipment.read().as_slot_pairs();
                                            broadcast_equipment(entity_id, &pairs, &players);
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        tokio::select! {
            read_res = stream.read_buf(&mut read_buf) => {
                let bytes_read = read_res?;
                if bytes_read == 0 {
                    if let Some(ref p) = profile {
                        info!("{} left the game", p.username);
                    }
                    return Err(NetworkError::ConnectionClosed);
                }
            }
            Some(outbound) = outbound_rx.recv() => {
                let is_disconnect = outbound.id == CLIENTBOUND_PLAY_DISCONNECT_ID;
                let mut pkt_payload = BytesMut::from(&outbound.payload[..]);
                send_packet(
                    &mut stream,
                    outbound.id,
                    &mut pkt_payload,
                    compression,
                    &mut write_buf,
                ).await?;
                while let Ok(more) = outbound_rx.try_recv() {
                    let mut more_payload = BytesMut::from(&more.payload[..]);
                    send_packet(
                        &mut stream,
                        more.id,
                        &mut more_payload,
                        compression,
                        &mut write_buf,
                    ).await?;
                }
                stream.flush().await?;
                if is_disconnect {
                    return Ok(());
                }
            }
            _ = keep_alive_interval.tick(), if state == ConnectionState::Play => {
                let now_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);
                if let Some(ref s) = session {
                    s.last_keep_alive_id.store(now_ms, Ordering::Relaxed);
                }
                payload_buf.clear();
                encode_keep_alive(now_ms, &mut payload_buf);
                send_packet(
                    &mut stream,
                    CLIENTBOUND_PLAY_KEEP_ALIVE_ID,
                    &payload_buf,
                    compression,
                    &mut write_buf,
                ).await?;
                stream.flush().await?;
            }
        }
    }
}

fn broadcast_metadata(entity_id: i32, session: &PlayerSession, players: &PlayerRegistry) {
    let mut meta_buf = BytesMut::with_capacity(32);
    encode_entity_metadata(
        entity_id,
        session.entity_flags(),
        session.entity_pose(),
        &mut meta_buf,
    );
    players.broadcast_except(
        entity_id,
        CLIENTBOUND_PLAY_SET_ENTITY_DATA_ID,
        meta_buf.freeze(),
    );
}

fn broadcast_equipment(entity_id: i32, pairs: &[(u8, i32); 6], players: &PlayerRegistry) {
    let mut eq_buf = BytesMut::with_capacity(48);
    encode_entity_equipment_all(entity_id, pairs, &mut eq_buf);
    players.broadcast_except(
        entity_id,
        CLIENTBOUND_PLAY_SET_EQUIPMENT_ID,
        eq_buf.freeze(),
    );
}

fn broadcast_movement(
    entity_id: i32,
    current: windy_entities::EntityTransform,
    players: &PlayerRegistry,
) {
    let mut sync_buf = BytesMut::with_capacity(64);
    encode_entity_position_sync(
        entity_id,
        current.x,
        current.y,
        current.z,
        current.yaw,
        current.pitch,
        current.on_ground,
        &mut sync_buf,
    );
    players.broadcast_except(
        entity_id,
        CLIENTBOUND_PLAY_ENTITY_POS_SYNC_ID,
        sync_buf.freeze(),
    );

    let mut head_buf = BytesMut::with_capacity(8);
    encode_rotate_head(entity_id, current.yaw, &mut head_buf);
    players.broadcast_except(
        entity_id,
        CLIENTBOUND_PLAY_ROTATE_HEAD_ID,
        head_buf.freeze(),
    );
}

#[allow(clippy::too_many_arguments)]
async fn maybe_stream_new_chunks(
    stream: &mut TcpStream,
    world: &World,
    config: &ServerConfig,
    metrics: &ServerMetrics,
    x: f64,
    z: f64,
    last_chunk_pos: &mut (i32, i32),
    sent_chunks: &mut HashSet<(i32, i32)>,
    compression: Option<i32>,
    payload_buf: &mut BytesMut,
    write_buf: &mut BytesMut,
) -> Result<(), NetworkError> {
    let cx = (x.floor() as i32) >> 4;
    let cz = (z.floor() as i32) >> 4;
    if (cx, cz) != *last_chunk_pos {
        *last_chunk_pos = (cx, cz);
        let adaptive_dist = metrics.effective_view_distance.load(Ordering::Relaxed) as i32;
        let stream_radius = adaptive_dist.min(8);
        stream_chunks_around(
            stream,
            world,
            cx,
            cz,
            stream_radius,
            sent_chunks,
            compression,
            payload_buf,
            write_buf,
        )
        .await?;
        stream.flush().await?;
    }
    Ok(())
}

fn extract_frame(buf: &mut BytesMut, compressed: bool) -> Result<Option<BytesMut>, NetworkError> {
    if buf.is_empty() {
        return Ok(None);
    }

    let Some((packet_len, prefix_len)) = try_decode_varint_prefix(buf)? else {
        return Ok(None);
    };

    if packet_len > MAX_PACKET_SIZE {
        return Err(NetworkError::Protocol(ProtocolError::PacketTooLarge(
            packet_len,
            MAX_PACKET_SIZE,
        )));
    }

    if buf.len() < prefix_len + packet_len {
        return Ok(None);
    }

    buf.advance(prefix_len);
    let raw_frame = buf.split_to(packet_len);

    if compressed {
        let decoded = decode_compressed_frame(raw_frame, MAX_PACKET_SIZE)?;
        Ok(Some(decoded))
    } else {
        Ok(Some(raw_frame))
    }
}
