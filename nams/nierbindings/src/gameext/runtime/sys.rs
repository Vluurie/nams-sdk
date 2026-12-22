use windows::Win32::System::Threading::{EnterCriticalSection, LeaveCriticalSection};

use crate::bindings::Hw::MemorySystem::CReadWriteLock;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Entity_GetTimeScale, GetPerformanceCounter, GetPerformanceFrequency, GetScaledFrametime,
    Hw_cCriticalSection_Init,
};
use crate::bindings::sys::ResourceMutex;
use crate::game_globals;

/// The time scale of the scene: the scene time-scale info value while set, else the
/// scene category of the time-scale manager, else 1.
#[allow(deprecated)]
pub fn scene_time_scale() -> f32 {
    unsafe { Entity_GetTimeScale(game_globals().g_SceneTimeScaleInfo.as_ptr()) }
}

/// Returns the frame time multiplied by the scene time scale.
///
/// The product of the raw frame time and the active scene time scale;
/// a time scale below one shortens the step by that factor.
///
/// # Examples
///
/// ```no_run
/// # use std::sync::atomic::{AtomicU32, Ordering};
/// # static SPENT_FRACTION: AtomicU32 = AtomicU32::new(0);
/// use nierbindings::gameext::sys::scaled_frametime;
///
/// // Charge spent so far plus this frame's step; whole units are consumed, the rest is kept.
/// let spent = f32::from_bits(SPENT_FRACTION.load(Ordering::Relaxed)) + scaled_frametime();
/// let seconds = spent.floor();
/// SPENT_FRACTION.store((spent - seconds).to_bits(), Ordering::Relaxed);
/// ```
#[allow(deprecated)]
pub fn scaled_frametime() -> f32 {
    unsafe { GetScaledFrametime() }
}

pub struct PerformanceCounter;

impl PerformanceCounter {
    /// The current `QueryPerformanceCounter` value in ticks; divide a difference by `frequency` for seconds.
    pub fn now() -> i64 {
        unsafe { GetPerformanceCounter() }
    }

    /// Ticks per second of the performance counter, from `QueryPerformanceFrequency`.
    pub fn frequency() -> i64 {
        unsafe { GetPerformanceFrequency() }
    }
}

impl ResourceMutex {
    /// Initialises the critical section with the engine's spin count of 4000 unless it already is;
    /// true when this call initialised it.
    #[allow(deprecated)]
    pub fn init(&mut self) -> bool {
        unsafe { Hw_cCriticalSection_Init(self).get() }
    }

    /// Enters the mutex's critical section, waiting while another thread holds it (the same thread may enter again); does nothing when the mutex was never initialised.
    pub fn enter(&mut self) {
        if self.isInitialized != 0 {
            unsafe { EnterCriticalSection(&mut self.criticalSection) }
        }
    }

    /// Leaves the critical section once, to be paired with an `enter`; does nothing when the mutex was never initialised.
    pub fn leave(&mut self) {
        if self.isInitialized != 0 {
            unsafe { LeaveCriticalSection(&mut self.criticalSection) }
        }
    }

    /// Runs `f` inside the critical section, which a panic in `f` leaves as well; a mutex whose
    /// `isInitialized` is not set runs `f` bare.
    pub fn with<R>(&mut self, f: impl FnOnce() -> R) -> R {
        struct Held<'a>(&'a mut ResourceMutex);

        impl Drop for Held<'_> {
            fn drop(&mut self) {
                self.0.leave();
            }
        }

        self.enter();
        let _held = Held(self);
        f()
    }

    /// Runs `f` inside the critical section of the mutex at `mutex` without forming a reference
    /// to it, for a mutex other threads lock at the same time. A panic in `f` leaves the section
    /// as well; a mutex that was never initialised runs `f` bare.
    ///
    /// # Safety
    /// `mutex` points at a mutex that stays alive through the call.
    pub unsafe fn with_raw<R>(mutex: *mut ResourceMutex, f: impl FnOnce() -> R) -> R {
        struct Held(*mut ResourceMutex);

        impl Drop for Held {
            fn drop(&mut self) {
                // SAFETY: leaves the section entered below, on a mutex the caller keeps alive.
                unsafe { LeaveCriticalSection(&raw mut (*self.0).criticalSection) }
            }
        }

        // SAFETY: the caller keeps the mutex alive; the flag is set once, before first use.
        if unsafe { (*mutex).isInitialized } == 0 {
            return f();
        }
        // SAFETY: as above; the section synchronises every thread that takes it.
        unsafe { EnterCriticalSection(&raw mut (*mutex).criticalSection) };
        let _held = Held(mutex);
        f()
    }
}

impl CReadWriteLock {
    /// Enters the lock's critical section, exclusive for every caller and waiting while another thread holds it (the same thread may enter again); does nothing when the section was never initialised.
    pub fn enter(&mut self) {
        if self.m_bCriticalSectionInitalized != 0 {
            unsafe { EnterCriticalSection(&mut self.m_CriticalSection) }
        }
    }

    /// Leaves the lock's critical section once, to be paired with an `enter`; does nothing when the section was never initialised.
    pub fn leave(&mut self) {
        if self.m_bCriticalSectionInitalized != 0 {
            unsafe { LeaveCriticalSection(&mut self.m_CriticalSection) }
        }
    }
}
