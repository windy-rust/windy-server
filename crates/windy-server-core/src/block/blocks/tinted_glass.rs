use windy_server_macros::windy_server_block;

use crate::block::BlockBehaviour;

#[windy_server_block("minecraft:tinted_glass")]
pub struct TintedGlassBlock;

impl BlockBehaviour for TintedGlassBlock {}
