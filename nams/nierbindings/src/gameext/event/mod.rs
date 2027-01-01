//! Cutscene event playback, work slots, scene data, and sequence track wrappers.

#![deny(unsafe_op_in_unsafe_fn)]

pub mod play_work;
pub mod read_unit;
pub mod scene_data;
pub mod seq;
pub mod work;

use std::ffi::CString;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::BOOL;
use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};
use crate::bindings::Event::{
    ActorSpawnParam, CameraFrame, DataId, DataIdType, EaseType, MoviePauseRequest, PlayMode,
    ProgressFlags, Work, WorkFlags,
};
use crate::bindings::Hw::FILTER_MODE;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::Behavior;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Event_AreAllWorksIdle, Event_DataId_GetCurrentCut, Event_DataId_GetCurrentCutFrame,
    Event_DataId_GetCurrentFrame, Event_DataId_GetMovieHandleId, Event_DataId_GetPlayWork,
    Event_DataId_GetTotalFrames, Event_DataId_HasPendingNextEvent,
    Event_DataId_Init, Event_DataId_IsCompleted, Event_DataId_IsFinished,
    Event_DataId_IsFullyReady, Event_DataId_IsGameplayEvent, Event_DataId_IsLoadedOrRunning,
    Event_DataId_IsLoading, Event_DataId_IsRunning, Event_DataId_JumpToCut, Event_DataId_Load,
    Event_DataId_LoadSubEvent, Event_DataId_Play, Event_DataId_Release, Event_Ease,
    Event_EaseInCosine, Event_EaseOutSine, Event_EvalCardinalSpline, Event_FindActorBehavior,
    Event_ForceStopAllWorks, Event_FormatDebugPath, Event_GetDebugModeFlags,
    Event_GetDefaultCutFrameRate, Event_GetFilterMode, Event_GetFrameStep,
    Event_GetRunningDataIdByIndex, Event_GetRunningWorkCount, Event_HasActiveNonSubEvent,
    Event_IsAnyWorkSkipDisabled, Event_RequestSkipRunningWorks, Event_SetControlledPlayerSuspended,
    Event_SetDualMotorVibration, Event_SetNextEventId, Event_SetPlayerInput, Event_SetStopped,
    Event_StopAllWorks, Event_StopVibration, RequestEventSkip,
};
use crate::gameext::hw::movie::MovieHandle;
use crate::gameext::threads::Scene;
use crate::{CCharArrayExt, CStrPtr, c_char, game_globals, zeroed_unchecked};

pub use play_work::{
    ActorModuleMut, ActorModuleRef, ActorSlotMut, ActorSlotRef, AttachActorModuleRef, BgmModuleRef,
    CameraModuleMut, CameraModuleRef, CameraSlotMut, CameraSlotRef, ControlModuleRef,
    DebugControlMut, DebugControlRef, EffectModuleRef, GraphicModuleMut, GraphicModuleRef,
    ModelControlModuleRef, MoveModuleRef, PlayWorkMut, PlayWorkRef, ProgressModuleMut,
    ProgressModuleRef, ScrModuleRef, SeModuleRef, StateModuleMut, StateModuleRef, UiModuleRef,
    VibModuleRef,
};
pub use read_unit::{
    ObjReadListRef, ReadUnitDebugMut, ReadUnitDebugRef, ReadUnitExternalMut, ReadUnitExternalRef,
    ReadUnitKind, ReadUnitMut, ReadUnitNormMut, ReadUnitNormRef, ReadUnitRef,
};
pub use scene_data::{
    ActorDataMut, ActorDataRef, BgmDataMut, BgmDataRef, CameraDataMut, CameraDataRef,
    ControlDataMut, ControlDataRef, CutDataMut, CutDataRef, EffectDataMut, EffectDataRef,
    GraphicDataMut, GraphicDataRef, ModelControlDataMut, ModelControlDataRef, MoveDataMut,
    MoveDataRef, SceneDataMut, SceneDataRef, ScrDataMut, ScrDataRef, SeDataMut, SeDataRef,
    StateDataMut, StateDataRef, UiDataMut, UiDataRef, VibDataMut, VibDataRef,
};
pub use seq::{
    CameraSeqView, CameraSeqViewMut, ControlSeqView, ControlSeqViewMut, GraphicSeqView,
    GraphicSeqViewMut, ModelControlSeqView, ModelControlSeqViewMut, ScrSeqView, ScrSeqViewMut,
};
pub use work::{EventWorkMut, EventWorkRef, EventWorkRegistryMut, EventWorkRegistryRef};

