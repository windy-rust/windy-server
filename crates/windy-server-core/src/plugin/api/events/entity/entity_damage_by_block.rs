use std::sync::Arc;

use windy_server_macros::{Event, cancellable};
use windy_server_util::math::position::BlockPos;

use crate::world::World;

/// An event that occurs when an entity takes damage from a block.
#[cancellable]
#[derive(Event, Clone)]
#[event(writeback = "selective")]
pub struct EntityDamageByBlockEvent {
    pub world: Arc<World>,

    /// The ID of the entity taking damage.
    pub entity_id: i32,

    /// The position of the damaging block, if known.
    pub damager_pos: Option<BlockPos>,

    /// The amount of damage dealt.
    #[event(writable)]
    pub damage: f32,

    /// The damage cause.
    pub cause: String,
}
