//! Parsed cutscene scene data and typed track data holders.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;
use std::slice;

use crate::HasVTable;
use crate::bindings::Animation::Motion::MotHeader;
use crate::bindings::Event::{
    ActorDataHolder, ActorObjEntry, ActorSeq, AttachData, AttachObj, AttachPart, BgmDataHolder,
    BgmSeq, CameraDataHolder, CameraSeq, ControlDataHolder, ControlSeq, CutDataHolder,
    DataHolderBase, EffectDataHolder, EffectSeq, GraphicDataHolder, GraphicSeq,
    ModelControlDataHolder, ModelControlSeq, MoveDataHolder, MoveSeq, OffsetData, SceneData,
    ScrDataHolder, ScrSeq, SeDataHolder, SeSeq, SeqBase, SeqDataHolder, SoundParam,
    StateDataHolder, StateSettings, UiDataHolder, UiSeq, VibDataHolder, VibSeq,
};
use crate::bindings::app::Enums::eObj;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Event_ActorDataHolder_FindActorIndex, Event_ActorDataHolder_FindEventMot,
    Event_CameraDataHolder_FindCameraMot, Event_CutDataHolder_Convert30FpsTo60Fps,
    Event_CutDataHolder_RebuildCumulativeFrames, Event_SceneData_ClampLaunch,
    Event_SceneData_IsLaunchInRange, Event_SceneData_ResolveLaunches, Event_SceneData_Unload,
    Event_SceneData_UnloadEffectsAndAudio, Sound_AcquireEventStateRef,
};
use crate::gameext::hw::movie::MovieHandle;

use super::EventId;

unsafe fn raw_slice<'a, T>(ptr: *mut T, count: i32) -> &'a [T] {
    let Ok(len) = usize::try_from(count) else {
        return &[];
    };
    if len == 0 || ptr.is_null() {
        return &[];
    }
    // SAFETY: caller ensures `ptr` points to `len` initialized `T` elements alive for `'a`.
    unsafe { slice::from_raw_parts(ptr, len) }
}

unsafe fn raw_slice_mut<'a, T>(ptr: *mut T, count: i32) -> &'a mut [T] {
    let Ok(len) = usize::try_from(count) else {
        return &mut [];
    };
    if len == 0 || ptr.is_null() {
        return &mut [];
    }
    // SAFETY: caller ensures `ptr` points to `len` exclusively borrowed `T` elements for `'a`.
    unsafe { slice::from_raw_parts_mut(ptr, len) }
}

unsafe fn raw_bytes<'a>(ptr: *mut (), size: u64) -> Option<&'a [u8]> {
    let len = usize::try_from(size).ok()?;
    if ptr.is_null() || len == 0 {
        return None;
    }
    // SAFETY: caller ensures `ptr` points to `len` readable bytes alive for `'a`.
    Some(unsafe { slice::from_raw_parts(ptr.cast::<u8>(), len) })
}

/// Borrowed read-only view of parsed cutscene [`SceneData`].
#[derive(Clone, Copy)]
pub struct SceneDataRef<'t> {
    ptr: NonNull<SceneData>,
    _token: PhantomData<&'t ()>,
}

impl<'t> SceneDataRef<'t> {
    /// # Safety
    /// `ptr` must point to a live `SceneData` for the duration of `'t`.
    pub(super) unsafe fn new(ptr: NonNull<SceneData>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn raw(&self) -> &'t SceneData {
        // SAFETY: `ptr` is valid for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Event identifier associated with this scene data.
    pub fn id(&self) -> EventId {
        EventId::from_raw(&self.raw().id)
    }

    /// Associated movie playback handle, if any.
    pub fn movie_handle(&self) -> Option<MovieHandle> {
        MovieHandle::new(self.raw().movieHandleId)
    }

    /// State settings and per-cut world offsets.
    pub fn state_data(&self) -> StateDataRef<'t> {
        StateDataRef {
            ptr: NonNull::from(&self.raw().stateData),
            _token: PhantomData,
        }
    }

