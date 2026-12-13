//! Sound events at points of the world.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ffi::CStr;
use std::num::NonZeroU32;
use std::ptr::null_mut;

use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::SoundEventFlags;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    CreateSoundEventAtPosition, Sound_SetSourceWorldPosition, Sound_StopEvent, SoundSource_IsAlive,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

const MAX_FADE_FRAMES: f32 = 1_000_000.0;

/// A sound event playing at a point of the world, not tied to an object; once it has ended its handle can be given to a later sound, so drop it then.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct WorldSound(NonZeroU32);

impl WorldSound {
    /// Starts the sound event `name` at `position` in world meters, where it stays until moved; it ends by itself, with `stop` or when the scene ends; `None` when none starts: an unknown name, a point too far from the listener for that event, the event's repeat limit, or no free sound slot.
    #[allow(deprecated)]
    pub fn play(_scene: &Scene<'_>, name: &CStr, position: cVec3) -> Option<Self> {
        let mut at = cVec4::new(position.x, position.y, position.z, 1.0);
        // SAFETY: `name` and `at` are only read during the call; the callee takes the sound lock.
        let handle = unsafe {
            CreateSoundEventAtPosition(
                name.as_ptr().cast_mut().cast(),
                &mut at,
                null_mut(),
                -1,
                SoundEventFlags::SOUND_EVENT_FLAG_NONE,
            )
        };
        NonZeroU32::new(handle).map(Self)
    }

    /// Whether the sound system still holds the sound: true until it has ended or, after `stop`, faded out.
    #[allow(deprecated)]
    pub fn is_playing(&self, _scene: &Scene<'_>) -> bool {
        // SAFETY: the callee only looks the handle up in the sound table, under the sound lock.
        unsafe { SoundSource_IsAlive(self.0.get()) }.get()
    }

    /// Moves the sound to `position` in world meters; nothing happens once it has ended.
    #[allow(deprecated)]
    pub fn set_position(&self, _scene: &Scene<'_>, position: cVec3) {
        let mut at = cVec4::new(position.x, position.y, position.z, 1.0);
        // SAFETY: the audio thread is parked; under the sound lock a held sound has an emitter.
        unsafe { Sound_SetSourceWorldPosition(self.0.get(), &mut at) };
    }

    /// Stops the sound, fading it out over `fade_frames` frames at 60 fps (0 to 1 000 000, 0 cuts it at once); nothing happens once it has ended.
    #[allow(deprecated)]
    pub fn stop(self, _scene: &Scene<'_>, fade_frames: f32) {
        let frames = if fade_frames > 0.0 {
            fade_frames.min(MAX_FADE_FRAMES)
        } else {
            0.0
        };
        // SAFETY: a handle is never 1 or 2 (stop every sound); the callee takes the sound lock.
        unsafe { Sound_StopEvent(self.0.get(), frames) };
    }
}

/// Where sounds are heard from, in world meters, placed by the sound system every frame; the reach of a sound at a point is measured from here.
pub fn listener_position(_scene: &Scene<'_>) -> cVec3 {
    let at = *game_globals().g_ListenerPosition;
    cVec3::new(at.x, at.y, at.z)
}
