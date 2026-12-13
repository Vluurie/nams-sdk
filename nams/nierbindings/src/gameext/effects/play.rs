use std::mem::zeroed;
use std::ptr::NonNull;

use crate::bindings::Effect::{EspPartFlags0, ParticleSocket};
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::cModel::Behavior::{Entity, ParticleTargetInfo};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::ParticleSocket_SetColor;
use crate::bindings::funcgen::Funcs::{
    ParticleSocket_FadeOut, ParticleSocket_dtor, ParticleTargetInfo_EmitToTargets,
};
use crate::gameext::custom_behavior::zero_is_none;

use super::Playable;

/// The slot filter that lets every record start. Any other value starts only the records whose
/// parent number matches it.
const EVERY_RECORD: u8 = 0xff;
/// Fades only the records that take part in a fade; the engine's default.
const FADING_RECORDS: i32 = 0;

/// Where an effect plays.
pub enum Place<'a> {
    /// On `entity`. Records that follow the entity or a bone follow it; `offset` moves every
    /// record by that many metres in the space it follows.
    On {
        entity: &'a mut Entity,
        offset: cVec3,
    },
    /// Without an entity, at `pos` in the world. Only world records start: the others need an
    /// entity.
    World { pos: cVec3 },
}

/// The socket of a playback and what it remembers about it, boxed together so the socket keeps
/// its address.
struct Slot {
    socket: ParticleSocket,
    /// Whether the effects running now were told to fade.
    fading: bool,
}

/// The effects of one or more plays, held by a socket of their own. Dropping it ends them: the esp
/// manager kills them on its next tick.
///
/// It is one pointer, so all zeroes is `None` for an `Option<Playback>`: a behavior may hold one
/// in memory the engine hands out zeroed.
pub struct Playback {
    /// Leaked from a box: the controller keeps the socket's address and the engine writes through
    /// it.
    slot: NonNull<Slot>,
}

const _: () = assert!(zero_is_none::<Playback>());

impl Playback {
    /// A playback with nothing running yet. The engine gives it a controller on its first play.
    pub fn new() -> Self {
        let slot = Box::new(Slot {
            // SAFETY: a zeroed socket is the state the engine sets a socket up from.
            socket: unsafe { zeroed() },
            fading: false,
        });
        Self {
            slot: NonNull::from(Box::leak(slot)),
        }
    }

    fn socket(&self) -> *mut ParticleSocket {
        // SAFETY: the slot lives until `self` drops.
        unsafe { &raw mut (*self.slot.as_ptr()).socket }
    }

    fn socket_mut(&mut self) -> &mut ParticleSocket {
        // SAFETY: the slot lives until `self` drops, and `&mut self` makes this the only
        // reference to it on this side.
        unsafe { &mut *self.socket() }
    }

    fn set_fading(&mut self, fading: bool) {
        // SAFETY: as in `socket`; only `self` reads the flag.
        unsafe { (*self.slot.as_ptr()).fading = fading };
    }

    fn fading(&self) -> bool {
        // SAFETY: as in `set_fading`.
        unsafe { (*self.slot.as_ptr()).fading }
    }

    /// Plays `effect` at `place`, `scale` times its size. False when the effect cannot be played
    /// yet, when the engine started nothing, or when `scale` is not a positive number.
    ///
    /// Only from an update lane or a safe point: emitting reads the bank without a lock, and
    /// banks change between those.
    pub fn play(&mut self, effect: &impl Playable, place: Place<'_>, scale: f32) -> bool {
        if !(scale.is_finite() && scale > 0.0) {
            return false;
        }
        let Some((mut container, no)) = effect.locate() else {
            return false;
        };
        let mut target = ParticleTargetInfo::new();
        target.scale = scale;
        let offset = match place {
            Place::On { entity, offset } => {
                target.assign_target(entity, EVERY_RECORD);
                offset
            }
            Place::World { pos } => pos,
        };
        // SAFETY: the socket lives until `self` drops, and only the engine writes to it.
        target.set_socket(unsafe { &mut *self.socket() });
        target.set_active(true);
        let mut matrix = emit_matrix(scale, offset);
        // SAFETY: the engine copies what the effects need from the target info and the matrix.
        let started = unsafe {
            ParticleTargetInfo_EmitToTargets(&mut container, no, &mut matrix, &mut target) != 0
        };
        if started {
            self.set_fading(false);
        }
        started
    }

