//! Behavior extension components attached to live entities.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::BehaviorEx::Damage::ExDamage;
use nierbindings::bindings::cModel::BehaviorEx::{
    BehaviorExtension, ExAtkCombo, ExAttack, ExCatch, ExCollision, ExLockOn, ExSendCommand,
    ExWeaponInfo,
};

/// Base behavior extension component (`BehaviorExtension`) attached in `behavior.behav_ext_info`.
pub type Extension = BehaviorExtension;

/// Attack/hitbox extension (`ExAttack`).
pub type AttackExt = ExAttack;

/// Attack combo chain and moveset extension (`ExAtkCombo`).
pub type AttackComboExt = ExAtkCombo;

/// Weapon projectile and attack metadata extension (`ExWeaponInfo`).
pub type WeaponInfoExt = ExWeaponInfo;

/// Damage reception extension (`ExDamage`).
pub type DamageExt = ExDamage;

/// Collision shape extension (`ExCollision`).
pub type CollisionExt = ExCollision;

/// Lock-on target point extension (`ExLockOn`).
pub type LockOnExt = ExLockOn;

/// Grab/ride/mount attachment extension (`ExCatch`).
pub type CatchExt = ExCatch;

/// Script command receiver extension (`ExSendCommand`).
pub type CommandExt = ExSendCommand;
