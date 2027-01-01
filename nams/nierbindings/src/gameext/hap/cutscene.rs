//! Cutscene actions: `PhaseEventAction`, the HAP action that loads and plays a cutscene.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    hap_PhaseEventAction_ResolveDataIds, hap_PhaseEventAction_clearQueue,
    hap_PhaseEventAction_load, hap_PhaseEventAction_pause, hap_PhaseEventAction_play,
    hap_PhaseEventAction_playImm, hap_PhaseEventAction_playQueued,
    hap_PhaseEventAction_releaseData, hap_PhaseEventAction_resume, hap_PhaseEventAction_stop,
};
use crate::bindings::hap::{
    Action, PhaseEventAction, PhaseEventConnectType, PhaseEventStartType, PhaseEventType, Puid,
    hap_action_state,
};
use crate::game_globals;
use crate::gameext::event::EventId;
use crate::gameext::threads::Scene;

use super::action::{ActionHandle, ActionMut, ActionRef};
use super::system::HapSystem;

/// Borrowed read-only view of a [`PhaseEventAction`].
#[derive(Clone, Copy)]
pub struct PhaseEventActionRef<'t> {
    ptr: NonNull<PhaseEventAction>,
    _token: PhantomData<&'t ()>,
}

impl<'t> PhaseEventActionRef<'t> {
    fn raw(&self) -> &'t PhaseEventAction {
        // SAFETY: `ptr` references a live `PhaseEventAction` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Underlying generic [`ActionRef`] view.
    pub fn action(&self) -> ActionRef<'t> {
        // SAFETY: `Action` is the base subobject at offset 0 of `PhaseEventAction`.
        unsafe { ActionRef::new(self.ptr.cast::<Action>()) }
    }

    /// Authored event number on this action.
    pub fn event_no(&self) -> i32 {
        self.raw().eventNo
    }

    /// Resolved primary event identifier.
    pub fn event_id(&self) -> EventId {
        EventId::from_raw(&self.raw()._assetHandle)
    }

    /// Asset lookup mode (`normal`, `phase`, or `room`).
    pub fn event_type(&self) -> PhaseEventType {
        self.raw().eventType
    }

    /// Automatic loading and playback trigger mode.
    pub fn start_type(&self) -> PhaseEventStartType {
        self.raw().startType
    }

    /// Whether leaving the load area releases preloaded data.
    pub fn release_when_leave_load_area(&self) -> bool {
        self.raw().releaseWhenLeaveLoadArea
    }

    /// Whether the leave-area release check is currently bypassed.
    pub fn override_leave_area_check(&self) -> bool {
        self.raw()._overrideLeaveAreaCheck
    }

    /// Three optional preload `(read_event_type, event_id)` slots.
    pub fn preload_slots(&self) -> [(i32, EventId); 3] {
        let raw = self.raw();
        [
            (raw.readEventType_00, EventId::from_raw(&raw.readEventNo_00)),
            (raw.readEventType_01, EventId::from_raw(&raw.readEventNo_01)),
            (raw.readEventType_02, EventId::from_raw(&raw.readEventNo_02)),
        ]
    }

    /// Whether playback is gated on matching [`Self::sub_phase`].
    pub fn start_specific_sub_phase(&self) -> bool {
        self.raw().startSpecificSubPhase
    }

    /// Sub-phase filter name string.
    pub fn sub_phase(&self) -> String {
        self.raw().subPhase.to_string()
    }

    /// Whether the action has finished executing.
    pub fn is_finished(&self) -> bool {
        self.raw()._isFinished
    }

    /// Transition mode executed before playback starts.
    pub fn connect_type(&self) -> PhaseEventConnectType {
        self.raw().connectType
    }

    /// Walk distance used when [`Self::connect_type`] is walk-in.
    pub fn connect_walk_dist(&self) -> f32 {
        self.raw().connectWalkDist
    }

    /// Caption wait duration used during walk-in connect.
    pub fn connect_walk_caption_wait(&self) -> f32 {
        self.raw().connectWalkCaptionWait
    }

    /// Whether the stop sequence has been triggered on this action.
    pub fn is_stop_sequence_triggered(&self) -> bool {
        self.raw()._stopSequenceTriggered
    }

    /// Whether starting this cutscene closes active message windows and conversations.
    pub fn stops_overlays(&self) -> bool {
        self.raw().bStop
    }

    /// Pre-cutscene fade-to-black duration in seconds.
    pub fn black_time(&self) -> f32 {
        self.raw().blackTime
    }

    /// Total duration of the active black fade timer.
    pub fn black_fade_total_time(&self) -> f32 {
        self.raw()._blackFadeTotalTime
    }

    /// Remaining seconds on the black fade timer.
    pub fn black_fade_timer(&self) -> f32 {
        self.raw()._blackFadeTimer
    }

    /// Pre-cutscene noise overlay duration in seconds.
    pub fn noise_time(&self) -> f32 {
        self.raw().noizeTime
    }

    /// Whether the pre-cutscene noise effect has started.
    pub fn noise_effect_started(&self) -> bool {
        self.raw()._noiseEffectStarted.get()
    }

    /// Total duration of the active noise effect timer.
    pub fn noise_effect_total_time(&self) -> f32 {
        self.raw()._noiseEffectTotalTime
    }

    /// Remaining seconds on the noise effect timer.
    pub fn noise_effect_timer(&self) -> f32 {
        self.raw()._noiseEffectTimer
    }

    /// Active screen fade handle owned by this action, or negative when unused.
    pub fn fade_id(&self) -> i32 {
        self.raw()._fadeID
    }

    /// Whether preloaded cutscene data has been released.
    pub fn is_data_released(&self) -> bool {
        self.raw()._dataReleased
    }

    /// Total wait duration for caption-connect mode.
    pub fn caption_wait_total_time(&self) -> f32 {
        self.raw()._captionWaitTotalTime
    }

    /// Remaining wait timer for caption-connect mode.
    pub fn caption_wait_timer(&self) -> f32 {
        self.raw()._captionWaitTimer
    }

    /// State machine step for caption-connect mode.
    pub fn caption_sequence_state(&self) -> i32 {
        self.raw()._captionSequenceState
    }

    /// Action state prior to the latest transition.
    pub fn previous_state(&self) -> hap_action_state {
        self.raw()._previousState
    }

    /// Whether the gentle start fade is enabled.
    pub fn start_fade(&self) -> bool {
        self.raw().startFade
    }

    /// Phase group checked for [`Self::start_fade`].
    pub fn fade_phase(&self) -> i32 {
        self.raw().fadePhase
    }

    /// Sub-phase name checked for [`Self::start_fade`].
    pub fn fade_sub_phase(&self) -> String {
        self.raw().fadeSubPhase.to_string()
    }

    /// Whether this action currently tracks active cutscene playback.
    pub fn is_playing(&self) -> bool {
        self.raw()._isPlaying.get()
    }

    /// Next linked cutscene action in the chain, if any.
    pub fn next_action(&self) -> Option<PhaseEventActionRef<'t>> {
        let ptr = NonNull::new(self.raw().next)?;
        Some(PhaseEventActionRef {
            ptr,
            _token: PhantomData,
        })
    }
}

