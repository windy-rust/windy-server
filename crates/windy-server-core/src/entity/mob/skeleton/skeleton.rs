use std::sync::Arc;
use windy_server_data::BlockState;
use windy_server_data::entity::EntityType;
use windy_server_data::item_stack::ItemStack;
use windy_server_data::sound::Sound;
use windy_server_data::tracked_data;
use windy_server_data::world::WorldEvent;
use windy_server_nbt::compound::NbtCompound;
use windy_server_util::math::position::BlockPos;

use crate::entity::{
    Entity, EntityBase,
    mob::{
        Mob, MobEntity,
        conversion::ConversionTracker,
        equipment::RegionalDifficulty,
        skeleton::SkeletonEntityBase,
        spawn::{EntitySpawnReason, SpawnGroupData},
    },
};
use crate::world::World;

/// Ticks in powder snow before the conversion starts.
const FREEZE_AFFLICTION_TICKS: i32 = 140;
/// Ticks of shaking before the skeleton becomes a stray.
const STRAY_CONVERSION_TICKS: i32 = 300;

pub struct SkeletonEntity {
    entity: Arc<SkeletonEntityBase>,
    freezing: ConversionTracker,
}

impl SkeletonEntity {
    pub fn new(entity: Entity) -> Arc<Self> {
        let entity = SkeletonEntityBase::new(entity);
        let skeleton = Self {
            entity,
            freezing: ConversionTracker::new(
                tracked_data::skeleton::DATA_STRAY_CONVERSION_ID,
                "FreezingTime",
                FREEZE_AFFLICTION_TICKS,
                "StrayConversionTime",
                STRAY_CONVERSION_TICKS,
            ),
        };
        Arc::new(skeleton)
    }
}

impl Mob for SkeletonEntity {
    /// Vanilla `Skeleton.tick` ticks the freezing tracker before the living entity tick.
    fn mob_tick(&self, _caller: &dyn EntityBase) {
        self.freezing.tick_conversion(
            self,
            self.get_entity().is_in_powder_snow(),
            &EntityType::STRAY,
            WorldEvent::SoundSkeletonToStray,
            |_| {},
        );
    }

    fn mob_can_freeze(&self) -> bool {
        false
    }

    fn mob_write_nbt(&self, nbt: &mut NbtCompound) {
        self.freezing
            .write_nbt(nbt, self.get_entity().is_in_powder_snow());
    }

    fn mob_read_nbt(&self, nbt: &NbtCompound) {
        self.freezing.read_nbt(self.get_entity(), nbt);
    }

    fn get_ambient_sound(&self) -> Option<Sound> {
        self.get_entity().entity_type.ambient_sound
    }

    fn mob_ride_tick(&self) {
        crate::entity::mob::copy_steered_vehicle_body_yaw(self);
    }

    fn finalize_spawn(
        &self,
        world: &Arc<World>,
        _reason: EntitySpawnReason,
        group_data: Option<SpawnGroupData>,
    ) -> Option<SpawnGroupData> {
        super::finalize_skeleton_spawn(self, world, group_data)
    }

    fn can_use_non_melee_weapon(&self, stack: &ItemStack) -> bool {
        super::can_use_non_melee_weapon(stack)
    }

    fn get_preferred_weapon_type(&self) -> Option<&'static windy_server_data::tag::Tag> {
        Some(&windy_server_data::tag::Item::MINECRAFT_SKELETON_PREFERRED_WEAPONS)
    }

    fn wants_to_pick_up(
        &self,
        stack: &ItemStack,
        _brain: Option<&crate::entity::ai::brain::BrainState>,
    ) -> bool {
        super::wants_to_pick_up(self, stack)
    }

    fn mob_play_step_sound(&self, _pos: &BlockPos, _state: &BlockState) {
        self.play_entity_sound(Sound::EntitySkeletonStep, 0.15, 1.0);
    }

    fn get_mob_entity(&self) -> &MobEntity {
        &self.entity.mob_entity
    }

    fn populate_default_equipment_slots(
        &self,
        world: &Arc<World>,
        difficulty: &RegionalDifficulty,
    ) {
        self.entity
            .populate_default_equipment_slots(world, difficulty);
    }

    fn populate_default_equipment_enchantments(&self, difficulty: &RegionalDifficulty) {
        self.entity
            .populate_default_equipment_enchantments(difficulty);
    }
}
