//! Cutscene work slots and the active event work registry.

#![deny(unsafe_op_in_unsafe_fn)]

use std::array::from_fn;
use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use crate::bindings::Event::{DataId, PlayMode, Work, WorkFlags, WorkRegistry, WorkState};
use crate::bindings::Hw::cVec3;
use crate::bindings::UI::HackingFilter;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Event_WorkRegistry_RegisterLoadedEvent, Event_WorkRegistry_ResetLoadedEvents,
    Event_WorkRegistry_SetLastUpdatedEvent, Event_WorkRegistry_SetNextEventWithFallback,
    Event_WorkRegistry_UnregisterLoadedEvent, Event_Work_ReleaseAndReset,
};
use crate::game_globals;

use super::{EventId, WorkFlagsExt};
use super::play_work::{PlayWorkMut, PlayWorkRef};
use super::read_unit::{ReadUnitMut, ReadUnitRef};
use super::scene_data::SceneDataRef;

impl Work {
    /// Whether this slot is active, unshadowed, and bound to `id`.
    pub fn matches_id(&self, id: &DataId) -> bool {
        self.flags.is_active_unshadowed() && self.id == *id
    }

    /// Resets runtime lifecycle fields and world transforms to empty defaults.
    pub fn reset_empty(&mut self) {
        self.flags = WorkFlags::WORK_NONE;
        self.state = WorkState::EMPTY;
        self.step = 0;
        self.releaseDelay = 0;
        self.readUnit = null_mut();
        self.playWork = null_mut();
        self.worldOfs = cVec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        };
        self.worldRot = cVec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        };
        self.startCut = -1;
    }

    /// Finds the active unshadowed work slot matching `id`.
    ///
    /// # Safety
    /// Must run on the scene thread with no conflicting mutable borrow of the work table.
    pub unsafe fn find_active_mut(id: &DataId) -> Option<&'static mut Self> {
        game_globals()
            .g_EventWorks
            .iter_mut()
            .find(|work| work.matches_id(id))
    }

    /// Finds the active unshadowed work slot matching `id` and `debug_count` compatibility.
    ///
    /// # Safety
    /// Must run on the scene thread with no conflicting mutable borrow of the work table.
    pub unsafe fn find_active_with_debug_count_mut(
        id: &DataId,
        debug_count: i32,
    ) -> Option<&'static mut Self> {
        game_globals()
            .g_EventWorks
            .iter_mut()
            .find(|work| work.matches_id(id) && (debug_count >= 0 || work.debugCount < 0))
    }

    /// Returns the lifecycle state of the active unshadowed slot matching `id`, or `EMPTY`.
    ///
    /// # Safety
    /// Must run on the scene thread with no conflicting mutable borrow of the work table.
    pub unsafe fn find_active_state(id: &DataId) -> WorkState {
        // SAFETY: caller upholds scene-thread access to the work table.
        unsafe { Self::find_active_mut(id) }.map_or(WorkState::EMPTY, |work| work.state)
    }
}

/// Borrowed read-only view of one cutscene [`Work`] slot.
#[derive(Clone, Copy)]
pub struct EventWorkRef<'t> {
    ptr: NonNull<Work>,
    _token: PhantomData<&'t ()>,
}

