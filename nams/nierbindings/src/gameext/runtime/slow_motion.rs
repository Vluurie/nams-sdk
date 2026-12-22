//! The slow-motion manager.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use nams_sdk_derive::with_unchecked;

use crate::bindings::Effect::TimeScaleCategoryId;
use crate::bindings::Managers::SloMoManager;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    SloMoManager_SetLowHealthSlow, SloMoManager_SetPlayerHitSlow, SloMoManager_Start,
    SloMoManager_StartBgmSlow, SloMoManager_StartFinishSlow, SloMoManager_StartNow,
};
use crate::game_globals;
use crate::gameext::threads::Scene;

/// Read view of the slow-motion manager, valid while the scene token is borrowed.
#[derive(Clone, Copy)]
pub struct SloMoRef<'t> {
    ptr: NonNull<SloMoManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> SloMoRef<'t> {
    /// Borrows the slow-motion manager for reading on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_SloMoManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t SloMoManager {
        // SAFETY: `&Scene` keeps every writer of the manager out for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the main slow motion runs; the hit, low-health, finish and BGM slows do not set it.
    pub fn active(self) -> bool {
        self.mgr().active.get()
    }

    /// Frames at 60 fps left of the main slow motion, counted down by the scene time scale.
    pub fn remaining_frames(self) -> f32 {
        self.mgr().remaining
    }

    /// Frames at 60 fps the main slow motion last started or extended with; `None` while none runs.
    pub fn duration_frames(self) -> Option<f32> {
        let mgr = self.mgr();
        mgr.active.get().then_some(mgr.duration)
    }

    /// Category the main slow motion spares, `Scene` when none; only `Player` keeps full speed.
    pub fn exempt_category(self) -> TimeScaleCategoryId {
        self.mgr().exempt_category
    }
}

/// Write view of the slow-motion manager, valid while the scene token is borrowed exclusively.
pub struct SloMoMut<'t> {
    ptr: NonNull<SloMoManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> SloMoMut<'t> {
    /// Borrows the slow-motion manager for changes on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().g_SloMoManager),
            _token: PhantomData,
        }
    }

    fn mgr_mut(&mut self) -> &mut SloMoManager {
        // SAFETY: `&mut Scene` gives this view the only access to the manager for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SloMoRef<'_> {
        SloMoRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Starts the main slow motion, in frames at 60 fps; no-op while blocked, a delay drops `exempt`, only `Player` keeps full speed.
    #[allow(deprecated)]
    pub fn start(
        &mut self,
        speed: f32,
        duration_frames: f32,
        delay_frames: f32,
        exempt: TimeScaleCategoryId,
    ) {
        // SAFETY: `&mut Scene` runs outside the parallel phases, so no lane calls into the manager.
        unsafe {
            SloMoManager_Start(
                self.ptr.as_ptr(),
                speed,
                duration_frames.max(0.0),
                delay_frames.max(0.0),
                exempt,
            )
        };
    }

    /// Starts the main slow motion now, in frames at 60 fps; a running one keeps its speed, only a longer duration extends it.
    #[allow(deprecated)]
    pub fn start_now(&mut self, speed: f32, duration_frames: f32) {
        // SAFETY: `&mut Scene` runs outside the parallel phases, so no lane calls into the manager.
        unsafe { SloMoManager_StartNow(self.ptr.as_ptr(), speed, duration_frames.max(0.0)) };
    }

    /// Scales `Player` by `scale` for `frames` frames, overwriting and ignoring blocks; `Enemy` and `Etc` slow down too.
    #[allow(deprecated)]
    pub fn set_player_hit_slow(&mut self, scale: f32, frames: i32) {
        // SAFETY: `&mut Scene` runs outside the parallel phases, so no lane calls into the manager.
        unsafe { SloMoManager_SetPlayerHitSlow(self.ptr.as_ptr(), scale, frames.max(0)) };
    }

    /// Scales `Player` and `Enemy` by `scale` for `frames` frames; no sound, no effect, no block test.
    #[allow(deprecated)]
    pub fn set_low_health_slow(&mut self, scale: f32, frames: i32) {
        // SAFETY: `&mut Scene` runs outside the parallel phases, so no lane calls into the manager.
        unsafe { SloMoManager_SetLowHealthSlow(self.ptr.as_ptr(), scale, frames.max(0)) };
    }

    /// Scales `Player` and `Enemy` by `scale` for `frames` frames with sounds; no-op while blocked, one of two such channels.
    #[allow(deprecated)]
    pub fn start_finish_slow(&mut self, scale: f32, frames: i32) {
        // SAFETY: `&mut Scene` runs outside the parallel phases, so no lane calls into the manager.
        unsafe { SloMoManager_StartFinishSlow(self.ptr.as_ptr(), scale, frames.max(0)) };
    }

    /// Scales `Player` and `Enemy` by `scale`, not only the music, for `frames` frames; ignores blocks, false while one runs.
    #[allow(deprecated)]
    pub fn start_bgm_slow(&mut self, scale: f32, frames: i32) -> bool {
        // SAFETY: `&mut Scene` runs outside the parallel phases, so no lane calls into the manager.
        unsafe { SloMoManager_StartBgmSlow(self.ptr.as_ptr(), scale, frames.max(0)) }.get()
    }

    /// Sets the frames at 60 fps left of the running main slow motion, at least 0; no-op when none runs.
    pub fn set_remaining_frames(&mut self, frames: f32) {
        let mgr = self.mgr_mut();
        if mgr.active.get() {
            mgr.remaining = frames.max(0.0);
        }
    }

    /// Blocks `start` and `start_finish_slow` for `frames` frames and ends the main slow motion; other starts still run.
    pub fn block(&mut self, frames: i32) {
        self.mgr_mut().blocked_frames = frames.max(0);
    }
}
