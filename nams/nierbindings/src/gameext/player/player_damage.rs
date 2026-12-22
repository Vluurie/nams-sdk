//! Damage a playable character takes.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_ApplyDirectHealthDamage, Pl0000_HealHPAndShowPopupWithVfx, Pl0000_HealHPWithPopup,
    Pl0000_RestoreHP, Pl0000_calculatePlayerDamage, Pl0000_setVirusDamage,
};
use crate::gameext::threads::Scene;

impl Pl0000 {
    /// Health points this character would lose to a hit of `damage`, after its level's defence, `damage_scale`, the melee or ranged defence chip and buff picked by `melee`, the difficulty and berserk; 0 while it cannot be damaged, and a `damage` below 1 comes back unchanged.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn damage_taken(
        &mut self,
        _scene: &Scene<'_>,
        damage: i32,
        damage_scale: f32,
        melee: bool,
    ) -> i32 {
        // SAFETY: `self` is a live playable character, exclusively borrowed for the call.
        unsafe { Pl0000_calculatePlayerDamage(self, damage, damage_scale, BOOL::from(melee), 0) }
    }

    /// Restores `heal_amount` health clamped to max health, shows the recovery popup, and plays the full-heal effect on reaching max health; no-op while dead.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn heal_with_feedback(&mut self, _scene: &mut Scene<'_>, heal_amount: i32) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee writes health and emits HUD/effect requests.
        unsafe { Pl0000_HealHPAndShowPopupWithVfx(self, heal_amount) }
    }

    /// Subtracts `damage` directly from health bypassing defence and chips, clamping to 1 when `non_lethal` is true (or in training/nonlethal virus mode), and updates damage HUD popups.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn apply_direct_damage(&mut self, _scene: &mut Scene<'_>, damage: u32, non_lethal: bool) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee updates health and HUD state.
        unsafe { Pl0000_ApplyDirectHealthDamage(self, damage, i32::from(non_lethal)) }
    }

    /// Forces dismount if riding, switches into the logic-virus damage stumble state, and plays its spark effect and sound.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn trigger_virus_damage(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee transitions animation state and emits VFX/SFX.
        unsafe { Pl0000_setVirusDamage(self) }
    }

    /// Restores `heal_amount` health clamped to max health and shows the recovery number popup without heal VFX; no-op while dead.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn heal_hp_with_popup(&mut self, _scene: &mut Scene<'_>, heal_amount: i32) {
        if self.entity_info.is_null() {
            return;
        }
        // SAFETY: `self` is a live `Pl0000` with non-null `entity_info` on the scene thread.
        unsafe { Pl0000_HealHPWithPopup(self, heal_amount) }
    }

    /// Restores positive `amount` health clamped to max health and emits the heal particle effect without a recovery popup; no-op while dead.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn restore_hp(&mut self, _scene: &mut Scene<'_>, amount: i32) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee updates health and emits heal VFX.
        unsafe { Pl0000_RestoreHP(self, amount) }
    }
}