impl<'t> EventWorkRef<'t> {
    /// # Safety
    /// `ptr` must point to a live `Work` slot for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<Work>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn raw(&self) -> &'t Work {
        unsafe { self.ptr.as_ref() }
    }

    /// Current status flags on this slot.
    pub fn flags(&self) -> WorkFlags {
        self.raw().flags
    }

    /// Whether this work slot is allocated and active.
    pub fn is_active(&self) -> bool {
        self.raw().flags.contains(WorkFlags::WORK_ACTIVE)
    }

    /// Event identifier bound to this slot.
    pub fn id(&self) -> EventId {
        EventId::from_raw(&self.raw().id)
    }

    /// Debug counter assigned to this slot.
    pub fn debug_count(&self) -> i32 {
        self.raw().debugCount
    }

    /// Lifecycle state of this work slot.
    pub fn state(&self) -> WorkState {
        self.raw().state
    }

    /// Sub-step within the current lifecycle state.
    pub fn step(&self) -> i32 {
        self.raw().step
    }

    /// Countdown frames remaining before releasing this slot.
    pub fn release_delay(&self) -> i32 {
        self.raw().releaseDelay
    }

    /// World position offset override for this slot.
    pub fn world_ofs(&self) -> cVec3 {
        self.raw().worldOfs
    }

    /// World Euler rotation override for this slot.
    pub fn world_rot(&self) -> cVec3 {
        self.raw().worldRot
    }

    /// Playback mode selected for this slot.
    pub fn play_mode(&self) -> PlayMode {
        self.raw().playMode
    }

    /// Starting cut index configured for this slot.
    pub fn start_cut(&self) -> i32 {
        self.raw().startCut
    }

    /// Active file read unit owned by this slot, if allocated.
    pub fn read_unit(&self) -> Option<ReadUnitRef<'t>> {
        let ptr = NonNull::new(self.raw().readUnit)?;
        Some(unsafe { ReadUnitRef::new(ptr) })
    }

    /// Active playback work owned by this slot, if running.
    pub fn play_work(&self) -> Option<PlayWorkRef<'t>> {
        let ptr = NonNull::new(self.raw().playWork)?;
        Some(unsafe { PlayWorkRef::new(ptr) })
    }

    /// Parsed scene data from either the playback work or read unit.
    pub fn scene_data(&self) -> Option<SceneDataRef<'t>> {
        self.play_work()
            .and_then(|pw| pw.scene_data())
            .or_else(|| self.read_unit().and_then(|ru| ru.scene_data()))
    }
}

/// Borrowed mutable view of one cutscene [`Work`] slot.
pub struct EventWorkMut<'t> {
    ptr: NonNull<Work>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> EventWorkMut<'t> {
    /// # Safety
    /// `ptr` must point to an exclusively borrowed live `Work` slot for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<Work>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Read-only view of this work slot.
    pub fn as_ref(&self) -> EventWorkRef<'_> {
        EventWorkRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn raw_mut(&mut self) -> &mut Work {
        unsafe { self.ptr.as_mut() }
    }

    /// Sets the work flags directly.
    pub fn set_flags(&mut self, flags: WorkFlags) {
        self.raw_mut().flags = flags;
    }

    /// Enables and sets the world position and rotation offset override on this slot.
    pub fn set_world_offset(&mut self, ofs: cVec3, rot: cVec3) {
        let work = self.raw_mut();
        work.worldOfs = ofs;
        work.worldRot = rot;
        work.flags.set_flag(WorkFlags::WORK_HAS_WORLD_OFFSET, true);
    }

    /// Clears the world offset override flag on this slot.
    pub fn clear_world_offset(&mut self) {
        self.raw_mut()
            .flags
            .set_flag(WorkFlags::WORK_HAS_WORLD_OFFSET, false);
    }

    /// Sets the playback mode for this slot.
    pub fn set_play_mode(&mut self, mode: PlayMode) {
        self.raw_mut().playMode = mode;
    }

    /// Sets the initial cut index for playback startup.
    pub fn set_start_cut(&mut self, cut: i32) {
        self.raw_mut().startCut = cut;
    }

    /// Sets the release delay frame counter.
    pub fn set_release_delay(&mut self, delay: i32) {
        self.raw_mut().releaseDelay = delay;
    }

    /// Mutable view of the read unit owned by this slot, if allocated.
    pub fn read_unit_mut(&mut self) -> Option<ReadUnitMut<'_>> {
        let ptr = NonNull::new(self.raw_mut().readUnit)?;
        Some(unsafe { ReadUnitMut::new(ptr) })
    }

    /// Mutable view of the playback work owned by this slot, if running.
    pub fn play_work_mut(&mut self) -> Option<PlayWorkMut<'_>> {
        let ptr = NonNull::new(self.raw_mut().playWork)?;
        Some(unsafe { PlayWorkMut::new(ptr) })
    }

    /// Releases resources held by this slot and resets it to empty.
    #[allow(deprecated)]
    pub fn release_and_reset(self) {
        unsafe { Event_Work_ReleaseAndReset(self.ptr.as_ptr()) };
    }
}

/// Borrowed read-only view of the global [`WorkRegistry`].
#[derive(Clone, Copy)]
pub struct EventWorkRegistryRef<'t> {
    ptr: NonNull<WorkRegistry>,
    _token: PhantomData<&'t ()>,
}

