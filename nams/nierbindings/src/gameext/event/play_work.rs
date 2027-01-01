//! Runtime cutscene playback work and all fifteen active track modules.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::mem::size_of;
use std::ptr::{NonNull, null_mut};
use std::slice;

use crate::bindings::BOOL;
use crate::bindings::Effect::ParticleSocket;
use crate::bindings::Event::{
    ActiveRtpcFade, ActorModule, ActorSlot, ActorSlotFlags, ActorSpawnParam, AttachActorModule,
    AttachPart, BgmModule, BranchCondition, CameraFrame, CameraModule, CameraSeq, CameraSlot,
    ControlModule, CutFrame, DataIdType, DebugControl, DynArray_ActorSlot, EffectModule, GraphicModule,
    ModelControlModule, MoveModule, PlayMode, PlayWork, PlayWorkSetupParam, ProgressFlags,
    ProgressModule, SceneData, ScrModule, SeModule, StateModule, StateSettings, UiActParam,
    UiModule, VibModule, VibSeq,
};
use crate::bindings::Hw::{cHeapInfo, cVec3};
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::{Behavior, Entity};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Event_ActorModule_Lookup, Event_CameraSlot_ctor, Event_CameraSlot_dtor,
    Event_EffectModule_Setup, Event_ProgressModule_GetEffectiveFrameStep,
    Event_ProgressModule_IsAtEnd, Event_ProgressModule_RequestSkip, Event_ProgressModule_Setup,
};
use crate::game_globals;
use crate::gameext::hw::movie::MovieHandle;
use crate::gameext::runtime::heap::EngineArray;

use super::EventId;
use super::scene_data::{SceneDataMut, SceneDataRef};

const CAMERA_HEADER_BYTES: usize = 0x10;

impl CameraModule {
    /// Allocates and constructs `count` camera slots with the heap element-count header.
    ///
    /// # Safety
    /// Any previously allocated slots must already be freed.
    #[allow(deprecated)]
    pub unsafe fn alloc_slots(&mut self, count: i32) -> bool {
        self.slotCount = count;
        if count == 0 {
            self.slots = null_mut();
            return true;
        }
        let count_u64 = (count as i64) as u64;
        let payload = count_u64
            .checked_mul(size_of::<CameraSlot>() as u64)
            .unwrap_or(u64::MAX);
        let total = payload
            .checked_add(CAMERA_HEADER_BYTES as u64)
            .unwrap_or(u64::MAX);
        let Some(total_usize) = usize::try_from(total).ok() else {
            self.slots = null_mut();
            return false;
        };
        let Some(heap) = NonNull::new(game_globals().g_SceneWorkHeap.as_ptr()) else {
            self.slots = null_mut();
            return false;
        };
        // SAFETY: allocates from the scene work heap using the standard array cookie layout.
        let Some(block) = (unsafe { cHeapInfo::alloc_raw(heap, total_usize, 0) }) else {
            self.slots = null_mut();
            return false;
        };
        let raw = block.as_ptr();
        // SAFETY: `raw` is non-null and large enough for the 16-byte header plus `count_u64` slots.
        unsafe {
            *raw.cast::<u64>() = count_u64;
            let slots = raw.cast::<u8>().add(CAMERA_HEADER_BYTES).cast::<CameraSlot>();
            for i in 0..count_u64 as usize {
                Event_CameraSlot_ctor(slots.add(i));
            }
            self.slots = slots;
        }
        true
    }

    /// Destroys all constructed camera slots and releases the backing cookie allocation.
    ///
    /// # Safety
    /// `self.slots` must be null or allocated by `alloc_slots`.
    #[allow(deprecated)]
    pub unsafe fn free_slots(&mut self) {
        if self.slots.is_null() {
            return;
        }
        // SAFETY: `self.slots` points immediately past the 16-byte count cookie.
        unsafe {
            let header = self.slots.cast::<u8>().sub(CAMERA_HEADER_BYTES);
            let count = *header.cast::<u64>() as usize;
            for i in (0..count).rev() {
                Event_CameraSlot_dtor(self.slots.add(i));
            }
            EngineArray::<CAMERA_HEADER_BYTES>::release(self.slots);
        }
        self.slots = null_mut();
    }
}

impl PlayWork {
    /// Initializes the progress module for this playback work.
    ///
    /// # Safety
    /// `param` must point to a valid setup record matching this playback work.
    #[allow(deprecated)]
    pub unsafe fn setup_progress(&mut self, param: &mut PlayWorkSetupParam) -> bool {
        let owner = self as *mut Self;
        // SAFETY: `owner` and `self.progress` refer to the same live allocation.
        unsafe { Event_ProgressModule_Setup(&raw mut (*owner).progress, param, owner) }.get()
    }

    /// Initializes the effect module for this playback work.
    ///
    /// # Safety
    /// `param` must point to a valid setup record matching this playback work.
    #[allow(deprecated)]
    pub unsafe fn setup_effect(&mut self, param: &mut PlayWorkSetupParam) -> bool {
        let owner = self as *mut Self;
        // SAFETY: `owner` and `self.effect` refer to the same live allocation.
        unsafe { Event_EffectModule_Setup(&raw mut (*owner).effect, param, owner) }.get()
    }

