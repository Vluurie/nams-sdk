use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::Entity::EntityHandle;

/// Health an object lost or kept after a damage request went through its own damage function.
/// Delivered on the main thread at the start of the next frame, before that frame's updates.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct DamageEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    pub target: EntityHandle,
    /// Zero when the damage had no attacker, e.g. a fall.
    pub cause: EntityHandle,
    pub target_obj: u32,
    pub cause_obj: u32,
    /// The damage asked for, before the target's own rules.
    pub requested: i32,
    /// `health_before - health_after`; `0` when the target shrugged it off.
    pub applied: i32,
    pub health_before: i32,
    pub health_after: i32,
    pub damage_scale: f32,
    /// See the `DamageEvent::*` constants.
    pub flags: u32,
}

impl DamageEvent {
    pub const TARGET_IS_PLAYER: u32 = 1;
    pub const CAUSE_IS_PLAYER: u32 = 2;
    /// Health went from above zero to zero with this damage.
    pub const KILLING_BLOW: u32 = 4;

    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        target: EntityHandle,
        cause: EntityHandle,
        target_obj: u32,
        cause_obj: u32,
        requested: i32,
        applied: i32,
        health_before: i32,
        health_after: i32,
        damage_scale: f32,
        flags: u32,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            target,
            cause,
            target_obj,
            cause_obj,
            requested,
            applied,
            health_before,
            health_after,
            damage_scale,
            flags,
        }
    }
}
