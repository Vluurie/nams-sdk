//! Wetness of characters and the wet object manager.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{self, NonNull, from_ref};

use nams_sdk_derive::with_unchecked;

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::{cModel, cWetObjectManager};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    cWetObjectManager_IsInsideSoundZone, cWetObjectManager_QueryWaterVolume,
    cWetObjectManager_RegisterWetEntity, cWetObjectManager_RegisterWetZoneEntity,
    cWetObjectManager_SetWetLevel, cWetObjectManager_UnregisterEntity,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Highest wet level: all eight wet zones of a model are wet.
pub const MAX_WET_LEVEL: u8 = 8;

/// Number of character slots the wet object manager keeps.
pub const WET_SLOT_COUNT: usize = 2;

impl cModel {
    /// Wet level of this model: 0 when dry, each step up to 8 wets one more of its eight zones from the feet up.
    pub fn wet_level(&self) -> u8 {
        u8::try_from(self.cModelExtendedWork.wet_level).unwrap_or(0)
    }
}

impl cWetObjectManager {
    /// Queries whether `world_pos` lies inside a water volume without a scene token.
    ///
    /// # Safety
    /// Caller must run on the scene thread or a gameplay lane where water volume lists are not mutated concurrently.
    #[doc(hidden)]
    #[allow(deprecated)]
    pub unsafe fn query_water_volume_unchecked(&self, mut world_pos: cVec3) -> Option<(i32, cVec3)> {
        if !world_pos.is_finite() {
            return None;
        }
        let mut surface_pos = cVec3::ZERO;
        // SAFETY: `self` is a live `cWetObjectManager` and both vectors are valid locals.
        let kind = unsafe {
            cWetObjectManager_QueryWaterVolume(
                from_ref(self).cast_mut(),
                &mut world_pos,
                &mut surface_pos,
            )
        };
        (kind != 0).then_some((kind, surface_pos))
    }

    /// Whether `world_pos` lies inside any tracked wet sound zone volume without a scene token.
    ///
    /// # Safety
    /// Caller must run on the scene thread or a gameplay lane where sound zone lists are not mutated concurrently.
    #[doc(hidden)]
    #[allow(deprecated)]
    pub unsafe fn is_inside_sound_zone_unchecked(&self, mut world_pos: cVec3) -> bool {
        if !world_pos.is_finite() {
            return false;
        }
        // SAFETY: `self` is a live `cWetObjectManager` and `world_pos` is a valid local vector.
        unsafe { cWetObjectManager_IsInsideSoundZone(from_ref(self).cast_mut(), &mut world_pos) }
            .get()
    }
}

/// Read view of the wet object manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct WetObjectsRef<'t> {
    ptr: NonNull<cWetObjectManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> WetObjectsRef<'t> {
    /// Borrows the wet object manager for reading on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().cWetObjectManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t cWetObjectManager {
        // SAFETY: `&Scene` keeps every writer of the manager out for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    fn entity(self, slot: usize) -> Option<&'t Entity> {
        self.mgr().local_handles.get(slot)?.get_entity()
    }

    /// Character in `slot` (0 or 1): playable characters take the first free slot as they awake and free it as they unload; `None` when empty or gone.
    pub fn character(self, slot: usize) -> Option<EntityHandle> {
        self.entity(slot).map(Entity::get_handle)
    }

    /// Slot (0 or 1) holding the character `handle` points to; `None` when neither slot holds it.
    pub fn slot_of(self, handle: EntityHandle) -> Option<usize> {
        let target = handle.get_entity()?;
        (0..WET_SLOT_COUNT).find(|&slot| self.entity(slot).is_some_and(|e| ptr::eq(e, target)))
    }

    /// Queries whether `world_pos` lies inside a water volume, returning `(volume_kind, surface_pos)` or `None` when outside water.
    pub fn query_water_volume(self, world_pos: cVec3) -> Option<(i32, cVec3)> {
        // SAFETY: `&Scene` keeps concurrent water-volume mutations out.
        unsafe { self.mgr().query_water_volume_unchecked(world_pos) }
    }

    /// Whether `world_pos` lies inside any tracked wet sound zone volume.
    pub fn is_inside_sound_zone(self, world_pos: cVec3) -> bool {
        // SAFETY: `&Scene` keeps concurrent sound-zone mutations out.
        unsafe { self.mgr().is_inside_sound_zone_unchecked(world_pos) }
    }
}

/// Write view of the wet object manager, valid while the scene token is borrowed exclusively.
pub struct WetObjectsMut<'t> {
    ptr: NonNull<cWetObjectManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> WetObjectsMut<'t> {
    /// Borrows the wet object manager for changes on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().cWetObjectManager),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> WetObjectsRef<'_> {
        WetObjectsRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Sets the wet level (0 to 8) of the character in `slot` for ten frames, then it falls to 0 unless set again; slot 1 waits while slot 0 still counts down; false for a level above 8 or a slot without a loaded character.
    #[allow(deprecated)]
    pub fn set_wet_level(&mut self, slot: usize, level: u8) -> bool {
        if level > MAX_WET_LEVEL {
            return false;
        }
        let loaded = self
            .as_ref()
            .entity(slot)
            .is_some_and(|entity| !entity.behavior_loaded_assets_0x48.is_null());
        if !loaded {
            return false;
        }
        // SAFETY: `&mut Scene` keeps the lanes out, `slot` is 0 or 1, the manager locks itself.
        unsafe { cWetObjectManager_SetWetLevel(self.ptr.as_ptr(), level as i8, slot as i32) }.get()
    }

    /// Removes `entity` from the wet object manager's tracked entity slots.
    #[allow(deprecated)]
    pub fn unregister(&mut self, entity: &mut Entity) {
        // SAFETY: `&mut Scene` prevents concurrent scene updates and the callee acquires the manager lock.
        unsafe { cWetObjectManager_UnregisterEntity(self.ptr.as_ptr(), entity) };
    }

    /// Registers `entity` in the wet object manager's tracked wet entity list.
    #[allow(deprecated)]
    pub fn register_wet_entity(&mut self, entity: &mut Entity) {
        // SAFETY: `&mut Scene` prevents concurrent scene updates and the callee acquires the manager lock.
        unsafe { cWetObjectManager_RegisterWetEntity(self.ptr.as_ptr(), entity) };
    }

    /// Registers `entity` as a wet zone volume in the wet object manager.
    #[allow(deprecated)]
    pub fn register_wet_zone_entity(&mut self, entity: &mut Entity) {
        // SAFETY: `&mut Scene` prevents concurrent scene updates and the callee acquires the manager lock.
        unsafe { cWetObjectManager_RegisterWetZoneEntity(self.ptr.as_ptr(), entity) };
    }
}
