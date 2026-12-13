//! Effect lights.
//!
//! A particle that gives off light puts a light entry into its esp manager, one entry per light
//! source. The manager keeps those entries in an array. Once per frame the engine loop takes every
//! active entry of the managers in use and hands it to the light manager, each by its light type.
//! The light manager parks it in a free slot of its lights with a single frame to live. A light that
//! should stay has to be registered again next frame, and that is what the Ruby light on an entity
//! does, placed on the entity or on one of its bones.

use std::mem::zeroed;

use crate::bindings::Effect::EspEntry;
use crate::bindings::Math::cVec4;
use crate::bindings::funcgen::Funcs::EspLight_RegisterType0;

impl EspEntry {
    /// A point light with the values the light esp class starts from when its
    /// est carries no `FWK `/`FVWK` slots.
    pub fn point_light(position: cVec4, inner: f32, outer: f32, rgb: [f32; 3]) -> Self {
        let mut entry: Self = unsafe { zeroed() };
        entry.position = position;
        entry.distInner = inner;
        entry.distOuter = outer;
        entry.distFalloff = 1.0;
        entry.vleColorRate = cVec4::new(1.0, 1.0, 1.0, 1.0);
        entry.colorRGB = rgb;
        entry.lightType = 0x1f;
        entry.applyScale = [1.0; 6];
        entry
    }

    /// Registers the light for the current frame.
    pub fn register(&mut self) {
        unsafe { EspLight_RegisterType0(self) }
    }
}