    /// Cut length and cumulative frame table.
    pub fn cut_data(&self) -> CutDataRef<'t> {
        CutDataRef {
            ptr: NonNull::from(&self.raw().cutData),
            _token: PhantomData,
        }
    }

    /// Actor list, attachment tables, and actor sequence entries.
    pub fn actor_data(&self) -> ActorDataRef<'t> {
        ActorDataRef {
            ptr: NonNull::from(&self.raw().actorData),
            _token: PhantomData,
        }
    }

    /// Camera track entries and motion archive lookup.
    pub fn camera_data(&self) -> CameraDataRef<'t> {
        CameraDataRef {
            ptr: NonNull::from(&self.raw().cameraData),
            _token: PhantomData,
        }
    }

    /// Control track entries.
    pub fn control_data(&self) -> ControlDataRef<'t> {
        ControlDataRef {
            ptr: NonNull::from(&self.raw().controlData),
            _token: PhantomData,
        }
    }

    /// Actor movement and animation track entries.
    pub fn move_data(&self) -> MoveDataRef<'t> {
        MoveDataRef {
            ptr: NonNull::from(&self.raw().moveData),
            _token: PhantomData,
        }
    }

    /// Effect track entries.
    pub fn effect_data(&self) -> EffectDataRef<'t> {
        EffectDataRef {
            ptr: NonNull::from(&self.raw().effectData),
            _token: PhantomData,
        }
    }

    /// Graphic track entries, GAD files, and color-table payload.
    pub fn graphic_data(&self) -> GraphicDataRef<'t> {
        GraphicDataRef {
            ptr: NonNull::from(&self.raw().graphicData),
            _token: PhantomData,
        }
    }

    /// Model control track entries.
    pub fn model_control_data(&self) -> ModelControlDataRef<'t> {
        ModelControlDataRef {
            ptr: NonNull::from(&self.raw().modelControlData),
            _token: PhantomData,
        }
    }

    /// Map mesh and layer control track entries.
    pub fn scr_data(&self) -> ScrDataRef<'t> {
        ScrDataRef {
            ptr: NonNull::from(&self.raw().scrData),
            _token: PhantomData,
        }
    }

    /// Sound effect track entries and optional sound bank bytes.
    pub fn se_data(&self) -> SeDataRef<'t> {
        SeDataRef {
            ptr: NonNull::from(&self.raw().seData),
            _token: PhantomData,
        }
    }

    /// BGM track entries and optional sound bank bytes.
    pub fn bgm_data(&self) -> BgmDataRef<'t> {
        BgmDataRef {
            ptr: NonNull::from(&self.raw().bgmData),
            _token: PhantomData,
        }
    }

    /// UI overlay and subtitle track entries.
    pub fn ui_data(&self) -> UiDataRef<'t> {
        UiDataRef {
            ptr: NonNull::from(&self.raw().uiData),
            _token: PhantomData,
        }
    }

    /// Controller vibration track entries.
    pub fn vib_data(&self) -> VibDataRef<'t> {
        VibDataRef {
            ptr: NonNull::from(&self.raw().vibData),
            _token: PhantomData,
        }
    }

    /// Whether `seq` has a launch cut and frame inside the cut table bounds.
    #[allow(deprecated)]
    pub fn is_launch_in_range(&self, seq: &SeqBase) -> bool {
        // SAFETY: `self.ptr` is live and `Event_SceneData_IsLaunchInRange` only reads both structs.
        unsafe { Event_SceneData_IsLaunchInRange(self.ptr.as_ptr(), (seq as *const SeqBase).cast_mut()) }
            .get()
    }

    /// Clamps `seq` to a valid `(cut, frame)` pair for `frame_step`, or returns `None` when empty.
    #[allow(deprecated)]
    pub fn clamp_launch(&self, seq: &SeqBase, frame_step: i32) -> Option<(i32, i32)> {
        let mut cut = 0i32;
        let mut frame = 0i32;
        // SAFETY: `self.ptr` is live, `seq` is read-only, and out-pointers are valid stack locals.
        let ok = unsafe {
            Event_SceneData_ClampLaunch(
                self.ptr.as_ptr(),
                &raw mut cut,
                &raw mut frame,
                (seq as *const SeqBase).cast_mut(),
                frame_step,
            )
        }
        .get();
        ok.then_some((cut, frame))
    }
}

