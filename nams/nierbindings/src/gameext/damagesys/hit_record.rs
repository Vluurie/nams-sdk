//! Hit records.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ptr::{copy_nonoverlapping, from_ref};

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::{DamageTypeFlags, DmgWkDamageType, cAtHit, cDmgHitWk};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    cAtHit_GetDamageDealer, cDmgHitWk_ClearAtHitHitFlag, cDmgHitWk_GetAtHitIfActive,
};
use crate::gameext::threads::Scene;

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

    /// Whether this hit record holds a recorded contact.
    pub fn has_hit(self) -> bool {
        self.hit.has_hit.get()
    }

    /// Damage reaction category of the hit.
    pub fn damage_type(self) -> DmgWkDamageType {
        self.hit.damage_type
    }

    /// Bitmask of damage traits carried by the hit.
    pub fn damage_flags(self) -> DamageTypeFlags {
        self.hit.damage_flags
    }

    /// Attack source category identifier.
    pub fn attack_source_type(self) -> i32 {
        self.hit.attack_source_type
    }

    /// Stun gauge damage dealt by the hit.
    pub fn stun_damage(self) -> i32 {
        self.hit.stun_damage
    }

    /// Multiplier applied to the hit damage.
    pub fn damage_multiplier(self) -> f32 {
        self.hit.hit_damage_multiplier
    }

    /// Knockback angle in radians carried by the hit.
    pub fn knockback_angle(self) -> f32 {
        self.hit.knockback_angle
    }

    /// Handle of the originating entity behind the attack.
    pub fn source_entity(self) -> EntityHandle {
        self.hit.source_entity
    }

    /// Weapon identifier associated with the hit.
    pub fn weapon_id(self) -> i32 {
        self.hit.weapon_id
    }

    /// Euler rotation recorded at the hit contact.
    pub fn rotation_euler(self) -> cVec3 {
        self.hit.rotation_euler
    }

    /// Object identifier of the hit visual effect bank.
    pub fn hit_effect_obj_id(self) -> i32 {
        self.hit.hit_effect_obj_id
    }

    /// Effect number played on hit contact.
    pub fn hit_effect_id(self) -> i32 {
        self.hit.hit_effect_id
    }

    /// Attribute flags carried on the hit record.
    pub fn hit_attr_flags(self) -> u32 {
        self.hit.hit_attr_flags
    }

    /// Index of the hit part that received the contact.
    pub fn hit_part_index(self) -> i32 {
        self.hit.hit_part_index
    }

    /// Whether this hit ignores reaction damage thresholds on the receiver.
    pub fn ignores_reaction_thresholds(self) -> bool {
        self.hit.ignore_reaction_thresholds.get()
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

    /// Sets the damage reaction category of the hit.
    pub fn set_damage_type(&mut self, damage_type: DmgWkDamageType) {
        self.hit.damage_type = damage_type;
    }

    /// Sets the damage trait bitmask of the hit.
    pub fn set_damage_flags(&mut self, flags: DamageTypeFlags) {
        self.hit.damage_flags = flags;
    }

    /// Sets the stun gauge damage dealt by the hit.
    pub fn set_stun_damage(&mut self, stun: i32) {
        self.hit.stun_damage = stun;
    }

    /// Sets the multiplier applied to the hit damage.
    pub fn set_damage_multiplier(&mut self, multiplier: f32) {
        self.hit.hit_damage_multiplier = multiplier;
    }

    /// Sets the knockback angle in radians carried by the hit.
    pub fn set_knockback_angle(&mut self, angle: f32) {
        self.hit.knockback_angle = angle;
    }

    /// Sets the world position where the hit landed.
    pub fn set_contact_point(&mut self, point: cVec3) {
        self.hit.contact_point = point;
    }

    /// Sets the world direction of the hit.
    pub fn set_direction(&mut self, dir: cVec3) {
        self.hit.dir = dir;
    }

    /// Sets the attribute flags carried on the hit record.
    pub fn set_hit_attr_flags(&mut self, flags: u32) {
        self.hit.hit_attr_flags = flags;
    }

    /// Enables or disables ignoring reaction damage thresholds on the receiver.
    pub fn set_ignores_reaction_thresholds(&mut self, ignore: bool) {
        self.hit.ignore_reaction_thresholds = BOOL::from(ignore);
    }

    /// Whether the attack behind this hit is still registered in its attack list.
    #[allow(deprecated)]
    pub fn attack_is_active(&mut self) -> bool {
        // SAFETY: the record is exclusively borrowed and stays alive for the call.
        !unsafe { cDmgHitWk_GetAtHitIfActive(self.hit) }.is_null()
    }

    /// Mutable access to the attack body behind this hit while it is still registered in its attack list.
    #[allow(deprecated)]
    pub fn active_attack_mut(&mut self) -> Option<&mut cAtHit> {
        // SAFETY: `self.hit` is exclusively borrowed and any non-null pointer returned references an active `cAtHit`.
        unsafe { cDmgHitWk_GetAtHitIfActive(self.hit).as_mut() }
    }

    /// Clears the contact flag of the attack behind this hit while that attack is still registered.
    #[allow(deprecated)]
    pub fn cancel_attack_contact(&mut self) {
        // SAFETY: the record is exclusively borrowed and stays alive for the call.
        unsafe { cDmgHitWk_ClearAtHitHitFlag(self.hit) };
    }
}

impl cDmgHitWk {
    /// Copies all hit record fields from `src` into `self`.
    #[inline]
    pub fn copy_from(&mut self, src: &Self) {
        // SAFETY: `cDmgHitWk` contains only plain scalar, vector, pointer, and handle fields.
        unsafe { copy_nonoverlapping(src, self, 1) };
    }

    /// Mutable access to the attack body behind this hit while it is still registered in its attack list.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn active_attack_mut(&mut self, _scene: &mut Scene<'_>) -> Option<&mut cAtHit> {
        // SAFETY: `&mut Scene` guards scene-thread access to the active attack list and `self` is live for the call.
        unsafe { cDmgHitWk_GetAtHitIfActive(self).as_mut() }
    }
}

impl cAtHit {
    /// Resolves the behavior that dealt this attack hit, if still live.
    #[allow(deprecated)]
    pub fn resolve_damage_dealer(&self) -> Option<&mut Behavior> {
        // SAFETY: `self` is a live `cAtHit` and null results map to `None`.
        unsafe { cAtHit_GetDamageDealer(from_ref(self).cast_mut()).as_mut() }
    }
}

impl<'t> From<&'t mut cDmgHitWk> for HitMut<'t> {
    fn from(hit: &'t mut cDmgHitWk) -> Self {
        Self::new(hit)
    }
}
