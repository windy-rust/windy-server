//! Types used by event payloads. Only the declaring alias requests generated conversions.
use windy_server_macros::api;

#[api(import = "event", generate_from)]
pub type PlayerFishState = windy_server_core::plugin::api::events::player::fish::PlayerFishState;
#[api(import = "event", generate_from)]
pub type InteractAction =
    windy_server_core::plugin::api::events::player::player_interact_event::InteractAction;
#[api(import = "event", generate_from)]
pub type TargetReason = windy_server_core::plugin::api::events::entity::entity_target::TargetReason;
#[api(import = "event", generate_from)]
pub type EntityInteractionAction = windy_server_protocol::java::server::play::ActionType;
#[api(import = "event", generate_from)]
pub type ServerLoadType = windy_server_core::plugin::api::events::server::server_load::LoadType;
#[api(import = "event", generate_from)]
pub type TeleportCause =
    windy_server_core::plugin::api::events::player::player_teleport::TeleportCause;
#[api(import = "event")]
pub type JavaConnectionState = windy_server_protocol::ConnectionState;
#[api(import = "common")]
pub type ClickType = windy_server_inventory::screen_handler::ClickType;
#[api(import = "common")]
pub type GameMode = windy_server_util::GameMode;
#[api(import = "common")]
pub type Hand = windy_server_util::Hand;
#[api(import = "damage-types")]
pub type DamageType = windy_server_data::damage::DamageType;
#[api(import = "screens", generate_from)]
pub type Screen = windy_server_data::screen::WindowType;
#[api(import = "player")]
pub type JavaMinecraftVersion = windy_server_util::version::JavaMinecraftVersion;
#[api(import = "player")]
pub type BedrockMinecraftVersion = windy_server_util::version::BedrockMinecraftVersion;
#[api(import = "world", generate_from)]
pub type BlockDirection = windy_server_data::BlockDirection;
#[api(import = "java-dialogs", generate_from)]
pub type LinkType = windy_server_protocol::LinkType;
