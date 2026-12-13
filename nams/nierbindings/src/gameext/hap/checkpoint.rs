//! HAP checkpoint state capture and restore.
#![deny(unsafe_op_in_unsafe_fn)]

use std::mem::size_of;

use crate::bindings::funcgen::Funcs::{
    BuildSaveStateSnapshot, SetHapSaveStatePoint, hap_System_ClearGameState, hap_System_reset_haps,
};
use crate::bindings::lib::tr::DocumentNode::StreamBuffer;
use crate::game_globals;
use crate::gameext::threads::{CanReadHap, Scene};

use super::system::HapSystem;

const SNAPSHOT_CAPACITY: usize = size_of::<StreamBuffer>();

/// Captures the full live HAP state document (scene states, variables, flags, saved action blocks).
#[allow(deprecated)]
pub fn capture_hap_state(_hap: &impl CanReadHap) -> Option<String> {
    let mut buffer = vec![0u8; SNAPSHOT_CAPACITY];
    // SAFETY: `buffer` has `0x30000` writable bytes and `CanReadHap` guarantees scene-thread access.
    let ok = unsafe { BuildSaveStateSnapshot(buffer.as_mut_ptr().cast(), 0, 0) };
    if !ok {
        return None;
    }
    let len = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    Some(String::from_utf8_lossy(&buffer[..len]).into_owned())
}

/// Restores a HAP state document produced by `capture_hap_state` and refreshes group conditions.
#[allow(deprecated)]
pub fn restore_hap_state(scene: &mut Scene<'_>, text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() >= SNAPSHOT_CAPACITY || bytes.contains(&0) {
        return false;
    }
    let mut buffer = vec![0u8; SNAPSHOT_CAPACITY];
    buffer[..bytes.len()].copy_from_slice(bytes);
    // SAFETY: `buffer` has `size_of::<StreamBuffer>()` bytes with alignment 1, NUL-terminated,
    // and `&mut Scene` guarantees exclusive scene-thread access.
    unsafe {
        SetHapSaveStatePoint(buffer.as_mut_ptr().cast::<StreamBuffer>());
    }
    reapply_group_conditions(scene);
    true
}

/// Clears saved HAP state, active scene states, scenario flags, variant values, and loaded quests, then resets active lists and group conditions.
#[allow(deprecated)]
pub fn reset_hap_state(scene: &mut Scene<'_>) {
    let system = game_globals().g_HAP_SYSTEM.as_ptr();
    // SAFETY: `&mut Scene` guarantees exclusive scene-thread access and the HAP system global is live.
    unsafe {
        hap_System_ClearGameState(system);
        hap_System_reset_haps(system);
    }
    reapply_group_conditions(scene);
}

fn reapply_group_conditions(scene: &mut Scene<'_>) {
    let groups: Vec<_> = HapSystem::get(&*scene)
        .groups()
        .map(|group| group.handle())
        .collect();
    for handle in groups {
        if let Some(mut group) = handle.get_mut(scene) {
            group.apply_token_conditions();
        }
    }
}
