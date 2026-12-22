//! The entity a behavior is handling.
//!
//! `ExCatch` is the extension a behavior carries for the one entity it is handling: built on
//! `BehaviorExtension`, it holds that entity's handle and a flag. `Pl0000` embeds one and attaches
//! it to itself when the player awakes; the player's pick-up state reads the item behind the
//! handle from it.

use std::ptr::{eq as ptr_eq, from_ref};

use crate::bindings::Hw::cVec3;
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::BehaviorEx::ExCatch;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::cModel;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ExCatch_ApplyLinkedTransform, ExCatch_GetLinkedCatch, ExCatch_GetOwnerPosition,
    ExCatch_IsLinkedInState2, ExCatch_IsMutuallyLinked, ExCatch_Link, ExCatch_ResetState,
};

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

    /// Copies the mutually linked partner's catch transform, position, and rotation onto `target`.
    #[allow(deprecated)]
    pub fn apply_linked_transform(&mut self, target: &mut cModel) {
        // SAFETY: `self` and `target` are valid mutable references.
        unsafe { ExCatch_ApplyLinkedTransform(self, target) };
    }

    /// Borrows the partner `ExCatch` extension referenced by `target_handle`, or `None` when absent.
    #[allow(deprecated)]
    pub fn linked_catch(&self) -> Option<&ExCatch> {
        // SAFETY: `self` is a live `ExCatch` and the returned pointer is checked for null.
        unsafe { ExCatch_GetLinkedCatch(from_ref(self).cast_mut()).as_ref() }
    }

    /// Mutably borrows the partner `ExCatch` referenced by `target_handle`, returning `None` if absent or self-linked.
    #[allow(deprecated)]
    pub fn linked_catch_mut(&mut self) -> Option<&mut ExCatch> {
        // SAFETY: `self` is a live `ExCatch`; self-aliasing is rejected before forming `&mut`.
        let ptr = unsafe { ExCatch_GetLinkedCatch(self) };
        if ptr.is_null() || ptr_eq(ptr, self) {
            return None;
        }
        // SAFETY: `ptr` is non-null, distinct from `self`, and points to a live partner `ExCatch`.
        unsafe { Some(&mut *ptr) }
    }

    /// Whether the target entity holds an active `ExCatch` that links back to this extension.
    #[allow(deprecated)]
    pub fn is_mutually_linked(&self) -> bool {
        // SAFETY: `self` is a live `ExCatch` and the callee only reads handles and link fields.
        unsafe { ExCatch_IsMutuallyLinked(from_ref(self).cast_mut()) }.get()
    }

    /// Whether the target entity's `ExCatch` is linked and in catch state 2.
    #[allow(deprecated)]
    pub fn is_linked_in_state2(&self) -> bool {
        // SAFETY: `self` is a live `ExCatch` and the callee only reads handles and state fields.
        unsafe { ExCatch_IsLinkedInState2(from_ref(self).cast_mut()) }.get()
    }

    /// Clears the linked flag and resets `catch_state` to 0.
    #[allow(deprecated)]
    pub fn reset_state(&mut self) {
        // SAFETY: `self` is a valid mutable `ExCatch`.
        unsafe { ExCatch_ResetState(self) };
    }

    /// World position of the owning behavior, or `None` when this extension has no owner.
    #[allow(deprecated)]
    pub fn owner_position(&self) -> Option<cVec3> {
        if self.owner().is_none() {
            return None;
        }
        // SAFETY: `owner()` verified a live owning behavior and `GetOwnerPosition` returns its position pointer.
        unsafe { ExCatch_GetOwnerPosition(from_ref(self).cast_mut()).as_ref().copied() }
    }
}
