//! Plain-English type aliases for collision and raycast structures.

#![forbid(unsafe_code)]

use nierbindings::bindings::Fw::RaycastHit as NativeRaycastHit;
use nierbindings::bindings::Managers::Parsing::Xml::PrimAtData::PrimAtType as NativePrimAtType;
use nierbindings::bindings::cModel::Entity::CollisionHitResult;
use nierbindings::bindings::cModel::{HitPrimType as NativeHitPrimType, cHitPrim};
pub use nierbindings::gameext::physics::*;

/// Collision raycast hit point, surface normal, and surface attribute record (`RaycastHit`).
pub type RaycastHit = NativeRaycastHit;

/// Swept and raycast surface collision result (`CollisionHitResult`).
pub type CollisionHit = CollisionHitResult;

/// Dynamic collision hit volume primitive (`cHitPrim`).
pub type HitPrim = cHitPrim;

/// Geometric shape discriminator for `HitPrim` (`HitPrimType`).
pub type HitPrimType = NativeHitPrimType;

/// Geometric shape discriminator for attack and effect area volumes (`PrimAtType`).
pub type PrimAtType = NativePrimAtType;
