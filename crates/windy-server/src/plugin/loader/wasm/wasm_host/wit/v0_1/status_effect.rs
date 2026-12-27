use crate::plugin::loader::wasm::wasm_host::{
    state::PluginHostState, wit::v0_1::pumpkin::plugin::status_effect,
};

impl status_effect::Host for PluginHostState {}

#[must_use]
#[allow(clippy::too_many_lines)]
pub const fn from_wasm_status_effect_type(
    t: status_effect::StatusEffectType,
) -> windy_server_data::status_effect::EffectType {
    match t {
        status_effect::StatusEffectType::Speed => windy_server_data::status_effect::EffectType::Speed,
        status_effect::StatusEffectType::Slowness => {
            windy_server_data::status_effect::EffectType::Slowness
        }
        status_effect::StatusEffectType::Haste => windy_server_data::status_effect::EffectType::Haste,
        status_effect::StatusEffectType::MiningFatigue => {
            windy_server_data::status_effect::EffectType::MiningFatigue
        }
        status_effect::StatusEffectType::Strength => {
            windy_server_data::status_effect::EffectType::Strength
        }
        status_effect::StatusEffectType::InstantHealth => {
            windy_server_data::status_effect::EffectType::InstantHealth
        }
        status_effect::StatusEffectType::InstantDamage => {
            windy_server_data::status_effect::EffectType::InstantDamage
        }
        status_effect::StatusEffectType::JumpBoost => {
            windy_server_data::status_effect::EffectType::JumpBoost
        }
        status_effect::StatusEffectType::Nausea => windy_server_data::status_effect::EffectType::Nausea,
        status_effect::StatusEffectType::Regeneration => {
            windy_server_data::status_effect::EffectType::Regeneration
        }
        status_effect::StatusEffectType::Resistance => {
            windy_server_data::status_effect::EffectType::Resistance
        }
        status_effect::StatusEffectType::FireResistance => {
            windy_server_data::status_effect::EffectType::FireResistance
        }
        status_effect::StatusEffectType::WaterBreathing => {
            windy_server_data::status_effect::EffectType::WaterBreathing
        }
        status_effect::StatusEffectType::Invisibility => {
            windy_server_data::status_effect::EffectType::Invisibility
        }
        status_effect::StatusEffectType::Blindness => {
            windy_server_data::status_effect::EffectType::Blindness
        }
        status_effect::StatusEffectType::NightVision => {
            windy_server_data::status_effect::EffectType::NightVision
        }
        status_effect::StatusEffectType::Hunger => windy_server_data::status_effect::EffectType::Hunger,
        status_effect::StatusEffectType::Weakness => {
            windy_server_data::status_effect::EffectType::Weakness
        }
        status_effect::StatusEffectType::Poison => windy_server_data::status_effect::EffectType::Poison,
        status_effect::StatusEffectType::Wither => windy_server_data::status_effect::EffectType::Wither,
        status_effect::StatusEffectType::HealthBoost => {
            windy_server_data::status_effect::EffectType::HealthBoost
        }
        status_effect::StatusEffectType::Absorption => {
            windy_server_data::status_effect::EffectType::Absorption
        }
        status_effect::StatusEffectType::Saturation => {
            windy_server_data::status_effect::EffectType::Saturation
        }
        status_effect::StatusEffectType::Glowing => {
            windy_server_data::status_effect::EffectType::Glowing
        }
        status_effect::StatusEffectType::Levitation => {
            windy_server_data::status_effect::EffectType::Levitation
        }
        status_effect::StatusEffectType::Luck => windy_server_data::status_effect::EffectType::Luck,
        status_effect::StatusEffectType::Unluck => windy_server_data::status_effect::EffectType::Unluck,
        status_effect::StatusEffectType::SlowFalling => {
            windy_server_data::status_effect::EffectType::SlowFalling
        }
        status_effect::StatusEffectType::ConduitPower => {
            windy_server_data::status_effect::EffectType::ConduitPower
        }
        status_effect::StatusEffectType::DolphinsGrace => {
            windy_server_data::status_effect::EffectType::DolphinsGrace
        }
        status_effect::StatusEffectType::BadOmen => {
            windy_server_data::status_effect::EffectType::BadOmen
        }
        status_effect::StatusEffectType::HeroOfTheVillage => {
            windy_server_data::status_effect::EffectType::HeroOfTheVillage
        }
        status_effect::StatusEffectType::Darkness => {
            windy_server_data::status_effect::EffectType::Darkness
        }
        status_effect::StatusEffectType::TrialOmen => {
            windy_server_data::status_effect::EffectType::TrialOmen
        }
        status_effect::StatusEffectType::RaidOmen => {
            windy_server_data::status_effect::EffectType::RaidOmen
        }
        status_effect::StatusEffectType::WindCharged => {
            windy_server_data::status_effect::EffectType::WindCharged
        }
        status_effect::StatusEffectType::Weaving => {
            windy_server_data::status_effect::EffectType::Weaving
        }
        status_effect::StatusEffectType::Oozing => windy_server_data::status_effect::EffectType::Oozing,
        status_effect::StatusEffectType::Infested => {
            windy_server_data::status_effect::EffectType::Infested
        }
    }
}

