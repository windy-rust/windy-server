use crate::block::{
    BlockBehaviour, BlockMetadata, GetStateForNeighborUpdateArgs, OnPlaceArgs, PathComputationType,
};
use windy_server_data::block_properties::{Axis, IronChainLikeProperties};
use windy_server_data::fluid::Fluid;
use windy_server_data::{BlockDirection, BlockId, BlockState, BlockStateId};
use windy_server_world::tick::TickPriority;

pub struct ChainBlock;

impl BlockMetadata for ChainBlock {
    fn ids() -> Box<[BlockId]> {
        [
            BlockId::IRON_CHAIN,
            BlockId::WAXED_COPPER_CHAIN,
            BlockId::WAXED_EXPOSED_COPPER_CHAIN,
            BlockId::WAXED_WEATHERED_COPPER_CHAIN,
            BlockId::WAXED_OXIDIZED_COPPER_CHAIN,
        ]
        .into()
    }
}

impl BlockBehaviour for ChainBlock {
    fn on_place(&self, args: OnPlaceArgs<'_>) -> BlockStateId {
        let mut props = IronChainLikeProperties::default(args.block);
        props.r#waterlogged = args.replacing.water_source();
        props.r#axis = match args.direction {
            BlockDirection::East | BlockDirection::West => Axis::X,
            BlockDirection::Up | BlockDirection::Down => Axis::Y,
            BlockDirection::North | BlockDirection::South => Axis::Z,
        };

        props.to_state_id(args.block)
    }

    fn get_state_for_neighbor_update(
        &self,
        args: GetStateForNeighborUpdateArgs<'_>,
    ) -> BlockStateId {
        let props = IronChainLikeProperties::from_state_id(args.state_id);
        if props.waterlogged {
            args.world.schedule_fluid_tick(
                &Fluid::WATER,
                *args.position,
                windy_server_data::fluid::Fluid::WATER.flow.tick_delay,
                TickPriority::Normal,
            );
        }
        args.state_id
    }

    fn is_pathfindable(&self, _state: &BlockState, _computation_type: PathComputationType) -> bool {
        false
    }
}
