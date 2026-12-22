//! Achievement unlock queries, progress updates, and Steam API metadata.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ffi::CStr;

use nams_sdk_derive::with_unchecked;

use crate::bindings::UI::Achievement_ALL;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Achievement_IsSecretTrophy, Achievement_has, Achievement_increment, Achievement_set,
    GetSteamAchievementApiName,
};
use crate::gameext::threads::Scene;

/// Whether `achievement` is currently unlocked for the active user.
#[with_unchecked]
#[allow(deprecated)]
pub fn has_achievement(_scene: &Scene<'_>, achievement: Achievement_ALL) -> bool {
    // SAFETY: `Achievement_has` validates the user and achievement device pointers and acquires its internal lock.
    unsafe { Achievement_has(achievement) != 0 }
}

/// Unlocks `achievement` for the active user; returns false when locked out or unavailable.
#[with_unchecked]
#[allow(deprecated)]
pub fn unlock_achievement(_scene: &mut Scene<'_>, achievement: Achievement_ALL) -> bool {
    // SAFETY: `&mut Scene` serializes scene-thread writes and `Achievement_set` acquires its own lock.
    unsafe { Achievement_set(achievement) }.get()
}

/// Increments the earnable progress counter for `achievement` and unlocks it upon reaching its target.
#[with_unchecked]
#[allow(deprecated)]
pub fn increment_achievement_progress(_scene: &mut Scene<'_>, achievement: Achievement_ALL) {
    // SAFETY: `&mut Scene` serializes scene-thread writes and `Achievement_increment` acquires its own lock.
    unsafe { Achievement_increment(achievement) };
}

/// Whether `achievement` is classified as a hidden secret trophy.
#[allow(deprecated)]
pub fn is_secret_achievement(achievement: Achievement_ALL) -> bool {
    // SAFETY: `Achievement_IsSecretTrophy` is a pure range test on the numeric id.
    unsafe { Achievement_IsSecretTrophy(u32::from(achievement)) }.get()
}

/// Static Steam API achievement name for `achievement`, or `None` when out of range.
#[allow(deprecated)]
pub fn steam_achievement_api_name(achievement: Achievement_ALL) -> Option<&'static str> {
    // SAFETY: `GetSteamAchievementApiName` bounds-checks the index and returns null or a static NUL-terminated string.
    let ptr = unsafe { GetSteamAchievementApiName(u32::from(achievement)) };
    if ptr.is_null() {
        return None;
    }
    // SAFETY: non-null return points into a static read-only ASCII string table.
    unsafe { CStr::from_ptr(ptr.cast()) }.to_str().ok()
}
