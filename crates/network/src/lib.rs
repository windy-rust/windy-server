use serde::Serialize;
use thiserror::Error;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    time::{Duration, timeout},
};
use windy_protocol::{
    GAME_VERSION, MAX_PACKET_LENGTH, PROTOCOL_VERSION, ProtocolError, decode_varint, encode_frame,
    encode_varint,
};

#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("network I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("protocol error: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("invalid handshake")]
    InvalidHandshake,
    #[error("invalid status request")]
    InvalidStatusRequest,
    #[error("invalid ping packet")]
    InvalidPing,
    #[error("status serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Clone, Debug)]
pub struct ServerStatus {
    pub description: String,
    pub max_players: u32,
    pub online_players: u32,
}

#[derive(Serialize)]
struct StatusDocument<'a> {
    version: Version<'a>,
    players: Players,
    description: Description<'a>,
}

#[derive(Serialize)]
struct Version<'a> {
    name: &'a str,
    protocol: i32,
}

#[derive(Serialize)]
struct Players {
    max: u32,
    online: u32,
}

#[derive(Serialize)]
struct Description<'a> {
    text: &'a str,
}

pub async fn serve(listener: TcpListener, status: ServerStatus) -> Result<(), NetworkError> {
    let connections = std::sync::Arc::new(Semaphore::new(1024));
    loop {
        let permit = connections
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| std::io::Error::other("connection limit closed"))?;
        let (stream, _) = listener.accept().await?;
        let status = status.clone();
        tokio::spawn(async move {
            let _permit = permit;
            match timeout(Duration::from_secs(10), handle_client(stream, status)).await {
                Ok(Err(error)) => eprintln!("client connection closed: {error}"),
                Err(_) => eprintln!("client connection timed out"),
                Ok(Ok(())) => {}
            }
        });
    }
}

async fn handle_client(mut stream: TcpStream, status: ServerStatus) -> Result<(), NetworkError> {
    let mut packet = read_packet(&mut stream).await?;
    let (packet_id, consumed) = decode_varint(&packet)?;
    if packet_id != 0 {
        return Err(NetworkError::InvalidHandshake);
    }
    let (_, version_len) = decode_varint(&packet[consumed..])?;
    let mut cursor = consumed + version_len;
    let (host_len, host_len_bytes) = decode_varint(&packet[cursor..])?;
    cursor += host_len_bytes;
    if host_len < 0 || host_len as usize > 255 || packet.len() < cursor + host_len as usize + 2 {
        return Err(NetworkError::InvalidHandshake);
    }
    std::str::from_utf8(&packet[cursor..cursor + host_len as usize])
        .map_err(|_| NetworkError::InvalidHandshake)?;
    cursor += host_len as usize;
    cursor += 2;
    let (next_state, state_len) = decode_varint(&packet[cursor..])?;
    cursor += state_len;
    if cursor != packet.len() || next_state != 1 {
        return Err(NetworkError::InvalidHandshake);
    }

    packet = read_packet(&mut stream).await?;
    let (packet_id, consumed) = decode_varint(&packet)?;
    if packet_id != 0 || consumed != packet.len() {
        return Err(NetworkError::InvalidStatusRequest);
    }
    let document = StatusDocument {
        version: Version {
            name: GAME_VERSION,
            protocol: PROTOCOL_VERSION,
        },
        players: Players {
            max: status.max_players,
            online: status.online_players,
        },
        description: Description {
            text: &status.description,
        },
    };
    let json = serde_json::to_vec(&document)?;
    let mut response = Vec::with_capacity(json.len() + 8);
    encode_varint(0, &mut response);
    encode_varint(json.len() as i32, &mut response);
    response.extend_from_slice(&json);
    write_packet(&mut stream, &response).await?;

    packet = read_packet(&mut stream).await?;
    let (packet_id, consumed) = decode_varint(&packet)?;
    if packet_id != 1 || packet.len() != consumed + 8 {
        return Err(NetworkError::InvalidPing);
    }
    let mut pong = Vec::with_capacity(9);
    encode_varint(1, &mut pong);
    pong.extend_from_slice(&packet[consumed..]);
    write_packet(&mut stream, &pong).await
}

async fn read_packet(stream: &mut TcpStream) -> Result<Vec<u8>, NetworkError> {
    let mut prefix = Vec::with_capacity(5);
    loop {
        let byte = stream.read_u8().await?;
        prefix.push(byte);
        if byte & 0x80 == 0 {
            break;
        }
        if prefix.len() == 5 {
            return Err(ProtocolError::InvalidVarInt.into());
        }
    }
    let (length, _) = decode_varint(&prefix)?;
    if length < 0 || length as usize > MAX_PACKET_LENGTH {
        return Err(ProtocolError::PacketTooLarge.into());
    }
    let mut body = vec![0; length as usize];
    stream.read_exact(&mut body).await?;
    Ok(body)
}

async fn write_packet(stream: &mut TcpStream, packet: &[u8]) -> Result<(), NetworkError> {
    let mut frame = Vec::with_capacity(packet.len() + 5);
    encode_frame(packet, &mut frame)?;
    stream.write_all(&frame).await?;
    Ok(())
}