const FORMAT_PATH_BUF_LEN: usize = 260;
const EVENT_NO_FILTER_OVERRIDE_A: i32 = 0xf130;
const EVENT_NO_FILTER_OVERRIDE_B: i32 = 0xf140;

impl PartialEq for DataId {
    fn eq(&self, other: &Self) -> bool {
        self.assetType == other.assetType
            && self.eventNo == other.eventNo
            && self.phase == other.phase
    }
}

impl Eq for DataId {}

impl DataId {
    /// Builds a raw event identifier from its three components.
    pub const fn from_parts(asset_type: DataIdType, event_no: i32, phase: i32) -> Self {
        // SAFETY: `DataId` consists solely of three plain 32-bit fields.
        let mut raw: Self = unsafe { zeroed_unchecked() };
        raw.assetType = asset_type;
        raw.eventNo = event_no;
        raw.phase = phase;
        raw
    }

    /// Empty event identifier with zeroed event and phase numbers.
    pub const fn empty() -> Self {
        Self::from_parts(DataIdType::NONE, 0, 0)
    }

    /// Invalid sentinel event identifier.
    pub const fn invalid() -> Self {
        Self::from_parts(DataIdType::NONE, -1, -1)
    }

    /// Copies the event identifier fields by value.
    pub const fn copied(&self) -> Self {
        Self::from_parts(self.assetType, self.eventNo, self.phase)
    }

    /// Whether this identifier classifies as a gameplay event.
    pub fn classify_gameplay_event(&self) -> bool {
        if self.assetType != DataIdType::EVENT {
            return false;
        }
        let low_nibble = (self.eventNo as u32) & 0xf;
        low_nibble != 1 && low_nibble != 6
    }

    /// Whether this identifier references a room or phase event.
    pub fn is_soft_event(&self) -> bool {
        u32::from(self.assetType).wrapping_sub(1) <= 1
    }

    /// Whether this identifier triggers a graphic filter override.
    pub fn is_filter_override_event(&self) -> bool {
        self.assetType == DataIdType::PHASE_EVENT
            && (self.eventNo == EVENT_NO_FILTER_OVERRIDE_A
                || self.eventNo == EVENT_NO_FILTER_OVERRIDE_B)
    }

    /// Maps this event identifier to its effect container identifier.
    pub fn effect_container_id(&self) -> EffectContainerId {
        match self.assetType {
            DataIdType::EVENT => EffectContainerId {
                kind: EffectContainerKind::EVENT,
                id: self.eventNo,
            },
            DataIdType::ROOM_EVENT => EffectContainerId {
                kind: EffectContainerKind::EVENT,
                id: ((((self.phase as u32) | 0x1000) << 16) | (self.eventNo as u32)) as i32,
            },
            DataIdType::PHASE_EVENT => EffectContainerId {
                kind: EffectContainerKind::EVENT,
                id: ((((self.phase as u32) | 0x2000) << 16) | (self.eventNo as u32)) as i32,
            },
            _ => EffectContainerId {
                kind: EffectContainerKind::NONE,
                id: 0,
            },
        }
    }
}

/// Extension helpers for [`ProgressFlags`].
pub trait ProgressFlagsExt {
    /// Whether playback has finished or been forced to stop.
    fn is_stopped(self) -> bool;

