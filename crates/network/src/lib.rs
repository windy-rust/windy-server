use bytes::{Buf, BytesMut};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tracing::{debug, error, info, warn};
use windy_config::ServerConfig;
use windy_protocol::codec::{frame_packet, try_decode_varint_prefix, PacketRead};
use windy_protocol::error::ProtocolError;
use windy_protocol::packets::{
    encode_pong_response, encode_status_response, HandshakePacket, NextState, StatusDescription,
    StatusPlayers, StatusResponsePayload, StatusVersion,
};
use windy_protocol::ConnectionState;

const MAX_UNCOMPRESSED_PACKET_SIZE: usize = 2_097_152;

#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("protocol error: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("connection closed by peer")]
    ConnectionClosed,
}

pub struct NetworkServer {
    config: Arc<ServerConfig>,
    online_count: Arc<AtomicUsize>,
}

impl NetworkServer {
    pub fn new(config: Arc<ServerConfig>, online_count: Arc<AtomicUsize>) -> Self {
        Self {
            config,
            online_count,
        }
    }

    pub async fn run(&self, mut shutdown_rx: watch::Receiver<bool>) -> Result<(), NetworkError> {
        let addr = format!(
            "{}:{}",
            self.config.network.bind_address, self.config.network.port
        );
        let listener = TcpListener::bind(&addr).await?;
        info!("Windy-Core network listener active on {}", addr);

        loop {
            tokio::select! {
                accept_result = listener.accept() => {
                    match accept_result {
                        Ok((stream, peer_addr)) => {
                            let cfg = Arc::clone(&self.config);
                            let online = Arc::clone(&self.online_count);
                            tokio::spawn(async move {
                                if let Err(err) = handle_connection(stream, peer_addr, cfg, online).await {
                                    debug!("Session {} ended: {}", peer_addr, err);
                                }
                            });
                        }
                        Err(err) => {
                            error!("TCP accept failure: {}", err);
                        }
                    }
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        info!("Network listener shutting down");
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}

async fn handle_connection(
    mut stream: TcpStream,
    peer_addr: SocketAddr,
    config: Arc<ServerConfig>,
    online_count: Arc<AtomicUsize>,
) -> Result<(), NetworkError> {
    stream.set_nodelay(true)?;
    let mut read_buf = BytesMut::with_capacity(config.network.read_buffer_size);
    let mut write_buf = BytesMut::with_capacity(4096);
    let mut payload_buf = BytesMut::with_capacity(2048);
    let mut state = ConnectionState::Handshaking;

    loop {
        if let Some(mut packet_data) = extract_frame(&mut read_buf)? {
            let packet_id = packet_data.read_varint()?;

            match state {
                ConnectionState::Handshaking => {
                    if packet_id != 0x00 {
                        return Err(NetworkError::Protocol(ProtocolError::UnknownPacket(
                            packet_id, state,
                        )));
                    }
                    let handshake = HandshakePacket::decode(&mut packet_data)?;
                    debug!(
                        "Handshake from {} (proto: {}, addr: {}:{}, next: {:?})",
                        peer_addr,
                        handshake.protocol_version,
                        handshake.server_address,
                        handshake.server_port,
                        handshake.next_state
                    );
                    state = match handshake.next_state {
                        NextState::Status => ConnectionState::Status,
                        NextState::Login | NextState::Transfer => ConnectionState::Login,
                    };
                }
                ConnectionState::Status => match packet_id {
                    0x00 => {
                        payload_buf.clear();
                        write_buf.clear();
                        let response = StatusResponsePayload {
                            version: StatusVersion {
                                name: &config.status.version_name,
                                protocol: config.status.protocol_version,
                            },
                            players: StatusPlayers {
                                max: config.network.max_players,
                                online: online_count.load(Ordering::Relaxed),
                            },
                            description: StatusDescription {
                                text: &config.status.motd,
                            },
                            enforces_secure_chat: false,
                        };
                        encode_status_response(&response, &mut payload_buf)?;
                        frame_packet(0x00, &payload_buf, &mut write_buf);
                        stream.write_all(&write_buf).await?;
                        stream.flush().await?;
                    }
                    0x01 => {
                        let timestamp = packet_data.read_i64_be()?;
                        payload_buf.clear();
                        write_buf.clear();
                        encode_pong_response(timestamp, &mut payload_buf);
                        frame_packet(0x01, &payload_buf, &mut write_buf);
                        stream.write_all(&write_buf).await?;
                        stream.flush().await?;
                        return Ok(());
                    }
                    _ => {
                        return Err(NetworkError::Protocol(ProtocolError::UnknownPacket(
                            packet_id, state,
                        )));
                    }
                },
                ConnectionState::Login => {
                    warn!(
                        "Login flow initiated by {} (packet {:#04x}), closing until auth stage",
                        peer_addr, packet_id
                    );
                    return Ok(());
                }
                ConnectionState::Configuration | ConnectionState::Play => {
                    return Ok(());
                }
            }
        }

        let bytes_read = stream.read_buf(&mut read_buf).await?;
        if bytes_read == 0 {
            return Err(NetworkError::ConnectionClosed);
        }
    }
}

fn extract_frame(buf: &mut BytesMut) -> Result<Option<BytesMut>, NetworkError> {
    if buf.is_empty() {
        return Ok(None);
    }

    let Some((packet_len, prefix_len)) = try_decode_varint_prefix(buf)? else {
        return Ok(None);
    };

    if packet_len > MAX_UNCOMPRESSED_PACKET_SIZE {
        return Err(NetworkError::Protocol(ProtocolError::PacketTooLarge(
            packet_len,
            MAX_UNCOMPRESSED_PACKET_SIZE,
        )));
    }

    if buf.len() < prefix_len + packet_len {
        return Ok(None);
    }

    buf.advance(prefix_len);
    let frame = buf.split_to(packet_len);
    Ok(Some(frame))
}
