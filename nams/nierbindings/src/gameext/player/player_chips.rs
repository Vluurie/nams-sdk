//! Chips equipped on a playable character.

use std::ptr::from_ref;

use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::{ChipId, ChipSet, PlayerInventoryWithCounters};
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::SkillParams;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_AggregatePassiveSkillBonus, Pl0000_EndOverclockEffect,
    Pl0000_GetPassiveSkillBonusAtLevel, Pl0000_GetPassiveSkillOrDefault, Pl0000_SetPassiveSkill,
    Pl0000_StartOverclockEffect, Pl0000_UpdateChipEffects,
    PlayerInventoryWithCounters_ApplyChipSetToControlledPlayerAndBuddy,
    PlayerInventoryWithCounters_ApplyChipSetToPlayer,
    PlayerInventory_GetUnlockedHackingStageId, PlayerInventory_HasMultipleChipsEquippedInSet,
    PlayerInventory_HasWeaponAtLevel, PlayerInventory_IsArchiveSlotCategoryHeader,
    PlayerInventory_IsFastTravelAvailable, PlayerInventory_IsHackingStageStatusOne,
    SkillParams_GetSecondValueBySkill, SkillParams_GetTypeFlagById, SkillParams_GetValueBySkill,
    SkillParams_getSkillValueByLevel,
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

    /// Recomputes equipped plug-in chip bonuses and optionally ticks timed chip effects.
    #[allow(deprecated)]
    pub fn update_chip_effects(&mut self, tick: bool) {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_UpdateChipEffects(self, BOOL::from(tick)) }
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

    /// Whether two or more copies of `chip` are equipped in chip set `set`; false without player data or for an invalid set.
    #[allow(deprecated)]
    pub fn has_multiple_chips_equipped_in_set(&self, chip: ChipId, set: ChipSet) -> bool {
        let set_idx = u32::from(set);
        if self.player_data_0x0.is_null() || set_idx >= 3 {
            return false;
        }
        // SAFETY: `self` points at live player data, `set_idx` is in `0..3`, and the callee only reads chip slots.
        unsafe {
            PlayerInventory_HasMultipleChipsEquippedInSet(
                (&raw const *self).cast_mut(),
                u32::from(chip) as i32,
                set_idx as i32,
            )
        }
        .get()
    }

    /// Whether fast travel is currently available (not in `Route/A` scene state and at least one access point is unlocked); false without player data.
    #[allow(deprecated)]
    pub fn is_fast_travel_available(&self) -> bool {
        if self.player_data_0x0.is_null() {
            return false;
        }
        // SAFETY: `self.player_data_0x0` is non-null and the callee only reads scene state and access-point unlock bytes.
        unsafe { PlayerInventory_IsFastTravelAvailable((&raw const self.player_data_0x0).cast_mut()) }
            .get()
    }

    /// Whether any owned weapon in this inventory is upgraded to exactly `level`; false without player data.
    #[allow(deprecated)]
    pub fn has_weapon_at_level(&self, level: u32) -> bool {
        if self.player_data_0x0.is_null() {
            return false;
        }
        // SAFETY: `self.player_data_0x0` is non-null and the callee only reads the 80 weapon level fields.
        unsafe { PlayerInventory_HasWeaponAtLevel((&raw const self.player_data_0x0).cast_mut(), level) }
            .get()
    }

    /// Stage identifier for unlocked hacking stage slot `stage_index` (0..48), or `None` when locked, out of bounds, or without player data.
    #[allow(deprecated)]
    pub fn unlocked_hacking_stage_id(&self, stage_index: u32) -> Option<i32> {
        if self.player_data_0x0.is_null() {
            return None;
        }
        // SAFETY: `self.player_data_0x0` is non-null and the callee bounds-checks `stage_index` against 48.
        let id = unsafe {
            PlayerInventory_GetUnlockedHackingStageId(
                (&raw const self.player_data_0x0).cast_mut(),
                stage_index,
            )
        };
        (id >= 0).then_some(id)
    }

    /// Whether hacking stage slot `stage_index` (0..48) currently has status byte 1; false when out of bounds or without player data.
    #[allow(deprecated)]
    pub fn is_hacking_stage_status_one(&self, stage_index: u32) -> bool {
        if self.player_data_0x0.is_null() {
            return false;
        }
        // SAFETY: `self.player_data_0x0` is non-null and the callee bounds-checks `stage_index` against 48.
        unsafe {
            PlayerInventory_IsHackingStageStatusOne(
                (&raw const self.player_data_0x0).cast_mut(),
                stage_index,
            )
        }
        .get()
    }

    /// Whether archive slot `slot_index` (0..96) holds a category header identifier; false when out of bounds or without player data.
    #[allow(deprecated)]
    pub fn is_archive_slot_category_header(&self, slot_index: u32) -> bool {
        if self.player_data_0x0.is_null() {
            return false;
        }
        // SAFETY: `self.player_data_0x0` is non-null and the callee bounds-checks `slot_index` against 96.
        unsafe {
            PlayerInventory_IsArchiveSlotCategoryHeader(
                (&raw const self.player_data_0x0).cast_mut(),
                slot_index,
            )
        }
    }
}

impl SkillParams {
    /// Parameter value for `skill_id` at `level_index` (clamped to 0..=3), or zero when absent.
    #[allow(deprecated)]
    pub fn value_at_level(&self, skill_id: i32, level_index: i32) -> i32 {
        // SAFETY: `self` is a live `SkillParams` table and the callee only reads its entries.
        unsafe { SkillParams_getSkillValueByLevel(from_ref(self).cast_mut(), skill_id, level_index) }
    }

    /// Primary passive skill parameter value for `skill_id`, or zero when absent.
    #[allow(deprecated)]
    pub fn value_by_skill(&self, skill_id: i32) -> i32 {
        // SAFETY: `self` is a live `SkillParams` table and the callee only reads its passive skill table.
        unsafe { SkillParams_GetValueBySkill(from_ref(self).cast_mut(), skill_id) }
    }

    /// Secondary passive skill parameter value for `skill_id`, or zero when absent.
    #[allow(deprecated)]
    pub fn second_value_by_skill(&self, skill_id: i32) -> i32 {
        // SAFETY: `self` is a live `SkillParams` table and the callee only reads its passive skill table.
        unsafe { SkillParams_GetSecondValueBySkill(from_ref(self).cast_mut(), skill_id) }
    }

    /// Type flag stored for `skill_id`, or zero when absent.
    #[allow(deprecated)]
    pub fn type_flag_by_id(&self, skill_id: i32) -> i32 {
        // SAFETY: `self` is a live `SkillParams` table and the callee only reads its entries.
        unsafe { SkillParams_GetTypeFlagById(from_ref(self).cast_mut(), skill_id) }
    }
}
