//! Plain-English type aliases for live NieR:Automata entities.
//!
//! Each `pub type` below is a zero-cost alias to the underlying `nierbindings` class, so every
//! `nierbindings::gameext` method works directly on it without conversion.

#![forbid(unsafe_code)]

pub mod characters;
pub mod enemies;
pub mod extensions;
pub mod hacking;
pub mod items;
pub mod wildlife;
pub mod world_props;

pub use crate::camera::Camera;
pub use characters::{
    Actor, Bullet, Character, EmilShop, EntityRecord, FaceAccessory, FlightUnit, Model, Npc,
    Player, PlayerPart, Pod, PodLaser, SceneObject, Weapon,
};
pub use enemies::{
    Auguste, Beauvoir, Emil, Enemy, EnemyFlightUnit, EnemyPart, Engels, Eve, GoliathBiped,
    GoliathFlyer, GoliathTank, Grun, GrunCore, KoshiRoshi, Marx, MediumBiped, MediumQuadruped,
    MultiLegMediumModel, RedGirl, ReverseJointedGoliath, SmallBiped, SmallFlyer, SmallSphere,
    SphereBoss, Stubby, YorhaEnemy,
};
pub use extensions::{
    AttackComboExt, AttackExt, CatchExt, CollisionExt, CommandExt, DamageExt, Extension, LockOnExt,
    WeaponInfoExt,
};
pub use hacking::{
    CreditsEnemy, HackableAnimTarget, HackableTarget, HackingBomb, HackingEnemy, HackingGround,
    HackingStage, SubTowerShield,
};
pub use items::{AnimalBait, DropPickup, DroppedItem, ItemActor, WorldItem};
pub use nierbindings::bindings::app::Enums::eObj;
pub use nierbindings::bindings::cModel::Behavior::BehaviorBa::BehaviorBa;
pub use nierbindings::bindings::cModel::Behavior::Entity;
pub use nierbindings::bindings::cModel::Entity::{EntityHandle, SpawnData};
pub use nierbindings::gameext::entity::*;
pub use nierbindings::gameext::extension::ExtensionClass;
pub use nierbindings::gameext::{
    ControlledBehaviorMut, ControlledBehaviorRef, SpawnBuilder, get_all_behaviors_mut,
    get_all_entities, get_player,
};
pub use wildlife::{Animal, Bird, Boar, Fish, FishingArea, Moose};
pub use world_props::{
    AccessPoint, AutoDoor, BackgroundProp, BeltConveyor, BreakableProp, C4Bomb, Chest, Door,
    ElevatorDoor, Gate, InstancedProp, Ladder, LibraryAccessPoint, Lift, MovableBlock,
    RollerCoaster, Scaffolding, SkyDome, StageBackground, TerrainChunk, TowerControl,
    TowerElevator, Transporter, TransporterAccessPoint, WorldGimmick, WorldProp,
};
