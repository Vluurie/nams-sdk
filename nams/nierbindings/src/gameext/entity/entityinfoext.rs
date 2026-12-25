//! `Entity`: the entity manager's record of an object.
//!
//! Every object in the world has one entry in the entity manager. A handle resolves to this entry,
//! and the entry leads to the behavior, the class instance that runs the object. Removal goes
//! through the entry as well: it is flagged, the entity system takes the object down, and the slot
//! is free for the next object.

use std::ptr::null_mut;

use nams_sdk_derive::with_unchecked;

#[allow(deprecated)]
use crate::{
    CCharArrayExt,
    bindings::{
        Hw::cVec3,
        cModel::{
            Behavior::{Behavior, Entity},
            BehaviorEx::ExLockOn,
            Entity::EntityHandle,
        },
        funcgen::Funcs::{
            EntityHandle_Destroy, EntityHandle_GetBehaviorIfLoaded, EntityHandle_GetExLockon,
            Entity_SetTimeScale, Entity_StartHacking, Entity_TryGetPosition, Entity_UpdateTimeScale,
        },
    },
    game_globals,
};

use crate::gameext::cobjext::IscObjChild;
use crate::gameext::threads::Scene;

impl From<&Entity> for EntityHandle {
    fn from(value: &Entity) -> Self {
        value.get_handle()
    }
}
impl From<&mut Entity> for EntityHandle {
    fn from(value: &mut Entity) -> Self {
        value.get_handle()
    }
}

impl Entity {
    /// Whether the entity is flagged neither for clearing nor as waiting for its assets, the test a handle makes before it resolves to an entity.
    #[inline(always)]
    // true if the behavior doesn't get terminated this frame
    pub fn is_not_terminated(&self) -> bool {
        self.flags & (1 | 2) == 0
    }

    /// Flags the entity for removal: its behaviors are deactivated, hidden and unloaded, the
    /// animation manager is freed and the slot is cleared by the entity system.
    #[allow(deprecated)]
    pub fn destroy(&mut self) {
        unsafe { EntityHandle_Destroy(self) }
    }

    ///Gets the [Behavior] or childclass that the [EntityInfo] is pointing at, mutable version
    #[inline(always)]
    pub fn get_behavior_mut<T: IscObjChild>(&mut self) -> Option<&mut T> {
        unsafe {
            self.behavior_0x60
                .as_mut()
                .and_then(|b| b.downcast_mut::<T>())
        }
    }
    ///Gets the [Behavior] or childclass that the [EntityInfo] is pointing at
    #[inline(always)]
    pub fn get_behavior<T: IscObjChild>(&self) -> Option<&T> {
        unsafe { self.behavior_0x60.as_ref().and_then(|b| b.downcast::<T>()) }
    }

    /// Behavior `T` if this entity is neither marked for clearing nor awaiting assets.
    #[inline(always)]
    pub fn get_live_behavior<T: IscObjChild>(&self) -> Option<&T> {
        if !self.is_not_terminated() {
            return None;
        }
        self.get_behavior::<T>()
    }

    /// Mutable behavior `T` if this entity is neither marked for clearing nor awaiting assets.
    #[inline(always)]
    pub fn get_live_behavior_mut<T: IscObjChild>(&mut self) -> Option<&mut T> {
        if !self.is_not_terminated() {
            return None;
        }
        self.get_behavior_mut::<T>()
    }

    /// The entity's stored name, read up to its first nul and at most 32 bytes; empty when it is not valid UTF-8.
    #[inline(always)]
    pub fn get_name(&self) -> &str {
        self.name.to_str().unwrap_or_default()
    }

    /// The lock-on extension of the entity's behavior, `None` when it has no behavior or the behavior carries none; the entity's clear flag is not checked.
    pub fn get_ex_lockon(&mut self) -> Option<&mut ExLockOn> {
        unsafe { EntityHandle_GetExLockon(self).as_mut() }
    }

    /// The entity's own handle, the one that resolves back to it while it exists.
    pub fn get_handle(&self) -> EntityHandle {
        self.handle
    }

    /// World-space location of this entity, if it has one.
    #[inline(always)]
    #[allow(deprecated)]
    pub fn try_get_location<'a>(&mut self) -> &'a mut cVec3 {
        // SAFETY: `Entity_TryGetPosition` returns a non-null pointer to a live `cVec3`.
        unsafe { &mut *Entity_TryGetPosition(self) }
    }

    /// Raw `*mut Behavior` for this entity. Does no downcast.
    pub fn behavior_ptr(&mut self) -> *mut Behavior {
        unsafe { EntityHandle_GetBehaviorIfLoaded(self) }
    }

    /// Starts this entity's hack into `target` and raises the hacking transition.
    pub fn start_hacking(&mut self, target: Option<&mut Entity>, not_encounter: bool) -> bool {
        let target = target.map_or(null_mut(), |t| &raw mut *t);
        unsafe { Entity_StartHacking(target, self, not_encounter as u32).get() }
    }

    /// Recomputes this entity's effective time scale from hitstop, base scale, and category scale.
    #[allow(deprecated)]
    pub fn update_time_scale(&mut self) {
        // SAFETY: `self` is a live `Entity`, exclusively borrowed for the update.
        unsafe { Entity_UpdateTimeScale(self) };
    }
}

/// Sets the fallback scene time-scale entry's time scale on the scene thread.
#[with_unchecked]
#[allow(deprecated)]
pub fn set_scene_fallback_time_scale(_scene: &mut Scene<'_>, scale: f32) {
    // SAFETY: `&mut Scene` or caller guarantees exclusive scene-thread access to `g_SceneTimeScaleInfo`.
    unsafe { Entity_SetTimeScale(game_globals().g_SceneTimeScaleInfo.as_ptr(), scale) };
}
