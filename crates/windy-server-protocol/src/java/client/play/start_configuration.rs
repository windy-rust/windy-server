use windy_server_data::packet::clientbound::play::START_CONFIGURATION;
use windy_server_macros::java_packet;

use crate::ClientPacket;
use windy_server_util::version::JavaMinecraftVersion;

#[java_packet(START_CONFIGURATION)]
pub struct CStartConfiguration;

impl ClientPacket for CStartConfiguration {
    fn write_packet_data(
        &self,
        _write: impl std::io::Write,
        _version: &JavaMinecraftVersion,
    ) -> Result<(), crate::ser::WritingError> {
        Ok(())
    }
}
