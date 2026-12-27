// Last verified for v2169

use windy_server_macros::packet;
use windy_server_util::math::position::BlockPos;

use crate::{codec::var_long::VarLong, serial::PacketWrite};

#[derive(PacketWrite)]
#[packet(46)]
pub struct CContainerOpen {
    pub container_id: u8,
    pub container_type: u8,
    pub position: BlockPos,
    pub target_entity_id: VarLong,
}
