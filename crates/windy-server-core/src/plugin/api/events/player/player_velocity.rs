use std::sync::Arc;
use windy_server_macros::{Event, cancellable};
use windy_server_util::math::vector3::Vector3;

use super::PlayerEvent;
use crate::entity::player::Player;

/// An event that occurs when a player's velocity changes.
#[cancellable]
#[derive(Event, Clone)]
#[event(writeback = "selective")]
pub struct PlayerVelocityEvent {
    /// The player involved.
    pub player: Arc<Player>,

    /// The new velocity vector.
    #[event(writable)]
    pub velocity: Vector3<f64>,
}

impl PlayerEvent for PlayerVelocityEvent {
    fn get_player(&self) -> &Arc<Player> {
        &self.player
    }
}
