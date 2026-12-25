//! Plain-English type aliases for world managers and environment records.

#![forbid(unsafe_code)]

use nierbindings::bindings::App::Death::CorpseRewardData;
use nierbindings::bindings::Hw::Graphics::AnimalRespawnManager;
use nierbindings::bindings::Hw::Texture::RoomLightWork;
use nierbindings::bindings::Hw::{
    ItemManager as NativeItemManager, LoopElevatorManager,
    PlayerItemManager as NativePlayerItemManager,
};
use nierbindings::bindings::cModel::Behavior::BAB::Player::BodyManager as NativeBodyManager;
use nierbindings::bindings::cModel::Behavior::BAB::PlayerFootPrint;
use nierbindings::bindings::cModel::{LadderManagerImplement, PlayerFootPrintManagerImplement};
use nierbindings::bindings::hap::YorhaManagerImplement;
pub use nierbindings::gameext::world::*;

/// Two-floor loop elevator manager (`LoopElevatorManager`).
pub type LoopElevator = LoopElevatorManager;

/// Player footprint record (`PlayerFootPrint`).
pub type FootPrint = PlayerFootPrint;

/// Player footprint manager (`PlayerFootPrintManagerImplement`).
pub type FootPrintManager = PlayerFootPrintManagerImplement;

/// Climbable ladder registry (`LadderManagerImplement`).
pub type LadderManager = LadderManagerImplement;

/// Wildlife respawn manager (`AnimalRespawnManager`).
pub type AnimalRespawn = AnimalRespawnManager;

/// Android body recovery manager (`BodyManager`).
pub type BodyManager = NativeBodyManager;

/// YoRHa unit squad manager (`YorhaManagerImplement`).
pub type YorhaManager = YorhaManagerImplement;

/// Room light source entry (`RoomLightWork`).
pub type RoomLight = RoomLightWork;

/// Android corpse recovery reward payload (`CorpseRewardData`).
pub type CorpseReward = CorpseRewardData;

/// Global item definition table manager (`ItemManager`).
pub type ItemManager = NativeItemManager;

/// Active save player item and money manager (`PlayerItemManager`).
pub type PlayerItemManager = NativePlayerItemManager;
