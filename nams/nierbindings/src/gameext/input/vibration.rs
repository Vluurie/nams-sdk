//! Controller vibration.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use nams_sdk_derive::with_unchecked;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{SetUserVibration, StopUserVibration};
use crate::gameext::threads::CanWriteInput;

/// One of the two rumble motors of a pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VibrationMotor {
    /// The left motor, the low-frequency one.
    Left = 0,
    /// The right motor, the high-frequency one.
    Right = 1,
}

/// Ramps `motor` of the pad of `user` (0..4, 0 is the player) linearly from `start` to `end` strength (each clamped to 0..1) over `frames` frames from the next pad poll, replacing that motor's ramp, and returns false when `user` is 4 or more or has no pad; `frames` 0 or less stops that motor, and the next poll drops the ramp while the vibration setting is off, the keyboard and mouse are in use, the pad is unplugged, the window is minimized or under the overlay, or the window is inactive without play in background.
#[with_unchecked]
#[allow(deprecated)]
pub fn start_vibration(
    _input: &mut impl CanWriteInput,
    user: u32,
    motor: VibrationMotor,
    start: f32,
    end: f32,
    frames: i32,
) -> bool {
    // SAFETY: the callee range-checks `user` and `motor` is 0 or 1; the input token keeps every lane and the pad poll out.
    let written = unsafe {
        SetUserVibration(
            user,
            motor as i32,
            start.clamp(0.0, 1.0),
            end.clamp(0.0, 1.0),
            frames.clamp(0, i32::MAX - 1),
        )
    };
    written.get()
}

/// Stops both motors of the pad of `user` (0..4, 0 is the player) at the next pad poll and returns false when `user` is 4 or more or has no pad.
#[with_unchecked]
#[allow(deprecated)]
pub fn stop_vibration(_input: &mut impl CanWriteInput, user: u32) -> bool {
    // SAFETY: the callee range-checks `user`; the input token keeps every lane and the pad poll out.
    let written = unsafe { StopUserVibration(user) };
    written != 0
}
