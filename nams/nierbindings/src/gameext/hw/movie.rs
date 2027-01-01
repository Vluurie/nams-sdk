//! Movie queue playback and inspection.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ffi::CString;
use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use crate::bindings::Hw::{
    MovieControlFlags, MovieCreateFlags, MovieDecoderFlags, MovieDecoderState, MoviePlayParams,
    MovieSlot, MovieStatus, MovieStatusState, cHeapInfo,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    MovieQueue_GetStatusById, MovieQueue_HasActiveFrame, MovieQueue_IsEmpty, MovieQueue_PlayById,
    MovieQueue_SetVolume, MovieQueue_Start, MovieQueue_StopById,
};
use crate::gameext::threads::Scene;
use crate::{CCharArrayExt, CStrPtr, game_globals, zeroed_unchecked};

/// Non-zero identifier of a queued or playing movie slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MovieHandle(i32);

impl MovieHandle {
    /// Wraps a raw handle identifier; returns `None` for zero.
    pub const fn new(raw: i32) -> Option<Self> {
        if raw == 0 { None } else { Some(Self(raw)) }
    }

    /// Raw handle identifier.
    pub const fn raw(self) -> i32 {
        self.0
    }
}

/// Builds a fullscreen `MoviePlayParams` with default UV corners and the given creation flags.
pub fn movie_play_params(create_flags: MovieCreateFlags) -> MoviePlayParams {
    // SAFETY: `MoviePlayParams` is a plain-old-data C struct of floats, flags, and char bytes.
    let mut params: MoviePlayParams = unsafe { zeroed_unchecked() };
    params.quad.x = -1.0;
    params.quad.y = -1.0;
    params.quad.width = -1.0;
    params.quad.height = -1.0;
    params.quad.corners[0].u = 0.0;
    params.quad.corners[0].v = 0.0;
    params.quad.corners[1].u = 1.0;
    params.quad.corners[1].v = 0.0;
    params.quad.corners[2].u = 0.0;
    params.quad.corners[2].v = 1.0;
    params.quad.corners[3].u = 1.0;
    params.quad.corners[3].v = 1.0;
    params.create_flags = create_flags;
    params
}

/// Borrowed read-only view of one movie slot.
#[derive(Clone, Copy)]
pub struct MovieSlotRef<'t> {
    ptr: NonNull<MovieSlot>,
    _token: PhantomData<&'t ()>,
}

impl<'t> MovieSlotRef<'t> {
    fn slot(&self) -> &'t MovieSlot {
        // SAFETY: `ptr` points to a live slot in the movie queue for the duration of `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Handle identifier of this slot; `None` if unassigned.
    pub fn handle(&self) -> Option<MovieHandle> {
        MovieHandle::new(self.slot().handle_id)
    }

    /// Pool index assigned to this slot.
    pub fn slot_index(&self) -> i32 {
        self.slot().slot_index
    }

    /// Creation flags applied when the movie was started.
    pub fn create_flags(&self) -> MovieCreateFlags {
        self.slot().create_flags
    }

    /// Pending control flags for the slot.
    pub fn control_flags(&self) -> MovieControlFlags {
        self.slot().control_flags
    }

    /// Current playback status record for the slot.
    pub fn status(&self) -> &'t MovieStatus {
        &self.slot().status
    }

    /// High-level playback state of the slot.
    pub fn state(&self) -> MovieStatusState {
        self.slot().status.state
    }

    /// Internal decoder state machine step of the slot.
    pub fn decoder_state(&self) -> MovieDecoderState {
        self.slot().decoder.state
    }

    /// Internal decoder status flags of the slot.
    pub fn decoder_flags(&self) -> MovieDecoderFlags {
        self.slot().decoder.flags
    }

    /// Current decoded frame number, or negative before the first frame.
    pub fn current_frame(&self) -> i32 {
        self.slot().status.current_frame_no
    }

    /// Total number of frames reported by the movie header.
    pub fn total_frames(&self) -> i32 {
        self.slot().status.total_frames
    }

    /// Movie framerate in thousandths of a frame per second (e.g. `30000` for 30 fps).
    pub fn framerate(&self) -> i32 {
        self.slot().status.framerate
    }

    /// Display dimensions `(width, height)` reported by the movie header.
    pub fn dimensions(&self) -> (i32, i32) {
        (self.slot().status.disp_width, self.slot().status.disp_height)
    }

    /// Whether a frame has been presented for this slot.
    pub fn is_frame_uploaded(&self) -> bool {
        self.slot().is_frame_uploaded.get()
    }

    /// Whether this slot belongs to the reserved slot pool.
    pub fn is_reserved_slot(&self) -> bool {
        self.slot().is_reserved_slot.get()
    }

    /// Tag string attached to this slot.
    pub fn tag(&self) -> String {
        self.slot().decoder.tag.to_string_acp()
    }

    /// Movie file path being played in this slot.
    pub fn movie_path(&self) -> String {
        self.slot().decoder.movie_path.to_string_acp()
    }
}

/// Iterator over a linked list of movie slots.
pub struct MovieSlotIter<'t> {
    cur: *mut MovieSlot,
    _token: PhantomData<&'t ()>,
}

impl<'t> Iterator for MovieSlotIter<'t> {
    type Item = MovieSlotRef<'t>;

    fn next(&mut self) -> Option<Self::Item> {
        let ptr = NonNull::new(self.cur)?;
        // SAFETY: `ptr` points to a live node in the queue linked list for `'t`.
        self.cur = unsafe { ptr.as_ref().next };
        Some(MovieSlotRef {
            ptr,
            _token: PhantomData,
        })
    }
}

/// Read-only view of the movie queue, scoped to the scene thread.
#[derive(Clone, Copy)]
pub struct MovieQueueRef<'t> {
    _scene: PhantomData<&'t ()>,
}