/// Borrowed mutable view of parsed cutscene [`SceneData`].
pub struct SceneDataMut<'t> {
    ptr: NonNull<SceneData>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> SceneDataMut<'t> {
    /// # Safety
    /// `ptr` must point to an exclusively borrowed live `SceneData` for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<SceneData>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Read-only view of this scene data.
    pub fn as_ref(&self) -> SceneDataRef<'_> {
        SceneDataRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn raw_mut(&mut self) -> &mut SceneData {
        // SAFETY: `self` holds exclusive access to `ptr`.
        unsafe { self.ptr.as_mut() }
    }

    /// Sets the associated movie handle identifier.
    pub fn set_movie_handle(&mut self, handle: Option<MovieHandle>) {
        self.raw_mut().movieHandleId = handle.map_or(0, MovieHandle::raw);
    }

    /// Mutable view of state settings and per-cut world offsets.
    pub fn state_data_mut(&mut self) -> StateDataMut<'_> {
        StateDataMut {
            ptr: NonNull::from(&mut self.raw_mut().stateData),
            _token: PhantomData,
        }
    }

    /// Mutable view of cut length and cumulative frame tables.
    pub fn cut_data_mut(&mut self) -> CutDataMut<'_> {
        CutDataMut {
            ptr: NonNull::from(&mut self.raw_mut().cutData),
            _token: PhantomData,
        }
    }

    /// Mutable view of actor data and actor sequence entries.
    pub fn actor_data_mut(&mut self) -> ActorDataMut<'_> {
        ActorDataMut {
            ptr: NonNull::from(&mut self.raw_mut().actorData),
            _token: PhantomData,
        }
    }

    /// Mutable view of camera track entries.
    pub fn camera_data_mut(&mut self) -> CameraDataMut<'_> {
        CameraDataMut {
            ptr: NonNull::from(&mut self.raw_mut().cameraData),
            _token: PhantomData,
        }
    }

    /// Mutable view of control track entries.
    pub fn control_data_mut(&mut self) -> ControlDataMut<'_> {
        ControlDataMut {
            ptr: NonNull::from(&mut self.raw_mut().controlData),
            _token: PhantomData,
        }
    }

    /// Mutable view of movement track entries.
    pub fn move_data_mut(&mut self) -> MoveDataMut<'_> {
        MoveDataMut {
            ptr: NonNull::from(&mut self.raw_mut().moveData),
            _token: PhantomData,
        }
    }

    /// Mutable view of effect track entries.
    pub fn effect_data_mut(&mut self) -> EffectDataMut<'_> {
        EffectDataMut {
            ptr: NonNull::from(&mut self.raw_mut().effectData),
            _token: PhantomData,
        }
    }

    /// Mutable view of graphic track entries.
    pub fn graphic_data_mut(&mut self) -> GraphicDataMut<'_> {
        GraphicDataMut {
            ptr: NonNull::from(&mut self.raw_mut().graphicData),
            _token: PhantomData,
        }
    }

    /// Mutable view of model control track entries.
    pub fn model_control_data_mut(&mut self) -> ModelControlDataMut<'_> {
        ModelControlDataMut {
            ptr: NonNull::from(&mut self.raw_mut().modelControlData),
            _token: PhantomData,
        }
    }

    /// Mutable view of map mesh and layer track entries.
    pub fn scr_data_mut(&mut self) -> ScrDataMut<'_> {
        ScrDataMut {
            ptr: NonNull::from(&mut self.raw_mut().scrData),
            _token: PhantomData,
        }
    }

    /// Mutable view of sound effect track entries.
    pub fn se_data_mut(&mut self) -> SeDataMut<'_> {
        SeDataMut {
            ptr: NonNull::from(&mut self.raw_mut().seData),
            _token: PhantomData,
        }
    }

    /// Mutable view of BGM track entries.
    pub fn bgm_data_mut(&mut self) -> BgmDataMut<'_> {
        BgmDataMut {
            ptr: NonNull::from(&mut self.raw_mut().bgmData),
            _token: PhantomData,
        }
    }

    /// Mutable view of UI track entries.
    pub fn ui_data_mut(&mut self) -> UiDataMut<'_> {
        UiDataMut {
            ptr: NonNull::from(&mut self.raw_mut().uiData),
            _token: PhantomData,
        }
    }

    /// Mutable view of controller vibration track entries.
    pub fn vib_data_mut(&mut self) -> VibDataMut<'_> {
        VibDataMut {
            ptr: NonNull::from(&mut self.raw_mut().vibData),
            _token: PhantomData,
        }
    }

    /// Resolves actor slot indices across all sequence data holders.
    #[allow(deprecated)]
    pub fn resolve_launches(&mut self) {
        unsafe { Event_SceneData_ResolveLaunches(self.ptr.as_ptr()) };
    }

    /// Unloads effect and audio banks owned by this scene data.
    #[allow(deprecated)]
    pub fn unload_effects_and_audio(&mut self) {
        unsafe { Event_SceneData_UnloadEffectsAndAudio(self.ptr.as_ptr()) };
    }

    /// Releases all parsed tables and resources held by this scene data.
    #[allow(deprecated)]
    pub fn unload(&mut self) {
        unsafe { Event_SceneData_Unload(self.ptr.as_ptr()) };
    }
}

