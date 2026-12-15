//! The entity a behavior is handling.
//!
//! `ExCatch` is the extension a behavior carries for the one entity it is handling: built on
//! `BehaviorExtension`, it holds that entity's handle and a flag. `Pl0000` embeds one and attaches
//! it to itself when the player awakes; the player's pick-up state reads the item behind the
//! handle from it.

use crate::bindings::Hw::cVec3;
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::BehaviorEx::ExCatch;
use crate::bindings::cModel::Entity::EntityHandle;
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

    /// Handle of the currently linked target entity.
    pub fn target_handle(&self) -> EntityHandle {
        self.target_handle
    }

    /// Whether a target entity is currently linked.
    pub fn is_linked(&self) -> bool {
        self.is_linked.get()
    }

    /// Current catch substate identifier.
    pub fn catch_state(&self) -> i32 {
        self.catch_state
    }

    /// Transform matrix used to position the caught target.
    pub fn catch_matrix(&self) -> &Matrix4x4f {
        &self.catch_matrix
    }

    /// Position offset applied to the caught target.
    pub fn catch_position(&self) -> cVec3 {
        self.catch_position
    }

    /// Sets the position offset applied to the caught target.
    pub fn set_catch_position(&mut self, pos: cVec3) {
        self.catch_position = pos;
    }

    /// Euler rotation offset applied to the caught target.
    pub fn catch_rotation(&self) -> cVec3 {
        self.catch_rotation
    }

    /// Sets the euler rotation offset applied to the caught target.
    pub fn set_catch_rotation(&mut self, rot: cVec3) {
        self.catch_rotation = rot;
    }
}