impl<'t> MovieQueueRef<'t> {
    /// Borrows the movie queue for read-only inspection on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            _scene: PhantomData,
        }
    }

    /// Whether neither the pending list nor the active list holds any movie slot.
    #[allow(deprecated)]
    pub fn is_empty(&self) -> bool {
        // SAFETY: Borrowed on the scene thread while the queue lists are stable.
        unsafe { MovieQueue_IsEmpty() }
    }

    /// Whether at least one active movie slot has a live decoded frame.
    #[allow(deprecated)]
    pub fn has_active_frame(&self) -> bool {
        // SAFETY: Reads the queue's active-frame bitmask on the scene thread.
        unsafe { MovieQueue_HasActiveFrame() }.get()
    }

    /// Current global movie audio volume multiplier.
    pub fn volume(&self) -> f32 {
        *game_globals().g_MovieVolume
    }

    /// Playback state of `handle`, or `MovieStatusState::IDLE` if not queued or active.
    #[allow(deprecated)]
    pub fn status(&self, handle: MovieHandle) -> MovieStatusState {
        // SAFETY: Scans the pending and active queue lists on the scene thread.
        unsafe { MovieQueue_GetStatusById(handle.raw()) }
    }

    /// Iterates over movie slots waiting to move into the active queue.
    pub fn pending_slots(&self) -> MovieSlotIter<'t> {
        MovieSlotIter {
            cur: *game_globals().g_MoviePendingHead,
            _token: PhantomData,
        }
    }

    /// Iterates over currently active movie slots.
    pub fn active_slots(&self) -> MovieSlotIter<'t> {
        MovieSlotIter {
            cur: *game_globals().g_MovieActiveHead,
            _token: PhantomData,
        }
    }

    /// Finds the queued or active slot matching `handle`.
    pub fn find(&self, handle: MovieHandle) -> Option<MovieSlotRef<'t>> {
        self.pending_slots()
            .chain(self.active_slots())
            .find(|slot| slot.handle() == Some(handle))
    }
}

/// Mutable view of the movie queue, scoped to the scene thread.
pub struct MovieQueueMut<'t> {
    _scene: PhantomData<&'t mut ()>,
}

impl<'t> MovieQueueMut<'t> {
    /// Borrows the movie queue for mutation on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            _scene: PhantomData,
        }
    }

    /// Read-only view of the movie queue.
    pub fn as_ref(&self) -> MovieQueueRef<'_> {
        MovieQueueRef {
            _scene: PhantomData,
        }
    }

    /// Starts playing `path` with `params` using the default movie file heap pool.
    #[allow(deprecated)]
    pub fn start(&mut self, path: &str, params: &mut MoviePlayParams) -> Option<MovieHandle> {
        let c_path = CString::new(path).ok()?;
        // SAFETY: `c_path` stays alive for the call, `params` is valid, and a null heap selects
        // from the movie file heap pool.
        let id = unsafe { MovieQueue_Start(c_path.as_cptr(), params, null_mut()) };
        MovieHandle::new(id)
    }

    /// Starts playing `path` with `params` allocated on `heap` (or the default pool when null).
    ///
    /// # Safety
    /// `heap` must be null or point to a live heap valid for the movie slot's lifetime.
    #[allow(deprecated)]
    pub unsafe fn start_with_heap(
        &mut self,
        path: &str,
        params: &mut MoviePlayParams,
        heap: *mut cHeapInfo,
    ) -> Option<MovieHandle> {
        let c_path = CString::new(path).ok()?;
        let id = unsafe { MovieQueue_Start(c_path.as_cptr(), params, heap) };
        MovieHandle::new(id)
    }

    /// Requests playback start on the slot identified by `handle`.
    #[allow(deprecated)]
    pub fn play(&mut self, handle: MovieHandle) {
        // SAFETY: Mutates control flags on the scene thread for a non-zero handle.
        unsafe { MovieQueue_PlayById(handle.raw()) };
    }

    /// Requests playback start on every queued and active slot.
    #[allow(deprecated)]
    pub fn play_all(&mut self) {
        // SAFETY: Passing `0` applies the play flag to all allocated slots on the scene thread.
        unsafe { MovieQueue_PlayById(0) };
    }

    /// Requests playback stop on the slot identified by `handle`.
    #[allow(deprecated)]
    pub fn stop(&mut self, handle: MovieHandle) {
        // SAFETY: Mutates control flags and active-slot mask on the scene thread.
        unsafe { MovieQueue_StopById(handle.raw()) };
    }

    /// Writes `seek_frame` into `requested_seek_frame` for the queued or active slot matching `handle`.
    pub fn set_requested_seek_frame(&mut self, handle: MovieHandle, seek_frame: i32) -> bool {
        let mut lists = [
            *game_globals().g_MoviePendingHead,
            *game_globals().g_MovieActiveHead,
        ];
        for head in &mut lists {
            let mut cur = *head;
            while let Some(slot) = unsafe { cur.as_mut() } {
                if slot.handle_id == handle.raw() {
                    slot.requested_seek_frame = seek_frame;
                    return true;
                }
                cur = slot.next;
            }
        }
        false
    }

    /// Requests playback stop on every queued and active slot.
    #[allow(deprecated)]
    pub fn stop_all(&mut self) {
        // SAFETY: Passing `0` stops all allocated slots on the scene thread.
        unsafe { MovieQueue_StopById(0) };
    }

    /// Sets the global movie audio volume multiplier.
    #[allow(deprecated)]
    pub fn set_volume(&mut self, volume: f32) {
        // SAFETY: Writes the global movie volume scalar on the scene thread.
        unsafe { MovieQueue_SetVolume(volume) };
    }
}