impl SceneData {
    /// Returns disjoint mutable references to all 14 data holders via RTTI `DerefMut`.
    pub fn holders_mut(&mut self) -> [&mut DataHolderBase; 14] {
        [
            &mut self.stateData,
            &mut self.cutData,
            &mut self.cameraData,
            &mut self.actorData,
            &mut self.controlData,
            &mut self.moveData,
            &mut self.effectData,
            &mut self.graphicData,
            &mut self.modelControlData,
            &mut self.scrData,
            &mut self.seData,
            &mut self.bgmData,
            &mut self.uiData,
            &mut self.vibData,
        ]
    }

    /// Returns disjoint mutable references to the 12 sequence data holders via RTTI `DerefMut`.
    pub fn seq_holders_mut(&mut self) -> [&mut SeqDataHolder; 12] {
        [
            &mut self.cameraData,
            &mut self.actorData,
            &mut self.controlData,
            &mut self.moveData,
            &mut self.effectData,
            &mut self.graphicData,
            &mut self.modelControlData,
            &mut self.scrData,
            &mut self.seData,
            &mut self.bgmData,
            &mut self.uiData,
            &mut self.vibData,
        ]
    }
}

/// Read-only view of [`StateDataHolder`].
#[derive(Clone, Copy)]
pub struct StateDataRef<'t> {
    ptr: NonNull<StateDataHolder>,
    _token: PhantomData<&'t ()>,
}

impl<'t> StateDataRef<'t> {
    fn raw(&self) -> &'t StateDataHolder {
        unsafe { self.ptr.as_ref() }
    }

    /// Scene playback rate and transition settings.
    pub fn settings(&self) -> &'t StateSettings {
        &self.raw().settings
    }

    /// Per-cut world position and rotation offsets.
    pub fn offsets(&self) -> &'t [OffsetData] {
        let arr = &self.raw().offsets;
        unsafe { raw_slice(arr.items, arr.count) }
    }
}

/// Mutable view of [`StateDataHolder`].
pub struct StateDataMut<'t> {
    ptr: NonNull<StateDataHolder>,
    _token: PhantomData<&'t mut ()>,
}

impl StateDataMut<'_> {
    /// Read-only view of this state data holder.
    pub fn as_ref(&self) -> StateDataRef<'_> {
        StateDataRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable scene playback rate and transition settings.
    pub fn settings_mut(&mut self) -> &mut StateSettings {
        unsafe { &mut self.ptr.as_mut().settings }
    }

    /// Mutable per-cut world position and rotation offsets.
    pub fn offsets_mut(&mut self) -> &mut [OffsetData] {
        let arr = unsafe { &self.ptr.as_ref().offsets };
        unsafe { raw_slice_mut(arr.items, arr.count) }
    }
}

impl SoundParam {
    /// Acquires an event sound state reference when this parameter activates one.
    ///
    /// # Safety
    /// The audio subsystem must be initialized.
    #[allow(deprecated)]
    pub unsafe fn acquire_event_state_ref(&self) -> Option<u32> {
        if self.setAct.wrapping_sub(4) <= 1 {
            // SAFETY: caller ensures the audio subsystem is initialized.
            unsafe { Sound_AcquireEventStateRef(self.paramId as i32) };
            Some(self.paramId)
        } else {
            None
        }
    }
}

