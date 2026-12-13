//! The entity a behavior is handling.
//!
//! `ExCatch` is the extension a behavior carries for the one entity it is handling: built on
//! `BehaviorExtension`, it holds that entity's handle and a flag. `Pl0000` embeds one and attaches
//! it to itself when the player awakes; the player's pick-up state reads the item behind the
//! handle from it.

use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::BehaviorEx::ExCatch;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::ExCatch_Link;

impl ExCatch {
    /// Points the extension at `entity` and sets its flag.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// // An enemy has taken hold of the player: the player's extension now refers to the enemy.
    /// player.ex_catch.link(enemy.get_entity_mut());
    /// ```
    #[allow(deprecated)]
    pub fn link(&mut self, entity: &mut Entity) {
        unsafe { ExCatch_Link(self, entity) };
    }
}
