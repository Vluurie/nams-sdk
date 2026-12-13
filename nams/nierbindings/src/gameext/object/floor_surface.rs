//! The floor under an actor.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::cModel::Behavior::BAB::BehaviorAppBase;

/// Surface type of a floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FloorSurface {
    /// Water: a water mesh, or any floor while the actor stands inside a water volume.
    Water,
    /// Sand, the ground of the desert.
    Sand,
    /// A liquid whose step effect is not water's: liquid meshes in the desert, or any floor inside a volume of that liquid.
    Liquid,
    /// A surface type whose material is not proven; holds the raw type, 0 to 255.
    Other(u8),
}

impl FloorSurface {
    /// The surface for a raw surface type, the top byte of a floor attribute.
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            11 | 19 | 20 | 21 => Self::Water,
            12 => Self::Sand,
            15 => Self::Liquid,
            other => Self::Other(other),
        }
    }
}

/// Slope marking of a floor mesh, read by playable characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FloorSlope {
    /// No slope marking.
    Unmarked,
    /// A playable character counts as on a slope where the floor tilts more than 10 degrees, on water partly from 3.
    From10Degrees,
    /// A playable character counts as on a slope where the floor tilts more than 3 degrees.
    From3Degrees,
}

impl BehaviorAppBase {
    /// Raw collision attribute of the floor under this actor as left by its last update, 0 for no floor; kept only for playable characters, enemies and animals.
    pub fn floor_attribute(&self) -> u32 {
        self.floor_collision_attribute
    }

    /// Surface type of the floor under this actor; `None` when its last ground check found no floor outside water, and always for actors other than playable characters, enemies and animals.
    pub fn floor_surface(&self) -> Option<FloorSurface> {
        let attribute = self.floor_collision_attribute;
        (attribute != 0).then(|| FloorSurface::from_raw((attribute >> 24) as u8))
    }

    /// Collision layer bits of the floor mesh under this actor, the bits ray and sweep queries pick meshes by; 0 for no floor.
    pub fn floor_layers(&self) -> u8 {
        (self.floor_collision_attribute & 0xff) as u8
    }

    /// Slope marking of the floor mesh under this actor.
    pub fn floor_slope(&self) -> FloorSlope {
        let attribute = self.floor_collision_attribute;
        if attribute & 0x8000 != 0 {
            FloorSlope::From3Degrees
        } else if attribute & 0x100 != 0 {
            FloorSlope::From10Degrees
        } else {
            FloorSlope::Unmarked
        }
    }
}