/// Borrowed mutable view of a [`PhaseEventAction`].
pub struct PhaseEventActionMut<'t> {
    ptr: NonNull<PhaseEventAction>,
    _token: PhantomData<&'t mut ()>,
}

impl PhaseEventActionMut<'_> {
    /// Read-only view of this cutscene action.
    pub fn as_ref(&self) -> PhaseEventActionRef<'_> {
        PhaseEventActionRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn raw_mut(&mut self) -> &mut PhaseEventAction {
        unsafe { self.ptr.as_mut() }
    }

    /// Sets the authored event number.
    pub fn set_event_no(&mut self, event_no: i32) {
        self.raw_mut().eventNo = event_no;
    }

    /// Sets the asset lookup mode (`normal`, `phase`, or `room`).
    pub fn set_event_type(&mut self, event_type: PhaseEventType) {
        self.raw_mut().eventType = event_type;
    }

    /// Sets the automatic trigger mode.
    pub fn set_start_type(&mut self, start_type: PhaseEventStartType) {
        self.raw_mut().startType = start_type;
    }

    /// Sets whether leaving the load area releases preloaded data.
    pub fn set_release_when_leave_load_area(&mut self, release: bool) {
        self.raw_mut().releaseWhenLeaveLoadArea = release;
    }

    /// Sets the pre-playback connect mode.
    pub fn set_connect_type(&mut self, connect_type: PhaseEventConnectType) {
        self.raw_mut().connectType = connect_type;
    }

    /// Sets the walk-in connect distance.
    pub fn set_connect_walk_dist(&mut self, dist: f32) {
        self.raw_mut().connectWalkDist = dist;
    }

    /// Sets the walk-in connect caption wait duration.
    pub fn set_connect_walk_caption_wait(&mut self, wait: f32) {
        self.raw_mut().connectWalkCaptionWait = wait;
    }

    /// Sets whether starting playback clears active overlays and conversations.
    pub fn set_stops_overlays(&mut self, stop: bool) {
        self.raw_mut().bStop = stop;
    }

    /// Sets the pre-playback fade-to-black duration in seconds.
    pub fn set_black_time(&mut self, seconds: f32) {
        self.raw_mut().blackTime = seconds;
    }

    /// Sets the pre-playback noise overlay duration in seconds.
    pub fn set_noise_time(&mut self, seconds: f32) {
        self.raw_mut().noizeTime = seconds;
    }

    /// Sets whether the gentle start fade is enabled.
    pub fn set_start_fade(&mut self, enabled: bool) {
        self.raw_mut().startFade = enabled;
    }

    /// Sets the phase group checked for [`PhaseEventActionRef::start_fade`].
    pub fn set_fade_phase(&mut self, phase: i32) {
        self.raw_mut().fadePhase = phase;
    }

    /// Recomputes resolved primary and preload [`EventId`] values from the action fields.
    #[allow(deprecated)]
    pub fn resolve_data_ids(&mut self) {
        unsafe { hap_PhaseEventAction_ResolveDataIds(self.ptr.as_ptr()) };
    }

    /// Runs the `LOAD` command on this cutscene action.
    #[allow(deprecated)]
    pub fn load(self) -> bool {
        unsafe { hap_PhaseEventAction_load(self.ptr.as_ptr()) }
    }

    /// Runs the `PLAY` command on this cutscene action.
    #[allow(deprecated)]
    pub fn play(self) -> bool {
        unsafe { hap_PhaseEventAction_play(self.ptr.as_ptr()) }
    }

    /// Runs the immediate `PLAY_IMM` command on this cutscene action.
    #[allow(deprecated)]
    pub fn play_imm(self) -> bool {
        unsafe { hap_PhaseEventAction_playImm(self.ptr.as_ptr()) }
    }

    /// Runs the `PAUSE` command on this cutscene action.
    #[allow(deprecated)]
    pub fn pause(self) -> bool {
        unsafe { hap_PhaseEventAction_pause(self.ptr.as_ptr()) }
    }

    /// Runs the `RESUME` command on this cutscene action.
    #[allow(deprecated)]
    pub fn resume(self) -> bool {
        unsafe { hap_PhaseEventAction_resume(self.ptr.as_ptr()) }
    }

    /// Runs the `STOP` command on this cutscene action.
    #[allow(deprecated)]
    pub fn stop(self) -> bool {
        unsafe { hap_PhaseEventAction_stop(self.ptr.as_ptr()) }
    }

    /// Releases preloaded event data when not blocked by active playback states.
    #[allow(deprecated)]
    pub fn release_data(self) -> bool {
        unsafe { hap_PhaseEventAction_releaseData(self.ptr.as_ptr()) }
    }
}