    /// Whether playback was seeked or jumped between cuts.
    fn is_seeked(self) -> bool;

    /// Marks a pending cut jump request.
    fn set_jump_pending(&mut self);
}

const PROG_BIT_JUMP_PENDING: u32 = 0x1;

impl ProgressFlagsExt for ProgressFlags {
    fn is_stopped(self) -> bool {
        self.contains(Self::PROG_FINISHED) || self.contains(Self::PROG_FORCE_STOP)
    }

    fn is_seeked(self) -> bool {
        self.contains(Self::PROG_SEEKED) || self.contains(Self::PROG_CUT_JUMPED)
    }

    fn set_jump_pending(&mut self) {
        // SAFETY: `0x1` is the cut-jump pending flag bit on `ProgressFlags`.
        *self = unsafe { Self::new_unchecked(u32::from(*self) | PROG_BIT_JUMP_PENDING) };
    }
}

impl CameraFrame {
    /// Copies all camera frame components by value.
    pub const fn copied(&self) -> Self {
        // SAFETY: `CameraFrame` consists solely of plain float and vector fields.
        let mut out: Self = unsafe { zeroed_unchecked() };
        out.eye = self.eye;
        out.target = self.target;
        out.up = self.up;
        out.roll = self.roll;
        out.fov = self.fov;
        out
    }
}

/// Extension helpers for [`WorkFlags`].
pub trait WorkFlagsExt {
    /// Whether the work slot is active and not shadowed by another slot.
    fn is_active_unshadowed(self) -> bool;
}

impl WorkFlagsExt for WorkFlags {
    fn is_active_unshadowed(self) -> bool {
        self.contains(Self::WORK_ACTIVE) && !self.contains(Self::WORK_SHADOWED)
    }
}

/// Extension helpers for [`PlayMode`].
pub trait PlayModeExt {
    /// Whether this playback mode represents a primary non-sub event.
    fn is_non_sub(self) -> bool;
}

impl PlayModeExt for PlayMode {
    fn is_non_sub(self) -> bool {
        (u32::from(self) & !u32::from(Self::PLAY_SUB_EVENT)) == u32::from(Self::PLAY_NORMAL)
    }
}

/// Identifier of a standalone, room, or phase cutscene event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EventId {
    asset_type: DataIdType,
    event_no: i32,
    phase: i32,
}

impl EventId {
    /// Standalone event identifier (`evXXXX`).
    pub const fn event(event_no: i32) -> Self {
        Self {
            asset_type: DataIdType::EVENT,
            event_no,
            phase: -1,
        }
    }

    /// Room-scoped event identifier (`rXXXevXXXX`).
    pub const fn room_event(room: i32, event_no: i32) -> Self {
        Self {
            asset_type: DataIdType::ROOM_EVENT,
            event_no,
            phase: room,
        }
    }

    /// Phase-scoped event identifier (`pXXXevXXXX`).
    pub const fn phase_event(phase: i32, event_no: i32) -> Self {
        Self {
            asset_type: DataIdType::PHASE_EVENT,
            event_no,
            phase,
        }
    }

    /// Empty sentinel event identifier.
    pub const fn none() -> Self {
        Self {
            asset_type: DataIdType::NONE,
            event_no: -1,
            phase: -1,
        }
    }

    /// Builds an [`EventId`] by running `Event::DataId::Init`.
    #[allow(deprecated)]
    pub fn init(asset_type: DataIdType, event_no: i32, phase: i32) -> Self {
        // SAFETY: `DataId` is plain integer fields initialized immediately by `Event_DataId_Init`.
        let mut raw: DataId = unsafe { zeroed_unchecked() };
        unsafe { Event_DataId_Init(&raw mut raw, asset_type, event_no, phase) };
        Self::from_raw(&raw)
    }

    /// Wraps a raw [`DataId`].
    pub const fn from_raw(raw: &DataId) -> Self {
        Self {
            asset_type: raw.assetType,
            event_no: raw.eventNo,
            phase: raw.phase,
        }
    }

