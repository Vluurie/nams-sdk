//! Cutscene file read units and actor object preload lists.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;
use std::slice;

use crate::bindings::Event::{
    ObjReadEntry, ObjReadList, ReadUnit, ReadUnitDebug, ReadUnitDebugState, ReadUnitExternal,
    ReadUnitExternalState, ReadUnitFlags, ReadUnitNorm, ReadUnitNormState, ReadUnitPhase,
    ReadUnitRoom,
};
use crate::bindings::FileRead::FileHandle;
use crate::bindings::Hw::MoviePlayParams;
use crate::rtti::Class;
use crate::{CCharArrayExt, VTClass, c_char};

use super::scene_data::{SceneDataMut, SceneDataRef};

const DEBUG_PATH_BUF_LEN: usize = 256;

/// Concrete runtime class of a [`ReadUnit`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReadUnitKind {
    /// Standalone `.evn`/`.evt`/movie loader (`Event::ReadUnitNorm`).
    Norm,
    /// Phase-embedded event loader (`Event::ReadUnitPhase`).
    Phase,
    /// Room-embedded event loader (`Event::ReadUnitRoom`).
    Room,
    /// Base external-container loader (`Event::ReadUnitExternal`).
    External,
    /// Debug section-by-section loader (`Event::ReadUnitDebug`).
    Debug,
    /// Unrecognized vtable.
    Unknown,
}

/// Read-only view of an [`ObjReadList`].
#[derive(Clone, Copy)]
pub struct ObjReadListRef<'t> {
    ptr: NonNull<ObjReadList>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ObjReadListRef<'t> {
    fn raw(&self) -> &'t ObjReadList {
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the object preload list is currently active.
    pub fn is_active(&self) -> bool {
        self.raw().active.get()
    }

    /// Actor object preload entries requested by the read unit.
    pub fn entries(&self) -> &'t [ObjReadEntry] {
        let arr = &self.raw().entries;
        let Ok(len) = usize::try_from(arr.count) else {
            return &[];
        };
        if len == 0 || arr.items.is_null() {
            return &[];
        }
        // SAFETY: `items` holds `count` initialized `ObjReadEntry` values for `'t`.
        unsafe { slice::from_raw_parts(arr.items, len) }
    }

    /// Allocated slot capacity of the list.
    pub fn capacity(&self) -> i32 {
        self.raw().entries.capacity
    }

    /// Internal preload status flags.
    pub fn flags(&self) -> u32 {
        self.raw().entries.owned as u32
    }
}

