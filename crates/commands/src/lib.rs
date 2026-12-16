use bytes::BytesMut;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::watch;
use tracing::info;
use windy_config::ServerConfig;
use windy_entities::{PlayerRegistry, PlayerSession, ServerMetrics};
use windy_protocol::packets::{
    encode_command_suggestions, encode_container_set_slot, encode_entity_equipment_all,
    encode_entity_metadata, encode_entity_position_sync, encode_game_event, encode_play_disconnect,
    encode_player_abilities, encode_player_info_gamemode, encode_player_position,
    encode_remove_entities, encode_rotate_head, encode_set_player_inventory, encode_set_time,
    encode_spawn_player_entity, encode_system_chat,
};
use windy_world::World;

const CLIENTBOUND_PLAY_SPAWN_ENTITY_ID: i32 = 0x01;
const CLIENTBOUND_PLAY_COMMAND_SUGGESTIONS_ID: i32 = 0x0F;
const CLIENTBOUND_PLAY_CONTAINER_SET_SLOT_ID: i32 = 0x15;
const CLIENTBOUND_PLAY_DISCONNECT_ID: i32 = 0x20;
const CLIENTBOUND_PLAY_ENTITY_POS_SYNC_ID: i32 = 0x7B;
const CLIENTBOUND_PLAY_GAME_EVENT_ID: i32 = 0x26;
const CLIENTBOUND_PLAY_PLAYER_ABILITIES_ID: i32 = 0x3E;
const CLIENTBOUND_PLAY_PLAYER_INFO_UPDATE_ID: i32 = 0x44;
const CLIENTBOUND_PLAY_POSITION_ID: i32 = 0x46;
const CLIENTBOUND_PLAY_REMOVE_ENTITIES_ID: i32 = 0x4B;
const CLIENTBOUND_PLAY_ROTATE_HEAD_ID: i32 = 0x51;
const CLIENTBOUND_PLAY_SET_ENTITY_DATA_ID: i32 = 0x61;
const CLIENTBOUND_PLAY_SET_EQUIPMENT_ID: i32 = 0x64;
const CLIENTBOUND_PLAY_SET_TIME_ID: i32 = 0x6A;
const CLIENTBOUND_PLAY_SET_PLAYER_INVENTORY_ID: i32 = 0x77;
const CLIENTBOUND_PLAY_SYSTEM_CHAT_ID: i32 = 0x77;

#[derive(Clone, Copy)]
pub enum CommandSource<'a> {
    Player(&'a Arc<PlayerSession>),
    Console,
}

pub struct CommandContext<'a> {
    pub source: CommandSource<'a>,
    pub players: &'a Arc<PlayerRegistry>,
    pub world: &'a Arc<World>,
    pub config: &'a Arc<ServerConfig>,
    pub metrics: &'a Arc<ServerMetrics>,
    pub boot_time: Instant,
    pub shutdown_tx: &'a watch::Sender<bool>,
}

impl CommandContext<'_> {
    fn reply(&self, text: &str) {
        match self.source {
            CommandSource::Player(p) => send_reply(p, text),
            CommandSource::Console => info!("{}", strip_color_codes(text)),
        }
    }
}

fn strip_color_codes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if (chars[i] == '&' || chars[i] == '§') && i + 1 < chars.len() {
            if chars[i + 1] == '#' && i + 7 < chars.len() {
                i += 8;
                continue;
            }
            i += 2;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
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

    let arg_index = if has_trailing_space {
        parts.len()
    } else {
        parts.len().saturating_sub(1)
    };
    let prefix = if has_trailing_space {
        ""
    } else {
        parts.last().copied().unwrap_or("")
    };

    let suggestions: Vec<String> = match (cmd.as_str(), arg_index) {
        ("gamemode", 1) => [
            "survival",
            "creative",
            "adventure",
            "spectator",
            "0",
            "1",
            "2",
            "3",
        ]
        .into_iter()
        .filter(|m| m.starts_with(&prefix.to_ascii_lowercase()))
        .map(String::from)
        .collect(),
        ("gamemode", 2) | ("tp", 1) | ("kick", 1) | ("give", 1) => players
            .all()
            .into_iter()
            .map(|p| p.profile.username.clone())
            .filter(|n| {
                n.to_ascii_lowercase()
                    .starts_with(&prefix.to_ascii_lowercase())
            })
            .collect(),
        ("give", 2) => [
            "elytra",
            "netherite_helmet",
            "netherite_chestplate",
            "netherite_leggings",
            "netherite_boots",
            "diamond_helmet",
            "diamond_chestplate",
            "diamond_leggings",
            "diamond_boots",
            "diamond_sword",
            "totem_of_undying",
            "golden_apple",
            "stone",
            "grass_block",
        ]
        .into_iter()
        .filter(|i| i.starts_with(&prefix.to_ascii_lowercase()))
        .map(String::from)
        .collect(),
        ("time", 1) => ["set"]
            .into_iter()
            .filter(|t| t.starts_with(&prefix.to_ascii_lowercase()))
            .map(String::from)
            .collect(),
        ("time", 2) => [
            "day", "noon", "night", "midnight", "1000", "6000", "13000", "18000",
        ]
        .into_iter()
        .filter(|t| t.starts_with(&prefix.to_ascii_lowercase()))
        .map(String::from)
        .collect(),
        _ => return,
    };

    let refs: Vec<&str> = suggestions.iter().map(|s| s.as_str()).collect();
    let mut buf = BytesMut::with_capacity(128);
    encode_command_suggestions(transaction_id, start, length, &refs, &mut buf);
    sender.send(CLIENTBOUND_PLAY_COMMAND_SUGGESTIONS_ID, buf.freeze());
}

