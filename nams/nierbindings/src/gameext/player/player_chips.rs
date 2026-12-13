//! Chips equipped on a playable character.

use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::{ChipId, ChipSet, PlayerInventoryWithCounters};
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_AggregatePassiveSkillBonus, Pl0000_EndOverclockEffect,
    Pl0000_GetPassiveSkillBonusAtLevel, Pl0000_GetPassiveSkillOrDefault, Pl0000_SetPassiveSkill,
    Pl0000_StartOverclockEffect, Pl0000_UpdateChipEffects,
    PlayerInventoryWithCounters_ApplyChipSetToControlledPlayerAndBuddy,
    PlayerInventoryWithCounters_ApplyChipSetToPlayer,
};
use crate::bindings::lib::StaticArrays::PassiveSkill;

impl Pl0000 {
    /// Effect value of `chip` at 0-based `level`, clamped to 0..=8: the table value / 100 for most chips, / 10 for Overclock, Combust and chip id 32, / 10000 for AutoHeal, raw for Stun, HijackBoost, ItemScan, AlienCells and AlienHeart, the table value plus 0.1 for AutoChainDamage; `second_value` reads the second table value only for LastStand, DamageAbsorb, Vengance, Reset and TauntUp (/ 100), AutoHeal and Stun (/ 10) and AutoUseItem (raw); DeathRattle to HUDFishingSpots give 1.0, AutoAttack to AutoWeaponSwitch, id 0 and Empty give 0.0, and the character itself is never read.
    #[allow(deprecated)]
    pub fn chip_bonus_at_level(&mut self, chip: ChipId, level: u32, second_value: bool) -> f32 {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe {
            Pl0000_GetPassiveSkillBonusAtLevel(
                self,
                chip,
                level.min(8) as i32,
                i32::from(second_value),
            )
        }
    }

    /// Value of the highest-level equipped copy of `chip`, recovered chips included, 0.0 when none is equipped; it is the `chip_bonus_at_level` value of that copy's level, so `second_value` reads the second table value only for the chips listed there.
    #[allow(deprecated)]
    pub fn chip_top_copy_value(&mut self, chip: ChipId, second_value: bool) -> f32 {
        let mode = if second_value { 1 } else { 2 };
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_AggregatePassiveSkillBonus(self, chip, mode) }
    }

    /// Copy of equipped chip slot `index` (0..=99) with its stored level, the 0-based level plus 1; an index above 99 gives id 0 and level 0.
    #[allow(deprecated)]
    pub fn chip_slot(&mut self, index: u32) -> PassiveSkill {
        let mut slot = PassiveSkill {
            id: ChipId::default(),
            level: 0,
        };
        // SAFETY: `self` is a live `Pl0000` and `slot` is a writable `PassiveSkill`.
        unsafe { Pl0000_GetPassiveSkillOrDefault(self, &mut slot, index) };
        slot
    }

    /// Puts `chip` at 0-based `level`, clamped to 8, into equipped chip slot `index` (0..=99) and stores the level plus 1; no-op above 99, and a clear with id 0 and level 0 leaves id 0 with stored level 1, not an empty slot.
    #[allow(deprecated)]
    pub fn set_chip_slot(&mut self, index: u32, chip: ChipId, level: u32) {
        // SAFETY: `self` is a live `Pl0000`; the callee ignores an index above 99.
        unsafe { Pl0000_SetPassiveSkill(self, index, chip, level.min(8) as i32) }
    }

    /// Recomputes the MaxHPUp health addition and clamps health to the new maximum, for use after a chip change; no chip timer advances.
    #[allow(deprecated)]
    pub fn refresh_chip_effects(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_UpdateChipEffects(self, BOOL::FALSE) }
    }

    /// Starts only the Overclock look, sound, music, flag and countdown on this character; the slow motion is started separately with `SloMoMut::start`.
    #[allow(deprecated)]
    pub fn start_overclock_effect(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_StartOverclockEffect(self) }
    }

    /// Fades out the Overclock look, plays its end sound and music and clears the flag; no-op while the flag is clear, and it does not stop the slow motion, whose tick calls it when the slow motion ends.
    #[allow(deprecated)]
    pub fn end_overclock_effect(&mut self) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_EndOverclockEffect(self) }
    }

    /// Whether the Overclock look runs on this character; a reset for continue clears it without running the end effect.
    pub fn is_overclock_active(&self) -> bool {
        self.overclock_effect_active.get()
    }

    /// The three chips copied from a recovered body, counted only while `is_recovered_chips_active`; chip effects read their level both raw and minus one, and the constructor and a reset for continue clear the id to 0, not `Empty`.
    pub fn recovered_chips(&self) -> [PassiveSkill; 3] {
        [&self.recovered_chip_0, &self.recovered_chip_1, &self.recovered_chip_2]
            .map(|chip| PassiveSkill {
                id: chip.id,
                level: chip.level,
            })
    }

    /// Seconds of scaled time since the Auto-Heal delay last reset (damage, no Auto-Heal chip, full health or one unknown state); healing starts once it reaches the chip's delay, and it stops growing then.
    pub fn auto_heal_delay_elapsed(&self) -> f32 {
        self.auto_heal_delay_timer
    }
}

impl PlayerInventoryWithCounters {
    /// Clears the 100 chip slots of the controlled character and its partner and fills them with the chips equipped in `set` of this inventory's player data; it always targets the controlled character, returns at once, partner included, when none is resolved, and is a no-op without player data.
    #[allow(deprecated)]
    pub fn apply_chip_set(&mut self, set: ChipSet) {
        if self.player_data_0x0.is_null() {
            return;
        }
        // SAFETY: `self` points at live player data, the only part of it the callee reads.
        unsafe { PlayerInventoryWithCounters_ApplyChipSetToControlledPlayerAndBuddy(self, set) }
    }

    /// Clears the 100 chip slots of `pl` and fills them with the chips equipped in `set` of this inventory's player data; no-op without player data.
    #[allow(deprecated)]
    pub fn apply_chip_set_to(&mut self, pl: &mut Pl0000, set: ChipSet) {
        if self.player_data_0x0.is_null() {
            return;
        }
        // SAFETY: `self` points at live player data and `pl` is a live `Pl0000`.
        unsafe { PlayerInventoryWithCounters_ApplyChipSetToPlayer(self, pl, set) }
    }
}
