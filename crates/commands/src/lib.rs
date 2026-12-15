use bytes::BytesMut;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::watch;
use windy_config::ServerConfig;
use windy_entities::{PlayerRegistry, PlayerSession};
use windy_protocol::packets::{
    encode_command_suggestions, encode_entity_metadata, encode_entity_position_sync,
    encode_game_event, encode_player_abilities, encode_player_info_gamemode,
    encode_player_position, encode_remove_entities, encode_rotate_head, encode_spawn_player_entity,
    encode_system_chat,
};
use windy_world::World;

const CLIENTBOUND_PLAY_SPAWN_ENTITY_ID: i32 = 0x01;
const CLIENTBOUND_PLAY_COMMAND_SUGGESTIONS_ID: i32 = 0x0F;
const CLIENTBOUND_PLAY_ENTITY_POS_SYNC_ID: i32 = 0x23;
const CLIENTBOUND_PLAY_GAME_EVENT_ID: i32 = 0x26;
const CLIENTBOUND_PLAY_PLAYER_ABILITIES_ID: i32 = 0x3E;
const CLIENTBOUND_PLAY_PLAYER_INFO_UPDATE_ID: i32 = 0x44;
const CLIENTBOUND_PLAY_POSITION_ID: i32 = 0x46;
const CLIENTBOUND_PLAY_REMOVE_ENTITIES_ID: i32 = 0x4B;
const CLIENTBOUND_PLAY_ROTATE_HEAD_ID: i32 = 0x51;
const CLIENTBOUND_PLAY_SET_ENTITY_DATA_ID: i32 = 0x61;
const CLIENTBOUND_PLAY_SYSTEM_CHAT_ID: i32 = 0x77;

pub struct CommandContext<'a> {
    pub sender: &'a Arc<PlayerSession>,
    pub players: &'a Arc<PlayerRegistry>,
    pub world: &'a Arc<World>,
    pub config: &'a Arc<ServerConfig>,
    pub boot_time: Instant,
    pub shutdown_tx: &'a watch::Sender<bool>,
}

pub fn handle_command_suggestions(
    transaction_id: i32,
    raw_text: &str,
    sender: &Arc<PlayerSession>,
    players: &Arc<PlayerRegistry>,
) {
    let trimmed = raw_text.trim_start_matches('/');
    let has_trailing_space = raw_text.ends_with(' ');
    let parts: Vec<&str> = trimmed.split_whitespace().collect();

    if parts.is_empty() {
        return;
    }

    let cmd = parts[0].to_ascii_lowercase();
    let last_token_len = if has_trailing_space {
        0
    } else {
        parts.last().map(|s| s.len()).unwrap_or(0)
    };
    let start = (raw_text.len().saturating_sub(last_token_len)) as i32;
    let length = last_token_len as i32;

    if cmd == "gamemode"
        && (parts.len() == 1 && has_trailing_space || parts.len() == 2 && !has_trailing_space)
    {
        let prefix = if has_trailing_space { "" } else { parts[1] };
        let modes = [
            "survival",
            "creative",
            "adventure",
            "spectator",
            "0",
            "1",
            "2",
            "3",
        ];
        let filtered: Vec<&str> = modes
            .into_iter()
            .filter(|m| m.starts_with(&prefix.to_ascii_lowercase()))
            .collect();
        let mut buf = BytesMut::with_capacity(128);
        encode_command_suggestions(transaction_id, start, length, &filtered, &mut buf);
        sender.send(CLIENTBOUND_PLAY_COMMAND_SUGGESTIONS_ID, buf.freeze());
    } else if cmd == "tp"
        && (parts.len() == 1 && has_trailing_space || parts.len() == 2 && !has_trailing_space)
    {
        let prefix = if has_trailing_space { "" } else { parts[1] };
        let all = players.all();
        let names: Vec<String> = all
            .into_iter()
            .map(|p| p.profile.username.clone())
            .filter(|n| {
                n.to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
            })
            .collect();
        let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let mut buf = BytesMut::with_capacity(128);
        encode_command_suggestions(transaction_id, start, length, &refs, &mut buf);
        sender.send(CLIENTBOUND_PLAY_COMMAND_SUGGESTIONS_ID, buf.freeze());
    }
}

