//! Playable character armor and accessory part visibility controls.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    PlParts_HideArmorHeadAndSyncOwner, PlParts_ShowArmorHeadAndSyncOwner,
    PlParts_UpdateVisibilityFromOwner,
};
use crate::bindings::lib::StaticArrays::PlParts;

impl PlParts {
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
}