#[must_use]
#[allow(clippy::too_many_lines)]
pub const fn to_wasm_status_effect_type(
    t: windy_server_data::status_effect::EffectType,
) -> status_effect::StatusEffectType {
    match t {
        windy_server_data::status_effect::EffectType::Speed => status_effect::StatusEffectType::Speed,
        windy_server_data::status_effect::EffectType::Slowness => {
            status_effect::StatusEffectType::Slowness
        }
        windy_server_data::status_effect::EffectType::Haste => status_effect::StatusEffectType::Haste,
        windy_server_data::status_effect::EffectType::MiningFatigue => {
            status_effect::StatusEffectType::MiningFatigue
        }
        windy_server_data::status_effect::EffectType::Strength => {
            status_effect::StatusEffectType::Strength
        }
        windy_server_data::status_effect::EffectType::InstantHealth => {
            status_effect::StatusEffectType::InstantHealth
        }
        windy_server_data::status_effect::EffectType::InstantDamage => {
            status_effect::StatusEffectType::InstantDamage
        }
        windy_server_data::status_effect::EffectType::JumpBoost => {
            status_effect::StatusEffectType::JumpBoost
        }
        windy_server_data::status_effect::EffectType::Nausea => status_effect::StatusEffectType::Nausea,
        windy_server_data::status_effect::EffectType::Regeneration => {
            status_effect::StatusEffectType::Regeneration
        }
        windy_server_data::status_effect::EffectType::Resistance => {
            status_effect::StatusEffectType::Resistance
        }
        windy_server_data::status_effect::EffectType::FireResistance => {
            status_effect::StatusEffectType::FireResistance
        }
        windy_server_data::status_effect::EffectType::WaterBreathing => {
            status_effect::StatusEffectType::WaterBreathing
        }
        windy_server_data::status_effect::EffectType::Invisibility => {
            status_effect::StatusEffectType::Invisibility
        }
        windy_server_data::status_effect::EffectType::Blindness => {
            status_effect::StatusEffectType::Blindness
        }
        windy_server_data::status_effect::EffectType::NightVision => {
            status_effect::StatusEffectType::NightVision
        }
        windy_server_data::status_effect::EffectType::Hunger => status_effect::StatusEffectType::Hunger,
        windy_server_data::status_effect::EffectType::Weakness => {
            status_effect::StatusEffectType::Weakness
        }
        windy_server_data::status_effect::EffectType::Poison => status_effect::StatusEffectType::Poison,
        windy_server_data::status_effect::EffectType::Wither => status_effect::StatusEffectType::Wither,
        windy_server_data::status_effect::EffectType::HealthBoost => {
            status_effect::StatusEffectType::HealthBoost
        }
        windy_server_data::status_effect::EffectType::Absorption => {
            status_effect::StatusEffectType::Absorption
        }
        windy_server_data::status_effect::EffectType::Saturation => {
            status_effect::StatusEffectType::Saturation
        }
        windy_server_data::status_effect::EffectType::Glowing => {
            status_effect::StatusEffectType::Glowing
        }
        windy_server_data::status_effect::EffectType::Levitation => {
            status_effect::StatusEffectType::Levitation
        }
        windy_server_data::status_effect::EffectType::Luck => status_effect::StatusEffectType::Luck,
        windy_server_data::status_effect::EffectType::Unluck => status_effect::StatusEffectType::Unluck,
        windy_server_data::status_effect::EffectType::SlowFalling => {
            status_effect::StatusEffectType::SlowFalling
        }
        windy_server_data::status_effect::EffectType::ConduitPower => {
            status_effect::StatusEffectType::ConduitPower
        }
        windy_server_data::status_effect::EffectType::DolphinsGrace => {
            status_effect::StatusEffectType::DolphinsGrace
        }
        windy_server_data::status_effect::EffectType::BadOmen => {
            status_effect::StatusEffectType::BadOmen
        }
        windy_server_data::status_effect::EffectType::HeroOfTheVillage => {
            status_effect::StatusEffectType::HeroOfTheVillage
        }
        windy_server_data::status_effect::EffectType::Darkness => {
            status_effect::StatusEffectType::Darkness
        }
        windy_server_data::status_effect::EffectType::TrialOmen => {
            status_effect::StatusEffectType::TrialOmen
        }
        windy_server_data::status_effect::EffectType::RaidOmen => {
            status_effect::StatusEffectType::RaidOmen
        }
        windy_server_data::status_effect::EffectType::WindCharged => {
            status_effect::StatusEffectType::WindCharged
        }
        windy_server_data::status_effect::EffectType::Weaving => {
            status_effect::StatusEffectType::Weaving
        }
        windy_server_data::status_effect::EffectType::Oozing => status_effect::StatusEffectType::Oozing,
        windy_server_data::status_effect::EffectType::Infested => {
            status_effect::StatusEffectType::Infested
        }
    }
}

#[must_use]
pub fn to_wasm_status_effect_instance(
    effect: &windy_server_data::potion::Effect,
) -> Option<status_effect::StatusEffectInstance> {
    let name = effect
        .effect_type
        .minecraft_name
        .strip_prefix("minecraft:")
        .unwrap_or(effect.effect_type.minecraft_name);
    let effect_type_enum = windy_server_data::status_effect::EffectType::from_name(name)?;
    let wasm_type = to_wasm_status_effect_type(effect_type_enum);
    Some(status_effect::StatusEffectInstance {
        effect_type: wasm_type,
        duration: u32::try_from(effect.duration).unwrap_or(0),
        amplifier: effect.amplifier,
        ambient: effect.ambient,
        show_particles: effect.show_particles,
        show_icon: effect.show_icon,
    })
}