impl SeqDataHolder {
    /// Returns the number of sequence entries reported by this holder.
    pub fn count(&mut self) -> i32 {
        // SAFETY: `self` is a live initialized `SeqDataHolder` with a valid vtable.
        unsafe { (self.vt().vGetCount)(self) }
    }
}

impl CutDataHolder {
    /// Returns the frame length of cut `cut_idx`, or `0` when out of bounds.
    pub fn cut_length(&self, cut_idx: i32) -> i32 {
        if cut_idx < 0 || cut_idx >= self.cutFrames.count {
            return 0;
        }
        let slot = self.cutFrames.items.wrapping_add(cut_idx as usize);
        if slot.is_null() {
            return 0;
        }
        // SAFETY: `cut_idx` is within `0..cutFrames.count` and `slot` is non-null.
        unsafe { *slot }
    }

    /// Returns the cumulative starting frame of cut `cut_idx`, or `0` when out of bounds.
    pub fn cumulative_frame(&self, cut_idx: i32) -> i32 {
        if cut_idx < 0 || cut_idx >= self.cutFrames.count || self.cumulativeFrames.items.is_null() {
            return 0;
        }
        // SAFETY: `cut_idx` is within `0..cutFrames.count` and `cumulativeFrames.items` is non-null.
        unsafe { *self.cumulativeFrames.items.add(cut_idx as usize) }
    }
}

/// Read-only view of [`CutDataHolder`].
#[derive(Clone, Copy)]
pub struct CutDataRef<'t> {
    ptr: NonNull<CutDataHolder>,
    _token: PhantomData<&'t ()>,
}

impl<'t> CutDataRef<'t> {
    fn raw(&self) -> &'t CutDataHolder {
        unsafe { self.ptr.as_ref() }
    }

    /// Motion playback rate code.
    pub fn motion_rate(&self) -> i8 {
        self.raw().motionRate
    }

    /// Runtime playback rate code.
    pub fn play_rate(&self) -> i8 {
        self.raw().playRate
    }

    /// Authored timeline data rate code.
    pub fn data_rate(&self) -> i8 {
        self.raw().dataRate
    }

    /// Frame length of each cut.
    pub fn cut_frames(&self) -> &'t [i32] {
        let arr = &self.raw().cutFrames;
        unsafe { raw_slice(arr.items, arr.count) }
    }

    /// Cumulative starting frame of each cut.
    pub fn cumulative_frames(&self) -> &'t [i32] {
        let arr = &self.raw().cumulativeFrames;
        unsafe { raw_slice(arr.items, arr.count) }
    }

    /// Sum of all cut lengths in frames.
    pub fn total_frames(&self) -> i32 {
        self.cut_frames().iter().copied().sum()
    }
}

/// Mutable view of [`CutDataHolder`].
pub struct CutDataMut<'t> {
    ptr: NonNull<CutDataHolder>,
    _token: PhantomData<&'t mut ()>,
}

impl CutDataMut<'_> {
    /// Read-only view of this cut data holder.
    pub fn as_ref(&self) -> CutDataRef<'_> {
        CutDataRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable slice of per-cut frame lengths.
    pub fn cut_frames_mut(&mut self) -> &mut [i32] {
        let arr = unsafe { &self.ptr.as_ref().cutFrames };
        unsafe { raw_slice_mut(arr.items, arr.count) }
    }

    /// Recomputes [`CutDataRef::cumulative_frames`] from [`CutDataRef::cut_frames`].
    #[allow(deprecated)]
    pub fn rebuild_cumulative_frames(&mut self) -> bool {
        unsafe { Event_CutDataHolder_RebuildCumulativeFrames(self.ptr.as_ptr()) }.get()
    }

    /// Converts 30 fps authored cut timings to 60 fps.
    #[allow(deprecated)]
    pub fn convert_30fps_to_60fps(&mut self) {
        unsafe { Event_CutDataHolder_Convert30FpsTo60Fps(self.ptr.as_ptr()) };
    }
}

