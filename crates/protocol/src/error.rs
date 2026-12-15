use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("negative length: {0}")]
    NegativeLength(i32),
    #[error("unexpected end of buffer")]
    UnexpectedEof,
    #[error("varint exceeds maximum 5 bytes")]
    VarIntTooLong,
    #[error("varlong exceeds maximum 10 bytes")]
    VarLongTooLong,
    #[error("string length {0} exceeds maximum {1}")]
    StringTooLong(usize, usize),
    #[error("invalid utf-8 string: {0}")]
    InvalidUtf8(#[from] std::string::FromUtf8Error),
    #[error("invalid connection state transition: {0}")]
    InvalidState(i32),
    #[error("packet length {0} exceeds limit {1}")]
    PacketTooLarge(usize, usize),
    #[error("compression error: {0}")]
    Compression(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unknown packet id {0:#04x} in state {1:?}")]
    UnknownPacket(i32, crate::ConnectionState),
}
