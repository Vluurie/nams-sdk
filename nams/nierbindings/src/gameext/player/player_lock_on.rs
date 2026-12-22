//! A playable character's lock-on target.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ptr::{self, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::EmBase::EmBase;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_LockOnTo, Pl0000_ReleaseLockOn, Pl0000_SelectAutoLockonTarget,
    Pl0000_SetCustomLockonOverridePos, Pl0000_get_lockon_player_fallback,
};
use crate::gameext::threads::Scene;

impl Pl0000 {
    /// The entity this character holds a lock-on on, `None` without a lock or once that entity is gone.
    pub fn lock_on_target(&self) -> Option<EntityHandle> {
        let target = self.manual_lockon_entity;
        let locked = self.is_manually_locked_on.get() && target.get_entity().is_some();
        locked.then_some(target)
    }

    /// Whether this character has an active lock-on, missile-lock hold, or hijacked-enemy lock-on target.
    pub fn has_active_lock_on_target(&self) -> bool {
        if self.selected_pod_index == 2 && self.rocket_lock_hold_timer > 0.0 {
            return true;
        }
        if self.is_controlling_hacked_enemy() {
            if let Some(em) = self.handleEmHackLoop.get_behavior::<EmBase>() {
                return em.use_alt_controlled_target != 0
                    && em.controlled_alt_lockon_target.get_entity().is_some();
            }
        }
        self.lock_on_target().is_some()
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

    /// Searches the auto-lockon list for the best target within `cone_angle` radians and `max_distance` metres, optionally excluding `excluded` entities and using character facing instead of camera forward.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn find_lockon_fallback(
        &mut self,
        _scene: &Scene<'_>,
        cone_angle: f32,
        max_distance: f32,
        excluded: &[EntityHandle],
        use_facing_dir: bool,
        check_line_of_sight: bool,
    ) -> Option<EntityHandle> {
        let mut excluded_ptrs: Vec<*mut Entity> = excluded
            .iter()
            .filter_map(|handle| handle.get_entity_mut().map(|e| &raw mut *e))
            .collect();
        let ptr = if excluded_ptrs.is_empty() {
            null_mut()
        } else {
            excluded_ptrs.as_mut_ptr()
        };
        let count = i32::try_from(excluded_ptrs.len()).unwrap_or(i32::MAX);
        // SAFETY: `self` is a live `Pl0000` on the scene thread and `ptr` points to `count` valid entity pointers or null.
        let found = unsafe {
            Pl0000_get_lockon_player_fallback(
                self,
                cone_angle,
                max_distance,
                ptr,
                count,
                i32::from(use_facing_dir),
                i32::from(check_line_of_sight),
            )
        };
        // SAFETY: `found` is null or a live `Entity` returned by the auto-lockon search.
        unsafe { found.as_ref() }.map(|entity| entity.get_handle())
    }

    /// Selects the auto-lockon target for `lockon_mode`, prioritizing active flight-orbit boss and manual lock-on handles before searching nearby targets.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn select_auto_lockon_target(
        &mut self,
        _scene: &Scene<'_>,
        lockon_mode: i32,
    ) -> Option<EntityHandle> {
        // SAFETY: `self` is a live `Pl0000` on the scene thread; the callee returns null or a live `Entity`.
        let found = unsafe { Pl0000_SelectAutoLockonTarget(self, lockon_mode) };
        // SAFETY: `found` is null or a live `Entity` from the auto-lockon list.
        unsafe { found.as_ref() }.map(|entity| entity.get_handle())
    }

    /// Locks onto `target` unconditionally without checking targetability or hacking state.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn lock_on_to_entity(&mut self, _scene: &mut Scene<'_>, mut target: EntityHandle) {
        // SAFETY: `self` is a live `Pl0000` on the scene thread and `target` is a local handle the call only reads.
        unsafe { Pl0000_LockOnTo(self, &mut target) };
    }

    /// Sets a temporary 2-frame custom lock-on override position on this character's lock-on extension.
    #[allow(deprecated)]
    pub fn set_custom_lockon_override_pos(&mut self, mut pos: cVec3) {
        // SAFETY: `self` is a live `Pl0000` and `pos` is a local copied into `ex_lockon.custom_lockon_location`.
        unsafe { Pl0000_SetCustomLockonOverridePos(self, &mut pos) };
    }
}
