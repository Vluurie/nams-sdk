use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::gameext::object::floor_surface::FloorSurface;

/// Which foot a footstep was made with.
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum FootstepFoot {
    /// The left foot.
    Left,
    /// The right foot.
    Right,
    /// Both feet, as in a landing.
    Both,
}

impl FootstepFoot {
    #[doc(hidden)]
    pub fn from_raw(raw: u32) -> Self {
        match raw {
            0 => Self::Left,
            1 => Self::Right,
            _ => Self::Both,
        }
    }
}

/// What kind of footstep it was.
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum FootstepKind {
    /// A step of a walk.
    Walk,
    /// A step of a run.
    Run,
    /// A landing after a jump or a fall.
    Land,
}

impl FootstepKind {
    #[doc(hidden)]
    pub fn from_raw(raw: u32) -> Self {
        match raw {
            0 => Self::Walk,
            1 => Self::Run,
            _ => Self::Land,
        }
    }
}

/// A step a playable character's motion made on the ground: one entry per step key its clip
/// crossed, plus one per landing. Collected while the characters update and delivered at the
/// start of the next frame, before that frame's updates. The floor it reports is the one the
/// character stood on before the update that made the step.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct FootstepEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// The character that stepped.
    pub actor: EntityHandle,
    /// The character's object id (`eObj`).
    pub actor_obj: u32,
    /// A [`FootstepFoot`] value; read it with [`Self::foot`].
    pub foot: u32,
    /// A [`FootstepKind`] value; read it with [`Self::kind`].
    pub kind: u32,
    /// Collision attribute of the floor: its surface type in the top byte, `0` without a floor.
    pub floor_attribute: u32,
    /// World position of the foot, or of the character for a landing. Only set with
    /// [`Self::HAS_FOOT_POSITION`].
    pub foot_position: [f32; 3],
    /// World position of the character.
    pub actor_position: [f32; 3],
    /// See the `FootstepEvent::*` constants.
    pub flags: u32,
}

impl FootstepEvent {
    /// The character is the one the player controls.
    pub const ACTOR_IS_CONTROLLED: u32 = 1;
    /// [`Self::foot_position`] is set.
    pub const HAS_FOOT_POSITION: u32 = 2;

    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        actor: EntityHandle,
        actor_obj: u32,
        foot: FootstepFoot,
        kind: FootstepKind,
        floor_attribute: u32,
        foot_position: Option<[f32; 3]>,
        actor_position: [f32; 3],
        actor_is_controlled: bool,
    ) -> Self {
        let mut flags = 0;
        if actor_is_controlled {
            flags |= Self::ACTOR_IS_CONTROLLED;
        }
        let foot_position = match foot_position {
            Some(position) => {
                flags |= Self::HAS_FOOT_POSITION;
                position
            }
            None => [0.0; 3],
        };
        Self {
            size: size_of::<Self>() as u32,
            actor,
            actor_obj,
            foot: foot as u32,
            kind: kind as u32,
            floor_attribute,
            foot_position,
            actor_position,
            flags,
        }
    }

    /// Which foot made the step.
    pub fn foot(&self) -> FootstepFoot {
        FootstepFoot::from_raw(self.foot)
    }

    /// What kind of step it was.
    pub fn kind(&self) -> FootstepKind {
        FootstepKind::from_raw(self.kind)
    }

    /// Surface of the floor the character stood on, `None` without a floor.
    pub fn surface(&self) -> Option<FloorSurface> {
        (self.floor_attribute != 0)
            .then(|| FloorSurface::from_raw((self.floor_attribute >> 24) as u8))
    }

    /// World position of the foot, or of the character for a landing; `None` when the foot's
    /// bone was not found.
    pub fn foot_position(&self) -> Option<[f32; 3]> {
        (self.flags & Self::HAS_FOOT_POSITION != 0).then_some(self.foot_position)
    }
}
