//! Core object bases, playable characters, companions, and NPCs.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::BAB::BehaviorBullet::BehaviorBullet;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Behavior::BAB::{BehaviorAppBase, BehaviorFlightUnit, NPC};
use nierbindings::bindings::cModel::Behavior::Funnel::BehaviorPodLaser;
use nierbindings::bindings::cModel::Behavior::{
    Behavior, BehaviorFunnel, BehaviorWeapon, Entity, Pl1010, PlFaceMask, cObj,
};
use nierbindings::bindings::cModel::cModel;
use nierbindings::bindings::lib::StaticArrays::PlParts;

/// Base renderable model (`cModel`): transform, skeleton, and mesh visibility.
pub type Model = cModel;

/// Base scene object (`cObj`): carries `objID` (`eObj`) and sound emission.
pub type SceneObject = cObj;

/// Base class of every live world object (`Behavior`): transform, model, animation, extensions, and handle.
pub type Actor = Behavior;

/// Base class of living characters and combat actors (`BehaviorAppBase`): HP, level, and state.
pub type Character = BehaviorAppBase;

/// Scene entity table entry (`Entity`) returned by `get_all_entities()` and `EntityHandle::get_entity()`.
pub type EntityRecord = Entity;

/// Playable androids and AI buddies (`Pl0000`): 2B (`eObj::pl0000`), A2 (`eObj::pl0100`), and 9S (`eObj::pl0200`).
pub type Player = Pl0000;

/// Player-attached face mask or accessory (`PlFaceMask`).
pub type FaceAccessory = PlFaceMask;

/// Player-attached armor or accessory part (`PlParts`).
pub type PlayerPart = PlParts;

/// Companion Pods (`BehaviorFunnel`): Pod 042 (`eObj::wp3000`), Pod 153 (`eObj::wp3001`), and Pod C (`eObj::wp3002`).
pub type Pod = BehaviorFunnel;

/// Pod laser beam attack entity (`BehaviorPodLaser`).
pub type PodLaser = BehaviorPodLaser;

/// Ho229 Flight Unit (`BehaviorFlightUnit`, `eObj::pl0010`).
pub type FlightUnit = BehaviorFlightUnit;

/// Equipped or spawned weapons (`BehaviorWeapon`, `eObj::wp0000` range).
pub type Weapon = BehaviorWeapon;

/// Projectiles, energy orbs, and beams (`BehaviorBullet`).
pub type Bullet = BehaviorBullet;

/// Non-combat story and camp NPCs (`NPC`): Pascal, Commander, Anemone, Devola, Popola, Operators, and Jackass.
pub type Npc = NPC;

/// Emil's roaming shop vehicle (`Pl1010`, `eObj::pl1010`).
pub type EmilShop = Pl1010;
