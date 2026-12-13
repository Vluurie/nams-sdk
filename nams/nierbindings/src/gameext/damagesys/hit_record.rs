//! Hit records.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cDmgHitWk;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{cDmgHitWk_ClearAtHitHitFlag, cDmgHitWk_GetAtHitIfActive};

/// How a hit record turns into damage on its receiver.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HitDamageMode {
    /// The record's damage times the scale the receiver computes.
    Scaled,
    /// A fixed amount of health points, applied as is.
    Fixed(i32),
    /// A fraction of the receiver's maximum health.
    MaxHealthRatio(f32),
    /// The record's damage without the computed scale.
    Unscaled,
    /// A mode value other than the four known ones.
    Other(i32),
}

/// Read view of a hit record, valid while the record is borrowed.
#[derive(Clone, Copy)]
pub struct HitRef<'t> {
    hit: &'t cDmgHitWk,
}

impl<'t> HitRef<'t> {
    /// Wraps a borrowed hit record for reading.
    pub fn new(hit: &'t cDmgHitWk) -> Self {
        Self { hit }
    }

    /// How the record turns into damage, with the value its mode uses.
    pub fn damage_mode(self) -> HitDamageMode {
        match self.hit.damage_mode {
            0 => HitDamageMode::Scaled,
            1 => HitDamageMode::Fixed(self.hit.fixed_damage),
            2 => HitDamageMode::MaxHealthRatio(self.hit.max_health_damage_ratio),
            3 => HitDamageMode::Unscaled,
            other => HitDamageMode::Other(other),
        }
    }

    /// Damage in health points before the receiver's own scaling.
    pub fn damage(self) -> i32 {
        self.hit.damage
    }

    /// Chance from 0 to 1 that the hit is critical; only enemy and animal receivers roll it.
    pub fn critical_rate(self) -> f32 {
        self.hit.critical_rate
    }

    /// World position where the hit landed.
    pub fn contact_point(self) -> cVec3 {
        self.hit.contact_point
    }

    /// World direction of the hit.
    pub fn direction(self) -> cVec3 {
        self.hit.dir
    }

    /// Handle of the object that dealt the hit: the attacker, or a bullet or weapon of it.
    pub fn dealer(self) -> EntityHandle {
        self.hit.damage_dealer
    }

    /// Hit stop in frames; 0 means a default chosen by damage type.
    pub fn hitstop_frames(self) -> i32 {
        self.hit.hitstop_frames
    }
}

impl<'t> From<&'t cDmgHitWk> for HitRef<'t> {
    fn from(hit: &'t cDmgHitWk) -> Self {
        Self::new(hit)
    }
}

/// Write view of a hit record, valid while the record is borrowed exclusively.
pub struct HitMut<'t> {
    hit: &'t mut cDmgHitWk,
}

impl<'t> HitMut<'t> {
    /// Wraps an exclusively borrowed hit record for changes.
    pub fn new(hit: &'t mut cDmgHitWk) -> Self {
        Self { hit }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> HitRef<'_> {
        HitRef { hit: self.hit }
    }

    /// Sets how the record turns into damage, together with the value that mode uses.
    pub fn set_damage_mode(&mut self, mode: HitDamageMode) {
        match mode {
            HitDamageMode::Scaled => self.hit.damage_mode = 0,
            HitDamageMode::Fixed(damage) => {
                self.hit.damage_mode = 1;
                self.hit.fixed_damage = damage;
            }
            HitDamageMode::MaxHealthRatio(ratio) => {
                self.hit.damage_mode = 2;
                self.hit.max_health_damage_ratio = ratio;
            }
            HitDamageMode::Unscaled => self.hit.damage_mode = 3,
            HitDamageMode::Other(raw) => self.hit.damage_mode = raw,
        }
    }

    /// Sets the damage in health points before the receiver's own scaling.
    pub fn set_damage(&mut self, damage: i32) {
        self.hit.damage = damage;
    }

    /// Sets the critical chance, at least 0; 1 or more makes every rolled hit critical.
    pub fn set_critical_rate(&mut self, rate: f32) {
        self.hit.critical_rate = rate.max(0.0);
    }

    /// Sets the hit stop in frames, at least 0; 0 selects the default by damage type.
    pub fn set_hitstop_frames(&mut self, frames: i32) {
        self.hit.hitstop_frames = frames.max(0);
    }

    /// Whether the attack behind this hit is still registered in its attack list.
    #[allow(deprecated)]
    pub fn attack_is_active(&mut self) -> bool {
        // SAFETY: the record is exclusively borrowed and stays alive for the call.
        !unsafe { cDmgHitWk_GetAtHitIfActive(self.hit) }.is_null()
    }

    /// Clears the contact flag of the attack behind this hit while that attack is still registered.
    #[allow(deprecated)]
    pub fn cancel_attack_contact(&mut self) {
        // SAFETY: the record is exclusively borrowed and stays alive for the call.
        unsafe { cDmgHitWk_ClearAtHitHitFlag(self.hit) };
    }
}

impl<'t> From<&'t mut cDmgHitWk> for HitMut<'t> {
    fn from(hit: &'t mut cDmgHitWk) -> Self {
        Self::new(hit)
    }
}