    /// Binds module owner pointers and holder pointers to `scene_data`.
    pub fn bind_module_owner(&mut self, scene_data: &mut SceneData) {
        let owner = self as *mut Self;
        self.state.owner = owner;
        self.state.sceneData = scene_data;
        self.state.settings = &raw mut scene_data.stateData.settings;
        self.control.owner = owner;
        self.control.holder = &raw mut scene_data.controlData;
        self.actor.owner = owner;
        self.actor.actorData = &raw mut scene_data.actorData;
        self.attachActor.owner = owner;
        self.attachActor.actorData = &raw mut scene_data.actorData;
        self.moveModule.owner = owner;
        self.moveModule.holder = &raw mut scene_data.moveData;
        self.camera.owner = owner;
        self.camera.holder = &raw mut scene_data.cameraData;
        self.graphic.owner = owner;
        self.graphic.holder = &raw mut scene_data.graphicData;
        self.modelControl.owner = owner;
        self.modelControl.holder = &raw mut scene_data.modelControlData;
        self.scr.owner = owner;
        self.scr.holder = &raw mut scene_data.scrData;
        self.se.owner = owner;
        self.se.holder = &raw mut scene_data.seData;
        self.bgm.owner = owner;
        self.bgm.holder = &raw mut scene_data.bgmData;
        self.ui.owner = owner;
        self.ui.holder = &raw mut scene_data.uiData;
        self.vib.owner = owner;
        self.vib.holder = &raw mut scene_data.vibData;
        self.debugControl.owner = owner;
    }

    /// Assigns this playback work as owner of each allocated camera slot.
    ///
    /// # Safety
    /// `self.camera.slots` must hold `self.camera.slotCount` initialized slots.
    pub unsafe fn assign_camera_slot_owners(&mut self) {
        let owner = self as *mut Self;
        for i in 0..self.camera.slotCount.max(0) as usize {
            // SAFETY: caller guarantees `slotCount` slots are live.
            unsafe { (*self.camera.slots.add(i)).owner = owner };
        }
    }
}

impl DynArray_ActorSlot {
    /// Clears slot entries and frees heap storage when owned.
    ///
    /// # Safety
    /// No active reference may remain into `self.items` while clearing.
    pub unsafe fn clear_and_free(&mut self) {
        if !self.items.is_null() {
            self.count = 0;
            if self.owned.get() {
                // SAFETY: `owned` marks `items` as a heap allocation belonging to this array.
                unsafe { cHeapInfo::free(self.items) };
                self.owned = BOOL::FALSE;
            }
            self.items = null_mut();
            self.capacity = 0;
        }
    }
}

/// Borrowed read-only view of a live [`PlayWork`].
#[derive(Clone, Copy)]
pub struct PlayWorkRef<'t> {
    ptr: NonNull<PlayWork>,
    _token: PhantomData<&'t ()>,
}

impl<'t> PlayWorkRef<'t> {
    /// # Safety
    /// `ptr` must point to a live `PlayWork` for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<PlayWork>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn raw(&self) -> &'t PlayWork {
        unsafe { self.ptr.as_ref() }
    }

    /// Event identifier being played.
    pub fn id(&self) -> EventId {
        EventId::from_raw(&self.raw().id)
    }

    /// Debug counter associated with this playback work.
    pub fn debug_count(&self) -> i32 {
        self.raw().debugCount
    }

    /// Active playback mode.
    pub fn play_mode(&self) -> PlayMode {
        self.raw().playMode
    }

    /// Cleanup flags set for playback teardown.
    pub fn cleanup_flags(&self) -> u32 {
        self.raw().cleanupFlags
    }

    /// Parsed scene data bound to this playback work.
    pub fn scene_data(&self) -> Option<SceneDataRef<'t>> {
        let ptr = NonNull::new(self.raw().sceneData)?;
        Some(unsafe { SceneDataRef::new(ptr) })
    }

    /// State and world-transform module.
    pub fn state(&self) -> StateModuleRef<'t> {
        StateModuleRef {
            ptr: NonNull::from(&self.raw().state),
            _token: PhantomData,
        }
    }

    /// Timeline progress and movie-sync module.
    pub fn progress(&self) -> ProgressModuleRef<'t> {
        ProgressModuleRef {
            ptr: NonNull::from(&self.raw().progress),
            _token: PhantomData,
        }
    }

    /// Primary actor slot module.
    pub fn actor(&self) -> ActorModuleRef<'t> {
        ActorModuleRef {
            ptr: NonNull::from(&self.raw().actor),
            _token: PhantomData,
        }
    }

    /// Attached child actor slot module.
    pub fn attach_actor(&self) -> AttachActorModuleRef<'t> {
        AttachActorModuleRef {
            ptr: NonNull::from(&self.raw().attachActor),
            _token: PhantomData,
        }
    }

    /// Control track runtime module.
    pub fn control(&self) -> ControlModuleRef<'t> {
        ControlModuleRef {
            ptr: NonNull::from(&self.raw().control),
            _token: PhantomData,
        }
    }

    /// Actor motion and position interpolation module.
    pub fn move_module(&self) -> MoveModuleRef<'t> {
        MoveModuleRef {
            ptr: NonNull::from(&self.raw().moveModule),
            _token: PhantomData,
        }
    }

    /// Camera runtime module.
    pub fn camera(&self) -> CameraModuleRef<'t> {
        CameraModuleRef {
            ptr: NonNull::from(&self.raw().camera),
            _token: PhantomData,
        }
    }

    /// Effect runtime module.
    pub fn effect(&self) -> EffectModuleRef<'t> {
        EffectModuleRef {
            ptr: NonNull::from(&self.raw().effect),
            _token: PhantomData,
        }
    }

    /// Graphic filter, focus, and fade module.
    pub fn graphic(&self) -> GraphicModuleRef<'t> {
        GraphicModuleRef {
            ptr: NonNull::from(&self.raw().graphic),
            _token: PhantomData,
        }
    }

    /// Model control module.
    pub fn model_control(&self) -> ModelControlModuleRef<'t> {
        ModelControlModuleRef {
            ptr: NonNull::from(&self.raw().modelControl),
            _token: PhantomData,
        }
    }

    /// Map mesh and layer control module.
    pub fn scr(&self) -> ScrModuleRef<'t> {
        ScrModuleRef {
            ptr: NonNull::from(&self.raw().scr),
            _token: PhantomData,
        }
    }

    /// Sound effect runtime module.
    pub fn se(&self) -> SeModuleRef<'t> {
        SeModuleRef {
            ptr: NonNull::from(&self.raw().se),
            _token: PhantomData,
        }
    }

    /// BGM runtime module.
    pub fn bgm(&self) -> BgmModuleRef<'t> {
        BgmModuleRef {
            ptr: NonNull::from(&self.raw().bgm),
            _token: PhantomData,
        }
    }

    /// UI overlay runtime module.
    pub fn ui(&self) -> UiModuleRef<'t> {
        UiModuleRef {
            ptr: NonNull::from(&self.raw().ui),
            _token: PhantomData,
        }
    }

    /// Controller vibration runtime module.
    pub fn vib(&self) -> VibModuleRef<'t> {
        VibModuleRef {
            ptr: NonNull::from(&self.raw().vib),
            _token: PhantomData,
        }
    }

    /// Debug playback control module.
    pub fn debug_control(&self) -> DebugControlRef<'t> {
        DebugControlRef {
            ptr: NonNull::from(&self.raw().debugControl),
            _token: PhantomData,
        }
    }
}

