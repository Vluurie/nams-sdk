//! Placed world pickups, bait, and dropped item entities.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::BehaviorItem::{
    BehaviorDrop, BehaviorDropItem, BehaviorItem, BehaviorSetItem, BehaviorSetItemFeed,
};

/// Base class of world pickups and dropped items (`BehaviorItem`).
pub type ItemActor = BehaviorItem;

/// Placed world item pickups and corpses (`BehaviorSetItem`).
pub type WorldItem = BehaviorSetItem;

/// Animal bait / feed placed on the ground (`BehaviorSetItemFeed`).
pub type AnimalBait = BehaviorSetItemFeed;

/// Base class of timed world drops (`BehaviorDrop`).
pub type DropPickup = BehaviorDrop;

/// Enemy or crate item drop (`BehaviorDropItem`).
pub type DroppedItem = BehaviorDropItem;
