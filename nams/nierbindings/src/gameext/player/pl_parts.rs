//! Playable character armor and accessory part visibility controls.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ptr::from_mut;

use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    PlFaceMask_CopyBonesFromPlayer, PlParts_HideArmorHeadAndSyncOwner,
    PlParts_ShowArmorHeadAndSyncOwner, PlParts_UpdateVisibilityFromOwner,
};
use crate::bindings::lib::StaticArrays::PlParts;

impl PlParts {
    /// Handle of the character owning this equipment or hair part.
    pub fn owner_handle(&self) -> EntityHandle {
        self.owner_handle
    }

    /// Whether this part is currently attached to its owner.
    pub fn is_attached(&self) -> bool {
        self.is_attached.get()
    }

    /// Whether this part is currently using its swapped-head configuration.
    pub fn is_head_swapped(&self) -> bool {
        self.is_head_swapped.get()
    }

    /// Hides the armor head mesh and updates the owner character's armor visibility flag.
    #[allow(deprecated)]
    pub fn hide_armor_head(&mut self) {
        // SAFETY: `self` is a live `PlParts`; the callee validates mesh pointers and resolves the owner handle safely.
        unsafe { PlParts_HideArmorHeadAndSyncOwner(self) };
    }

    /// Shows the armor head mesh and updates the owner character's armor visibility flag.
    #[allow(deprecated)]
    pub fn show_armor_head(&mut self) {
        // SAFETY: `self` is a live `PlParts`; the callee validates mesh pointers and resolves the owner handle safely.
        unsafe { PlParts_ShowArmorHeadAndSyncOwner(self) };
    }

    /// Hides this part, fades out its active particle socket, and clears the owner's visibility flag when resolved.
    #[allow(deprecated)]
    pub fn hide_and_sync_owner(&mut self) {
        // SAFETY: `self` is a live `PlParts`; the callee checks for a null owner before syncing visibility.
        unsafe { PlParts_UpdateVisibilityFromOwner(self) };
    }

    /// Copies matching bones and root position from the owner entity referenced by `owner_handle`.
    #[allow(deprecated)]
    pub fn copy_bones_from_owner(&mut self) {
        // SAFETY: `PlParts` shares the `(Behavior, owner_handle)` layout prefix with `PlFaceMask`.
        unsafe { PlFaceMask_CopyBonesFromPlayer(from_mut(self).cast()) };
    }
}
