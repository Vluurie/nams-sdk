//! Talks with actors.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::cModel::Behavior::BAB::BehaviorAppBase;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::gameext::threads::Scene;

impl EntityHandle {
    /// Runs this entity's talk handler as the interact button next to it does, which sends its talk signal so its scripts can start the talk; false when the entity is gone or is not an actor.
    pub fn start_talk(self, _scene: &mut Scene<'_>) -> bool {
        let Some(actor) = self.get_behavior_mut::<BehaviorAppBase>() else {
            return false;
        };
        actor.on_interact();
        true
    }
}
