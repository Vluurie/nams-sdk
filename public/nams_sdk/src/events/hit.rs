use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::Entity::EntityHandle;

/// A hit an object took: one entry of the hits its damage extension collected during a frame,
/// before the object decided what the hit does to it. Delivered on the main thread at the start
/// of the next frame, before that frame's updates.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct HitEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// The object that was hit.
    pub target: EntityHandle,
    /// The object the hit came from; a bullet when one was fired. Zero when unknown.
    pub cause: EntityHandle,
    /// The target's object id (`eObj`).
    pub target_obj: u32,
    /// The cause's object id, `0` when unknown.
    pub cause_obj: u32,
    pub attack_source_type: i32,
    /// A `DmgWkDamageType` value.
    pub damage_type: u32,
    pub damage_flags: u32,
    pub base_damage: i32,
    pub damage_multiplier: f32,
    pub hit_attr_flags: u32,
    /// World position of the hit.
    pub position: [f32; 4],
    /// Direction of the hit.
    pub direction: [f32; 4],
    /// See the `HitEvent::*` constants.
    pub flags: u32,
    /// Index of this hit in the target's hits of the frame.
    pub hit_index: u32,
}

impl HitEvent {
    pub const TARGET_IS_PLAYER: u32 = 1;
    pub const CAUSE_IS_PLAYER: u32 = 2;

    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        target: EntityHandle,
        cause: EntityHandle,
        target_obj: u32,
        cause_obj: u32,
        attack_source_type: i32,
        damage_type: u32,
        damage_flags: u32,
        base_damage: i32,
        damage_multiplier: f32,
        hit_attr_flags: u32,
        position: [f32; 4],
        direction: [f32; 4],
        flags: u32,
        hit_index: u32,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            target,
            cause,
            target_obj,
            cause_obj,
            attack_source_type,
            damage_type,
            damage_flags,
            base_damage,
            damage_multiplier,
            hit_attr_flags,
            position,
            direction,
            flags,
            hit_index,
        }
    }
}
