use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("toml parse error: {0}")]
    TomlDe(#[from] toml::de::Error),
    #[error("toml serialize error: {0}")]
    TomlSer(#[from] toml::ser::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub network: NetworkConfig,
    pub gameplay: GameplayConfig,
    pub status: StatusConfig,
    #[serde(default)]
    pub optimization: OptimizationConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub bind_address: String,
    pub port: u16,
    pub max_players: usize,
    pub compression_threshold: i32,
    pub read_buffer_size: usize,
    #[serde(default = "default_max_packets_per_sec")]
    pub max_packets_per_sec: u32,
}

fn default_max_packets_per_sec() -> u32 {
    300
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameplayConfig {
    pub target_tps: u32,
    pub view_distance: u8,
    pub simulation_distance: u8,
    pub world_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusConfig {
    pub version_name: String,
    pub protocol_version: i32,
    pub motd: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationConfig {
    pub adaptive_view_distance: bool,
    pub min_adaptive_view_distance: u8,
    pub watchdog_warn_ms: u64,
}

impl Default for OptimizationConfig {
    fn default() -> Self {
        Self {
            adaptive_view_distance: true,
            min_adaptive_view_distance: 4,
            watchdog_warn_ms: 50,
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            network: NetworkConfig {
                bind_address: "0.0.0.0".to_string(),
                port: 25565,
                max_players: 100,
                compression_threshold: 256,
                read_buffer_size: 16384,
                max_packets_per_sec: 300,
            },
            gameplay: GameplayConfig {
                target_tps: 20,
                view_distance: 10,
                simulation_distance: 8,
                world_name: "world".to_string(),
            },
            status: StatusConfig {
                version_name: "1.21.11".to_string(),
                protocol_version: 774,
                motd: "Windy-Core 1.21.11 | High-Performance Rust Engine".to_string(),
            },
            optimization: OptimizationConfig::default(),
        }
    }
}

impl ServerConfig {
    pub fn load_or_create<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let path_ref = path.as_ref();
        if !path_ref.exists() {
            if let Some(parent) = path_ref.parent() {
                fs::create_dir_all(parent)?;
            }
            let default_cfg = Self::default();
            let serialized = toml::to_string_pretty(&default_cfg)?;
            fs::write(path_ref, serialized)?;
            return Ok(default_cfg);
        }

        let content = fs::read_to_string(path_ref)?;
        let parsed: Self = toml::from_str(&content)?;
        Ok(parsed)
    }
}
