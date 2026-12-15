//! Hacking targets, minigame actors, and Ending E credits entity type aliases.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::BAB::EndRollEnemy;
use nierbindings::bindings::cModel::Behavior::BAB::Hacking::{
    HackingBomb as NativeHackingBomb, HackingEnemy as NativeHackingEnemy,
};
use nierbindings::bindings::cModel::Behavior::BehaviorHacking::BehaviorHackingAnim::BehaviorHackingAnim;
use nierbindings::bindings::cModel::Behavior::BehaviorHacking::{BehaviorHacking, Bg6001};
use nierbindings::bindings::cModel::Behavior::{BehaviorHackingGround, BehaviorHackingStage};

/// Non-enemy world targets 9S can hack (`BehaviorHacking`).
pub type HackableTarget = BehaviorHacking;

/// Animated hackable doors and chests (`BehaviorHackingAnim`, `Ba2018`).
pub type HackableAnimTarget = BehaviorHackingAnim;

/// Hackable sub-tower barrier (`Bg6001`).
pub type SubTowerShield = Bg6001;

/// Hostile enemy inside 9S hacking minigames (`HackingEnemy`).
pub type HackingEnemy = NativeHackingEnemy;

/// Explosive bomb inside 9S hacking minigames (`HackingBomb`).
pub type HackingBomb = NativeHackingBomb;

/// Hacking minigame stage controller (`BehaviorHackingStage`).
pub type HackingStage = BehaviorHackingStage;

/// Hacking minigame floor/arena surface (`BehaviorHackingGround`).
pub type HackingGround = BehaviorHackingGround;

/// Ending E credits shooting target (`EndRollEnemy`).
pub type CreditsEnemy = EndRollEnemy;
