use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use nierbindings::abi::Abi;
use nierbindings::game_globals;

/// Time scale, shared by NAMS and every plugin.
#[doc(hidden)]
#[repr(C)]
#[derive(Debug, Abi)]
pub struct TimeManager {
    timescale_fps: AtomicU32,
    deterministic: AtomicBool,
}

impl TimeManager {
    #[doc(hidden)]
    pub const fn new() -> Self {
        Self {
            timescale_fps: AtomicU32::new(60),
            deterministic: AtomicBool::new(false),
        }
    }

    /// Sets the time scale: `1.0` is normal speed, `0.5` half speed, `0.0` frozen. Non-finite or
    /// negative values are ignored.
    pub fn set_timescale(&self, timescale: f32) {
        if !timescale.is_finite() || timescale < 0.0 {
            return;
        }
        let ticks = if timescale == 0.0 {
            u32::MAX
        } else {
            ((1.0 / timescale) * 60.0)
                .round()
                .clamp(1.0, u32::MAX as f32) as u32
        };
        self.timescale_fps.store(ticks, Ordering::SeqCst);
    }

    /// The current time scale.
    pub fn get_timescale(&self) -> f32 {
        let ticks = self.timescale_fps.load(Ordering::SeqCst).max(1);
        60.0 / ticks as f32
    }

    /// Whether every frame advances by exactly [`get_timescale`](Self::get_timescale),
    /// independent of the real frame time.
    pub fn is_deterministic(&self) -> bool {
        self.deterministic.load(Ordering::Relaxed)
    }

    #[doc(hidden)]
    pub fn set_deterministic(&self, enabled: bool) {
        self.deterministic.store(enabled, Ordering::SeqCst);
    }

    #[doc(hidden)]
    pub fn timescale_ptr(&self) -> *const u32 {
        self.timescale_fps.as_ptr()
    }
}

impl Default for TimeManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Frame-rate limit, shared by NAMS and every plugin.
#[doc(hidden)]
#[repr(C)]
#[derive(Abi)]
pub struct FpsManager {
    target_fps: AtomicU32,
    uncapped: AtomicBool,
}

impl FpsManager {
    #[doc(hidden)]
    pub const fn new() -> Self {
        Self {
            target_fps: AtomicU32::new(61.8f32.to_bits()),
            uncapped: AtomicBool::new(false),
        }
    }

    /// Sets the frame-rate limit. Non-finite or non-positive values are ignored.
    pub fn set_target_fps(&self, fps: f32) {
        if !fps.is_finite() || fps <= 0.0 {
            return;
        }
        if !self.uncapped.load(Ordering::Relaxed)
            && let Some(graphics) = unsafe { game_globals().g_GraphicsGlobals.m_pGraphics.as_mut() }
        {
            let step = (3000.0 / f64::from(fps)).round().clamp(1.0, i32::MAX as f64) as i32;
            graphics.m_iTimeStep2 = step;
        }
        self.target_fps.store(fps.to_bits(), Ordering::Relaxed);
    }

    /// The current frame-rate limit.
    pub fn get_target_fps(&self) -> f32 {
        f32::from_bits(self.target_fps.load(Ordering::Relaxed))
    }

    /// Whether the frame-rate limit is switched off.
    pub fn is_uncapped(&self) -> bool {
        self.uncapped.load(Ordering::Relaxed)
    }

    #[doc(hidden)]
    pub fn set_uncapped(&self, uncapped: bool) {
        self.uncapped.store(uncapped, Ordering::Relaxed);
    }
}

impl Default for FpsManager {
    fn default() -> Self {
        Self::new()
    }
}

/// The time scale, as NAMS runs it.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct TimeApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub set_timescale: extern "C" fn(timescale: f32),
    #[doc(hidden)]
    pub get_timescale: extern "C" fn() -> f32,
    #[doc(hidden)]
    pub is_deterministic: extern "C" fn() -> bool,
}

impl TimeApi {
    /// Sets the time scale: `1.0` is normal speed, `0.5` half speed. Above `2.0` the engine
    /// ticks several times per frame, `10.0` ticks it five times. In deterministic mode it
    /// always ticks once.
    pub fn set_timescale(&self, timescale: f32) {
        (self.set_timescale)(timescale);
    }

    /// The current time scale.
    pub fn get_timescale(&self) -> f32 {
        (self.get_timescale)()
    }

    /// Whether every frame advances by exactly [`get_timescale`](Self::get_timescale),
    /// independent of the real frame time.
    pub fn is_deterministic(&self) -> bool {
        (self.is_deterministic)()
    }
}

/// The frame-rate limit, as NAMS runs it.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct FpsApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub set_target_fps: extern "C" fn(fps: f32),
    #[doc(hidden)]
    pub get_target_fps: extern "C" fn() -> f32,
    #[doc(hidden)]
    pub is_uncapped: extern "C" fn() -> bool,
}

impl FpsApi {
    /// Sets the frame-rate limit.
    pub fn set_target_fps(&self, fps: f32) {
        (self.set_target_fps)(fps);
    }

    /// The current frame-rate limit.
    pub fn get_target_fps(&self) -> f32 {
        (self.get_target_fps)()
    }

    /// Whether the frame-rate limit is switched off.
    pub fn is_uncapped(&self) -> bool {
        (self.is_uncapped)()
    }
}
