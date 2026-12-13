//! Camera shake.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::Hw::cVec3;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{RequestCameraShake, RequestCameraShakePulse};
use crate::game_globals;
use crate::gameext::threads::Scene;

/// One request for a held camera offset; a shake is the same request repeated every frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraShake {
    /// Strength: 1.0 moves the camera 0.1 world units to the left or right and 0.1 up or down, each side picked at random; a strength under 0.05 ends the request.
    pub amplitude: f32,
    /// From 1.0 up it divides the offset; under 1.0 the offset shrinks and is zero at 0.5 and below; 0.0 counts as 1.0.
    pub period: f32,
    /// Shake ticks the request lasts, counted in frames at 60 fps; 0.0 never runs out, so the offset stays until another request replaces it.
    pub duration: f32,
    /// Multiplies the strength at the request and once more on the first shake tick; 0.0 leaves no offset.
    pub decay: f32,
    /// A running request is replaced only by one of the same or a higher priority.
    pub priority: i8,
}

impl CameraShake {
    /// Starts the request and returns false while one of higher priority runs; steps the main RNG twice.
    #[allow(deprecated)]
    pub fn request(self, _scene: &Scene<'_>) -> bool {
        let state = game_globals().g_CameraShakeState.as_ptr();
        // SAFETY: `state` is the global shake state; the callee takes the shake lock itself.
        let shake = unsafe {
            RequestCameraShake(
                state,
                self.amplitude,
                self.period,
                self.duration,
                self.decay,
                self.priority,
            )
        };
        !shake.is_null()
    }
}

/// Moves the camera by `offset` world units and turns its up vector by the euler angles `rotation` in radians, both relative to the camera's heading, until the second shake tick after the request; returns false while a request of higher priority runs.
#[allow(deprecated)]
pub fn request_camera_shake_pulse(
    _scene: &Scene<'_>,
    mut offset: cVec3,
    mut rotation: cVec3,
    priority: i8,
) -> bool {
    let state = game_globals().g_CameraShakeState.as_ptr();
    // SAFETY: `state` is the global shake state; the callee takes the shake lock and copies both vectors.
    let shake = unsafe { RequestCameraShakePulse(state, &mut offset, &mut rotation, priority) };
    !shake.is_null()
}
