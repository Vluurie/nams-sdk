//! A playable character's lock-on target.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ptr;

use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::EmBase::EmBase;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{Pl0000_LockOnTo, Pl0000_ReleaseLockOn};

impl Pl0000 {
    /// The entity this character holds a lock-on on, `None` without a lock or once that entity is gone.
    pub fn lock_on_target(&self) -> Option<EntityHandle> {
        let target = self.manual_lockon_entity;
        let locked = self.is_manually_locked_on.get() && target.get_entity().is_some();
        locked.then_some(target)
    }

    /// Locks onto `target` as a toggled lock-on that the next short lock-on press releases; false without a change when `target` is this character, gone, hacked or not targetable, and the lock-on update drops it on hard difficulty and above, in some modes such as fishing, or once the target dies, leaves lock range (50 m for most targets) or stays out of sight for 2 seconds.
    #[allow(deprecated)]
    pub fn lock_on_to(&mut self, mut target: EntityHandle) -> bool {
        let Some(entity) = target.get_entity() else {
            return false;
        };
        if ptr::eq(entity, self.entity_info.cast_const()) {
            return false;
        }
        if !target
            .get_ex_lockon()
            .is_some_and(|lock_on| lock_on.is_targetable())
        {
            return false;
        }
        if target
            .get_behavior::<EmBase>()
            .is_some_and(|enemy| enemy.is_hacked.get())
        {
            return false;
        }
        // SAFETY: `self` is a live `Pl0000` and `target` is a local handle the call only reads.
        unsafe { Pl0000_LockOnTo(self, &mut target) };
        true
    }

    /// Drops the lock-on target at once; a lock-on press seen by this character's next lock-on update starts a new target search.
    #[allow(deprecated)]
    pub fn release_lock_on(&mut self) {
        // SAFETY: `self` is a live `Pl0000`; the call only writes its own lock-on fields.
        unsafe { Pl0000_ReleaseLockOn(self) };
    }
}
