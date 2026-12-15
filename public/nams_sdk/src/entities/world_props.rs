//! Interactive world props, doors, lifts, roller coaster, chests, access points, and background props.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::{
    Ba2014, BaAccess, BehaviorGuimmick,
};
use nierbindings::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::{
    BehaviorDoor, BehaviorTransporterBa,
};
use nierbindings::bindings::cModel::Behavior::BehaviorBa::{
    Ba0011, Ba0210, BaBreakable, BehaviorBa, BehaviorBeltConveyor, BehaviorScaffolding,
    BehaviorTowerElevator,
};
use nierbindings::bindings::cModel::Behavior::BehaviorBg::{
    BehaviorBg, BehaviorGate, BehaviorLadder, BehaviorMovableBlock, BehaviorStgBg,
    BehaviorTransporter,
};
use nierbindings::bindings::cModel::Behavior::{
    BehaviorC4Bomb, BehaviorCelestialSphere, BehaviorInstance, BehaviorLibraryAccessPoint,
    BehaviorScr, BehaviorTowerControl,
};
use nierbindings::bindings::hap::{BehaviorAutoDoor, BehaviorElevDoor};

/// Base interactive world prop (`BehaviorBa`).
pub type WorldProp = BehaviorBa;

/// Base scripted world gimmick (`BehaviorGuimmick`).
pub type WorldGimmick = BehaviorGuimmick;

/// Base level background/structural behavior (`BehaviorBg`).
pub type BackgroundProp = BehaviorBg;

/// Loaded map terrain chunk (`BehaviorScr`).
pub type TerrainChunk = BehaviorScr;

/// Access point terminals (`BaAccess`).
pub type AccessPoint = BaAccess;

/// Library access point terminals (`BehaviorLibraryAccessPoint`).
pub type LibraryAccessPoint = BehaviorLibraryAccessPoint;

/// Transporter access points (`BehaviorTransporterBa`).
pub type TransporterAccessPoint = BehaviorTransporterBa;

/// Treasure chests (`Ba2014`: small `eObj::ba2014`, large `eObj::ba2015`, locked 9S `eObj::ba2016`).
pub type Chest = Ba2014;

/// Manual or scripted doors (`BehaviorDoor`).
pub type Door = BehaviorDoor;

/// Proximity automatic doors (`BehaviorAutoDoor`).
pub type AutoDoor = BehaviorAutoDoor;

/// Elevator doors (`BehaviorElevDoor`).
pub type ElevatorDoor = BehaviorElevDoor;

/// Level gates (`BehaviorGate`).
pub type Gate = BehaviorGate;

/// Climbable ladders (`BehaviorLadder`).
pub type Ladder = BehaviorLadder;

/// Pushable and pullable blocks (`BehaviorMovableBlock`).
pub type MovableBlock = BehaviorMovableBlock;

/// Moving platforms and transporters (`BehaviorTransporter`).
pub type Transporter = BehaviorTransporter;

/// Amusement park roller coaster (`Ba0011`, `eObj::ba0011`).
pub type RollerCoaster = Ba0011;

/// Two-floor shaft lift (`Ba0210`, `eObj::ba0210`).
pub type Lift = Ba0210;

/// Tower ascent elevator (`BehaviorTowerElevator`).
pub type TowerElevator = BehaviorTowerElevator;

/// Tower entity controller (`BehaviorTowerControl`).
pub type TowerControl = BehaviorTowerControl;

/// Attached stage background prop (`BehaviorStgBg`).
pub type StageBackground = BehaviorStgBg;

/// Instanced stage prop group (`BehaviorInstance`).
pub type InstancedProp = BehaviorInstance;

/// Destructible props and crates (`BaBreakable`).
pub type BreakableProp = BaBreakable;

/// Breakable scaffolding structures (`BehaviorScaffolding`).
pub type Scaffolding = BehaviorScaffolding;

/// Moving conveyor belts (`BehaviorBeltConveyor`).
pub type BeltConveyor = BehaviorBeltConveyor;

/// Placeable C4 explosives (`BehaviorC4Bomb`).
pub type C4Bomb = BehaviorC4Bomb;

/// Sky dome following the camera (`BehaviorCelestialSphere`).
pub type SkyDome = BehaviorCelestialSphere;