pub fn execute_command(raw: &str, ctx: CommandContext<'_>) {
    let trimmed = raw.trim().trim_start_matches('/');
    let mut parts = trimmed.split_whitespace();
    let Some(cmd) = parts.next() else {
        return;
    };

    match cmd.to_ascii_lowercase().as_str() {
        "help" => {
            ctx.reply("&b[Windy-Core] &fКоманды: &e/help, /list, /gamemode, /tp, /give, /time, /say, /kick, /tps, /debug, /stop");
        }
        "list" => {
            let all = ctx.players.all();
            let names: Vec<String> = all.iter().map(|p| p.profile.username.clone()).collect();
            ctx.reply(&format!(
                "&aОнлайн (&f{}&a): &f{}",
                names.len(),
                names.join(", ")
            ));
        }
        "tps" => {
            let snap = ctx.metrics.snapshot(ctx.config.gameplay.target_tps);
            let tps_color = if snap.tps_1s >= 19.5 {
                "&a"
            } else if snap.tps_1s >= 16.0 {
                "&e"
            } else {
                "&c"
            };
            ctx.reply(&format!(
                "&b[Windy-Core] &7TPS (1s/10s/60s): {}{:.2}&7, {}{:.2}&7, {}{:.2} &7| &7MSPT (avg/p95/max): &f{:.2}&7/&f{:.2}&7/&f{:.2} ms &7| &7ViewDist: &b{}",
                tps_color,
                snap.tps_1s,
                tps_color,
                snap.tps_10s,
                tps_color,
                snap.tps_60s,
                snap.mspt_avg,
                snap.mspt_p95,
                snap.mspt_max,
                snap.effective_view_distance
            ));
        }
        "debug" => {
            let uptime = ctx.boot_time.elapsed().as_secs();
            let chunks = ctx.world.loaded_chunk_count();
            let online = ctx.players.count();
            let snap = ctx.metrics.snapshot(ctx.config.gameplay.target_tps);
            match ctx.source {
                CommandSource::Player(p) => {
                    let t = *p.transform.read();
                    let ping = p.ping_ms.load(Ordering::Relaxed);
                    ctx.reply(&format!(
                        "&d[Debug] &7Uptime: &f{}s &7| &7Ping: &a{}ms &7| &7Chunks: &f{} &7| &7Watchdog: &f{} &7| &7Pos: &f({:.1}, {:.1}, {:.1})",
                        uptime, ping, chunks, snap.watchdog_warnings, t.x, t.y, t.z
                    ));
                }
                CommandSource::Console => {
                    ctx.reply(&format!(
                        "[Debug] Uptime: {}s | Players: {} | Chunks: {} | Ticks: {} | Watchdog warns: {} | RateLimit kicks: {}",
                        uptime, online, chunks, snap.total_ticks, snap.watchdog_warnings, snap.rate_limited_kicks
                    ));
                }
            }
        }
        "say" => {
            let msg: Vec<&str> = parts.collect();
            if msg.is_empty() {
                ctx.reply("&cИспользование: /say <сообщение>");
                return;
            }
            let sender_name = match ctx.source {
                CommandSource::Player(p) => p.profile.username.as_str(),
                CommandSource::Console => "Server",
            };
            broadcast_system_chat(
                ctx.players,
                &format!("&d[{}] &f{}", sender_name, msg.join(" ")),
            );
        }
        "kick" => {
            let Some(target_name) = parts.next() else {
                ctx.reply("&cИспользование: /kick <игрок> [причина]");
                return;
            };
            let Some(target) = ctx.players.find_by_name(target_name) else {
                ctx.reply(&format!("&cИгрок '{}' не найден", target_name));
                return;
            };
            let reason_parts: Vec<&str> = parts.collect();
            let reason = if reason_parts.is_empty() {
                "&cВы были кикнуты с сервера".to_string()
            } else {
                reason_parts.join(" ")
            };
            let mut disc_buf = BytesMut::with_capacity(64);
            encode_play_disconnect(&reason, &mut disc_buf);
            target.kick_flag.store(true, Ordering::Relaxed);
            target.send(CLIENTBOUND_PLAY_DISCONNECT_ID, disc_buf.freeze());
            ctx.reply(&format!(
                "&eИгрок &f{} &eкикнут: &r{}",
                target.profile.username, reason
            ));
        }
        "give" => {
            let Some(target_name) = parts.next() else {
                ctx.reply("&cИспользование: /give <игрок> <предмет> [количество]");
                return;
            };
            let Some(item_name) = parts.next() else {
                ctx.reply(
                    "&cУкажите предмет (например: elytra, diamond_sword, netherite_chestplate)",
                );
                return;
            };
            let count: i32 = parts
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1)
                .clamp(1, 64);
            let Some(target) = ctx.players.find_by_name(target_name) else {
                ctx.reply(&format!("&cИгрок '{}' не найден", target_name));
                return;
            };

            let Some((item_id, armor_slot)) = resolve_item_1_21_11(item_name) else {
                ctx.reply(&format!("&cНеизвестный предмет: {}", item_name));
                return;
            };

            if let Some(eq_slot) = armor_slot {
                let mut eq = target.equipment.write();
                match eq_slot {
                    2 => eq.boots = item_id,
                    3 => eq.leggings = item_id,
                    4 => eq.chestplate = item_id,
                    5 => eq.helmet = item_id,
                    _ => {}
                }
                let player_inv_slot = match eq_slot {
                    2 => 36,
                    3 => 37,
                    4 => 38,
                    5 => 39,
                    _ => 0,
                };
                let mut slot_buf = BytesMut::with_capacity(32);
                encode_set_player_inventory(player_inv_slot, item_id, 1, &mut slot_buf);
                target.send(CLIENTBOUND_PLAY_SET_PLAYER_INVENTORY_ID, slot_buf.freeze());

                let mut eq_buf = BytesMut::with_capacity(48);
                encode_entity_equipment_all(target.entity_id, &eq.as_slot_pairs(), &mut eq_buf);
                ctx.players.broadcast_except(
                    target.entity_id,
                    CLIENTBOUND_PLAY_SET_EQUIPMENT_ID,
                    eq_buf.freeze(),
                );
            } else {
                let held = target.get_held_slot();
                target.hotbar_items.write()[held as usize] = item_id;
                target.equipment.write().mainhand = item_id;

                let mut slot_buf = BytesMut::with_capacity(32);
                encode_set_player_inventory(held as i32, item_id, count, &mut slot_buf);
                target.send(CLIENTBOUND_PLAY_SET_PLAYER_INVENTORY_ID, slot_buf.freeze());

                let pairs = target.equipment.read().as_slot_pairs();
                let mut eq_buf = BytesMut::with_capacity(48);
                encode_entity_equipment_all(target.entity_id, &pairs, &mut eq_buf);
                ctx.players.broadcast_except(
                    target.entity_id,
                    CLIENTBOUND_PLAY_SET_EQUIPMENT_ID,
                    eq_buf.freeze(),
                );
            }

            ctx.reply(&format!(
                "&aВыдано &f{} x{} &aигроку &f{}",
                item_name, count, target.profile.username
            ));
        }
        "time" => {
            let sub = parts.next().unwrap_or("");
            let val = parts.next().unwrap_or("");
            if sub.eq_ignore_ascii_case("set") {
                let ticks = match val.to_ascii_lowercase().as_str() {
                    "day" => Some(1000i64),
                    "noon" => Some(6000i64),
                    "night" => Some(13000i64),
                    "midnight" => Some(18000i64),
                    other => other.parse::<i64>().ok(),
                };
                if let Some(t) = ticks {
                    let mut time_buf = BytesMut::with_capacity(24);
                    encode_set_time(t, t, true, &mut time_buf);
                    ctx.players
                        .broadcast_all(CLIENTBOUND_PLAY_SET_TIME_ID, time_buf.freeze());
                    ctx.reply(&format!("&aВремя установлено на &f{}", t));
                    return;
                }
            }
            ctx.reply("&cИспользование: /time set <day|noon|night|midnight|ticks>");
        }
        "gamemode" => {
            let Some(arg) = parts.next() else {
                ctx.reply("&cИспользование: /gamemode <0..3|mode> [игрок]");
                return;
            };
            let mode = match arg.to_ascii_lowercase().as_str() {
                "0" | "survival" | "s" => Some(0u8),
                "1" | "creative" | "c" => Some(1u8),
                "2" | "adventure" | "a" => Some(2u8),
                "3" | "spectator" | "sp" => Some(3u8),
                _ => None,
            };
            let Some(m) = mode else {
                ctx.reply("&cНеизвестный режим игры. Используйте 0, 1, 2 или 3.");
                return;
            };

            let target = match parts.next() {
                Some(name) => match ctx.players.find_by_name(name) {
                    Some(p) => p,
                    None => {
                        ctx.reply(&format!("&cИгрок '{}' не найден", name));
                        return;
                    }
                },
                None => match ctx.source {
                    CommandSource::Player(p) => Arc::clone(p),
                    CommandSource::Console => {
                        ctx.reply("&cИз консоли укажите игрока: /gamemode <mode> <player>");
                        return;
                    }
                },
            };

            apply_gamemode(&target, m, ctx.players);
            let mode_name = match m {
                0 => "Survival",
                1 => "Creative",
                2 => "Adventure",
                3 => "Spectator",
                _ => "Unknown",
            };
            ctx.reply(&format!(
                "&aРежим игры &f{} &aустановлен на &e{}",
                target.profile.username, mode_name
            ));
        }
        "tp" => {
            let args: Vec<&str> = parts.collect();
            match args.len() {
                1 => {
                    let CommandSource::Player(sender) = ctx.source else {
                        ctx.reply("&cИз консоли: /tp <игрок> <x> <y> <z>");
                        return;
                    };
                    if let Some(target) = ctx.players.find_by_name(args[0]) {
                        let tt = *target.transform.read();
                        teleport_player(sender, ctx.players, tt.x, tt.y, tt.z);
                        ctx.reply(&format!("&aТелепортация к &f{}", target.profile.username));
                    } else {
                        ctx.reply(&format!("&cИгрок '{}' не найден", args[0]));
                    }
                }
                3 => {
                    let CommandSource::Player(sender) = ctx.source else {
                        ctx.reply("&cИз консоли: /tp <игрок> <x> <y> <z>");
                        return;
                    };
                    if let (Ok(x), Ok(y), Ok(z)) = (
                        args[0].parse::<f64>(),
                        args[1].parse::<f64>(),
                        args[2].parse::<f64>(),
                    ) {
                        teleport_player(sender, ctx.players, x, y, z);
                        ctx.reply(&format!("&aТелепортация на &f{:.1}, {:.1}, {:.1}", x, y, z));
                    } else {
                        ctx.reply("&cНеверные координаты");
                    }
                }
                4 => {
                    let Some(target) = ctx.players.find_by_name(args[0]) else {
                        ctx.reply(&format!("&cИгрок '{}' не найден", args[0]));
                        return;
                    };
                    if let (Ok(x), Ok(y), Ok(z)) = (
                        args[1].parse::<f64>(),
                        args[2].parse::<f64>(),
                        args[3].parse::<f64>(),
                    ) {
                        teleport_player(&target, ctx.players, x, y, z);
                        ctx.reply(&format!(
                            "&aИгрок &f{} &aтелепортирован на &f{:.1}, {:.1}, {:.1}",
                            target.profile.username, x, y, z
                        ));
                    } else {
                        ctx.reply("&cНеверные координаты");
                    }
                }
                _ => {
                    ctx.reply("&cИспользование: /tp <x> <y> <z> или /tp <игрок> [x y z]");
                }
            }
        }
        "stop" => {
            broadcast_system_chat(ctx.players, "&c[Windy-Core] Остановка сервера...");
            let _ = ctx.shutdown_tx.send(true);
        }
        other => {
            ctx.reply(&format!("&cНеизвестная команда: /{}", other));
        }
    }
}