    /// Converts back into a raw [`DataId`].
    pub const fn to_raw(self) -> DataId {
        // SAFETY: `DataId` consists solely of three plain 32-bit fields.
        let mut raw: DataId = unsafe { zeroed_unchecked() };
        raw.assetType = self.asset_type;
        raw.eventNo = self.event_no;
        raw.phase = self.phase;
        raw
    }

    /// Asset kind of this identifier.
    pub const fn asset_type(self) -> DataIdType {
        self.asset_type
    }

    /// Numeric event number.
    pub const fn event_no(self) -> i32 {
        self.event_no
    }

    /// Owning phase or room identifier, or `-1` for standalone events.
    pub const fn phase(self) -> i32 {
        self.phase
    }

    /// Whether this identifier refers to a concrete event rather than the empty sentinel.
    pub fn is_valid(self) -> bool {
        self.asset_type != DataIdType::NONE && self.event_no >= 0
    }

    /// Whether this identifier classifies as a gameplay event.
    #[allow(deprecated)]
    pub fn is_gameplay_event(self) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_IsGameplayEvent(&raw mut raw) }.get()
    }

    /// Default authored cut frame rate for this event.
    #[allow(deprecated)]
    pub fn default_cut_frame_rate(self) -> u8 {
        let mut raw = self.to_raw();
        unsafe { Event_GetDefaultCutFrameRate(&raw mut raw) }
    }

    /// Formats a debug asset path with `root_path` and `suffix`.
    #[allow(deprecated)]
    pub fn format_debug_path(self, root_path: &str, suffix: &str) -> Option<String> {
        let c_root = CString::new(root_path).ok()?;
        let c_suffix = CString::new(suffix).ok()?;
        let mut raw = self.to_raw();
        let mut buf: [c_char; FORMAT_PATH_BUF_LEN] = [0; FORMAT_PATH_BUF_LEN];
        unsafe {
            Event_FormatDebugPath(
                buf.as_mut_ptr().cast(),
                FORMAT_PATH_BUF_LEN as u64,
                c_root.as_cptr(),
                &raw mut raw,
                c_suffix.as_cptr(),
            )
        };
        Some(buf.to_string_acp())
    }

    /// Requests asynchronous loading of this event.
    #[allow(deprecated)]
    pub fn load(self, _scene: &mut Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_Load(&raw mut raw) }.get()
    }

    /// Requests asynchronous loading of this event as a sub-event.
    #[allow(deprecated)]
    pub fn load_sub_event(self, _scene: &mut Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_LoadSubEvent(&raw mut raw) }.get()
    }

    /// Starts playback of this event.
    #[allow(deprecated)]
    pub fn play(self, _scene: &mut Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_Play(&raw mut raw) }.get()
    }

    /// Releases this event's work slot and loaded data.
    #[allow(deprecated)]
    pub fn release(self, _scene: &mut Scene<'_>) {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_Release(&raw mut raw) };
    }

    /// Chains `next` to start automatically when this event finishes.
    #[allow(deprecated)]
    pub fn set_next_event(self, next: EventId, _scene: &mut Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        let mut raw_next = next.to_raw();
        unsafe { Event_SetNextEventId(&raw mut raw, &raw mut raw_next) }.get()
    }

    /// Seeks an active playback of this event to `cut_idx` and `frame`.
    #[allow(deprecated)]
    pub fn jump_to_cut(self, cut_idx: i32, frame: f32, _scene: &mut Scene<'_>) {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_JumpToCut(&raw mut raw, cut_idx, frame) };
    }

    /// Whether this event is currently loading.
    #[allow(deprecated)]
    pub fn is_loading(self, _scene: &Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_IsLoading(&raw mut raw) }.get()
    }

    /// Whether this event is loaded or running.
    #[allow(deprecated)]
    pub fn is_loaded_or_running(self, _scene: &Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_IsLoadedOrRunning(&raw mut raw) }.get()
    }

    /// Whether all files and actors for this event are ready for playback.
    #[allow(deprecated)]
    pub fn is_fully_ready(self, _scene: &Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_IsFullyReady(&raw mut raw) }.get()
    }

    /// Whether this event is currently running.
    #[allow(deprecated)]
    pub fn is_running(self, _scene: &Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_IsRunning(&raw mut raw) }.get()
    }

    /// Whether this event has reached its end condition.
    #[allow(deprecated)]
    pub fn is_finished(self, _scene: &Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_IsFinished(&raw mut raw) }.get()
    }

    /// Whether this event has completed playback and teardown.
    #[allow(deprecated)]
    pub fn is_completed(self, _scene: &Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_IsCompleted(&raw mut raw) }.get()
    }

    /// Whether a follow-up event is queued to chain after this event.
    #[allow(deprecated)]
    pub fn has_pending_next_event(self, _scene: &Scene<'_>) -> bool {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_HasPendingNextEvent(&raw mut raw) }.get()
    }

    /// Current cut index of this running event, or negative when inactive.
    #[allow(deprecated)]
    pub fn current_cut(self, _scene: &Scene<'_>) -> i32 {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_GetCurrentCut(&raw mut raw) }
    }

    /// Current frame within the active cut.
    #[allow(deprecated)]
    pub fn current_cut_frame(self, _scene: &Scene<'_>) -> f32 {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_GetCurrentCutFrame(&raw mut raw) }
    }

    /// Current cumulative playback frame of this event.
    #[allow(deprecated)]
    pub fn current_frame(self, _scene: &Scene<'_>) -> f32 {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_GetCurrentFrame(&raw mut raw) }
    }

    /// Total frame count across all cuts of this event.
    #[allow(deprecated)]
    pub fn total_frames(self, _scene: &Scene<'_>) -> i32 {
        let mut raw = self.to_raw();
        unsafe { Event_DataId_GetTotalFrames(&raw mut raw) }
    }

    /// Associated movie handle for this event, if any.
    #[allow(deprecated)]
    pub fn movie_handle(self, _scene: &Scene<'_>) -> Option<MovieHandle> {
        let mut raw = self.to_raw();
        MovieHandle::new(unsafe { Event_DataId_GetMovieHandleId(&raw mut raw) })
    }

    /// Parsed scene data for this event, if loaded.
    pub fn scene_data<'t>(self, _scene: &'t Scene<'_>) -> Option<SceneDataRef<'t>> {
        let raw = self.to_raw();
        // SAFETY: guarded by the borrowed scene token.
        let work = unsafe { Work::find_active_mut(&raw) }?;
        let read_unit = work.readUnit;
        if read_unit.is_null() {
            return None;
        }
        // SAFETY: live work slot owns an initialized `ReadUnit` with `vGetSceneData`.
        let ptr = NonNull::new(unsafe { ((*(*read_unit).vt).vGetSceneData)(read_unit) })?;
        Some(unsafe { SceneDataRef::new(ptr) })
    }

    /// Mutable parsed scene data for this event, if loaded.
    pub fn scene_data_mut<'t>(self, _scene: &'t mut Scene<'_>) -> Option<SceneDataMut<'t>> {
        let raw = self.to_raw();
        // SAFETY: guarded by the exclusive scene token.
        let work = unsafe { Work::find_active_mut(&raw) }?;
        let read_unit = work.readUnit;
        if read_unit.is_null() {
            return None;
        }
        // SAFETY: live work slot owns an initialized `ReadUnit` with `vGetSceneData`.
        let ptr = NonNull::new(unsafe { ((*(*read_unit).vt).vGetSceneData)(read_unit) })?;
        Some(unsafe { SceneDataMut::new(ptr) })
    }

    /// Active playback work for this event matching `debug_count`.
    #[allow(deprecated)]
    pub fn play_work<'t>(self, debug_count: i32, _scene: &'t Scene<'_>) -> Option<PlayWorkRef<'t>> {
        let mut raw = self.to_raw();
        let ptr = NonNull::new(unsafe { Event_DataId_GetPlayWork(&raw mut raw, debug_count) })?;
        Some(unsafe { PlayWorkRef::new(ptr) })
    }

    /// Mutable active playback work for this event matching `debug_count`.
    #[allow(deprecated)]
    pub fn play_work_mut<'t>(
        self,
        debug_count: i32,
        _scene: &'t mut Scene<'_>,
    ) -> Option<PlayWorkMut<'t>> {
        let mut raw = self.to_raw();
        let ptr = NonNull::new(unsafe { Event_DataId_GetPlayWork(&raw mut raw, debug_count) })?;
        Some(unsafe { PlayWorkMut::new(ptr) })
    }

    /// Looks up a live actor [`Behavior`] bound to this running event.
    #[allow(deprecated)]
    pub fn find_actor_behavior<'t>(
        self,
        obj_id: eObj,
        sub_no: i32,
        _scene: &'t Scene<'_>,
    ) -> Option<&'t Behavior> {
        let mut raw = self.to_raw();
        unsafe { Event_FindActorBehavior(obj_id, sub_no, &raw mut raw).as_ref() }
    }

    /// Looks up a mutable live actor [`Behavior`] bound to this running event.
    #[allow(deprecated)]
    pub fn find_actor_behavior_mut<'t>(
        self,
        obj_id: eObj,
        sub_no: i32,
        _scene: &'t mut Scene<'_>,
    ) -> Option<&'t mut Behavior> {
        let mut raw = self.to_raw();
        unsafe { Event_FindActorBehavior(obj_id, sub_no, &raw mut raw).as_mut() }
    }
}

