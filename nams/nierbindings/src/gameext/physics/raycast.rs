//! A ray through the collision world.
//!
//! The simplest question put to the collision manager, described in `collision`: a line from one
//! point to another. The channel says which layer of surfaces the ray may hit, the same choice the
//! actors' sweeps make. A surface the ray starts behind does not stop it, and only the nearest hit
//! comes back, with its position and normal. The camera keeps itself out of walls with this ray, and
//! the ground under a point is the same ray cast straight down.

use std::ptr::from_ref;

use nams_sdk_derive::with_unchecked;

use crate::bindings::Fw::{CollisionChannel, Matrix4x4Ext, RaycastHit, RaytraceParam};
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    PerformRaceTrace, Raycast, cEsp_RaycastSegmentPos, cEsp_RaycastSegmentPosNormal,
    raycast_geometry,
};
use crate::gameext::threads::CanPlay;
use crate::zeroed_unchecked;

#[derive(Clone, Copy)]
pub enum RaycastLayer {
    /// Static world geometry only.
    Static = 1,
    /// Dynamic entities (enemies, props, NPCs).
    Dynamic = 2,
}

impl RaycastHit {
    /// True when this hit is meaningful — game checks `flags & 0x80 == 0`
    /// (bit 7 marks "ignore / back-face / too close").
    pub fn is_valid(&self) -> bool {
        let byte: u8 = self.surface_flags;
        byte & 0x80 == 0
    }

    /// Hit position
    pub fn position(&self) -> cVec3 {
        cVec3::new(self.pos.x, self.pos.y, self.pos.z)
    }

    /// Surface normal at the hit point.
    pub fn normal(&self) -> cVec3 {
        self.normal.into()
    }

    /// Distance along the ray from origin to the hit point.
    pub fn hit_distance(&self) -> f32 {
        self.hit_distance
    }

    /// Raw collision hit flag bitmask recorded on this hit.
    pub fn hit_flags(&self) -> u32 {
        self.pad_0x24
    }

    /// Raw surface flag byte recorded on this hit.
    pub fn surface_flags(&self) -> u8 {
        self.surface_flags
    }

    /// Lower 32-bit surface identifier recorded on this hit.
    pub fn surface_id_lo(&self) -> i32 {
        self.surface_id_lo
    }

    /// Surface identifier recorded on this hit.
    pub fn surface_id(&self) -> i32 {
        self.surface_id
    }

    /// Surface attribute byte recorded on this hit.
    pub fn surface_attribute(&self) -> u8 {
        self.surface_attribute
    }

    /// Surface attribute byte recorded on this hit.
    pub fn surface_attribute_byte(&self) -> u8 {
        self.surface_attribute
    }
}

/// Casts a ray from `from` to `to` against the requested collision layer.
/// Returns the hit only if the raycast reported `true` and the hit's flags
/// indicate it is usable (`is_valid`).
pub fn raycast(from: &mut cVec4, to: &mut cVec4, layer: RaycastLayer) -> Option<RaycastHit> {
    let mut hit: RaycastHit = unsafe { std::mem::zeroed() };
    let did_hit = unsafe { raycast_geometry(&mut hit, from, to, layer as i32) };
    if did_hit.get() && hit.is_valid() {
        Some(hit)
    } else {
        None
    }
}

/// Traces a segment from `start` to `end` against `collision_type`, returning the hit point on contact.
pub fn raycast_trace(mut start: cVec4, mut end: cVec4, collision_type: i32) -> Option<cVec4> {
    let mut out_hit = cVec4::zero();
    // SAFETY: all three vector pointers refer to valid stack locals for the call.
    let hit = unsafe {
        PerformRaceTrace(
            &mut out_hit,
            &mut start,
            &mut end,
            CollisionChannel::new_unchecked(collision_type),
        )
    };
    hit.get().then_some(out_hit)
}

/// The height of the static ground under `at`, searched from `above` metres over it down to
/// `below` metres under it.
pub fn ground_below(at: cVec3, above: f32, below: f32) -> Option<f32> {
    let mut from = cVec4::new(at.x, at.y + above, at.z, 1.0);
    let mut to = cVec4::new(at.x, at.y - below, at.z, 1.0);
    raycast(&mut from, &mut to, RaycastLayer::Static).map(|hit| hit.position().y)
}

/// Casts an effect collision ray from `start` to `end`, returning the hit position or `None` on miss or non-finite input.
#[allow(deprecated)]
pub fn raycast_effect_segment(mut start: cVec3, mut end: cVec3) -> Option<cVec3> {
    if !(start.is_finite() && end.is_finite()) {
        return None;
    }
    let mut hit_pos = cVec4::zero();
    // SAFETY: `start`, `end`, and `hit_pos` are valid local vectors for the raycast call.
    let hit = unsafe { cEsp_RaycastSegmentPos(&mut hit_pos, &mut start, &mut end) }.get();
    hit.then(|| hit_pos.into())
}

/// Casts an effect collision ray from `start` to `end`, returning `(hit_position, hit_normal)` or `None` on miss or non-finite input.
#[allow(deprecated)]
pub fn raycast_effect_segment_with_normal(
    mut start: cVec3,
    mut end: cVec3,
) -> Option<(cVec3, cVec3)> {
    if !(start.is_finite() && end.is_finite()) {
        return None;
    }
    let mut hit_pos = cVec4::zero();
    let mut hit_normal = cVec4::zero();
    // SAFETY: all four vectors are valid locals for the raycast call.
    let hit = unsafe {
        cEsp_RaycastSegmentPosNormal(&mut hit_pos, &mut hit_normal, &mut start, &mut end)
    }
    .get();
    hit.then(|| (hit_pos.into(), hit_normal.into()))
}

/// Casts a collision ray from `start` to `end` configured by `param`, returning the hit transform matrix on contact.
#[with_unchecked]
#[allow(deprecated)]
pub fn raycast_param(
    _token: &impl CanPlay,
    mut start: cVec3,
    mut end: cVec3,
    param: &RaytraceParam,
) -> Option<Matrix4x4Ext> {
    if !(start.is_finite() && end.is_finite()) {
        return None;
    }
    // SAFETY: `Matrix4x4Ext` is plain numeric data initialized by `Raycast` before reading.
    let mut hit: Matrix4x4Ext = unsafe { zeroed_unchecked() };
    // SAFETY: `hit`, `start`, `end`, and `param` are valid for the call and caller upholds the thread invariant.
    let ok = unsafe { Raycast(&mut hit, &mut start, &mut end, from_ref(param).cast_mut()) }.get();
    ok.then_some(hit)
}