/// Read-only view of [`ActorDataHolder`].
#[derive(Clone, Copy)]
pub struct ActorDataRef<'t> {
    ptr: NonNull<ActorDataHolder>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ActorDataRef<'t> {
    fn raw(&self) -> &'t ActorDataHolder {
        unsafe { self.ptr.as_ref() }
    }

    /// Sequence header flags.
    pub fn header_flag(&self) -> u32 {
        self.raw().headerFlag
    }

    /// Sequence header FPS setting.
    pub fn header_fps(&self) -> i8 {
        self.raw().headerFps
    }

    /// Actor timeline sequence entries.
    pub fn entries(&self) -> &'t [ActorSeq] {
        let arr = &self.raw().entries;
        unsafe { raw_slice(arr.items, arr.count) }
    }

    /// Registered actor descriptors.
    pub fn objects(&self) -> &'t [ActorObjEntry] {
        let arr = &self.raw().objList;
        unsafe { raw_slice(arr.items, arr.count) }
    }

    /// Parent-to-attachment group descriptors.
    pub fn attach_list(&self) -> &'t [AttachData] {
        let arr = &self.raw().attachList;
        unsafe { raw_slice(arr.items, arr.count) }
    }

    /// Attached child object descriptors.
    pub fn attach_objs(&self) -> &'t [AttachObj] {
        let arr = &self.raw().attachObjs;
        unsafe { raw_slice(arr.items, arr.count) }
    }

    /// Bone/part attachment pairs.
    pub fn attach_parts(&self) -> &'t [AttachPart] {
        let arr = &self.raw().attachParts;
        unsafe { raw_slice(arr.items, arr.count) }
    }

    /// Currently selected actor index in editor mode.
    pub fn selected_actor_index(&self) -> i32 {
        self.raw().selectedActorIdx
    }

    /// Finds the actor index matching `obj_id` and `sub_no`.
    #[allow(deprecated)]
    pub fn find_actor_index(&self, obj_id: eObj, sub_no: i32) -> Option<usize> {
        let idx = unsafe { Event_ActorDataHolder_FindActorIndex(self.ptr.as_ptr(), obj_id, sub_no) };
        usize::try_from(idx).ok()
    }

    /// Looks up a motion header inside the actor archive for `actor_idx` and `mot_no`.
    #[allow(deprecated)]
    pub fn find_event_mot(&self, actor_idx: i32, mot_no: u32) -> Option<&'t MotHeader> {
        // SAFETY: returned header lives inside the actor archive owned for `'t`.
        unsafe { Event_ActorDataHolder_FindEventMot(self.ptr.as_ptr(), actor_idx, mot_no).as_ref() }
    }
}

impl ActorDataHolder {
    /// Returns the raw actor index matching `obj_id` and `sub_no`, or `-1` when absent.
    #[allow(deprecated)]
    pub fn find_actor_index(&mut self, obj_id: eObj, sub_no: i32) -> i32 {
        unsafe { Event_ActorDataHolder_FindActorIndex(self, obj_id, sub_no) }
    }

    /// Returns a pointer to the motion header for `actor_idx` and `mot_no`, or null.
    #[allow(deprecated)]
    pub fn find_event_mot(&mut self, actor_idx: i32, mot_no: u32) -> *mut MotHeader {
        unsafe { Event_ActorDataHolder_FindEventMot(self, actor_idx, mot_no) }
    }
}

impl CameraDataHolder {
    /// Looks up a camera motion header inside the camera archive.
    #[allow(deprecated)]
    pub fn find_camera_mot(&mut self, camera_idx: u32, cut_no: u32) -> *mut MotHeader {
        unsafe { Event_CameraDataHolder_FindCameraMot(self, camera_idx, cut_no) }
    }
}

/// Mutable view of [`ActorDataHolder`].
pub struct ActorDataMut<'t> {
    ptr: NonNull<ActorDataHolder>,
    _token: PhantomData<&'t mut ()>,
}

impl ActorDataMut<'_> {
    /// Read-only view of this actor data holder.
    pub fn as_ref(&self) -> ActorDataRef<'_> {
        ActorDataRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable slice of actor timeline sequence entries.
    pub fn entries_mut(&mut self) -> &mut [ActorSeq] {
        let arr = unsafe { &self.ptr.as_ref().entries };
        unsafe { raw_slice_mut(arr.items, arr.count) }
    }

    /// Mutable slice of actor object descriptors.
    pub fn objects_mut(&mut self) -> &mut [ActorObjEntry] {
        let arr = unsafe { &self.ptr.as_ref().objList };
        unsafe { raw_slice_mut(arr.items, arr.count) }
    }
}

