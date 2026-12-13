//! Damage a playable character takes.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::Pl0000_calculatePlayerDamage;
use crate::gameext::threads::Scene;

impl Pl0000 {
    /// Health points this character would lose to a hit of `damage`, after its level's defence, `damage_scale`, the melee or ranged defence chip and buff picked by `melee`, the difficulty and berserk; 0 while it cannot be damaged, and a `damage` below 1 comes back unchanged.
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
}