/// Borrowed mutable view of a live [`PlayWork`].
pub struct PlayWorkMut<'t> {
    ptr: NonNull<PlayWork>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> PlayWorkMut<'t> {
    /// # Safety
    /// `ptr` must point to an exclusively borrowed live `PlayWork` for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<PlayWork>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Read-only view of this playback work.
    pub fn as_ref(&self) -> PlayWorkRef<'_> {
        PlayWorkRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn raw_mut(&mut self) -> &mut PlayWork {
        unsafe { self.ptr.as_mut() }
    }

    /// Mutable view of the bound scene data, if present.
    pub fn scene_data_mut(&mut self) -> Option<SceneDataMut<'_>> {
        let ptr = NonNull::new(self.raw_mut().sceneData)?;
        Some(unsafe { SceneDataMut::new(ptr) })
    }

    /// Mutable view of the state and world-transform module.
    pub fn state_mut(&mut self) -> StateModuleMut<'_> {
        StateModuleMut {
            ptr: NonNull::from(&mut self.raw_mut().state),
            _token: PhantomData,
        }
    }

    /// Mutable view of the timeline progress module.
    pub fn progress_mut(&mut self) -> ProgressModuleMut<'_> {
        ProgressModuleMut {
            ptr: NonNull::from(&mut self.raw_mut().progress),
            _token: PhantomData,
        }
    }

    /// Mutable view of the primary actor module.
    pub fn actor_mut(&mut self) -> ActorModuleMut<'_> {
        ActorModuleMut {
            ptr: NonNull::from(&mut self.raw_mut().actor),
            _token: PhantomData,
        }
    }

    /// Mutable view of the camera module.
    pub fn camera_mut(&mut self) -> CameraModuleMut<'_> {
        CameraModuleMut {
            ptr: NonNull::from(&mut self.raw_mut().camera),
            _token: PhantomData,
        }
    }

    /// Mutable view of the graphic module.
    pub fn graphic_mut(&mut self) -> GraphicModuleMut<'_> {
        GraphicModuleMut {
            ptr: NonNull::from(&mut self.raw_mut().graphic),
            _token: PhantomData,
        }
    }

    /// Mutable view of the debug control module.
    pub fn debug_control_mut(&mut self) -> DebugControlMut<'_> {
        DebugControlMut {
            ptr: NonNull::from(&mut self.raw_mut().debugControl),
            _token: PhantomData,
        }
    }
}

/// Read-only view of [`StateModule`].
#[derive(Clone, Copy)]
pub struct StateModuleRef<'t> {
    ptr: NonNull<StateModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> StateModuleRef<'t> {
    fn raw(&self) -> &'t StateModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Runtime state flags.
    pub fn flags(&self) -> u32 {
        self.raw().flags
    }

    /// Active progress frame rate code.
    pub fn progress_fps(&self) -> i8 {
        self.raw().progressFps
    }

    /// Timeline frame step applied per tick.
    pub fn frame_step(&self) -> f32 {
        self.raw().frameStep
    }

    /// Category index registered for this event.
    pub fn category_index(&self) -> i32 {
        self.raw().categoryIndex
    }

    /// Active world offset applied to cutscene coordinates.
    pub fn world_ofs(&self) -> cVec3 {
        self.raw().worldOfs
    }

    /// Active world Euler rotation applied to cutscene coordinates.
    pub fn world_rot(&self) -> cVec3 {
        self.raw().worldRot
    }

    /// Composed world transform matrix for the current cut.
    pub fn world_matrix(&self) -> &'t Matrix4x4f {
        &self.raw().worldMatrix
    }

    /// Bound state settings, if initialized.
    pub fn settings(&self) -> Option<&'t StateSettings> {
        unsafe { self.raw().settings.as_ref() }
    }
}

