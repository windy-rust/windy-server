use crate::entity::player::Player;
use std::sync::Arc;
use windy_server_data::Block;
use windy_server_macros::{Event, cancellable};
use windy_server_util::math::position::BlockPos;

/// An event that occurs when a block ignites.
#[cancellable]
#[derive(Event, Clone)]
pub struct BlockIgniteEvent {
    /// The position of the ignited block.
    pub block_pos: BlockPos,

    /// The block that ignited this block.
    #[event(hidden = "fire")]
    pub igniting_block: &'static Block,

    /// The player that ignited the block, if any.
    #[event(hidden = "none")]
    pub player: Option<Arc<Player>>,
}

impl BlockIgniteEvent {
    #[must_use]
    pub const fn new(
        block_pos: BlockPos,
        igniting_block: &'static Block,
        player: Option<Arc<Player>>,
    ) -> Self {
        Self {
            block_pos,
            igniting_block,
            player,
            cancelled: false,
        }
    }
}
