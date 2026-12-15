use crate::codec::{PacketRead, PacketWrite};
use crate::error::ProtocolError;
use bytes::BytesMut;
use serde::Serialize;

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
