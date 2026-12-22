//! Shared LCG state access for the SDK random helpers.
#![deny(unsafe_op_in_unsafe_fn)]

use crate::game_globals;

#[doc(hidden)]
#[deprecated(note = "use nams_sdk::rng helpers instead")]
#[inline(always)]
pub fn state_cell() -> *mut u32 {
    game_globals().MAIN_RNG_LCG_STATE.as_ptr()
}

pub(crate) fn with_state_kept<R>(call: impl FnOnce() -> R) -> R {
    let cell = game_globals().MAIN_RNG_LCG_STATE.as_ptr();
    let kept = unsafe { cell.read() };
    let result = call();
    unsafe { cell.write(kept) };
    result
}