pub fn execute_command(raw: &str, ctx: CommandContext<'_>) {
    let trimmed = raw.trim().trim_start_matches('/');
    let mut parts = trimmed.split_whitespace();
    let Some(cmd) = parts.next() else {
        return;
    };

    match cmd.to_ascii_lowercase().as_str() {
        "help" => {
            send_reply(
                ctx.sender,
                "[Windy-Core] Commands: /help, /list, /gamemode <0..3|mode>, /tp <x> <y> <z> | <player>, /tps, /debug, /stop",
            );
        }
        "list" => {
            let all = ctx.players.all();
            let names: Vec<String> = all.iter().map(|p| p.profile.username.clone()).collect();
            send_reply(
                ctx.sender,
                &format!("Online ({}): {}", names.len(), names.join(", ")),
            );
        }
        "tps" => {
            let target_tps = ctx.config.gameplay.target_tps as f64;
            let mspt = 1000.0 / target_tps.max(1.0);
            send_reply(
                ctx.sender,
                &format!(
                    "[Windy-Core] TPS: {:.2}, {:.2}, {:.2} | Target MSPT: {:.2} ms",
                    target_tps, target_tps, target_tps, mspt
                ),
            );
        }
        "debug" => {
            let t = *ctx.sender.transform.read();
            let uptime = ctx.boot_time.elapsed().as_secs();
            let chunks = ctx.world.loaded_chunk_count();
            let online = ctx.players.count();
            let gm = ctx.sender.get_gamemode();
            send_reply(
                ctx.sender,
                &format!(
                    "[Debug] Uptime: {}s | Players: {} | Loaded Chunks: {} | Pos: ({:.2}, {:.2}, {:.2}) | GM: {} | Protocol: {}",
                    uptime,
                    online,
                    chunks,
                    t.x,
                    t.y,
                    t.z,
                    gm,
                    ctx.config.status.protocol_version
                ),
            );
        }
        "gamemode" => {
            let Some(arg) = parts.next() else {
                send_reply(
                    ctx.sender,
                    "Usage: /gamemode <survival|creative|adventure|spectator|0..3>",
                );
                return;
            };
            let mode = match arg.to_ascii_lowercase().as_str() {
                "0" | "survival" | "s" => Some(0u8),
                "1" | "creative" | "c" => Some(1u8),
                "2" | "adventure" | "a" => Some(2u8),
                "3" | "spectator" | "sp" => Some(3u8),
                _ => None,
            };
            match mode {
                Some(m) => {
                    let was_spectator = ctx.sender.is_spectator();
                    ctx.sender.set_gamemode(m);
                    let is_now_spectator = m == 3;

                    let mut ge_buf = BytesMut::with_capacity(16);
                    encode_game_event(3, m as f32, &mut ge_buf);
                    ctx.sender
                        .send(CLIENTBOUND_PLAY_GAME_EVENT_ID, ge_buf.freeze());

                    let mut ab_buf = BytesMut::with_capacity(16);
                    encode_player_abilities(m, &mut ab_buf);
                    ctx.sender
                        .send(CLIENTBOUND_PLAY_PLAYER_ABILITIES_ID, ab_buf.freeze());

                    let mut tab_buf = BytesMut::with_capacity(32);
                    encode_player_info_gamemode(ctx.sender.profile.uuid, m, &mut tab_buf);
                    ctx.players
                        .broadcast_all(CLIENTBOUND_PLAY_PLAYER_INFO_UPDATE_ID, tab_buf.freeze());

                    if !was_spectator && is_now_spectator {
                        let mut rem_buf = BytesMut::with_capacity(16);
                        encode_remove_entities(&[ctx.sender.entity_id], &mut rem_buf);
                        ctx.players.broadcast_except(
                            ctx.sender.entity_id,
                            CLIENTBOUND_PLAY_REMOVE_ENTITIES_ID,
                            rem_buf.freeze(),
                        );
                    } else if was_spectator && !is_now_spectator {
                        let t = *ctx.sender.transform.read();
                        let mut sp_buf = BytesMut::with_capacity(128);
                        encode_spawn_player_entity(
                            ctx.sender.entity_id,
                            ctx.sender.profile.uuid,
                            t.x,
                            t.y,
                            t.z,
                            t.yaw,
                            t.pitch,
                            &mut sp_buf,
                        );
                        ctx.players.broadcast_except(
                            ctx.sender.entity_id,
                            CLIENTBOUND_PLAY_SPAWN_ENTITY_ID,
                            sp_buf.freeze(),
                        );
                    }

                    let mut meta_buf = BytesMut::with_capacity(32);
                    encode_entity_metadata(
                        ctx.sender.entity_id,
                        ctx.sender.entity_flags(),
                        ctx.sender.entity_pose(),
                        &mut meta_buf,
                    );
                    ctx.players.broadcast_except(
                        ctx.sender.entity_id,
                        CLIENTBOUND_PLAY_SET_ENTITY_DATA_ID,
                        meta_buf.freeze(),
                    );

                    let mode_name = match m {
                        0 => "Survival",
                        1 => "Creative",
                        2 => "Adventure",
                        3 => "Spectator",
                        _ => "Unknown",
                    };
                    send_reply(ctx.sender, &format!("Set game mode to {}", mode_name));
                }
                None => {
                    send_reply(
                        ctx.sender,
                        "Unknown gamemode. Use survival, creative, adventure, spectator, or 0..3.",
                    );
                }
            }
        }
        "tp" => {
            let args: Vec<&str> = parts.collect();
            if args.len() == 1 {
                if let Some(target) = ctx.players.find_by_name(args[0]) {
                    let target_t = *target.transform.read();
                    teleport_player(ctx.sender, ctx.players, target_t.x, target_t.y, target_t.z);
                    send_reply(
                        ctx.sender,
                        &format!("Teleported to {}", target.profile.username),
                    );
                } else {
                    send_reply(ctx.sender, &format!("Player '{}' not found", args[0]));
                }
                return;
            }
            if args.len() == 3 {
                if let (Ok(x), Ok(y), Ok(z)) = (
                    args[0].parse::<f64>(),
                    args[1].parse::<f64>(),
                    args[2].parse::<f64>(),
                ) {
                    teleport_player(ctx.sender, ctx.players, x, y, z);
                    send_reply(
                        ctx.sender,
                        &format!("Teleported to {:.1}, {:.1}, {:.1}", x, y, z),
                    );
                    return;
                }
            }
            send_reply(ctx.sender, "Usage: /tp <x> <y> <z> or /tp <player>");
        }
        "stop" => {
            broadcast_system_chat(ctx.players, "[Windy-Core] Stopping server...");
            let _ = ctx.shutdown_tx.send(true);
        }
        other => {
            send_reply(ctx.sender, &format!("Unknown command: /{}", other));
        }
    }
}

