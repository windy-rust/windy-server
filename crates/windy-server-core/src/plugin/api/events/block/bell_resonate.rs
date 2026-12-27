use std::sync::Arc;
use windy_server_macros::{Event, cancellable};
use windy_server_util::math::position::BlockPos;

use crate::world::World;

/// An event that occurs when a bell resonates and highlights nearby raiders.
#[cancellable]
#[derive(Event, Clone)]
#[event(cancel_only)]
pub struct BellResonateEvent {
    pub block_pos: BlockPos,
    pub world: Arc<World>,
}

impl BellResonateEvent {
    #[must_use]
    pub const fn new(block_pos: BlockPos, world: Arc<World>) -> Self {
        Self {
            block_pos,
            world,
            cancelled: false,
        }
    }
}