fn resolve_item_1_21_11(name: &str) -> Option<(i32, Option<u8>)> {
    let clean = name.trim_start_matches("minecraft:").to_ascii_lowercase();
    match clean.as_str() {
        "stone" => Some((1, None)),
        "grass_block" => Some((14, None)),
        "dirt" => Some((15, None)),
        "cobblestone" => Some((22, None)),
        "oak_planks" => Some((23, None)),
        "glass" => Some((104, None)),
        "elytra" => Some((759, Some(4))),
        "diamond_sword" => Some((841, None)),
        "netherite_sword" => Some((846, None)),
        "leather_helmet" => Some((862, Some(5))),
        "leather_chestplate" => Some((863, Some(4))),
        "leather_leggings" => Some((864, Some(3))),
        "leather_boots" => Some((865, Some(2))),
        "iron_helmet" => Some((870, Some(5))),
        "iron_chestplate" => Some((871, Some(4))),
        "iron_leggings" => Some((872, Some(3))),
        "iron_boots" => Some((873, Some(2))),
        "diamond_helmet" => Some((874, Some(5))),
        "diamond_chestplate" => Some((875, Some(4))),
        "diamond_leggings" => Some((876, Some(3))),
        "diamond_boots" => Some((877, Some(2))),
        "netherite_helmet" => Some((882, Some(5))),
        "netherite_chestplate" => Some((883, Some(4))),
        "netherite_leggings" => Some((884, Some(3))),
        "netherite_boots" => Some((885, Some(2))),
        "golden_apple" => Some((904, None)),
        "totem_of_undying" => Some((1238, None)),
        _ => None,
    }
}