/// Mutable view of [`StateModule`].
pub struct StateModuleMut<'t> {
    ptr: NonNull<StateModule>,
    _token: PhantomData<&'t mut ()>,
}

impl StateModuleMut<'_> {
    /// Read-only view of this state module.
    pub fn as_ref(&self) -> StateModuleRef<'_> {
        StateModuleRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Updates the runtime world offset vector.
    pub fn set_world_ofs(&mut self, ofs: cVec3) {
        unsafe { self.ptr.as_mut().worldOfs = ofs };
    }

    /// Updates the runtime world Euler rotation vector.
    pub fn set_world_rot(&mut self, rot: cVec3) {
        unsafe { self.ptr.as_mut().worldRot = rot };
    }
}

/// Read-only view of [`ProgressModule`].
#[derive(Clone, Copy)]
pub struct ProgressModuleRef<'t> {
    ptr: NonNull<ProgressModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ProgressModuleRef<'t> {
    fn raw(&self) -> &'t ProgressModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Synchronized movie playback handle, if any.
    pub fn movie_handle(&self) -> Option<MovieHandle> {
        MovieHandle::new(self.raw().movieHandleId)
    }

    /// Current timeline progress flags.
    pub fn flags(&self) -> ProgressFlags {
        self.raw().flags
    }

    /// Active cut index.
    pub fn current_cut(&self) -> i32 {
        self.raw().current.cut
    }

    /// Frame position within the active cut.
    pub fn current_cut_frame(&self) -> f32 {
        self.raw().current.frame
    }

    /// Previous tick cut index.
    pub fn prev_cut(&self) -> i32 {
        self.raw().prev.cut
    }

    /// Previous tick frame position within [`Self::prev_cut`].
    pub fn prev_cut_frame(&self) -> f32 {
        self.raw().prev.frame
    }

    /// Next tick target cut index.
    pub fn next_cut(&self) -> i32 {
        self.raw().next.cut
    }

    /// Next tick target frame within [`Self::next_cut`].
    pub fn next_cut_frame(&self) -> f32 {
        self.raw().next.frame
    }

    /// Pending cut jump target index.
    pub fn jump_cut(&self) -> i32 {
        self.raw().jump.cut
    }

    /// Pending cut jump target frame.
    pub fn jump_frame(&self) -> f32 {
        self.raw().jump.frame
    }

    /// Asset kind of the playing event.
    pub fn asset_type(&self) -> DataIdType {
        self.raw().assetType
    }

    /// Playback speed multiplier.
    pub fn play_speed(&self) -> f32 {
        self.raw().playSpeed
    }

    /// Time-scale category index sampled during ticks.
    pub fn time_scale_category(&self) -> i32 {
        self.raw().timeScaleCategory
    }

    /// Chained next event identifier.
    pub fn next_event_id(&self) -> EventId {
        EventId::from_raw(&self.raw().nextEventId)
    }

    /// Locked cut index used in cut-only preview mode.
    pub fn locked_cut(&self) -> i32 {
        self.raw().lockedCut
    }

    /// Current movie frame read during movie synchronization.
    pub fn movie_current_frame(&self) -> i32 {
        self.raw().movieCurrentFrame
    }

    /// Total movie frames reported by the movie decoder.
    pub fn movie_total_frames(&self) -> i32 {
        self.raw().movieTotalFrames
    }

    /// Effective timeline step per tick taking playback rate into account.
    #[allow(deprecated)]
    pub fn effective_frame_step(&self) -> i32 {
        unsafe { Event_ProgressModule_GetEffectiveFrameStep(self.ptr.as_ptr()) }
    }

    /// Whether the timeline has reached its final frame and the cut completion state code.
    #[allow(deprecated)]
    pub fn is_at_end(&self) -> (bool, i32) {
        let mut cut_state = CutFrame { cut: 0, frame: 0.0 };
        let at_end =
            unsafe { Event_ProgressModule_IsAtEnd(self.ptr.as_ptr(), &raw mut cut_state) }.get();
        (at_end, cut_state.cut)
    }
}

/// Mutable view of [`ProgressModule`].
pub struct ProgressModuleMut<'t> {
    ptr: NonNull<ProgressModule>,
    _token: PhantomData<&'t mut ()>,
}

impl ProgressModuleMut<'_> {
    /// Read-only view of this progress module.
    pub fn as_ref(&self) -> ProgressModuleRef<'_> {
        ProgressModuleRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Sets the playback speed multiplier.
    pub fn set_play_speed(&mut self, speed: f32) {
        unsafe { self.ptr.as_mut().playSpeed = speed };
    }

    /// Sets the chained next event identifier.
    pub fn set_next_event_id(&mut self, id: EventId) {
        unsafe { self.ptr.as_mut().nextEventId = id.to_raw() };
    }

    /// Requests skipping the active cutscene playback.
    #[allow(deprecated)]
    pub fn request_skip(&mut self) {
        unsafe { Event_ProgressModule_RequestSkip(self.ptr.as_ptr()) };
    }
}

