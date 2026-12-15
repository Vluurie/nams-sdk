use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::Hw::cVec3;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::bindings::cModel::{DamageTypeFlags, DmgWkDamageType, cAtHit, cDmgWk};

/// Confirmed hitbox-vs-hurtbox overlap handed to `set_on_can_damage` before hit registration.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct CanDamageEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// Attacking entity handle.
    pub attacker: EntityHandle,
    /// Defending entity handle, or zero if the hurtbox has no owning entity.
    pub defender: EntityHandle,
    /// Base damage carried by the hitbox.
    pub damage: i32,
    /// Damage category from the hitbox.
    pub damage_type: DmgWkDamageType,
    /// Damage flags from the hitbox.
    pub damage_flags: DamageTypeFlags,
    /// Weapon id carried by the hitbox.
    pub weapon_id: i32,
    /// Hurtbox group index on the defender.
    pub hurtbox_group: u32,
    /// World contact position carried by the hitbox.
    pub contact_point: cVec3,
    pub(crate) at_hit: *const cAtHit,
    pub(crate) dmg_wk: *const cDmgWk,
}

impl CanDamageEvent {
    /// Builds a hitbox-vs-hurtbox overlap event borrowing `at_hit` and `dmg_wk`.
    ///
    /// # Safety
    /// The returned value must not outlive `at_hit` or `dmg_wk`.
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const unsafe fn new(
        attacker: EntityHandle,
        defender: EntityHandle,
        damage: i32,
        damage_type: DmgWkDamageType,
        damage_flags: DamageTypeFlags,
        weapon_id: i32,
        hurtbox_group: u32,
        contact_point: cVec3,
        at_hit: &cAtHit,
        dmg_wk: &cDmgWk,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            attacker,
            defender,
            damage,
            damage_type,
            damage_flags,
            weapon_id,
            hurtbox_group,
            contact_point,
            at_hit: &raw const *at_hit,
            dmg_wk: &raw const *dmg_wk,
        }
    }

    /// Attacking hitbox work struct when available.
    pub fn attacker_hit(&self) -> Option<&cAtHit> {
        if self.at_hit.is_null() || !self.at_hit.is_aligned() {
            return None;
        }
        // SAFETY: `at_hit` is non-null, aligned, and points to a live `cAtHit` for this callback.
        unsafe { self.at_hit.as_ref() }
    }

    /// Defending hurtbox work struct when available.
    pub fn defender_hurtbox(&self) -> Option<&cDmgWk> {
        if self.dmg_wk.is_null() || !self.dmg_wk.is_aligned() {
            return None;
        }
        // SAFETY: `dmg_wk` is non-null, aligned, and points to a live `cDmgWk` for this callback.
        unsafe { self.dmg_wk.as_ref() }
    }
}