/// Borrowed read-only view of a polymorphic [`ReadUnit`].
#[derive(Clone, Copy)]
pub struct ReadUnitRef<'t> {
    ptr: NonNull<ReadUnit>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ReadUnitRef<'t> {
    /// # Safety
    /// `ptr` must point to a live `ReadUnit` for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<ReadUnit>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn vtable_class(&self) -> Option<Class> {
        // SAFETY: live `ReadUnit` has a valid vtable pointer.
        let vt = unsafe { (*self.ptr.as_ptr()).vt } as usize;
        Class::of_vtable(vt)
    }

    fn is_a<T: VTClass>(&self) -> bool {
        self.vtable_class().is_some_and(Class::is::<T>)
    }

    /// Concrete class of this read unit determined via RTTI.
    pub fn kind(&self) -> ReadUnitKind {
        let Some(class) = self.vtable_class() else {
            return ReadUnitKind::Unknown;
        };
        if class.is::<ReadUnitNorm>() {
            ReadUnitKind::Norm
        } else if class.is::<ReadUnitPhase>() {
            ReadUnitKind::Phase
        } else if class.is::<ReadUnitRoom>() {
            ReadUnitKind::Room
        } else if class.is::<ReadUnitExternal>() {
            ReadUnitKind::External
        } else if class.is::<ReadUnitDebug>() {
            ReadUnitKind::Debug
        } else {
            ReadUnitKind::Unknown
        }
    }

    /// RTTI class name of this read unit.
    pub fn class_name(&self) -> &'static str {
        self.vtable_class().map_or("<unknown>", Class::name)
    }

    /// Whether this read unit is still loading resources.
    pub fn is_loading(&self) -> bool {
        let raw = self.ptr.as_ptr();
        // SAFETY: live `ReadUnit` dispatches `vIsLoading` cleanly as a read-only query.
        unsafe { ((*(*raw).vt).vIsLoading)(raw) }
    }

    /// Whether this read unit has finished loading and is ready for playback.
    pub fn is_ready(&self) -> bool {
        let raw = self.ptr.as_ptr();
        // SAFETY: live `ReadUnit` dispatches `vIsReady` cleanly as a read-only query.
        unsafe { ((*(*raw).vt).vIsReady)(raw) }
    }

    /// Whether this read unit has pending async I/O or release work.
    pub fn is_busy(&self) -> bool {
        let raw = self.ptr.as_ptr();
        // SAFETY: live `ReadUnit` dispatches `vIsBusy` cleanly as a read-only query.
        unsafe { ((*(*raw).vt).vIsBusy)(raw) }.get()
    }

    /// Parsed scene data owned by this read unit, if available.
    pub fn scene_data(&self) -> Option<SceneDataRef<'t>> {
        let raw = self.ptr.as_ptr();
        // SAFETY: live `ReadUnit` returns null or its embedded `SceneData`.
        let ptr = NonNull::new(unsafe { ((*(*raw).vt).vGetSceneData)(raw) })?;
        Some(unsafe { SceneDataRef::new(ptr) })
    }

    /// Debug path reported by this read unit, if non-empty.
    pub fn debug_path(&self) -> Option<String> {
        let raw = self.ptr.as_ptr();
        let mut buf: [c_char; DEBUG_PATH_BUF_LEN] = [0; DEBUG_PATH_BUF_LEN];
        // SAFETY: `buf` is writable for `DEBUG_PATH_BUF_LEN` bytes.
        unsafe { ((*(*raw).vt).vGetDebugPath)(raw, buf.as_mut_ptr().cast(), DEBUG_PATH_BUF_LEN as u32) };
        let path = buf.to_string_acp();
        (!path.is_empty()).then_some(path)
    }

    /// Downcasts to [`ReadUnitNormRef`] when this read unit is `Event::ReadUnitNorm`.
    pub fn as_norm(&self) -> Option<ReadUnitNormRef<'t>> {
        self.is_a::<ReadUnitNorm>().then(|| ReadUnitNormRef {
            ptr: self.ptr.cast::<ReadUnitNorm>(),
            _token: PhantomData,
        })
    }

    /// Downcasts to [`ReadUnitExternalRef`] for phase or room external read units.
    pub fn as_external(&self) -> Option<ReadUnitExternalRef<'t>> {
        self.is_a::<ReadUnitExternal>()
            .then(|| ReadUnitExternalRef {
                ptr: self.ptr.cast::<ReadUnitExternal>(),
                _token: PhantomData,
            })
    }

    /// Downcasts to [`ReadUnitDebugRef`] when this read unit is `Event::ReadUnitDebug`.
    pub fn as_debug(&self) -> Option<ReadUnitDebugRef<'t>> {
        self.is_a::<ReadUnitDebug>().then(|| ReadUnitDebugRef {
            ptr: self.ptr.cast::<ReadUnitDebug>(),
            _token: PhantomData,
        })
    }
}

/// Borrowed mutable view of a polymorphic [`ReadUnit`].
pub struct ReadUnitMut<'t> {
    ptr: NonNull<ReadUnit>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> ReadUnitMut<'t> {
    /// # Safety
    /// `ptr` must point to an exclusively borrowed live `ReadUnit` for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<ReadUnit>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Read-only view of this read unit.
    pub fn as_ref(&self) -> ReadUnitRef<'_> {
        ReadUnitRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable view of the parsed scene data owned by this read unit, if available.
    pub fn scene_data_mut(&mut self) -> Option<SceneDataMut<'_>> {
        let raw = self.ptr.as_ptr();
        let ptr = NonNull::new(unsafe { ((*(*raw).vt).vGetSceneData)(raw) })?;
        Some(unsafe { SceneDataMut::new(ptr) })
    }

    /// Starts asynchronous loading on this read unit.
    pub fn begin_load(&mut self) {
        let raw = self.ptr.as_ptr();
        unsafe { ((*(*raw).vt).vBeginLoad)(raw) };
    }

    /// Releases files and parsed data held by this read unit.
    pub fn unload(&mut self) {
        let raw = self.ptr.as_ptr();
        unsafe { ((*(*raw).vt).vUnload)(raw) };
    }

    /// Mutable downcast to [`ReadUnitNormMut`].
    pub fn as_norm_mut(&mut self) -> Option<ReadUnitNormMut<'_>> {
        self.as_ref().is_a::<ReadUnitNorm>().then(|| ReadUnitNormMut {
            ptr: self.ptr.cast::<ReadUnitNorm>(),
            _token: PhantomData,
        })
    }

    /// Mutable downcast to [`ReadUnitExternalMut`].
    pub fn as_external_mut(&mut self) -> Option<ReadUnitExternalMut<'_>> {
        self.as_ref()
            .is_a::<ReadUnitExternal>()
            .then(|| ReadUnitExternalMut {
                ptr: self.ptr.cast::<ReadUnitExternal>(),
                _token: PhantomData,
            })
    }

    /// Mutable downcast to [`ReadUnitDebugMut`].
    pub fn as_debug_mut(&mut self) -> Option<ReadUnitDebugMut<'_>> {
        self.as_ref()
            .is_a::<ReadUnitDebug>()
            .then(|| ReadUnitDebugMut {
                ptr: self.ptr.cast::<ReadUnitDebug>(),
                _token: PhantomData,
            })
    }
}

