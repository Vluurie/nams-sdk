//! The player picking up items.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::Entity;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::Pl0000_HandlePickupAnimsOnPl;

impl Pl0000 {
    /// Starts picking up `item`: links it and enters the pick-up state, a separate one for an `it0020`; while riding, an effect plays on the player and a set or drop item enters its picked-up state at once instead; nothing happens for a dead player or an entity without an item behavior; can step the main RNG.
    #[allow(deprecated)]
    pub fn start_pickup(&mut self, item: &mut Entity) {
        // SAFETY: both are live and exclusively borrowed; the callee checks that the player is alive and that `item` carries an item behavior before it acts.
        unsafe { Pl0000_HandlePickupAnimsOnPl(self, item) };
    }
}
