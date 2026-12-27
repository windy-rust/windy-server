// Last verified for v2169

use crate::{bedrock::client::GameType, serial::PacketWrite};
use windy_server_macros::packet;

#[derive(PacketWrite)]
#[packet(62)]
pub struct CSetPlayerGameType {
    pub player_game_type: GameType,
}