impl<'t> ActionRef<'t> {
    /// Views this action as a [`PhaseEventActionRef`] when it is a cutscene action.
    pub fn as_phase_event(self) -> Option<PhaseEventActionRef<'t>> {
        let cutscene = self.downcast::<PhaseEventAction>()?;
        Some(PhaseEventActionRef {
            ptr: NonNull::from(cutscene),
            _token: PhantomData,
        })
    }
}

impl ActionMut<'_> {
    /// Views this action as a mutable [`PhaseEventActionMut`] when it is a cutscene action.
    pub fn as_phase_event(&mut self) -> Option<PhaseEventActionMut<'_>> {
        let ptr = self.class_ptr::<PhaseEventAction>()?;
        Some(PhaseEventActionMut {
            ptr,
            _token: PhantomData,
        })
    }

    /// Runs the `STOP` command of a cutscene action: the playing event is stopped and its skip is
    /// requested, as when a list sends the command. `false` unless the action is a cutscene
    /// action that plays or is paused. Consumes the view, since the command sets and signals the
    /// action's state.
    #[allow(deprecated)]
    pub fn stop_cutscene(self) -> bool {
        let Some(cutscene) = self.class_ptr::<PhaseEventAction>() else {
            return false;
        };
        // SAFETY: the action is live and of that class, and `&mut Scene` is held; no reference
        // into HAP memory exists during the call.
        unsafe { hap_PhaseEventAction_stop(cutscene.as_ptr()) }
    }
}

/// Returns the queued cutscene action PUIDs waiting in the global phase event queue.
pub fn phase_event_queue(_scene: &Scene<'_>) -> Vec<Puid> {
    game_globals().g_PhaseEventActionQueue.as_slice().to_vec()
}

/// Clears all pending cutscene action PUIDs from the global phase event queue.
#[allow(deprecated)]
pub fn clear_phase_event_queue(_scene: &mut Scene<'_>) {
    unsafe { hap_PhaseEventAction_clearQueue() };
}

/// Dequeues and starts the next cutscene action in the global phase event queue.
#[allow(deprecated)]
pub fn play_queued_phase_event(_scene: &mut Scene<'_>) {
    unsafe { hap_PhaseEventAction_playQueued() };
}

/// Sends `STOP` to every cutscene action that plays or is paused, and returns how many took it.
pub fn skip_cutscenes(scene: &mut Scene<'_>) -> usize {
    let cutscenes: Vec<u32> = HapSystem::get(&*scene)
        .actions()
        .filter(|action| action.downcast::<PhaseEventAction>().is_some())
        .map(|action| action.id())
        .collect();
    cutscenes
        .into_iter()
        .filter(|&id| {
            ActionHandle::new(id)
                .get_mut(scene)
                .is_some_and(ActionMut::stop_cutscene)
        })
        .count()
}
