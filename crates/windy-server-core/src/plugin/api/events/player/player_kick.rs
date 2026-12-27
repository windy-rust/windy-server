use crate::entity::player::Player;
use std::sync::Arc;
use windy_server_macros::{Event, cancellable};

/// An event that occurs when a player is kicked from the server.
#[cancellable]
#[derive(Event, Clone)]
#[event(writeback = "selective")]
pub struct PlayerKickEvent {
    /// The player being kicked.
    pub player: Arc<Player>,

    /// The reason for the kick.
    #[event(writable)]
    pub reason: String,
}

impl PlayerKickEvent {
    #[must_use]
    pub const fn new(player: Arc<Player>, reason: String) -> Self {
        Self {
            player,
            reason,
            cancelled: false,
        }
    }
}
