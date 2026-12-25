//! Plain-English type aliases for hacking minigame state and managers.

#![forbid(unsafe_code)]

use nierbindings::bindings::EnemyHacking::HackingEnemyManagerImplement;
use nierbindings::bindings::hap::HackingState as NativeHackingState;
pub use nierbindings::gameext::hacking::*;

/// Hacking minigame enemy manager (`HackingEnemyManagerImplement`).
pub type HackingEnemyManager = HackingEnemyManagerImplement;

/// Active hacking minigame session state (`HackingState`).
pub type HackingState = NativeHackingState;
