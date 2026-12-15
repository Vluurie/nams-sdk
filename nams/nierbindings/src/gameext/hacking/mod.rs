//! Hacking.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

pub mod behavior_hacking;
pub mod hacking_enemy;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::HackingManager_GetExitActiveFlag;
use crate::gameext::threads::Scene;

/// Whether the hacking manager's exit transition flag is currently active.
#[allow(deprecated)]
pub fn is_hacking_exit_active(_scene: &Scene<'_>) -> bool {
    // SAFETY: `&Scene` excludes concurrent scene updates and the callee only reads a global flag.
    unsafe { HackingManager_GetExitActiveFlag() }.get()
}