/// Read-only view of [`CameraDataHolder`].
#[derive(Clone, Copy)]
pub struct CameraDataRef<'t> {
    ptr: NonNull<CameraDataHolder>,
    _token: PhantomData<&'t ()>,
}

impl<'t> CameraDataRef<'t> {
    fn raw(&self) -> &'t CameraDataHolder {
        unsafe { self.ptr.as_ref() }
    }

    /// Sequence header flags.
    pub fn header_flag(&self) -> u32 {
        self.raw().headerFlag
    }

    /// Sequence header FPS setting.
    pub fn header_fps(&self) -> i8 {
        self.raw().headerFps
    }

    /// Camera timeline sequence entries.
    pub fn entries(&self) -> &'t [CameraSeq] {
        let arr = &self.raw().entries;
        unsafe { raw_slice(arr.items, arr.count) }
    }

    /// Number of active camera channels referenced by this event.
    pub fn camera_count(&self) -> i32 {
        self.raw().cameraCount
    }

    /// Looks up a camera motion header inside the camera archive.
    #[allow(deprecated)]
    pub fn find_camera_mot(&self, camera_idx: u32, cut_no: u32) -> Option<&'t MotHeader> {
        // SAFETY: returned header lives inside the camera archive owned for `'t`.
        unsafe { Event_CameraDataHolder_FindCameraMot(self.ptr.as_ptr(), camera_idx, cut_no).as_ref() }
    }
}

/// Mutable view of [`CameraDataHolder`].
pub struct CameraDataMut<'t> {
    ptr: NonNull<CameraDataHolder>,
    _token: PhantomData<&'t mut ()>,
}

impl CameraDataMut<'_> {
    /// Read-only view of this camera data holder.
    pub fn as_ref(&self) -> CameraDataRef<'_> {
        CameraDataRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable slice of camera timeline sequence entries.
    pub fn entries_mut(&mut self) -> &mut [CameraSeq] {
        let arr = unsafe { &self.ptr.as_ref().entries };
        unsafe { raw_slice_mut(arr.items, arr.count) }
    }
}

macro_rules! seq_holder_views {
    ($ref_name:ident, $mut_name:ident, $holder:ty, $entry:ty, $doc_ref:literal, $doc_mut:literal) => {
        #[doc = $doc_ref]
        #[derive(Clone, Copy)]
        pub struct $ref_name<'t> {
            ptr: NonNull<$holder>,
            _token: PhantomData<&'t ()>,
        }

        impl<'t> $ref_name<'t> {
            fn raw(&self) -> &'t $holder {
                unsafe { self.ptr.as_ref() }
            }

            /// Sequence header flags.
            pub fn header_flag(&self) -> u32 {
                self.raw().headerFlag
            }

            /// Sequence header FPS setting.
            pub fn header_fps(&self) -> i8 {
                self.raw().headerFps
            }

            /// Timeline sequence entries.
            pub fn entries(&self) -> &'t [$entry] {
                let arr = &self.raw().entries;
                unsafe { raw_slice(arr.items, arr.count) }
            }
        }

        #[doc = $doc_mut]
        pub struct $mut_name<'t> {
            ptr: NonNull<$holder>,
            _token: PhantomData<&'t mut ()>,
        }

        impl $mut_name<'_> {
            /// Read-only view of this track data holder.
            pub fn as_ref(&self) -> $ref_name<'_> {
                $ref_name {
                    ptr: self.ptr,
                    _token: PhantomData,
                }
            }

            /// Mutable slice of timeline sequence entries.
            pub fn entries_mut(&mut self) -> &mut [$entry] {
                let arr = unsafe { &self.ptr.as_ref().entries };
                unsafe { raw_slice_mut(arr.items, arr.count) }
            }
        }
    };
}