fn apply_gamemode(target: &Arc<PlayerSession>, m: u8, players: &Arc<PlayerRegistry>) {
    let was_spectator = target.is_spectator();
    target.set_gamemode(m);
    let is_now_spectator = m == 3;

    let mut ge_buf = BytesMut::with_capacity(16);
    encode_game_event(3, m as f32, &mut ge_buf);
    target.send(CLIENTBOUND_PLAY_GAME_EVENT_ID, ge_buf.freeze());

    let mut ab_buf = BytesMut::with_capacity(16);
    encode_player_abilities(m, &mut ab_buf);
    target.send(CLIENTBOUND_PLAY_PLAYER_ABILITIES_ID, ab_buf.freeze());

    let mut tab_buf = BytesMut::with_capacity(32);
    encode_player_info_gamemode(target.profile.uuid, m, &mut tab_buf);
    players.broadcast_all(CLIENTBOUND_PLAY_PLAYER_INFO_UPDATE_ID, tab_buf.freeze());

    if !was_spectator && is_now_spectator {
        let mut rem_buf = BytesMut::with_capacity(16);
        encode_remove_entities(&[target.entity_id], &mut rem_buf);
        players.broadcast_except(
            target.entity_id,
            CLIENTBOUND_PLAY_REMOVE_ENTITIES_ID,
            rem_buf.freeze(),
        );
    } else if was_spectator && !is_now_spectator {
        let t = *target.transform.read();
        let mut sp_buf = BytesMut::with_capacity(128);
        encode_spawn_player_entity(
            target.entity_id,
            target.profile.uuid,
            t.x,
            t.y,
            t.z,
            t.yaw,
            t.pitch,
            &mut sp_buf,
        );
        players.broadcast_except(
            target.entity_id,
            CLIENTBOUND_PLAY_SPAWN_ENTITY_ID,
            sp_buf.freeze(),
        );

        let pairs = target.equipment.read().as_slot_pairs();
        let mut eq_buf = BytesMut::with_capacity(48);
        encode_entity_equipment_all(target.entity_id, &pairs, &mut eq_buf);
        players.broadcast_except(
            target.entity_id,
            CLIENTBOUND_PLAY_SET_EQUIPMENT_ID,
            eq_buf.freeze(),
        );
    }

    let mut meta_buf = BytesMut::with_capacity(32);
    encode_entity_metadata(
        target.entity_id,
        target.entity_flags(),
        target.entity_pose(),
        &mut meta_buf,
    );
    players.broadcast_except(
        target.entity_id,
        CLIENTBOUND_PLAY_SET_ENTITY_DATA_ID,
        meta_buf.freeze(),
    );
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
    let formatted = format!("&7<&f{}&7> &r{}", sender.profile.username, message);
    broadcast_system_chat(players, &formatted);
}

pub fn broadcast_system_chat(players: &Arc<PlayerRegistry>, text: &str) {
    let mut buf = BytesMut::with_capacity(text.len() * 2 + 64);
    encode_system_chat(text, false, &mut buf);
    players.broadcast_all(CLIENTBOUND_PLAY_SYSTEM_CHAT_ID, buf.freeze());
}

fn send_reply(target: &Arc<PlayerSession>, text: &str) {
    let mut buf = BytesMut::with_capacity(text.len() * 2 + 64);
    encode_system_chat(text, false, &mut buf);
    target.send(CLIENTBOUND_PLAY_SYSTEM_CHAT_ID, buf.freeze());
}