/// Read-only view of one bound [`ActorSlot`].
#[derive(Clone, Copy)]
pub struct ActorSlotRef<'t> {
    ptr: NonNull<ActorSlot>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ActorSlotRef<'t> {
    fn raw(&self) -> &'t ActorSlot {
        unsafe { self.ptr.as_ref() }
    }

    /// Index into the event's actor list.
    pub fn actor_index(&self) -> i32 {
        self.raw().actorIdx
    }

    /// Object identifier of the actor.
    pub fn obj_id(&self) -> eObj {
        self.raw().objId
    }

    /// Resource object identifier loaded for this actor.
    pub fn read_obj_id(&self) -> eObj {
        self.raw().readObjId
    }

    /// Spawn parameter record bound to this actor slot, if present.
    pub fn spawn_param(&self) -> Option<&'t ActorSpawnParam> {
        unsafe { self.raw().spawnParam.as_ref() }
    }

    /// Bound live entity, if currently spawned or attached.
    pub fn entity(&self) -> Option<&'t Entity> {
        unsafe { self.raw().entity.as_ref() }
    }

    /// Cut index of the last motion applied to this actor.
    pub fn last_mot_cut(&self) -> i32 {
        self.raw().lastMotCut
    }

    /// Runtime actor slot state flags.
    pub fn flags(&self) -> ActorSlotFlags {
        self.raw().flags
    }

    /// Saved world position prior to entering event mode.
    pub fn initial_pos(&self) -> [f32; 3] {
        self.raw().initialPos
    }

    /// Saved Euler rotation prior to entering event mode.
    pub fn initial_rot(&self) -> [f32; 3] {
        self.raw().initialRot
    }

    /// Saved frustum culling state prior to event override.
    pub fn saved_frustum_culling(&self) -> bool {
        self.raw().savedFrustumCulling.get()
    }

    /// Bone/part attachment pairs bound to this slot.
    pub fn attach_parts(&self) -> &'t [AttachPart] {
        let slot = self.raw();
        let Ok(len) = usize::try_from(slot.attachPartCount) else {
            return &[];
        };
        if len == 0 || slot.attachParts.is_null() {
            return &[];
        }
        unsafe { slice::from_raw_parts(slot.attachParts, len) }
    }
}

/// Mutable view of one bound [`ActorSlot`].
pub struct ActorSlotMut<'t> {
    ptr: NonNull<ActorSlot>,
    _token: PhantomData<&'t mut ()>,
}

impl ActorSlotMut<'_> {
    /// Read-only view of this actor slot.
    pub fn as_ref(&self) -> ActorSlotRef<'_> {
        ActorSlotRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable reference to the bound live entity, if present.
    pub fn entity_mut(&mut self) -> Option<&mut Entity> {
        unsafe { self.ptr.as_mut().entity.as_mut() }
    }
}

/// Read-only view of [`ActorModule`].
#[derive(Clone, Copy)]
pub struct ActorModuleRef<'t> {
    ptr: NonNull<ActorModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ActorModuleRef<'t> {
    fn raw(&self) -> &'t ActorModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Number of allocated actor slots.
    pub fn len(&self) -> usize {
        usize::try_from(self.raw().slots.count).unwrap_or(0)
    }

    /// Whether no actor slots are allocated.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Actor slot at `index`.
    pub fn slot(&self, index: usize) -> Option<ActorSlotRef<'t>> {
        let arr = &self.raw().slots;
        let len = usize::try_from(arr.count).ok()?;
        if index >= len || arr.items.is_null() {
            return None;
        }
        // SAFETY: `index < len` and `arr.items` points to `len` contiguous `ActorSlot` entries.
        let ptr = NonNull::new(unsafe { arr.items.add(index) })?;
        Some(ActorSlotRef {
            ptr,
            _token: PhantomData,
        })
    }

    /// Iterates over all primary actor slots.
    pub fn slots(&self) -> impl Iterator<Item = ActorSlotRef<'t>> + 't {
        let copy = *self;
        (0..copy.len()).filter_map(move |idx| copy.slot(idx))
    }

    /// Looks up a live actor [`Behavior`] by `obj_id` and `sub_no`.
    #[allow(deprecated)]
    pub fn lookup_behavior(&self, obj_id: eObj, sub_no: i32) -> Option<&'t Behavior> {
        unsafe { Event_ActorModule_Lookup(self.ptr.as_ptr(), obj_id, sub_no).as_ref() }
    }
}

/// Mutable view of [`ActorModule`].
pub struct ActorModuleMut<'t> {
    ptr: NonNull<ActorModule>,
    _token: PhantomData<&'t mut ()>,
}

impl ActorModuleMut<'_> {
    /// Read-only view of this actor module.
    pub fn as_ref(&self) -> ActorModuleRef<'_> {
        ActorModuleRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable actor slot at `index`.
    pub fn slot_mut(&mut self, index: usize) -> Option<ActorSlotMut<'_>> {
        let arr = unsafe { &self.ptr.as_ref().slots };
        let len = usize::try_from(arr.count).ok()?;
        if index >= len || arr.items.is_null() {
            return None;
        }
        let ptr = NonNull::new(unsafe { arr.items.add(index) })?;
        Some(ActorSlotMut {
            ptr,
            _token: PhantomData,
        })
    }

    /// Looks up a mutable live actor [`Behavior`] by `obj_id` and `sub_no`.
    #[allow(deprecated)]
    pub fn lookup_behavior_mut(&mut self, obj_id: eObj, sub_no: i32) -> Option<&mut Behavior> {
        unsafe { Event_ActorModule_Lookup(self.ptr.as_ptr(), obj_id, sub_no).as_mut() }
    }
}

impl ActorModule {
    /// Looks up a live actor [`Behavior`] pointer by `obj_id` and `sub_no`.
    #[allow(deprecated)]
    pub fn lookup_raw(&mut self, obj_id: eObj, sub_no: i32) -> *mut Behavior {
        unsafe { Event_ActorModule_Lookup(self, obj_id, sub_no) }
    }
}

