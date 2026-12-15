use bytes::BytesMut;
use std::sync::Arc;
use tokio::sync::watch;
use windy_entities::{PlayerRegistry, PlayerSession};
use windy_protocol::packets::{
    encode_entity_position_sync, encode_game_event, encode_player_position, encode_rotate_head,
    encode_system_chat,
};

const CLIENTBOUND_PLAY_ENTITY_POS_SYNC_ID: i32 = 0x23;
const CLIENTBOUND_PLAY_GAME_EVENT_ID: i32 = 0x26;
const CLIENTBOUND_PLAY_POSITION_ID: i32 = 0x46;
const CLIENTBOUND_PLAY_ROTATE_HEAD_ID: i32 = 0x51;
const CLIENTBOUND_PLAY_SYSTEM_CHAT_ID: i32 = 0x77;

pub fn execute_command(
    raw: &str,
    sender: &Arc<PlayerSession>,
    players: &Arc<PlayerRegistry>,
    shutdown_tx: &watch::Sender<bool>,
) {
    let trimmed = raw.trim().trim_start_matches('/');
    let mut parts = trimmed.split_whitespace();
    let Some(cmd) = parts.next() else {
        return;
    };

    match cmd.to_ascii_lowercase().as_str() {
        "help" => {
            send_reply(
                sender,
                "[Windy-Core] Commands: /help, /list, /gamemode <0|1|2|3>, /tp <x> <y> <z>, /stop",
            );
        }
        "list" => {
            let all = players.all();
            let names: Vec<String> = all.iter().map(|p| p.profile.username.clone()).collect();
            send_reply(
                sender,
                &format!("Online ({}): {}", names.len(), names.join(", ")),
            );
        }
        "gamemode" => {
            let Some(arg) = parts.next() else {
                send_reply(
                    sender,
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
                    sender.set_gamemode(m);
                    let mut buf = BytesMut::with_capacity(16);
                    encode_game_event(3, m as f32, &mut buf);
                    sender.send(CLIENTBOUND_PLAY_GAME_EVENT_ID, buf.freeze());
                    send_reply(sender, &format!("Gamemode updated to {}", m));
                }
                None => {
                    send_reply(sender, "Unknown gamemode. Use 0, 1, 2, or 3.");
                }
            }
        }
        "tp" => {
            let coords: Vec<&str> = parts.collect();
            if coords.len() == 3 {
                if let (Ok(x), Ok(y), Ok(z)) = (
                    coords[0].parse::<f64>(),
                    coords[1].parse::<f64>(),
                    coords[2].parse::<f64>(),
                ) {
                    let mut t = *sender.transform.read();
                    t.x = x;
                    t.y = y;
                    t.z = z;
                    *sender.transform.write() = t;

                    let mut pos_buf = BytesMut::with_capacity(64);
                    encode_player_position(2, x, y, z, t.yaw, t.pitch, &mut pos_buf);
                    sender.send(CLIENTBOUND_PLAY_POSITION_ID, pos_buf.freeze());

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

                    send_reply(
                        sender,
                        &format!("Teleported to {:.1}, {:.1}, {:.1}", x, y, z),
                    );
                    return;
                }
            }
            send_reply(sender, "Usage: /tp <x> <y> <z>");
        }
        "stop" => {
            broadcast_system_chat(players, "[Windy-Core] Stopping server...");
            let _ = shutdown_tx.send(true);
        }
        other => {
            send_reply(sender, &format!("Unknown command: /{}", other));
        }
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