seq_holder_views!(
    ControlDataRef,
    ControlDataMut,
    ControlDataHolder,
    ControlSeq,
    "Read-only view of [`ControlDataHolder`].",
    "Mutable view of [`ControlDataHolder`]."
);
seq_holder_views!(
    MoveDataRef,
    MoveDataMut,
    MoveDataHolder,
    MoveSeq,
    "Read-only view of [`MoveDataHolder`].",
    "Mutable view of [`MoveDataHolder`]."
);
seq_holder_views!(
    EffectDataRef,
    EffectDataMut,
    EffectDataHolder,
    EffectSeq,
    "Read-only view of [`EffectDataHolder`].",
    "Mutable view of [`EffectDataHolder`]."
);
seq_holder_views!(
    GraphicDataRef,
    GraphicDataMut,
    GraphicDataHolder,
    GraphicSeq,
    "Read-only view of [`GraphicDataHolder`].",
    "Mutable view of [`GraphicDataHolder`]."
);
seq_holder_views!(
    ModelControlDataRef,
    ModelControlDataMut,
    ModelControlDataHolder,
    ModelControlSeq,
    "Read-only view of [`ModelControlDataHolder`].",
    "Mutable view of [`ModelControlDataHolder`]."
);
seq_holder_views!(
    ScrDataRef,
    ScrDataMut,
    ScrDataHolder,
    ScrSeq,
    "Read-only view of [`ScrDataHolder`].",
    "Mutable view of [`ScrDataHolder`]."
);
seq_holder_views!(
    SeDataRef,
    SeDataMut,
    SeDataHolder,
    SeSeq,
    "Read-only view of [`SeDataHolder`].",
    "Mutable view of [`SeDataHolder`]."
);
seq_holder_views!(
    BgmDataRef,
    BgmDataMut,
    BgmDataHolder,
    BgmSeq,
    "Read-only view of [`BgmDataHolder`].",
    "Mutable view of [`BgmDataHolder`]."
);
seq_holder_views!(
    UiDataRef,
    UiDataMut,
    UiDataHolder,
    UiSeq,
    "Read-only view of [`UiDataHolder`].",
    "Mutable view of [`UiDataHolder`]."
);
seq_holder_views!(
    VibDataRef,
    VibDataMut,
    VibDataHolder,
    VibSeq,
    "Read-only view of [`VibDataHolder`].",
    "Mutable view of [`VibDataHolder`]."
);

impl EffectDataRef<'_> {
    /// Whether the event's effect bank has been loaded.
    pub fn is_loaded(&self) -> bool {
        self.raw().loaded.get()
    }
}

impl<'t> GraphicDataRef<'t> {
    /// Raw color-grading context bytes, if present.
    pub fn ctx_bytes(&self) -> Option<&'t [u8]> {
        let h = self.raw();
        unsafe { raw_bytes(h.ctxData, h.ctxSize) }
    }

    /// Number of GAD filter payloads loaded with this event.
    pub fn gad_count(&self) -> usize {
        let arr = &self.raw().gadEntries;
        unsafe { raw_slice(arr.items, arr.count) }.len()
    }

    /// Raw GAD filter bytes at `index`.
    pub fn gad_bytes(&self, index: usize) -> Option<&'t [u8]> {
        let arr = &self.raw().gadEntries;
        let entry = unsafe { raw_slice(arr.items, arr.count) }.get(index)?;
        unsafe { raw_bytes(entry.data, entry.size) }
    }

    /// Whether this holder owns its GAD and CTX buffers.
    pub fn owns_files(&self) -> bool {
        self.raw().ownedFiles.get()
    }
}

impl<'t> SeDataRef<'t> {
    /// Raw event sound effect bank bytes, if loaded.
    pub fn bank_bytes(&self) -> Option<&'t [u8]> {
        let h = self.raw();
        unsafe { raw_bytes(h.bankData, h.bankSize) }
    }

    /// Whether this holder owns its sound effect bank allocation.
    pub fn owns_bank(&self) -> bool {
        self.raw().bankOwned.get()
    }
}

impl<'t> BgmDataRef<'t> {
    /// Raw event BGM bank bytes, if loaded.
    pub fn bank_bytes(&self) -> Option<&'t [u8]> {
        let h = self.raw();
        unsafe { raw_bytes(h.bankData, h.bankSize) }
    }

    /// Whether this holder owns its BGM bank allocation.
    pub fn owns_bank(&self) -> bool {
        self.raw().bankOwned.get()
    }
}