/// Read-only view of [`AttachActorModule`].
#[derive(Clone, Copy)]
pub struct AttachActorModuleRef<'t> {
    ptr: NonNull<AttachActorModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> AttachActorModuleRef<'t> {
    fn raw(&self) -> &'t AttachActorModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Number of allocated attached actor slots.
    pub fn len(&self) -> usize {
        usize::try_from(self.raw().slots.count).unwrap_or(0)
    }

    /// Whether no attached actor slots are allocated.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Attached actor slot at `index`.
    pub fn slot(&self, index: usize) -> Option<ActorSlotRef<'t>> {
        let arr = &self.raw().slots;
        let len = usize::try_from(arr.count).ok()?;
        if index >= len || arr.items.is_null() {
            return None;
        }
        let ptr = NonNull::new(unsafe { arr.items.add(index) })?;
        Some(ActorSlotRef {
            ptr,
            _token: PhantomData,
        })
    }

    /// Iterates over all attached child actor slots.
    pub fn slots(&self) -> impl Iterator<Item = ActorSlotRef<'t>> + 't {
        let copy = *self;
        (0..copy.len()).filter_map(move |idx| copy.slot(idx))
    }
}

/// Read-only view of [`ControlModule`].
#[derive(Clone, Copy)]
pub struct ControlModuleRef<'t> {
    ptr: NonNull<ControlModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ControlModuleRef<'t> {
    fn raw(&self) -> &'t ControlModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Cut index targeted by a skip request.
    pub fn skip_target_cut(&self) -> i32 {
        self.raw().skipTargetCut
    }

    /// Frame within [`Self::skip_target_cut`] targeted by a skip request.
    pub fn skip_target_frame(&self) -> f32 {
        self.raw().skipTargetFrame
    }

    /// Whether skipping ends the cutscene immediately.
    pub fn skip_ends_event(&self) -> bool {
        self.raw().skipEndsEvent.get()
    }

    /// Active skip setting mode.
    pub fn skip_setting_mode(&self) -> i32 {
        self.raw().skipSettingMode
    }

    /// Whether playable cutscene mode is currently active.
    pub fn is_playable_active(&self) -> bool {
        self.raw().playableActive.get()
    }

    /// Whether playback is currently waiting on a conditional branch.
    pub fn is_waiting_branch(&self) -> bool {
        self.raw().waitingBranch.get()
    }

    /// Whether the active branch condition has already been evaluated.
    pub fn is_branch_evaluated(&self) -> bool {
        self.raw().branchEvaluated.get()
    }

    /// Active branch condition descriptor.
    pub fn active_branch(&self) -> &'t BranchCondition {
        &self.raw().activeBranch
    }

    /// Previous frame time-scale category multipliers.
    pub fn prev_category_scales(&self) -> [f32; 8] {
        self.raw().prevCategoryScales
    }

    /// Current frame time-scale category multipliers.
    pub fn curr_category_scales(&self) -> [f32; 8] {
        self.raw().currCategoryScales
    }
}

/// Read-only view of [`MoveModule`].
#[derive(Clone, Copy)]
pub struct MoveModuleRef<'t> {
    ptr: NonNull<MoveModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> MoveModuleRef<'t> {
    fn raw(&self) -> &'t MoveModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Number of per-actor interpolation state slots allocated.
    pub fn interp_count(&self) -> usize {
        usize::try_from(self.raw().interpCount).unwrap_or(0)
    }

    /// Bitmask of actor slots currently undergoing position interpolation.
    pub fn interpolated_actor_mask(&self) -> [u32; 4] {
        self.raw().interpolatedActorMask
    }

    /// Whether a motion camera track is active.
    pub fn has_motion_camera(&self) -> bool {
        self.raw().hasMotionCamera.get()
    }
}

/// Read-only view of one runtime [`CameraSlot`].
#[derive(Clone, Copy)]
pub struct CameraSlotRef<'t> {
    ptr: NonNull<CameraSlot>,
    _token: PhantomData<&'t ()>,
}

impl<'t> CameraSlotRef<'t> {
    fn raw(&self) -> &'t CameraSlot {
        unsafe { self.ptr.as_ref() }
    }

    /// Camera channel index.
    pub fn camera_index(&self) -> i32 {
        self.raw().cameraIdx
    }

    /// Runtime camera slot flags.
    pub fn flags(&self) -> u32 {
        self.raw().flags
    }

    /// Whether this camera channel is active.
    pub fn is_active(&self) -> bool {
        self.raw().active.get()
    }

    /// Default fallback camera keyframe.
    pub fn default_key(&self) -> &'t CameraSeq {
        &self.raw().defaultKey
    }

    /// Initial camera frame captured when the event started.
    pub fn initial_pose(&self) -> &'t CameraFrame {
        &self.raw().initialPose
    }

    /// Gameplay camera frame saved for return blending.
    pub fn saved_game_pose(&self) -> &'t CameraFrame {
        &self.raw().savedGamePose
    }

    /// Evaluated camera frame for the current tick.
    pub fn current_pose(&self) -> &'t CameraFrame {
        &self.raw().currentPose
    }

    /// Active camera keyframe, if any.
    pub fn active_key(&self) -> Option<&'t CameraSeq> {
        unsafe { self.raw().activeKey.as_ref() }
    }

    /// Previous camera keyframe used for interpolation, if any.
    pub fn prev_key(&self) -> Option<&'t CameraSeq> {
        unsafe { self.raw().prevKey.as_ref() }
    }

    /// Current camera shake integer tick counter.
    pub fn shake_frame_tick(&self) -> i32 {
        self.raw().shakeFrameTick
    }

    /// Fractional accumulator for camera shake evaluation.
    pub fn shake_frame_frac(&self) -> f32 {
        self.raw().shakeFrameFrac
    }

    /// Active camera shake speed parameter.
    pub fn shake_speed(&self) -> f32 {
        self.raw().shakeSpeed
    }
}