/// Read-only view of [`ReadUnitNorm`].
#[derive(Clone, Copy)]
pub struct ReadUnitNormRef<'t> {
    ptr: NonNull<ReadUnitNorm>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ReadUnitNormRef<'t> {
    fn raw(&self) -> &'t ReadUnitNorm {
        unsafe { self.ptr.as_ref() }
    }

    /// Loader flags describing available `.evn`, `.evt`, `.eff`, and movie resources.
    pub fn flags(&self) -> ReadUnitFlags {
        self.raw().flags
    }

    /// Current loader state machine stage.
    pub fn state(&self) -> ReadUnitNormState {
        self.raw().state
    }

    /// Sub-step within the current loader stage.
    pub fn step(&self) -> i32 {
        self.raw().step
    }

    /// Movie node identifier assigned during loading.
    pub fn movie_node_id(&self) -> i32 {
        self.raw().movieNodeId
    }

    /// Movie file path configured for this event.
    pub fn movie_path(&self) -> String {
        self.raw().moviePath.to_string_acp()
    }

    /// Movie playback parameters prepared by this loader.
    pub fn movie_params(&self) -> &'t MoviePlayParams {
        &self.raw().movieParams
    }

    /// File handle for the `.evn` archive.
    pub fn evn_file(&self) -> FileHandle {
        self.raw().evnFile
    }

    /// File handle for the `.evt` archive.
    pub fn evt_file(&self) -> FileHandle {
        self.raw().evtFile
    }

    /// Embedded parsed scene data.
    pub fn scene_data(&self) -> SceneDataRef<'t> {
        unsafe { SceneDataRef::new(NonNull::from(&self.raw().sceneData)) }
    }

    /// Actor object preload list.
    pub fn obj_read_list(&self) -> ObjReadListRef<'t> {
        ObjReadListRef {
            ptr: NonNull::from(&self.raw().objReadList),
            _token: PhantomData,
        }
    }
}

/// Mutable view of [`ReadUnitNorm`].
pub struct ReadUnitNormMut<'t> {
    ptr: NonNull<ReadUnitNorm>,
    _token: PhantomData<&'t mut ()>,
}

impl ReadUnitNormMut<'_> {
    /// Read-only view of this standalone read unit.
    pub fn as_ref(&self) -> ReadUnitNormRef<'_> {
        ReadUnitNormRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Updates the movie file path buffer.
    pub fn set_movie_path(&mut self, path: &str) {
        unsafe { self.ptr.as_mut().moviePath.set_from_str(path) };
    }

    /// Mutable reference to the movie playback parameters.
    pub fn movie_params_mut(&mut self) -> &mut MoviePlayParams {
        unsafe { &mut self.ptr.as_mut().movieParams }
    }

    /// Mutable view of the embedded scene data.
    pub fn scene_data_mut(&mut self) -> SceneDataMut<'_> {
        unsafe { SceneDataMut::new(NonNull::from(&mut self.ptr.as_mut().sceneData)) }
    }
}

