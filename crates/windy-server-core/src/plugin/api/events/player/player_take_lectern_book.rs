use std::sync::Arc;
use windy_server_data::item_stack::ItemStack;
use windy_server_macros::{Event, cancellable};
use windy_server_util::math::position::BlockPos;

use super::PlayerEvent;
use crate::entity::player::Player;

/// An event that occurs when a player takes a book from a lectern.
#[cancellable]
#[derive(Event, Clone)]
#[event(cancel_only)]
pub struct PlayerTakeLecternBookEvent {
    /// The player taking the book.
    pub player: Arc<Player>,

    /// The position of the lectern.
    pub block_pos: BlockPos,

    /// The book item stack.
    pub book: ItemStack,
}

impl PlayerTakeLecternBookEvent {
    #[must_use]
    pub const fn new(player: Arc<Player>, block_pos: BlockPos, book: ItemStack) -> Self {
        Self {
            player,
            block_pos,
            book,
            cancelled: false,
        }
    }
}

impl PlayerEvent for PlayerTakeLecternBookEvent {
    fn get_player(&self) -> &Arc<Player> {
        &self.player
    }
}