/// Mutable view of one runtime [`CameraSlot`].
pub struct CameraSlotMut<'t> {
    ptr: NonNull<CameraSlot>,
    _token: PhantomData<&'t mut ()>,
}

impl CameraSlotMut<'_> {
    /// Read-only view of this camera slot.
    pub fn as_ref(&self) -> CameraSlotRef<'_> {
        CameraSlotRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable access to the current evaluated camera frame.
    pub fn current_pose_mut(&mut self) -> &mut CameraFrame {
        unsafe { &mut self.ptr.as_mut().currentPose }
    }
}

/// Read-only view of [`CameraModule`].
#[derive(Clone, Copy)]
pub struct CameraModuleRef<'t> {
    ptr: NonNull<CameraModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> CameraModuleRef<'t> {
    fn raw(&self) -> &'t CameraModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Number of allocated camera slots.
    pub fn len(&self) -> usize {
        usize::try_from(self.raw().slotCount).unwrap_or(0)
    }

    /// Whether no camera slots are allocated.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Camera slot at `index`.
    pub fn slot(&self, index: usize) -> Option<CameraSlotRef<'t>> {
        let module = self.raw();
        let len = usize::try_from(module.slotCount).ok()?;
        if index >= len || module.slots.is_null() {
            return None;
        }
        let ptr = NonNull::new(unsafe { module.slots.add(index) })?;
        Some(CameraSlotRef {
            ptr,
            _token: PhantomData,
        })
    }

    /// Iterates over all camera slots.
    pub fn slots(&self) -> impl Iterator<Item = CameraSlotRef<'t>> + 't {
        let copy = *self;
        (0..copy.len()).filter_map(move |idx| copy.slot(idx))
    }
}

/// Mutable view of [`CameraModule`].
pub struct CameraModuleMut<'t> {
    ptr: NonNull<CameraModule>,
    _token: PhantomData<&'t mut ()>,
}

impl CameraModuleMut<'_> {
    /// Read-only view of this camera module.
    pub fn as_ref(&self) -> CameraModuleRef<'_> {
        CameraModuleRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable camera slot at `index`.
    pub fn slot_mut(&mut self, index: usize) -> Option<CameraSlotMut<'_>> {
        let module = unsafe { self.ptr.as_ref() };
        let len = usize::try_from(module.slotCount).ok()?;
        if index >= len || module.slots.is_null() {
            return None;
        }
        let ptr = NonNull::new(unsafe { module.slots.add(index) })?;
        Some(CameraSlotMut {
            ptr,
            _token: PhantomData,
        })
    }
}

/// Read-only view of [`EffectModule`].
#[derive(Clone, Copy)]
pub struct EffectModuleRef<'t> {
    ptr: NonNull<EffectModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> EffectModuleRef<'t> {
    fn raw(&self) -> &'t EffectModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Effect module state flags.
    pub fn flags(&self) -> u32 {
        self.raw().flags
    }

    /// Whether effect isolation has been disabled for this event.
    pub fn is_isolate_disabled(&self) -> bool {
        self.raw().isolateDisabled.get()
    }

    /// Per-cut effect socket.
    pub fn cut_socket(&self) -> &'t ParticleSocket {
        &self.raw().cutSocket
    }

    /// Numbered effect sockets managed by the event.
    pub fn sockets(&self) -> &'t [ParticleSocket; 32] {
        &self.raw().sockets
    }

    /// One-shot effect socket.
    pub fn one_shot_socket(&self) -> &'t ParticleSocket {
        &self.raw().oneShotSocket
    }
}

/// Read-only view of [`GraphicModule`].
#[derive(Clone, Copy)]
pub struct GraphicModuleRef<'t> {
    ptr: NonNull<GraphicModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> GraphicModuleRef<'t> {
    fn raw(&self) -> &'t GraphicModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Current GAD filter blend intensity.
    pub fn filter_intensity(&self) -> f32 {
        self.raw().filterIntensity
    }

    /// Whether depth-of-field focus override is active.
    pub fn is_focus_active(&self) -> bool {
        self.raw().focusActive.get()
    }

    /// Whether an event fade is active.
    pub fn is_fade_active(&self) -> bool {
        self.raw().fadeActive.get()
    }

    /// Whether the active fade persists after event end.
    pub fn keep_fade_on_end(&self) -> bool {
        self.raw().keepFadeOnEnd.get()
    }
}

/// Mutable view of [`GraphicModule`].
pub struct GraphicModuleMut<'t> {
    ptr: NonNull<GraphicModule>,
    _token: PhantomData<&'t mut ()>,
}

impl GraphicModuleMut<'_> {
    /// Read-only view of this graphic module.
    pub fn as_ref(&self) -> GraphicModuleRef<'_> {
        GraphicModuleRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Sets the GAD filter blend intensity.
    pub fn set_filter_intensity(&mut self, intensity: f32) {
        unsafe { self.ptr.as_mut().filterIntensity = intensity };
    }

    /// Sets whether the active fade persists after event end.
    pub fn set_keep_fade_on_end(&mut self, keep: bool) {
        unsafe { self.ptr.as_mut().keepFadeOnEnd = BOOL::from(keep) };
    }
}