/// Read-only view of the cutscene event system, scoped to the scene thread.
#[derive(Clone, Copy)]
pub struct EventSystemRef<'t> {
    _scene: PhantomData<&'t ()>,
}

impl<'t> EventSystemRef<'t> {
    /// Borrows the event system for read-only inspection on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            _scene: PhantomData,
        }
    }

    /// Whether the event subsystem is currently active.
    pub fn is_system_active(&self) -> bool {
        game_globals().g_EventSystemActive.get()
    }

    /// Whether global event playback is currently paused/stopped.
    pub fn is_stopped(&self) -> bool {
        game_globals().g_EventStopped.get()
    }

    /// Whether every event work slot is empty and idle.
    #[allow(deprecated)]
    pub fn are_all_idle(&self) -> bool {
        unsafe { Event_AreAllWorksIdle() }.get()
    }

    /// Whether any running event work currently disables cutscene skipping.
    #[allow(deprecated)]
    pub fn is_any_skip_disabled(&self) -> bool {
        unsafe { Event_IsAnyWorkSkipDisabled() }.get()
    }

    /// Whether a running primary (non-sub-event) cutscene is active.
    #[allow(deprecated)]
    pub fn has_active_non_sub_event(&self) -> bool {
        unsafe { Event_HasActiveNonSubEvent() }.get()
    }

    /// Number of currently running event works.
    #[allow(deprecated)]
    pub fn running_count(&self) -> usize {
        usize::try_from(unsafe { Event_GetRunningWorkCount() }).unwrap_or(0)
    }

    /// Event identifier of the running work at `index`.
    #[allow(deprecated)]
    pub fn running_id(&self, index: usize) -> Option<EventId> {
        let raw_idx = i32::try_from(index).ok()?;
        let ptr = unsafe { Event_GetRunningDataIdByIndex(raw_idx) };
        let id = unsafe { ptr.as_ref() }?;
        Some(EventId::from_raw(id))
    }

    /// Identifiers of all currently running events.
    pub fn running_ids(&self) -> Vec<EventId> {
        (0..self.running_count())
            .filter_map(|idx| self.running_id(idx))
            .collect()
    }

    /// Graphic filter mode requested by active cutscenes.
    #[allow(deprecated)]
    pub fn filter_mode(&self) -> FILTER_MODE {
        unsafe { Event_GetFilterMode() }
    }

    /// Base timeline frame step for the current frame.
    #[allow(deprecated)]
    pub fn frame_step(&self) -> i32 {
        unsafe { Event_GetFrameStep() }
    }

    /// Active debug mode flag bits.
    #[allow(deprecated)]
    pub fn debug_mode_flags(&self) -> i32 {
        unsafe { Event_GetDebugModeFlags() }
    }

    /// Reference count of active effect isolation scopes.
    pub fn effect_isolate_ref_count(&self) -> i32 {
        *game_globals().g_EventEffectIsolateRefCount
    }

    /// Reference count of active effect un-isolation scopes.
    pub fn effect_unisolate_ref_count(&self) -> i32 {
        *game_globals().g_EventEffectUnisolateRefCount
    }

    /// Active per-category event reference counts.
    pub fn category_ref_counts(&self) -> [i32; 4] {
        *game_globals().g_EventCategoryRefCount
    }

    /// Default spawn parameter template for event actors.
    pub fn default_actor_spawn_param(&self) -> &'t ActorSpawnParam {
        &game_globals().g_DefaultEventActorSpawnParam
    }

    /// Pending delayed movie pause requests.
    pub fn movie_pause_queue(&self) -> &'t [MoviePauseRequest; 4] {
        &game_globals().g_MoviePauseQueue
    }

    /// Read-only view of the global event work registry.
    pub fn registry(&self) -> EventWorkRegistryRef<'t> {
        let ptr = NonNull::from(&*game_globals().g_EventWorkRegistry);
        unsafe { EventWorkRegistryRef::new(ptr) }
    }

    /// Currently focused active event work, if any.
    pub fn active_work(&self) -> Option<EventWorkRef<'t>> {
        let ptr = NonNull::new(*game_globals().g_ActiveEventWork)?;
        Some(unsafe { EventWorkRef::new(ptr) })
    }

    /// Event work slot at `index` in `0..8`.
    pub fn work(&self, index: usize) -> Option<EventWorkRef<'t>> {
        let slot = game_globals().g_EventWorks.get(index)?;
        Some(unsafe { EventWorkRef::new(NonNull::from(slot)) })
    }

    /// Iterates over all eight event work slots.
    pub fn works(&self) -> impl Iterator<Item = EventWorkRef<'t>> + 't {
        let copy = *self;
        (0..8).filter_map(move |idx| copy.work(idx))
    }

    /// Iterates over currently active event work slots.
    pub fn active_works(&self) -> impl Iterator<Item = EventWorkRef<'t>> + 't {
        self.works()
            .filter(|work| work.flags().contains(WorkFlags::WORK_ACTIVE))
    }

    /// Work slots currently queued for asynchronous loading.
    pub fn loading_queue(&self) -> Vec<EventWorkRef<'t>> {
        game_globals()
            .g_EventLoadingQueue
            .as_slice()
            .iter()
            .filter_map(|&ptr| NonNull::new(ptr))
            .map(|ptr| unsafe { EventWorkRef::new(ptr) })
            .collect()
    }
}

