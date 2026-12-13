//! The talk mark over an entity's head.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::BOOL;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::RequestTalkMark;
use crate::gameext::threads::Scene;

impl EntityHandle {
    /// Asks for the talk mark over this entity for this frame, with `blocked` in its form for an entity that cannot be talked to now; it shows after 16 frames of requests in a row at 60 fps of scene time and goes about 3 frames after they stop, only the last request of a frame counts, and nothing happens for a gone entity, while HUD requests are off or while the `NpcUIMask` scene state is set.
    #[allow(deprecated)]
    pub fn request_talk_mark(mut self, _scene: &Scene<'_>, blocked: bool) {
        // SAFETY: the callee resolves the handle itself and returns for a gone entity; it takes the HUD lock, copies the handle and reads the scene states, which `&Scene` allows.
        unsafe { RequestTalkMark(&mut self, BOOL::from(blocked)) };
    }
}