/// Read-only view of [`ModelControlModule`].
#[derive(Clone, Copy)]
pub struct ModelControlModuleRef<'t> {
    ptr: NonNull<ModelControlModule>,
    _token: PhantomData<&'t ()>,
}

impl ModelControlModuleRef<'_> {
    /// Whether this module is bound to a model control data holder.
    pub fn has_holder(&self) -> bool {
        unsafe { !self.ptr.as_ref().holder.is_null() }
    }
}

/// Read-only view of [`ScrModule`].
#[derive(Clone, Copy)]
pub struct ScrModuleRef<'t> {
    ptr: NonNull<ScrModule>,
    _token: PhantomData<&'t ()>,
}

impl ScrModuleRef<'_> {
    /// Whether this module is bound to a map control data holder.
    pub fn has_holder(&self) -> bool {
        unsafe { !self.ptr.as_ref().holder.is_null() }
    }
}

/// Read-only view of [`SeModule`].
#[derive(Clone, Copy)]
pub struct SeModuleRef<'t> {
    ptr: NonNull<SeModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> SeModuleRef<'t> {
    fn raw(&self) -> &'t SeModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Active RTPC parameter fades on sound effects.
    pub fn active_rtpc_fades(&self) -> &'t [ActiveRtpcFade] {
        self.raw().activeRtpcFades.as_slice()
    }

    /// Active Wwise sound effect event identifiers.
    pub fn wwise_event_ids(&self) -> &'t [u32] {
        self.raw().wwiseEventIds.as_slice()
    }

    /// Cut index last synchronized for sound playback.
    pub fn sync_cut(&self) -> i32 {
        self.raw().syncCut
    }

    /// Cut frame last synchronized for sound playback.
    pub fn sync_frame(&self) -> f32 {
        self.raw().syncFrame
    }

    /// Active Wwise sync playing handle identifier.
    pub fn sync_handle_id(&self) -> u32 {
        self.raw().syncHandleId
    }
}

/// Read-only view of [`BgmModule`].
#[derive(Clone, Copy)]
pub struct BgmModuleRef<'t> {
    ptr: NonNull<BgmModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> BgmModuleRef<'t> {
    fn raw(&self) -> &'t BgmModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Active RTPC parameter fades on BGM tracks.
    pub fn active_rtpc_fades(&self) -> &'t [ActiveRtpcFade] {
        self.raw().activeRtpcFades.as_slice()
    }

    /// Active Wwise BGM event identifiers.
    pub fn wwise_event_ids(&self) -> &'t [u32] {
        self.raw().wwiseEventIds.as_slice()
    }

    /// Cut index last synchronized for BGM playback.
    pub fn sync_cut(&self) -> i32 {
        self.raw().syncCut
    }

    /// Cut frame last synchronized for BGM playback.
    pub fn sync_frame(&self) -> f32 {
        self.raw().syncFrame
    }

    /// Active Wwise sync playing handle identifier.
    pub fn sync_handle_id(&self) -> u32 {
        self.raw().syncHandleId
    }
}

/// Read-only view of [`UiModule`].
#[derive(Clone, Copy)]
pub struct UiModuleRef<'t> {
    ptr: NonNull<UiModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> UiModuleRef<'t> {
    fn raw(&self) -> &'t UiModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Whether playback is currently waiting on an active UI overlay.
    pub fn is_waiting_overlay(&self) -> bool {
        self.raw().waitingOverlay.get()
    }

    /// UI action parameters being awaited.
    pub fn wait_param(&self) -> &'t UiActParam {
        &self.raw().waitParam
    }
}

/// Read-only view of [`VibModule`].
#[derive(Clone, Copy)]
pub struct VibModuleRef<'t> {
    ptr: NonNull<VibModule>,
    _token: PhantomData<&'t ()>,
}

impl<'t> VibModuleRef<'t> {
    fn raw(&self) -> &'t VibModule {
        unsafe { self.ptr.as_ref() }
    }

    /// Whether a vibration envelope or pattern is active.
    pub fn is_active(&self) -> bool {
        self.raw().active.get()
    }

    /// Currently executing vibration sequence keyframe.
    pub fn active_seq(&self) -> &'t VibSeq {
        &self.raw().activeSeq
    }

    /// Elapsed frames since the active vibration started.
    pub fn elapsed_frames(&self) -> f32 {
        self.raw().elapsedFrames
    }

    /// Completed vibration loop count.
    pub fn loop_count(&self) -> i32 {
        self.raw().loopCount
    }
}

/// Read-only view of [`DebugControl`].
#[derive(Clone, Copy)]
pub struct DebugControlRef<'t> {
    ptr: NonNull<DebugControl>,
    _token: PhantomData<&'t ()>,
}

impl DebugControlRef<'_> {
    /// Current debug control bitmask.
    pub fn flags(&self) -> u32 {
        unsafe { self.ptr.as_ref().flags }
    }

    /// Previous tick debug control bitmask.
    pub fn prev_flags(&self) -> u32 {
        unsafe { self.ptr.as_ref().prevFlags }
    }
}

/// Mutable view of [`DebugControl`].
pub struct DebugControlMut<'t> {
    ptr: NonNull<DebugControl>,
    _token: PhantomData<&'t mut ()>,
}

impl DebugControlMut<'_> {
    /// Read-only view of this debug control module.
    pub fn as_ref(&self) -> DebugControlRef<'_> {
        DebugControlRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Sets the debug control bitmask.
    pub fn set_flags(&mut self, flags: u32) {
        unsafe { self.ptr.as_mut().flags = flags };
    }
}