impl<'t> EventWorkRegistryRef<'t> {
    /// # Safety
    /// `ptr` must point to the live global `WorkRegistry` for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<WorkRegistry>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn raw(&self) -> &'t WorkRegistry {
        unsafe { self.ptr.as_ref() }
    }

    /// Whether any registered event is currently active.
    pub fn is_event_active(&self) -> bool {
        self.raw().isEventActive.get()
    }

    /// Currently active primary and secondary event identifiers.
    pub fn active_events(&self) -> [EventId; 2] {
        let arr = &self.raw().activeEvents;
        [EventId::from_raw(&arr[0]), EventId::from_raw(&arr[1])]
    }

    /// Pending chained event identifier.
    pub fn pending_event(&self) -> EventId {
        EventId::from_raw(&self.raw().pendingEvent)
    }

    /// Secondary reserved event identifier slot.
    pub fn reserved_event(&self) -> EventId {
        EventId::from_raw(&self.raw().reservedEvent)
    }

    /// Most recently updated event identifier.
    pub fn last_updated_event(&self) -> EventId {
        EventId::from_raw(&self.raw().lastUpdatedEvent)
    }

    /// Currently registered loaded event identifiers.
    pub fn loaded_events(&self) -> [EventId; 8] {
        let loaded = &self.raw().loadedEvents;
        from_fn(|i| EventId::from_raw(&loaded[i]))
    }

    /// Live entity handles tracked across event transitions.
    pub fn tracked_entities(&self) -> &'t [EntityHandle] {
        let reg = self.raw();
        let len = usize::try_from(reg.trackedEntityCount)
            .unwrap_or(0)
            .min(reg.trackedEntities.len());
        &reg.trackedEntities[..len]
    }

    /// GAD room identifier saved before entering an event.
    pub fn saved_gad_room_id(&self) -> u32 {
        self.raw().savedGadRoomId
    }

    /// GAD filter identifier saved before entering an event.
    pub fn saved_gad_filter_no(&self) -> HackingFilter {
        self.raw().savedGadFilterNo
    }
}

/// Borrowed mutable view of the global [`WorkRegistry`].
pub struct EventWorkRegistryMut<'t> {
    ptr: NonNull<WorkRegistry>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> EventWorkRegistryMut<'t> {
    /// # Safety
    /// `ptr` must point to the exclusively borrowed global `WorkRegistry` for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<WorkRegistry>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Read-only view of this work registry.
    pub fn as_ref(&self) -> EventWorkRegistryRef<'_> {
        EventWorkRegistryRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Registers `id` as a loaded event in the registry.
    #[allow(deprecated)]
    pub fn register_loaded_event(&mut self, id: EventId) {
        let mut raw = id.to_raw();
        unsafe { Event_WorkRegistry_RegisterLoadedEvent(self.ptr.as_ptr(), &raw mut raw) };
    }

    /// Unregisters `id` from the loaded event list.
    #[allow(deprecated)]
    pub fn unregister_loaded_event(&mut self, id: EventId) {
        let mut raw = id.to_raw();
        unsafe { Event_WorkRegistry_UnregisterLoadedEvent(self.ptr.as_ptr(), &raw mut raw) };
    }

    /// Clears all entries in the loaded event list.
    #[allow(deprecated)]
    pub fn reset_loaded_events(&mut self) {
        unsafe { Event_WorkRegistry_ResetLoadedEvents(self.ptr.as_ptr()) };
    }

    /// Records `id` as the last updated event.
    #[allow(deprecated)]
    pub fn set_last_updated_event(&mut self, id: EventId) {
        let mut raw = id.to_raw();
        unsafe { Event_WorkRegistry_SetLastUpdatedEvent(self.ptr.as_ptr(), &raw mut raw) };
    }

    /// Chains `next` to play after `target` finishes, falling back to the pending slot.
    #[allow(deprecated)]
    pub fn set_next_event_with_fallback(&mut self, target: EventId, next: EventId) {
        let mut raw_target = target.to_raw();
        let mut raw_next = next.to_raw();
        unsafe {
            Event_WorkRegistry_SetNextEventWithFallback(
                self.ptr.as_ptr(),
                &raw mut raw_target,
                &raw mut raw_next,
            )
        };
    }
}