/// Mutable view of the cutscene event system, scoped to the scene thread.
pub struct EventSystemMut<'t> {
    _scene: PhantomData<&'t mut ()>,
}

impl<'t> EventSystemMut<'t> {
    /// Borrows the event system for mutation on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            _scene: PhantomData,
        }
    }

    /// Read-only view of the event system.
    pub fn as_ref(&self) -> EventSystemRef<'_> {
        EventSystemRef {
            _scene: PhantomData,
        }
    }

    /// Mutable view of the global event work registry.
    pub fn registry_mut(&mut self) -> EventWorkRegistryMut<'_> {
        let ptr = NonNull::from(&mut *game_globals().g_EventWorkRegistry);
        unsafe { EventWorkRegistryMut::new(ptr) }
    }

    /// Mutable view of the currently focused active event work, if any.
    pub fn active_work_mut(&mut self) -> Option<EventWorkMut<'_>> {
        let ptr = NonNull::new(*game_globals().g_ActiveEventWork)?;
        Some(unsafe { EventWorkMut::new(ptr) })
    }

    /// Mutable view of the event work slot at `index` in `0..8`.
    pub fn work_mut(&mut self, index: usize) -> Option<EventWorkMut<'_>> {
        let slot = game_globals().g_EventWorks.get_mut(index)?;
        Some(unsafe { EventWorkMut::new(NonNull::from(slot)) })
    }

    /// Pauses or resumes global cutscene event playback.
    #[allow(deprecated)]
    pub fn set_stopped(&mut self, stop: bool) {
        unsafe { Event_SetStopped(BOOL::from(stop)) };
    }

    /// Requests skipping all running event works; `force` ignores skip-disabled flags.
    #[allow(deprecated)]
    pub fn request_skip(&mut self, force: bool) {
        unsafe { Event_RequestSkipRunningWorks(BOOL::from(force)) };
    }

    /// Triggers the standard user skip flow for the active event.
    #[allow(deprecated)]
    pub fn request_event_skip(&mut self) {
        unsafe { RequestEventSkip() };
    }

    /// Gracefully stops all active event works.
    #[allow(deprecated)]
    pub fn stop_all(&mut self) {
        unsafe { Event_StopAllWorks() };
    }

    /// Immediately force-stops all active event works.
    #[allow(deprecated)]
    pub fn force_stop_all(&mut self) {
        unsafe { Event_ForceStopAllWorks() };
    }

    /// Stops active cutscene controller vibration.
    #[allow(deprecated)]
    pub fn stop_vibration(&mut self) {
        unsafe { Event_StopVibration() };
    }

    /// Starts dual-motor controller vibration for `duration` frames.
    #[allow(deprecated)]
    pub fn set_dual_motor_vibration(&mut self, low_freq: f32, high_freq: f32, duration: i32) {
        unsafe { Event_SetDualMotorVibration(low_freq, high_freq, duration) };
    }

    /// Enables or disables player input from cutscene control logic.
    #[allow(deprecated)]
    pub fn set_player_input(&mut self, enable: bool) {
        unsafe { Event_SetPlayerInput(BOOL::from(enable)) };
    }

    /// Suspends or resumes the controlled player entity.
    #[allow(deprecated)]
    pub fn set_controlled_player_suspended(&mut self, suspended: bool) {
        unsafe { Event_SetControlledPlayerSuspended(i32::from(suspended)) };
    }
}

/// Evaluates an event timeline easing curve for normalized time `t`.
#[allow(deprecated)]
pub fn ease(ease_type: EaseType, t: f32, power: f32, bias: f32) -> f32 {
    unsafe { Event_Ease(i32::from(ease_type.to_repr()), t, power, bias) }
}

/// Evaluates the cosine ease-in curve at `t` with curve `strength`.
#[allow(deprecated)]
pub fn ease_in_cosine(t: f32, strength: f32) -> f32 {
    unsafe { Event_EaseInCosine(t, strength) }
}

/// Evaluates the sine ease-out curve at `t` with curve `strength`.
#[allow(deprecated)]
pub fn ease_out_sine(t: f32, strength: f32) -> f32 {
    unsafe { Event_EaseOutSine(t, strength) }
}

/// Evaluates a 1D cardinal spline across `(p0, p1, p2, p3)` at `t` with `tension`.
#[allow(deprecated)]
pub fn eval_cardinal_spline(
    p0: f32,
    p1: f32,
    p2: f32,
    p3: f32,
    tension: f32,
    t: f32,
) -> f32 {
    unsafe { Event_EvalCardinalSpline(p0, p1, p2, p3, tension, t) }
}
