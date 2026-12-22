//! Shared 32-bit random number helpers.

use std::sync::atomic::{AtomicU32, Ordering};

/// Advances the shared random state and returns the new 32-bit value.
pub fn next_rng() -> u32 {
    #[allow(deprecated)]
    let ptr = nierbindings::lcg::state_cell();
    assert!(!ptr.is_null() && ptr.is_aligned(), "the LCG state is not resolved");
    // SAFETY: the LCG state is a valid, 4-byte-aligned `u32` global for the process lifetime.
    let state = unsafe { AtomicU32::from_ptr(ptr) };
    let mut current = state.load(Ordering::Acquire);
    loop {
        let next = current.wrapping_mul(0x19660d).wrapping_add(0x3c6ef35f);
        match state.compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return next,
            Err(observed) => current = observed,
        }
    }
}

const UNIT_SCALE: f32 = 1.0 / 16_777_216.0;

/// A random number in `0.0..1.0`.
pub fn random_unit() -> f32 {
    (next_rng() >> 8) as f32 * UNIT_SCALE
}

/// A random number in `min..max`.
pub fn random_range(min: f32, max: f32) -> f32 {
    min + (max - min) * random_unit()
}

/// A random index into something `len` long, `None` when it is empty.
pub fn random_index(len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let bits = u128::from(next_rng() >> 8);
    usize::try_from((bits * len as u128) >> 24).ok()
}

/// A random item of `items`, `None` when it is empty.
pub fn choose<T>(items: &[T]) -> Option<&T> {
    random_index(items.len()).and_then(|index| items.get(index))
}

#[cfg(test)]
mod tests {
    use super::UNIT_SCALE;

    #[test]
    fn random_unit_upper_bound_is_strictly_below_one() {
        assert_eq!(UNIT_SCALE.to_bits(), 0x3380_0000);
        assert_eq!((0_u32 >> 8) as f32 * UNIT_SCALE, 0.0);
        assert!(((u32::MAX >> 8) as f32 * UNIT_SCALE) < 1.0);
        assert!(((u32::MAX >> 8) as f32 * (1.0 / 16_777_216.0)) < 1.0);
    }
}
