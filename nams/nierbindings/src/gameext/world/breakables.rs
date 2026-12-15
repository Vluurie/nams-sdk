//! Breakable background objects and their damage stages.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::BehaviorBa::BaBreakable;
use crate::bindings::cModel::Behavior::BehaviorBh;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BaBreakable_vGetHealth, BaBreakable_vGetHpRatio, BaBreakable_vGetMaxHealth,
    BaBreakable_vIsAlive, BehaviorBh_CountBreakableMeshStages,
    BehaviorBh_EmitBreakParticleAtOffset, BehaviorBh_SetBreakStageMeshAndEffects,
};

impl BehaviorBh {
    /// Counts and caches how many breakable damage mesh stages this object carries (0..=3).
    #[allow(deprecated)]
    pub fn breakable_stage_count(&mut self) -> i32 {
        // SAFETY: `self` is a live `BehaviorBh`, exclusively borrowed for the call.
        unsafe { BehaviorBh_CountBreakableMeshStages(self) }
    }

    /// Switches mesh visibility, collision groups, and damage bounds to `stage` (0..=3), optionally emitting stage effects.
    #[allow(deprecated)]
    pub fn set_break_stage(&mut self, stage: i32, emit_fx: bool) {
        // SAFETY: `self` is a live `BehaviorBh`, exclusively borrowed for the call.
        unsafe { BehaviorBh_SetBreakStageMeshAndEffects(self, stage.clamp(0, 3), BOOL::from(emit_fx)) };
    }

    /// Advances the break stage, plays break particles and sound at `offset`, and updates mesh visibility; false when `offset` is not finite.
    #[allow(deprecated)]
    pub fn emit_break_particle(&mut self, offset: cVec3) -> bool {
        if !offset.is_finite() {
            return false;
        }
        let mut offset_vec = cVec4::new(offset.x, offset.y, offset.z, 0.0);
        // SAFETY: `self` is a live `BehaviorBh` and `offset_vec` is a local vector the callee only reads.
        unsafe { BehaviorBh_EmitBreakParticleAtOffset(self, &mut offset_vec) };
        true
    }
}

impl BaBreakable {
    /// Whether this breakable actor is still intact and has positive health.
    #[allow(deprecated)]
    pub fn is_alive(&self) -> bool {
        // SAFETY: `self` is a live `BaBreakable` and the callee only reads its flags and health.
        unsafe { BaBreakable_vIsAlive((&raw const *self).cast_mut()) }.get()
    }

    /// Current health points remaining on this breakable actor.
    #[allow(deprecated)]
    pub fn health(&self) -> i32 {
        // SAFETY: `self` is a live `BaBreakable` and the callee only reads its health field.
        unsafe { BaBreakable_vGetHealth((&raw const *self).cast_mut()) }
    }

    /// Maximum health points configured on this breakable actor.
    #[allow(deprecated)]
    pub fn max_health(&self) -> i32 {
        // SAFETY: `self` is a live `BaBreakable` and the callee only reads its max health field.
        unsafe { BaBreakable_vGetMaxHealth((&raw const *self).cast_mut()) }
    }

    /// Ratio of current health to maximum health, or 0.0 when maximum health is zero.
    #[allow(deprecated)]
    pub fn hp_ratio(&self) -> f32 {
        // SAFETY: `self` is a live `BaBreakable` and the callee only reads its health fields.
        unsafe { BaBreakable_vGetHpRatio((&raw const *self).cast_mut()) }
    }

    /// Sets the current health points remaining on this breakable actor, clamped at zero.
    pub fn set_health(&mut self, hp: i32) {
        self.hp = hp.max(0);
    }

    /// Sets the maximum health points on this breakable actor, clamped at zero.
    pub fn set_max_health(&mut self, max_hp: i32) {
        self.max_hp = max_hp.max(0);
    }

    /// Whether this breakable actor has collapsed.
    pub fn is_collapsed(&self) -> bool {
        self.is_collapsed.get()
    }

    /// Whether this breakable actor had already collapsed on the previous update.
    pub fn was_collapsed(&self) -> bool {
        self.prev_is_collapsed.get()
    }
}
