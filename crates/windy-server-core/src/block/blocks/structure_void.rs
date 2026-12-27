use windy_server_macros::windy_server_block;

use crate::block::BlockBehaviour;

#[windy_server_block("minecraft:structure_void")]
pub struct StructureVoidBlock;

impl BlockBehaviour for StructureVoidBlock {}
