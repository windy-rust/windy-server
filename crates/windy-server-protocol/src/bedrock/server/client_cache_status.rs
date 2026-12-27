// Last verified for v2169

use crate::serial::PacketRead;
use windy_server_macros::packet;

#[derive(PacketRead)]
#[packet(129)]
pub struct SClientCacheStatus {
    pub is_cache_supported: bool,
}
