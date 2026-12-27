use arc_swap::ArcSwap;
use std::sync::Arc;
use tracing::debug;
use uuid::Uuid;
use windy_server_data::{packet::CURRENT_MC_VERSION, translation};
use windy_server_protocol::{
    ConnectionState, Label, Link, LinkType,
    java::client::{
        config::{
            CConfigAddResourcePack, CConfigServerLinks, CFeatureFlags, CFinishConfig, CKnownPacks,
            CRegistryData, CUpdateTags,
        },
        login::{
            CApplyOptions, CEncryptionRequest, CLoginSuccess, CSetCompression, FLAG_COMPRESSION,
            FLAG_ENCRYPTION,
        },
    },
    java::server::login::{
        SEncryptionResponse, SLoginCookieResponse, SLoginPluginResponse, SLoginStart,
    },
};
use windy_server_util::text::TextComponent;

use crate::{
    net::{
        EncryptionError, GameProfile, PacketHandlerResult,
        authentication::{self, AuthError},
        is_valid_player_name,
        java::pending::PendingConnection,
        offline_uuid,
        proxy::{bungeecord, velocity, vine},
    },
    server::{
        Server,
        session_key_exchange::{SERVER_NAME, SessionKeyExchange, StreamKeys},
    },
};

pub mod cookie_response;
pub mod encryption_response;
pub mod known_packs;
pub mod login_acknowledged;
pub mod login_start;
pub mod plugin_response;

#[cfg(test)]
mod tests;
