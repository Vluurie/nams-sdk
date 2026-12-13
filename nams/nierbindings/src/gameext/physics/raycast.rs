//! A ray through the collision world.
//!
//! The simplest question put to the collision manager, described in `collision`: a line from one
//! point to another. The channel says which layer of surfaces the ray may hit, the same choice the
//! actors' sweeps make. A surface the ray starts behind does not stop it, and only the nearest hit
//! comes back, with its position and normal. The camera keeps itself out of walls with this ray, and
//! the ground under a point is the same ray cast straight down.

use crate::bindings::Fw::RaycastHit;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::funcgen::Funcs::raycast_geometry;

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
        let byte: u8 = self.flags_0x38;
        byte & 0x80 == 0
    }

    /// Hit position
    pub fn position(&self) -> cVec3 {
        cVec3::new(self.pos.x, self.pos.y, self.pos.z)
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

/// The height of the static ground under `at`, searched from `above` metres over it down to
/// `below` metres under it.
pub fn ground_below(at: cVec3, above: f32, below: f32) -> Option<f32> {
    let mut from = cVec4::new(at.x, at.y + above, at.z, 1.0);
    let mut to = cVec4::new(at.x, at.y - below, at.z, 1.0);
    raycast(&mut from, &mut to, RaycastLayer::Static).map(|hit| hit.position().y)
}
