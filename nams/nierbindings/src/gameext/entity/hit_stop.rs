//! Hit stop of an entity.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ptr::from_mut;

use crate::bindings::cModel::Behavior::Entity;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{Entity_StartHitStop, Entity_UpdateTimeScale};

impl Entity {
    /// Runs this entity and what shares its time scale at `scale` (at least 0) until `frames` frames pass, after `delay` frames at 1, then at 1; 0 and 0 end one; false if it has no time scale of its own or `scale` is not finite.
    #[allow(deprecated)]
    pub fn start_hit_stop(&mut self, frames: i32, scale: f32, delay: i32) -> bool {
        if self.ei.is_null() || !scale.is_finite() {
            return false;
        }
        let entity = from_mut(self);
        // SAFETY: `entity` is this live entity with a time scale record; both calls write only that record and read the group factors.
        unsafe {
            Entity_StartHitStop(entity, scale.max(0.0), frames.max(0), delay.max(0));
            Entity_UpdateTimeScale(entity);
        }
        true
    }

    /// The running or waiting hit stop as (frames until it ends after the wait, time scale, frames left to wait), `None` when there is none.
    pub fn hit_stop(&self) -> Option<(i32, f32, i32)> {
        // SAFETY: a set record stays this entity's until termination clears the pointer.
        let ext = unsafe { self.ei.as_ref() }?;
        (ext.hitstop_active != 0).then_some((
            ext.hitstop_frames,
            ext.hitstop_scale,
            ext.hitstop_delay,
        ))
    }
}