    /// Whether anything played is still running.
    pub fn is_running(&self) -> bool {
        // SAFETY: as in `play`.
        unsafe { &*self.socket() }.is_active()
    }

    /// Fades out everything running over `seconds`. A record with fade times of its own keeps
    /// them. Until the next play starts something, a second call changes nothing, so it can be
    /// called every frame: the engine itself only shortens a fade, but a fade of 0 seconds it would
    /// start over on every call, and a record with a vanish delay would then never vanish.
    pub fn fade_out(&mut self, seconds: f32) {
        if self.fading() {
            return;
        }
        self.set_fading(true);
        let seconds = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
        // SAFETY: as in `play`; the engine takes the controller's lock.
        unsafe { ParticleSocket_FadeOut(self.socket(), seconds, 0.0, FADING_RECORDS) };
        // An emitter that ignores fades would keep emitting; its particles still fade.
        if let Some(controller) = self.socket_mut().controller_mut() {
            controller.for_each_effect(|effect| {
                if effect.ignores_fade() {
                    effect.mark_killed();
                }
            });
        }
    }

    /// Sets the colour the controller of this playback tints its effects with. Nothing happens
    /// before the first play, when there is no controller yet.
    pub fn set_color(&mut self, color: cVec4) {
        // SAFETY: as in `play`; the engine only writes the colour into the controller, if there
        // is one.
        #[allow(deprecated)]
        unsafe {
            ParticleSocket_SetColor(self.socket(), color.x, color.y, color.z, color.w)
        };
    }

    /// Ends everything running. The esp manager kills the effects on its next tick and frees
    /// them afterwards, so [`Self::is_running`] stays true until then.
    pub fn stop(&mut self) {
        if let Some(controller) = self.socket_mut().controller_mut() {
            controller.for_each_effect(|effect| {
                if !effect.outlives_controller() {
                    effect.mark_killed();
                }
            });
        }
    }
}

impl Default for Playback {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        // The socket's dtor kills every effect still on the controller at once, while the last
        // frame may still draw it. One marked to outlive the controller it only takes off, and
        // the esp manager kills it on its next tick instead.
        if let Some(controller) = self.socket_mut().controller_mut() {
            controller.for_each_effect(|effect| {
                if !effect.outlives_controller() {
                    effect.mark_killed();
                    effect.part_flags0 |= EspPartFlags0::OUTLIVES_CONTROLLER;
                }
            });
        }
        // SAFETY: the dtor leaves a socket alone that never got a controller; otherwise it takes
        // every effect off and hands the controller back to its pool, and then nothing refers to
        // the socket.
        unsafe { ParticleSocket_dtor(self.socket()) };
        // SAFETY: leaked from a box in `new`.
        drop(unsafe { Box::from_raw(self.slot.as_ptr()) });
    }
}

/// The placement an emit from code starts with: `scale` on every axis, moved by `offset`.
fn emit_matrix(scale: f32, offset: cVec3) -> Matrix4x4f {
    // SAFETY: a matrix of plain floats; every row is set below.
    let mut matrix: Matrix4x4f = unsafe { zeroed() };
    matrix.x = cVec4::new(scale, 0.0, 0.0, 0.0);
    matrix.y = cVec4::new(0.0, scale, 0.0, 0.0);
    matrix.z = cVec4::new(0.0, 0.0, scale, 0.0);
    matrix.w = cVec4::new(offset.x, offset.y, offset.z, 1.0);
    matrix
}
