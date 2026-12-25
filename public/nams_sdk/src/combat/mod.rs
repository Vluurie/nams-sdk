//! Plain-English type aliases for combat projectiles, missiles, pod lasers, and enemy AI state.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::BAB::BehaviorBullet::BulletType as NativeBulletType;
use nierbindings::bindings::cModel::Behavior::Funnel::SubLaser;
use nierbindings::bindings::cModel::Behavior::StateMachine::StateMachineContextEnemy;
use nierbindings::bindings::lib::StaticArrays::FlightMissile as NativeFlightMissile;
pub use nierbindings::gameext::damagesys::*;

/// Projectile behavior variant driving bullet updates (`BulletType`).
pub type BulletType = NativeBulletType;

/// Flight-unit lock-on missile slot (`FlightMissile`).
pub type FlightMissile = NativeFlightMissile;

/// Pod auxiliary laser beam state (`SubLaser`).
pub type PodSubLaser = SubLaser;

/// Enemy state-machine AI animation and hover-fuel context (`StateMachineContextEnemy`).
pub type EnemyAiContext = StateMachineContextEnemy;
