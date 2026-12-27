use super::PlayerEvent;
use crate::entity::player::Player;
use std::sync::Arc;
use windy_server_macros::{Event, cancellable};

/// An event that occurs when player inputs are received.
#[cancellable]
#[derive(Event, Clone)]
#[event(writeback = "selective")]
pub struct PlayerInputEvent {
    /// The player.
    pub player: Arc<Player>,
    /// Input descriptor.
    #[event(writable)]
    pub input: String,
}

impl PlayerInputEvent {
    #[must_use]
    pub const fn new(player: Arc<Player>, input: String) -> Self {
        Self {
            player,
            input,
            cancelled: false,
        }
    }
}

impl PlayerEvent for PlayerInputEvent {
    fn get_player(&self) -> &Arc<Player> {
        &self.player
    }
}
