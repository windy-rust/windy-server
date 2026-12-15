use bytes::{Buf, BytesMut};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tracing::{debug, error, info};
use windy_authentication::{AuthError, GameProfile};
use windy_config::ServerConfig;
use windy_protocol::codec::{
    decode_compressed_frame, frame_packet, try_decode_varint_prefix, PacketRead,
};
use windy_protocol::error::ProtocolError;
use windy_protocol::packets::{
    build_minimal_registries, encode_clientbound_known_packs, encode_game_event, encode_keep_alive,
    encode_login_disconnect, encode_login_success, encode_play_login, encode_player_position,
    encode_pong_response, encode_set_compression, encode_status_response, HandshakePacket,
    LoginStartPacket, NextState, StatusDescription, StatusPlayers, StatusResponsePayload,
    StatusVersion,
};
use windy_protocol::ConnectionState;

const MAX_PACKET_SIZE: usize = 2_097_152;
const CLIENTBOUND_PLAY_LOGIN_ID: i32 = 0x30;
const CLIENTBOUND_PLAY_POSITION_ID: i32 = 0x46;
const CLIENTBOUND_PLAY_GAME_EVENT_ID: i32 = 0x26;
const CLIENTBOUND_PLAY_KEEP_ALIVE_ID: i32 = 0x2B;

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
}

impl NetworkServer {
    pub fn new(config: Arc<ServerConfig>, online_count: Arc<AtomicUsize>) -> Self {
        Self {
            config,
            online_count,
            next_entity_id: Arc::new(AtomicI32::new(1)),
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
                            let entity_id = self.next_entity_id.fetch_add(1, Ordering::Relaxed);
                            tokio::spawn(async move {
                                if let Err(err) = handle_connection(stream, peer_addr, cfg, online, entity_id).await {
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

struct SessionTracker {
    online_count: Arc<AtomicUsize>,
    counted: bool,
}

impl SessionTracker {
    fn new(online_count: Arc<AtomicUsize>) -> Self {
        Self {
            online_count,
            counted: false,
        }
    }

    fn mark_online(&mut self) {
        if !self.counted {
            self.online_count.fetch_add(1, Ordering::Relaxed);
            self.counted = true;
        }
    }
}

impl Drop for SessionTracker {
    fn drop(&mut self) {
        if self.counted {
            self.online_count.fetch_sub(1, Ordering::Relaxed);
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

async fn handle_connection(
    mut stream: TcpStream,
    peer_addr: SocketAddr,
    config: Arc<ServerConfig>,
    online_count: Arc<AtomicUsize>,
    entity_id: i32,
) -> Result<(), NetworkError> {
    stream.set_nodelay(true)?;
    let mut read_buf = BytesMut::with_capacity(config.network.read_buffer_size);
    let mut write_buf = BytesMut::with_capacity(4096);
    let mut payload_buf = BytesMut::with_capacity(2048);
    let mut state = ConnectionState::Handshaking;
    let mut compression: Option<i32> = None;
    let mut profile: Option<GameProfile> = None;
    let mut tracker = SessionTracker::new(Arc::clone(&online_count));
    let mut keep_alive_interval = tokio::time::interval(Duration::from_secs(15));
    keep_alive_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        while let Some(mut packet_data) = extract_frame(&mut read_buf, compression.is_some())? {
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
                                    "Outdated client/server! Required protocol {} ({})",
                                    config.status.protocol_version, config.status.version_name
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
                        tracker.mark_online();
                        if let Some(ref p) = profile {
                            info!(
                                "{} ({}) joined the game (entity_id={})",
                                p.username, p.uuid, entity_id
                            );
                        }

                        payload_buf.clear();
                        encode_play_login(
                            entity_id,
                            config.gameplay.view_distance as i32,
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
                        encode_game_event(13, 0.0, &mut payload_buf);
                        send_packet(
                            &mut stream,
                            CLIENTBOUND_PLAY_GAME_EVENT_ID,
                            &payload_buf,
                            compression,
                            &mut write_buf,
                        )
                        .await?;

                        payload_buf.clear();
                        encode_player_position(1, 0.0, 64.0, 0.0, 0.0, 0.0, &mut payload_buf);
                        send_packet(
                            &mut stream,
                            CLIENTBOUND_PLAY_POSITION_ID,
                            &payload_buf,
                            compression,
                            &mut write_buf,
                        )
                        .await?;

                        stream.flush().await?;
                    }
                    _ => {
                        debug!("Ignoring configuration packet {:#04x}", packet_id);
                    }
                },
                ConnectionState::Play => {
                    debug!(
                        "Play packet {:#04x} ({} bytes)",
                        packet_id,
                        packet_data.len()
                    );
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
            _ = keep_alive_interval.tick(), if state == ConnectionState::Play => {
                let now_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);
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
