//! The scene's entity list and entity transforms.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ffi::CStr;
use std::marker::PhantomData;
use std::ptr::{NonNull, from_mut, from_ref, null_mut};

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::{
    EntityHandle, EntitySpawnParams, SceneEntitySystem, SpawnData,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Entity_IsNotDestroyed, Entity_SetPosition, Entity_SetRotation, Entity_SetScale,
    Entity_TryGetPosition, Entity_TryGetRotation, Event_SetEntitySuspend,
    Event_SetEntityTransform, SceneEntitySystem_IsEmpty, SpawnManager_CreateEntity,
    SpawnManager_FindEntityByObjectIdExcluding, SpawnManager_SpawnEntityEx,
};
use crate::gameext::threads::Scene;
use crate::{CStrPtr, game_globals};

impl Entity {
    /// World position of the entity's model; `None` while the entity has no model.
    #[allow(deprecated)]
    pub fn position(&self) -> Option<cVec3> {
        if self.behavior_loaded_assets_0x48.is_null() {
            return None;
        }
        // SAFETY: with a model the callee only reads and returns a pointer into that live model.
        Some(unsafe { *Entity_TryGetPosition(from_ref(self).cast_mut()) })
    }

    /// Euler rotation in radians of the entity's model; `None` while the entity has no model.
    #[allow(deprecated)]
    pub fn rotation(&self) -> Option<cVec3> {
        if self.behavior_loaded_assets_0x48.is_null() {
            return None;
        }
        // SAFETY: with a model the callee only reads and returns a pointer into that live model.
        Some(unsafe { *Entity_TryGetRotation(from_ref(self).cast_mut()) })
    }

    /// Sets the world position of the entity's model; matrix and collision are not updated, no model means no effect.
    #[allow(deprecated)]
    pub fn set_position(&mut self, mut position: cVec3) {
        // SAFETY: `self` is a live entity and `position` outlives the call, which only copies it.
        unsafe { Entity_SetPosition(self, &mut position) };
    }

    /// Sets the euler rotation in radians of the entity's model; the matrix is not updated.
    #[allow(deprecated)]
    pub fn set_rotation(&mut self, mut rotation: cVec3) {
        // SAFETY: `self` is a live entity and `rotation` outlives the call, which only copies it.
        unsafe { Entity_SetRotation(self, &mut rotation) };
    }

    /// Sets the scale of the entity's model, 1.0 being unscaled; root motion takes the x factor.
    #[allow(deprecated)]
    pub fn set_scale(&mut self, mut scale: cVec3) {
        // SAFETY: `self` is a live entity and `scale` outlives the call, which only copies it.
        unsafe { Entity_SetScale(self, &mut scale) };
    }

    /// Sets world position and euler rotation in radians of the entity's model; `None` leaves that part.
    #[allow(deprecated)]
    pub fn set_transform(&mut self, mut position: Option<cVec3>, mut rotation: Option<cVec3>) {
        let position = position.as_mut().map_or(null_mut(), from_mut);
        let rotation = rotation.as_mut().map_or(null_mut(), from_mut);
        // SAFETY: `self` is a live entity; each pointer is null or points at a local that outlives the call.
        unsafe { Event_SetEntityTransform(self, position, rotation) };
    }

    /// Suspends or resumes the entity's behavior; an entity without a behavior is left alone.
    #[allow(deprecated)]
    pub fn set_suspended(&mut self, suspend: bool) {
        // SAFETY: `self` is a live entity, exclusively borrowed for the call.
        unsafe { Event_SetEntitySuspend(self, BOOL::from(suspend)) };
    }

    /// Whether no destroy was requested for this entity yet.
    #[allow(deprecated)]
    pub fn is_not_destroyed(&mut self) -> bool {
        // SAFETY: `self` is a live entity, exclusively borrowed for the call.
        unsafe { Entity_IsNotDestroyed(self) }.get()
    }
}

/// Read view of the scene's active entity list, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct SceneEntitiesRef<'t> {
    ptr: NonNull<SceneEntitySystem>,
    _token: PhantomData<&'t ()>,
}

impl<'t> SceneEntitiesRef<'t> {
    /// Borrows the scene's entity list for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_SceneEntitySystem),
            _token: PhantomData,
        }
    }

    fn system(self) -> &'t SceneEntitySystem {
        // SAFETY: `&Scene` keeps every writer of the entity list out for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the active list is empty; entities marked destroyed but not yet freed still count.
    #[allow(deprecated)]
    pub fn is_empty(self) -> bool {
        // SAFETY: the pointer is the global entity system and the callee only reads its count.
        unsafe { SceneEntitySystem_IsEmpty(self.ptr.as_ptr()) }.get()
    }

    /// Number of entity records the list was created with.
    pub fn capacity(self) -> i32 {
        self.system().capacity
    }

    /// Handle of the first active entity with this object id; it may already be marked destroyed.
    #[allow(deprecated)]
    pub fn find_by_obj_id(self, id: eObj) -> Option<EntityHandle> {
        // SAFETY: the pointer is the global entity system; the callee locks the list while it walks it.
        let entity = unsafe {
            SpawnManager_FindEntityByObjectIdExcluding(self.ptr.as_ptr(), id, null_mut())
        };
        // SAFETY: a non-null result is a record of the active list, which `&Scene` keeps alive.
        unsafe { entity.as_ref() }.map(|entity| entity.handle)
    }
}

/// Write view of the scene's active entity list, valid while the scene token is borrowed exclusively.
pub struct SceneEntitiesMut<'t> {
    ptr: NonNull<SceneEntitySystem>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> SceneEntitiesMut<'t> {
    /// Borrows the scene's entity list for changes on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().g_SceneEntitySystem),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SceneEntitiesRef<'_> {
        SceneEntitiesRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Spawns `obj_id` as a `class_name` entity built from `spawn_data` and returns its handle.
    #[allow(deprecated)]
    pub fn spawn_entity(
        &mut self,
        class_name: &CStr,
        obj_id: eObj,
        spawn_data: &mut SpawnData,
    ) -> Option<EntityHandle> {
        // SAFETY: `&mut Scene` guarantees exclusive scene-thread access and both arguments are valid.
        let entity = unsafe {
            SpawnManager_SpawnEntityEx(
                self.ptr.as_ptr(),
                class_name.as_cptr(),
                obj_id,
                spawn_data,
            )
            .as_ref()
        }?;
        Some(entity.handle)
    }

    /// Creates an entity directly from `spawn_params` and returns its handle.
    #[allow(deprecated)]
    pub fn create_entity(&mut self, spawn_params: &EntitySpawnParams) -> Option<EntityHandle> {
        // SAFETY: `&mut Scene` guarantees exclusive scene-thread access and `spawn_params` is valid.
        let entity = unsafe {
            SpawnManager_CreateEntity(self.ptr.as_ptr(), from_ref(spawn_params).cast_mut()).as_ref()
        }?;
        Some(entity.handle)
    }
}
