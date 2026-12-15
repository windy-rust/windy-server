use crate::codec::{PacketRead, PacketWrite};
use crate::error::ProtocolError;
use crate::nbt::NetworkNbtWriter;
use bytes::BytesMut;
use serde::Serialize;
use uuid::Uuid;
use windy_authentication::GameProfile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextState {
    Status = 1,
    Login = 2,
    Transfer = 3,
}

impl TryFrom<i32> for NextState {
    type Error = ProtocolError;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Status),
            2 => Ok(Self::Login),
            3 => Ok(Self::Transfer),
            other => Err(ProtocolError::InvalidState(other)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HandshakePacket {
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub next_state: NextState,
}

impl HandshakePacket {
    pub fn decode(buf: &mut BytesMut) -> Result<Self, ProtocolError> {
        let protocol_version = buf.read_varint()?;
        let server_address = buf.read_string(255)?;
        let server_port = buf.read_u16_be()?;
        let next_state_raw = buf.read_varint()?;
        let next_state = NextState::try_from(next_state_raw)?;

        Ok(Self {
            protocol_version,
            server_address,
            server_port,
            next_state,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct StatusResponsePayload<'a> {
    pub version: StatusVersion<'a>,
    pub players: StatusPlayers,
    pub description: StatusDescription<'a>,
    #[serde(rename = "enforcesSecureChat")]
    pub enforces_secure_chat: bool,
}

#[derive(Debug, Serialize)]
pub struct StatusVersion<'a> {
    pub name: &'a str,
    pub protocol: i32,
}

#[derive(Debug, Serialize)]
pub struct StatusPlayers {
    pub max: usize,
    pub online: usize,
}

#[derive(Debug, Serialize)]
pub struct StatusDescription<'a> {
    pub text: &'a str,
}

pub fn encode_status_response(
    response: &StatusResponsePayload<'_>,
    buf: &mut BytesMut,
) -> Result<(), ProtocolError> {
    let json = serde_json::to_string(response)?;
    buf.write_string(&json);
    Ok(())
}

pub fn encode_pong_response(timestamp: i64, buf: &mut BytesMut) {
    buf.write_i64_be(timestamp);
}

#[derive(Debug, Clone)]
pub struct LoginStartPacket {
    pub username: String,
    pub player_uuid: Uuid,
}

impl LoginStartPacket {
    pub fn decode(buf: &mut BytesMut) -> Result<Self, ProtocolError> {
        let username = buf.read_string(16)?;
        let player_uuid = buf.read_uuid()?;
        Ok(Self {
            username,
            player_uuid,
        })
    }
}

pub fn encode_set_compression(threshold: i32, buf: &mut BytesMut) {
    buf.write_varint(threshold);
}

pub fn encode_login_success(profile: &GameProfile, buf: &mut BytesMut) {
    buf.write_uuid(profile.uuid);
    buf.write_string(&profile.username);
    buf.write_varint(profile.properties.len() as i32);
    for prop in &profile.properties {
        buf.write_string(&prop.name);
        buf.write_string(&prop.value);
        match &prop.signature {
            Some(sig) => {
                buf.write_bool(true);
                buf.write_string(sig);
            }
            None => {
                buf.write_bool(false);
            }
        }
    }
}

pub fn encode_login_disconnect(reason: &str, buf: &mut BytesMut) {
    let payload = serde_json::json!({ "text": reason }).to_string();
    buf.write_string(&payload);
}

pub fn encode_clientbound_known_packs(version: &str, buf: &mut BytesMut) {
    buf.write_varint(1);
    buf.write_string("minecraft");
    buf.write_string("core");
    buf.write_string(version);
}

pub struct RegistryEntry<'a> {
    pub id: &'a str,
    pub data: Option<BytesMut>,
}

pub fn encode_registry_data(registry_id: &str, entries: &[RegistryEntry<'_>], buf: &mut BytesMut) {
    buf.write_string(registry_id);
    buf.write_varint(entries.len() as i32);
    for entry in entries {
        buf.write_string(entry.id);
        match &entry.data {
            Some(nbt_bytes) => {
                buf.write_bool(true);
                buf.extend_from_slice(nbt_bytes);
            }
            None => {
                buf.write_bool(false);
            }
        }
    }
}

pub fn build_minimal_registries(out_packets: &mut Vec<(i32, BytesMut)>) {
    let mut dim_nbt = BytesMut::new();
    {
        let mut w = NetworkNbtWriter::begin_root_compound(&mut dim_nbt);
        w.write_byte("has_skylight", 1);
        w.write_byte("has_ceiling", 0);
        w.write_byte("ultrawarm", 0);
        w.write_byte("natural", 1);
        w.write_double("coordinate_scale", 1.0);
        w.write_byte("bed_works", 1);
        w.write_byte("respawn_anchor_works", 0);
        w.write_int("min_y", -64);
        w.write_int("height", 384);
        w.write_int("logical_height", 384);
        w.write_string("infiniburn", "#minecraft:infiniburn_overworld");
        w.write_string("effects", "minecraft:overworld");
        w.write_float("ambient_light", 0.0);
        w.write_byte("piglin_safe", 0);
        w.write_byte("has_raids", 1);
        w.write_int("monster_spawn_light_level", 0);
        w.write_int("monster_spawn_block_light_limit", 0);
        w.finish();
    }

    let mut dim_buf = BytesMut::new();
    encode_registry_data(
        "minecraft:dimension_type",
        &[RegistryEntry {
            id: "minecraft:overworld",
            data: Some(dim_nbt),
        }],
        &mut dim_buf,
    );
    out_packets.push((0x07, dim_buf));

    let mut biome_nbt = BytesMut::new();
    {
        let mut w = NetworkNbtWriter::begin_root_compound(&mut biome_nbt);
        w.write_byte("has_precipitation", 1);
        w.write_float("temperature", 0.8);
        w.write_float("downfall", 0.4);
        w.begin_compound("effects");
        w.write_int("sky_color", 7907327);
        w.write_int("water_fog_color", 329011);
        w.write_int("fog_color", 12638463);
        w.write_int("water_color", 4159204);
        w.end_compound();
        w.finish();
    }

    let mut biome_buf = BytesMut::new();
    encode_registry_data(
        "minecraft:worldgen/biome",
        &[RegistryEntry {
            id: "minecraft:plains",
            data: Some(biome_nbt),
        }],
        &mut biome_buf,
    );
    out_packets.push((0x07, biome_buf));

    let damage_types = [
        "minecraft:in_fire",
        "minecraft:campfire",
        "minecraft:lightning_bolt",
        "minecraft:on_fire",
        "minecraft:lava",
        "minecraft:hot_floor",
        "minecraft:in_wall",
        "minecraft:cramming",
        "minecraft:drown",
        "minecraft:starve",
        "minecraft:cactus",
        "minecraft:fall",
        "minecraft:ender_pearl",
        "minecraft:fly_into_wall",
        "minecraft:out_of_world",
        "minecraft:generic",
        "minecraft:magic",
        "minecraft:wither",
        "minecraft:dragon_breath",
        "minecraft:dry_out",
        "minecraft:sweet_berry_bush",
        "minecraft:freeze",
        "minecraft:stalagmite",
        "minecraft:falling_block",
        "minecraft:falling_anvil",
        "minecraft:falling_stalactite",
        "minecraft:sting",
        "minecraft:mob_attack",
        "minecraft:mob_attack_no_aggro",
        "minecraft:player_attack",
        "minecraft:arrow",
        "minecraft:trident",
        "minecraft:mob_projectile",
        "minecraft:spit",
        "minecraft:wind_charge",
        "minecraft:fireworks",
        "minecraft:fireball",
        "minecraft:unattributed_fireball",
        "minecraft:wither_skull",
        "minecraft:thrown",
        "minecraft:indirect_magic",
        "minecraft:thorns",
        "minecraft:explosion",
        "minecraft:player_explosion",
        "minecraft:sonic_boom",
        "minecraft:bad_respawn_point",
        "minecraft:outside_border",
        "minecraft:generic_kill",
        "minecraft:mace_smash",
    ];

    let mut dmg_entries = Vec::with_capacity(damage_types.len());
    for dt in damage_types {
        let mut nbt = BytesMut::new();
        let mut w = NetworkNbtWriter::begin_root_compound(&mut nbt);
        w.write_string("message_id", "generic");
        w.write_string("scaling", "when_caused_by_living_non_player");
        w.write_float("exhaustion", 0.0);
        w.finish();
        dmg_entries.push(RegistryEntry {
            id: dt,
            data: Some(nbt),
        });
    }
    let mut dmg_buf = BytesMut::new();
    encode_registry_data("minecraft:damage_type", &dmg_entries, &mut dmg_buf);
    out_packets.push((0x07, dmg_buf));

    let simple_registries: [(&str, &str); 9] = [
        ("minecraft:painting_variant", "minecraft:kebab"),
        ("minecraft:wolf_variant", "minecraft:pale"),
        ("minecraft:wolf_sound_variant", "minecraft:classic"),
        ("minecraft:cat_variant", "minecraft:tabby"),
        ("minecraft:chicken_variant", "minecraft:temperate"),
        ("minecraft:cow_variant", "minecraft:temperate"),
        ("minecraft:frog_variant", "minecraft:temperate"),
        ("minecraft:pig_variant", "minecraft:temperate"),
        ("minecraft:zombie_nautilus_variant", "minecraft:temperate"),
    ];

    for (reg_id, entry_id) in simple_registries {
        let mut buf = BytesMut::new();
        encode_registry_data(
            reg_id,
            &[RegistryEntry {
                id: entry_id,
                data: None,
            }],
            &mut buf,
        );
        out_packets.push((0x07, buf));
    }
}

pub fn encode_play_login(
    entity_id: i32,
    view_distance: i32,
    simulation_distance: i32,
    buf: &mut BytesMut,
) {
    buf.write_i32_be(entity_id);
    buf.write_bool(false);
    buf.write_varint(1);
    buf.write_string("minecraft:overworld");
    buf.write_varint(20);
    buf.write_varint(view_distance);
    buf.write_varint(simulation_distance);
    buf.write_bool(false);
    buf.write_bool(true);
    buf.write_bool(false);
    buf.write_varint(0);
    buf.write_string("minecraft:overworld");
    buf.write_i64_be(0);
    buf.write_u8_val(1);
    buf.write_u8_val(255);
    buf.write_bool(false);
    buf.write_bool(true);
    buf.write_bool(false);
    buf.write_varint(0);
    buf.write_varint(63);
    buf.write_bool(false);
}

pub fn encode_player_position(
    teleport_id: i32,
    x: f64,
    y: f64,
    z: f64,
    yaw: f32,
    pitch: f32,
    buf: &mut BytesMut,
) {
    buf.write_varint(teleport_id);
    buf.write_f64_be(x);
    buf.write_f64_be(y);
    buf.write_f64_be(z);
    buf.write_f64_be(0.0);
    buf.write_f64_be(0.0);
    buf.write_f64_be(0.0);
    buf.write_f32_be(yaw);
    buf.write_f32_be(pitch);
    buf.write_i32_be(0);
}

pub fn encode_set_center_chunk(chunk_x: i32, chunk_z: i32, buf: &mut BytesMut) {
    buf.write_varint(chunk_x);
    buf.write_varint(chunk_z);
}

pub fn encode_chunk_batch_finished(batch_size: i32, buf: &mut BytesMut) {
    buf.write_varint(batch_size);
}

pub fn encode_game_event(event: u8, value: f32, buf: &mut BytesMut) {
    buf.write_u8_val(event);
    buf.write_f32_be(value);
}

pub fn encode_player_abilities(gamemode: u8, buf: &mut BytesMut) {
    let (flags, fly_speed) = match gamemode {
        1 => (0x01 | 0x02 | 0x04 | 0x08, 0.05f32),
        3 => (0x01 | 0x02 | 0x04, 0.05f32),
        _ => (0x00, 0.05f32),
    };
    buf.write_u8_val(flags);
    buf.write_f32_be(fly_speed);
    buf.write_f32_be(0.1);
}

pub fn encode_keep_alive(id: i64, buf: &mut BytesMut) {
    buf.write_i64_be(id);
}

pub fn encode_player_info_add(entries: &[(&GameProfile, u8, i32)], buf: &mut BytesMut) {
    let actions: u8 = 0x01 | 0x04 | 0x08 | 0x10 | 0x20;
    buf.write_u8_val(actions);
    buf.write_varint(entries.len() as i32);
    for (profile, gamemode, ping_ms) in entries {
        buf.write_uuid(profile.uuid);
        buf.write_string(&profile.username);
        buf.write_varint(profile.properties.len() as i32);
        for prop in &profile.properties {
            buf.write_string(&prop.name);
            buf.write_string(&prop.value);
            match &prop.signature {
                Some(sig) => {
                    buf.write_bool(true);
                    buf.write_string(sig);
                }
                None => {
                    buf.write_bool(false);
                }
            }
        }
        buf.write_varint(*gamemode as i32);
        buf.write_bool(true);
        buf.write_varint(*ping_ms);
        buf.write_bool(false);
    }
}

pub fn encode_player_info_gamemode(uuid: Uuid, gamemode: u8, buf: &mut BytesMut) {
    buf.write_u8_val(0x04);
    buf.write_varint(1);
    buf.write_uuid(uuid);
    buf.write_varint(gamemode as i32);
}

pub fn encode_player_info_remove(uuids: &[Uuid], buf: &mut BytesMut) {
    buf.write_varint(uuids.len() as i32);
    for &id in uuids {
        buf.write_uuid(id);
    }
}

pub fn encode_spawn_player_entity(
    entity_id: i32,
    uuid: Uuid,
    x: f64,
    y: f64,
    z: f64,
    yaw: f32,
    pitch: f32,
    buf: &mut BytesMut,
) {
    buf.write_varint(entity_id);
    buf.write_uuid(uuid);
    buf.write_varint(155);
    buf.write_f64_be(x);
    buf.write_f64_be(y);
    buf.write_f64_be(z);
    buf.write_u8_val(0);
    buf.write_u8_val(angle_to_byte(pitch));
    buf.write_u8_val(angle_to_byte(yaw));
    buf.write_u8_val(angle_to_byte(yaw));
    buf.write_varint(0);
}

pub fn encode_entity_animation(entity_id: i32, animation: u8, buf: &mut BytesMut) {
    buf.write_varint(entity_id);
    buf.write_u8_val(animation);
}

pub fn encode_entity_metadata(entity_id: i32, flags: u8, pose: i32, buf: &mut BytesMut) {
    buf.write_varint(entity_id);

    buf.write_u8_val(0);
    buf.write_varint(0);
    buf.write_u8_val(flags);

    buf.write_u8_val(6);
    buf.write_varint(20);
    buf.write_varint(pose);

    buf.write_u8_val(16);
    buf.write_varint(0);
    buf.write_u8_val(0x7F);

    buf.write_u8_val(0xFF);
}

pub fn encode_entity_equipment_mainhand(entity_id: i32, item_id: i32, buf: &mut BytesMut) {
    buf.write_varint(entity_id);
    buf.write_u8_val(0);
    if item_id <= 0 {
        buf.write_varint(0);
    } else {
        buf.write_varint(1);
        buf.write_varint(item_id);
        buf.write_varint(0);
        buf.write_varint(0);
    }
}

pub fn encode_entity_position_sync(
    entity_id: i32,
    x: f64,
    y: f64,
    z: f64,
    yaw: f32,
    pitch: f32,
    on_ground: bool,
    buf: &mut BytesMut,
) {
    buf.write_varint(entity_id);
    buf.write_f64_be(x);
    buf.write_f64_be(y);
    buf.write_f64_be(z);
    buf.write_f64_be(0.0);
    buf.write_f64_be(0.0);
    buf.write_f64_be(0.0);
    buf.write_f32_be(yaw);
    buf.write_f32_be(pitch);
    buf.write_bool(on_ground);
}

pub fn encode_rotate_head(entity_id: i32, yaw: f32, buf: &mut BytesMut) {
    buf.write_varint(entity_id);
    buf.write_u8_val(angle_to_byte(yaw));
}

pub fn encode_remove_entities(entity_ids: &[i32], buf: &mut BytesMut) {
    buf.write_varint(entity_ids.len() as i32);
    for &id in entity_ids {
        buf.write_varint(id);
    }
}

pub fn encode_block_update(x: i32, y: i32, z: i32, state_id: u32, buf: &mut BytesMut) {
    buf.write_position(x, y, z);
    buf.write_varint(state_id as i32);
}

pub fn encode_block_changed_ack(sequence: i32, buf: &mut BytesMut) {
    buf.write_varint(sequence);
}

pub fn encode_system_chat(text: &str, overlay: bool, buf: &mut BytesMut) {
    let mut nbt = NetworkNbtWriter::begin_root_compound(buf);
    nbt.write_string("text", text);
    nbt.finish();
    buf.write_bool(overlay);
}

pub fn encode_command_tree(buf: &mut BytesMut) {
    buf.write_varint(13);

    buf.write_u8_val(0x00);
    buf.write_varint(7);
    for idx in 1..=7 {
        buf.write_varint(idx);
    }

    buf.write_u8_val(0x01 | 0x04);
    buf.write_varint(0);
    buf.write_string("help");

    buf.write_u8_val(0x01 | 0x04);
    buf.write_varint(0);
    buf.write_string("list");

    buf.write_u8_val(0x01 | 0x04);
    buf.write_varint(0);
    buf.write_string("tps");

    buf.write_u8_val(0x01 | 0x04);
    buf.write_varint(0);
    buf.write_string("debug");

    buf.write_u8_val(0x01 | 0x04);
    buf.write_varint(0);
    buf.write_string("stop");

    buf.write_u8_val(0x01);
    buf.write_varint(1);
    buf.write_varint(8);
    buf.write_string("gamemode");

    buf.write_u8_val(0x01);
    buf.write_varint(2);
    buf.write_varint(9);
    buf.write_varint(12);
    buf.write_string("tp");

    buf.write_u8_val(0x02 | 0x04 | 0x10);
    buf.write_varint(0);
    buf.write_string("mode");
    buf.write_varint(5);
    buf.write_varint(0);
    buf.write_string("minecraft:ask_server");

    buf.write_u8_val(0x02);
    buf.write_varint(1);
    buf.write_varint(10);
    buf.write_string("x");
    buf.write_varint(3);
    buf.write_u8_val(0);

    buf.write_u8_val(0x02);
    buf.write_varint(1);
    buf.write_varint(11);
    buf.write_string("y");
    buf.write_varint(3);
    buf.write_u8_val(0);

    buf.write_u8_val(0x02 | 0x04);
    buf.write_varint(0);
    buf.write_string("z");
    buf.write_varint(3);
    buf.write_u8_val(0);

    buf.write_u8_val(0x02 | 0x04 | 0x10);
    buf.write_varint(0);
    buf.write_string("target");
    buf.write_varint(5);
    buf.write_varint(0);
    buf.write_string("minecraft:ask_server");

    buf.write_varint(0);
}

pub fn encode_command_suggestions(
    transaction_id: i32,
    start: i32,
    length: i32,
    suggestions: &[&str],
    buf: &mut BytesMut,
) {
    buf.write_varint(transaction_id);
    buf.write_varint(start);
    buf.write_varint(length);
    buf.write_varint(suggestions.len() as i32);
    for s in suggestions {
        buf.write_string(s);
        buf.write_bool(false);
    }
}

#[inline]
fn angle_to_byte(degrees: f32) -> u8 {
    ((degrees.rem_euclid(360.0) / 360.0) * 256.0) as u8
}