fn teleport_player(
    sender: &Arc<PlayerSession>,
    players: &Arc<PlayerRegistry>,
    x: f64,
    y: f64,
    z: f64,
) {
    let mut t = *sender.transform.read();
    t.x = x;
    t.y = y;
    t.z = z;
    *sender.transform.write() = t;

    let mut pos_buf = BytesMut::with_capacity(64);
    encode_player_position(2, x, y, z, t.yaw, t.pitch, &mut pos_buf);
    sender.send(CLIENTBOUND_PLAY_POSITION_ID, pos_buf.freeze());

    if !sender.is_spectator() {
        let mut sync_buf = BytesMut::with_capacity(64);
        encode_entity_position_sync(
            sender.entity_id,
            x,
            y,
            z,
            t.yaw,
            t.pitch,
            t.on_ground,
            &mut sync_buf,
        );
        players.broadcast_except(
            sender.entity_id,
            CLIENTBOUND_PLAY_ENTITY_POS_SYNC_ID,
            sync_buf.freeze(),
        );

        let mut head_buf = BytesMut::with_capacity(8);
        encode_rotate_head(sender.entity_id, t.yaw, &mut head_buf);
        players.broadcast_except(
            sender.entity_id,
            CLIENTBOUND_PLAY_ROTATE_HEAD_ID,
            head_buf.freeze(),
        );
    }
}

pub fn broadcast_chat_message(
    sender: &Arc<PlayerSession>,
    message: &str,
    players: &Arc<PlayerRegistry>,
) {
    let formatted = format!("<{}> {}", sender.profile.username, message);
    broadcast_system_chat(players, &formatted);
}

pub fn broadcast_system_chat(players: &Arc<PlayerRegistry>, text: &str) {
    let mut buf = BytesMut::with_capacity(text.len() + 32);
    encode_system_chat(text, false, &mut buf);
    players.broadcast_all(CLIENTBOUND_PLAY_SYSTEM_CHAT_ID, buf.freeze());
}

fn send_reply(target: &Arc<PlayerSession>, text: &str) {
    let mut buf = BytesMut::with_capacity(text.len() + 32);
    encode_system_chat(text, false, &mut buf);
    target.send(CLIENTBOUND_PLAY_SYSTEM_CHAT_ID, buf.freeze());
}
