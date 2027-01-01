//! Time scale of the object groups.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use nams_sdk_derive::with_unchecked;

use crate::bindings::Effect::{TimeScaleCategory, TimeScaleCategoryId, TimeScaleManager};
use crate::bindings::cModel::Behavior::{Entity, cObj};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Entity_GetTimeScale, Entity_SetBaseTimeScale, EntityInfoPool_AssignEntityInfo,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

impl Entity {
    /// The group whose time scale this entity follows, `Etc` when it has no time scale of its own.
    pub fn time_scale_group(&self) -> TimeScaleCategoryId {
        // SAFETY: a set record stays this entity's until termination clears the pointer.
        unsafe { self.ei.as_ref() }.map_or(TimeScaleCategoryId::Etc, |ext| ext.category)
    }

    /// How fast this entity runs, the scene's own factor when it has no time scale of its own.
    #[allow(deprecated)]
    pub fn time_scale(&mut self) -> f32 {
        // SAFETY: `self` is a live `Entity` and the callee null-checks its extension pointer.
        unsafe { Entity_GetTimeScale(&raw mut self.ei) }
    }

    /// Assigns this entity to time-scale `category`, returning `false` when the manager is absent or its pool is full.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn assign_time_scale_group(
        &mut self,
        _scene: &mut Scene<'_>,
        category: TimeScaleCategoryId,
    ) -> bool {
        // SAFETY: `self` is a live `Entity` and `&mut Scene` guarantees exclusive scene-thread access to the pool.
        unsafe { EntityInfoPool_AssignEntityInfo(self, category) }.get()
    }

    /// Sets this entity's base time-scale factor before category multipliers are applied.
    #[allow(deprecated)]
    pub fn set_base_time_scale(&mut self, scale: f32) {
        // SAFETY: `self` is a live `Entity` and the callee null-checks its extension pointer.
        unsafe { Entity_SetBaseTimeScale(self, scale) };
    }
}

impl cObj {
    /// Assigns this object's entity (or the fallback time-scale entry when detached) to `category`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_time_scale_group(
        &mut self,
        _scene: &mut Scene<'_>,
        category: TimeScaleCategoryId,
    ) -> bool {
        // SAFETY: `self` is a live `cObj`, `g_SceneTimeScaleInfo` is the detached fallback entry, and `&mut Scene` guarantees exclusive scene-thread access.
        unsafe {
            let info = if self.entity_info.is_null() {
                (&raw mut *game_globals().g_SceneTimeScaleInfo).cast::<Entity>()
            } else {
                self.entity_info
            };
            EntityInfoPool_AssignEntityInfo(info, category)
        }
        .get()
    }
}

/// Read view of the group time scales, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct TimeScaleRef<'t> {
    ptr: NonNull<TimeScaleManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> TimeScaleRef<'t> {
    /// Borrows the group time scales for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_TimeScaleManager),
            _token: PhantomData,
        }
    }

    fn group(self, group: TimeScaleCategoryId) -> Option<&'t TimeScaleCategory> {
        // SAFETY: `&Scene` keeps the manager's tick, slow motion and events, the writers of the groups, out for `'t`.
        let groups = unsafe { &(*self.ptr.as_ptr()).categories };
        groups.get(usize::from(group))
    }

    /// Factor of `group` this frame, game speed, slow motion, events and its own factor multiplied; 1 for an unknown id.
    pub fn group_scale(self, group: TimeScaleCategoryId) -> f32 {
        self.group(group).map_or(1.0, |entry| entry.result)
    }

    /// The factor set on `group` alone by `set_group_own_scale`, 1 until set and for an unknown id.
    pub fn group_own_scale(self, group: TimeScaleCategoryId) -> f32 {
        self.group(group).map_or(1.0, |entry| entry.local_scale)
    }
}

/// Write view of the group time scales, valid while the scene token is borrowed exclusively.
pub struct TimeScaleMut<'t> {
    ptr: NonNull<TimeScaleManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> TimeScaleMut<'t> {
    /// Borrows the group time scales for changes on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().g_TimeScaleManager),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> TimeScaleRef<'_> {
        TimeScaleRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Multiplies only `group` by `scale` (at least 0) from the next frame until set again or the scene is torn down; false for an unknown id or a non-finite `scale`.
    pub fn set_group_own_scale(&mut self, group: TimeScaleCategoryId, scale: f32) -> bool {
        if !scale.is_finite() {
            return false;
        }
        // SAFETY: `&mut Scene` gives this view the only access to the groups for `'t`.
        let groups = unsafe { &mut (*self.ptr.as_ptr()).categories };
        let Some(entry) = groups.get_mut(usize::from(group)) else {
            return false;
        };
        entry.local_scale = scale.max(0.0);
        true
    }
}
