use crate::block::registry::BlockActionResult;
use crate::block::{BlockBehaviour, PathComputationType, RandomTickArgs, UseWithItemArgs};
use windy_server_data::flower_pot_transformations::get_potted_item;
use windy_server_data::{Block, BlockId, BlockState};
use windy_server_macros::windy_server_block_from_tag;
use windy_server_world::world::BlockFlags;

#[windy_server_block_from_tag("minecraft:flower_pots")]
pub struct FlowerPotBlock;

impl BlockBehaviour for FlowerPotBlock {
    fn use_with_item(&self, args: UseWithItemArgs<'_>) -> BlockActionResult {
        {
            let item = args.item_stack.item;
            //Place the flower inside the pot
            let potted_block_id = get_potted_item(item.id);
            if args.block.eq(&Block::FLOWER_POT) {
                if potted_block_id != BlockId::AIR {
                    args.world.set_block_state(
                        args.position,
                        Block::from_id(potted_block_id).default_state.id,
                        BlockFlags::NOTIFY_ALL,
                    );
                    args.player.increment_stat(
                        windy_server_data::statistic::StatisticCategory::Custom,
                        windy_server_data::statistic::CustomStatistic::PotFlower as i32,
                        1,
                    );
                }
                return BlockActionResult::Success;
            } else if potted_block_id != BlockId::AIR {
                //if the player have an item that can be potted in his hand, nothing happens
                return BlockActionResult::Consume;
            }

            //get the flower + empty the pot
            args.world.set_block_state(
                args.position,
                Block::FLOWER_POT.default_state.id,
                BlockFlags::NOTIFY_ALL,
            );
            BlockActionResult::Success
        }
    }

    fn random_tick(&self, args: RandomTickArgs<'_>) {
        let is_open_potted = args.block.eq(&Block::POTTED_OPEN_EYEBLOSSOM);
        let is_closed_potted = args.block.eq(&Block::POTTED_CLOSED_EYEBLOSSOM);
        if !is_open_potted && !is_closed_potted {
            return;
        }

        let is_open = is_open_potted;
        let should_be_open = args.world.eyeblossom_open(args.position).unwrap_or(is_open);

        if is_open != should_be_open {
            let next_block = if should_be_open {
                &Block::POTTED_OPEN_EYEBLOSSOM
            } else {
                &Block::POTTED_CLOSED_EYEBLOSSOM
            };
            args.world.set_block_state(
                args.position,
                next_block.default_state.id,
                BlockFlags::NOTIFY_ALL,
            );
        }
    }

    fn is_pathfindable(&self, _state: &BlockState, _computation_type: PathComputationType) -> bool {
        false
    }
}
