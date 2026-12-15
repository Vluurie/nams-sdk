//! Wildlife, fish, and fishing zone entity type aliases.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::BAB::BaAnimal::{BaAnimal, Baa000, Baa010, Baa020};
use nierbindings::bindings::cModel::Behavior::{BehaviorFish, BehaviorFishingArea};

/// Wildlife base class (`BaAnimal`): rideable `Boar`, rideable `Moose`, and non-rideable `Bird`.
pub type Animal = BaAnimal;

/// Rideable Boar (`Baa000`, `eObj::ema000`/`ema001`).
pub type Boar = Baa000;

/// Rideable Moose (`Baa010`, `eObj::ema010`/`ema011`).
pub type Moose = Baa010;

/// Non-rideable Bird (`Baa020`, `eObj::ema020`).
pub type Bird = Baa020;

/// Catchable fish actor (`BehaviorFish`).
pub type Fish = BehaviorFish;

/// Fishing spot trigger zone (`BehaviorFishingArea`).
pub type FishingArea = BehaviorFishingArea;