/// Read-only view of [`ReadUnitExternal`] (phase or room loader).
#[derive(Clone, Copy)]
pub struct ReadUnitExternalRef<'t> {
    ptr: NonNull<ReadUnitExternal>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ReadUnitExternalRef<'t> {
    fn raw(&self) -> &'t ReadUnitExternal {
        unsafe { self.ptr.as_ref() }
    }

    /// Loader flags describing available external resources.
    pub fn flags(&self) -> ReadUnitFlags {
        self.raw().flags
    }

    /// Current external loader stage.
    pub fn state(&self) -> ReadUnitExternalState {
        self.raw().state
    }

    /// Sub-step within the current loader stage.
    pub fn step(&self) -> i32 {
        self.raw().step
    }

    /// Embedded parsed scene data.
    pub fn scene_data(&self) -> SceneDataRef<'t> {
        unsafe { SceneDataRef::new(NonNull::from(&self.raw().sceneData)) }
    }

    /// Actor object preload list.
    pub fn obj_read_list(&self) -> ObjReadListRef<'t> {
        ObjReadListRef {
            ptr: NonNull::from(&self.raw().objReadList),
            _token: PhantomData,
        }
    }
}

/// Mutable view of [`ReadUnitExternal`].
pub struct ReadUnitExternalMut<'t> {
    ptr: NonNull<ReadUnitExternal>,
    _token: PhantomData<&'t mut ()>,
}

impl ReadUnitExternalMut<'_> {
    /// Read-only view of this external read unit.
    pub fn as_ref(&self) -> ReadUnitExternalRef<'_> {
        ReadUnitExternalRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable view of the embedded scene data.
    pub fn scene_data_mut(&mut self) -> SceneDataMut<'_> {
        unsafe { SceneDataMut::new(NonNull::from(&mut self.ptr.as_mut().sceneData)) }
    }
}

/// Read-only view of [`ReadUnitDebug`].
#[derive(Clone, Copy)]
pub struct ReadUnitDebugRef<'t> {
    ptr: NonNull<ReadUnitDebug>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ReadUnitDebugRef<'t> {
    fn raw(&self) -> &'t ReadUnitDebug {
        unsafe { self.ptr.as_ref() }
    }

    /// Loader flags describing available debug resources.
    pub fn flags(&self) -> ReadUnitFlags {
        self.raw().flags
    }

    /// Current debug loader stage.
    pub fn state(&self) -> ReadUnitDebugState {
        self.raw().state
    }

    /// Sub-step within the current loader stage.
    pub fn step(&self) -> i32 {
        self.raw().step
    }

    /// Debug load priority value.
    pub fn debug_priority(&self) -> i32 {
        self.raw().debugPriority
    }

    /// Index of the debug section currently being loaded.
    pub fn section_index(&self) -> i32 {
        self.raw().sectionIndex
    }

    /// Step counter within the active debug section.
    pub fn section_step(&self) -> i32 {
        self.raw().sectionStep
    }

    /// Sub-step counter within the active debug section.
    pub fn section_sub_step(&self) -> i32 {
        self.raw().sectionSubStep
    }

    /// Movie node identifier assigned during debug loading.
    pub fn movie_node_id(&self) -> i32 {
        self.raw().movieNodeId
    }

    /// Status message recorded by the debug loader.
    pub fn status_message(&self) -> String {
        self.raw().statusMessage.to_string_acp()
    }

    /// Embedded parsed scene data.
    pub fn scene_data(&self) -> SceneDataRef<'t> {
        unsafe { SceneDataRef::new(NonNull::from(&self.raw().sceneData)) }
    }

    /// Actor object preload list.
    pub fn obj_read_list(&self) -> ObjReadListRef<'t> {
        ObjReadListRef {
            ptr: NonNull::from(&self.raw().objReadList),
            _token: PhantomData,
        }
    }
}

/// Mutable view of [`ReadUnitDebug`].
pub struct ReadUnitDebugMut<'t> {
    ptr: NonNull<ReadUnitDebug>,
    _token: PhantomData<&'t mut ()>,
}

impl ReadUnitDebugMut<'_> {
    /// Read-only view of this debug read unit.
    pub fn as_ref(&self) -> ReadUnitDebugRef<'_> {
        ReadUnitDebugRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Mutable view of the embedded scene data.
    pub fn scene_data_mut(&mut self) -> SceneDataMut<'_> {
        unsafe { SceneDataMut::new(NonNull::from(&mut self.ptr.as_mut().sceneData)) }
    }
}
