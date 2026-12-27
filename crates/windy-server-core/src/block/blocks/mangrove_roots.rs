use crate::block::{
    BlockBehaviour, BlockMetadata, GetStateForNeighborUpdateArgs, OnPlaceArgs, PathComputationType,
};
use windy_server_data::block_properties::MangroveRootsLikeProperties;
use windy_server_data::fluid::Fluid;
use windy_server_data::{Block, BlockId, BlockState, BlockStateId};
use windy_server_world::tick::TickPriority;

pub struct MangroveRootsBlock;

impl BlockMetadata for MangroveRootsBlock {
    fn ids() -> Box<[BlockId]> {
        [BlockId::MANGROVE_ROOTS, BlockId::HEAVY_CORE].into()
    }
}

impl BlockBehaviour for MangroveRootsBlock {
    fn on_place(&self, args: OnPlaceArgs<'_>) -> BlockStateId {
        let mut props = MangroveRootsLikeProperties::default(args.block);
        props.waterlogged = args.replacing.water_source();
        props.to_state_id(args.block)
    }

    fn get_state_for_neighbor_update(
        &self,
        args: GetStateForNeighborUpdateArgs<'_>,
    ) -> BlockStateId {
        let props = MangroveRootsLikeProperties::from_state_id(args.state_id);
        if props.waterlogged {
            args.world.schedule_fluid_tick(
                &Fluid::WATER,
                *args.position,
                windy_server_data::fluid::Fluid::WATER.flow.tick_delay,
                TickPriority::Normal,
            );
        }
        props.to_state_id(args.block)
    }

    fn is_pathfindable(&self, state: &BlockState, _computation_type: PathComputationType) -> bool {
        Block::from_state_id(state.id) != &Block::HEAVY_CORE
    }
}
