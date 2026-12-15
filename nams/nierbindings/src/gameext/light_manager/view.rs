//! Token-scoped read view of the light manager.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::Texture::{RoomLightWork, cLightDataMinimum};
use crate::bindings::Hw::{cLightManager, cVec3};
use crate::bindings::Math::cVec4;
use crate::game_globals;
use crate::gameext::threads::{Frame, Scene};

/// Read view of the light manager, valid while the token is borrowed.
#[derive(Clone, Copy)]
pub struct LightManagerRef<'t> {
    ptr: NonNull<cLightManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> LightManagerRef<'t> {
    /// Borrows the light manager for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_LIGHT_MANAGER),
            _token: PhantomData,
        }
    }

    /// Borrows the light manager for reading after update and draw finish.
    pub fn of_frame(_frame: &'t Frame<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_LIGHT_MANAGER),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t cLightManager {
        // SAFETY: light manager state is updated during the frame tick and read-only during scene and draw.
        unsafe { self.ptr.as_ref() }
    }

    /// Current blended lighting profile used to shade the frame.
    pub fn current_light_data(self) -> &'t cLightDataMinimum {
        &self.mgr().currentLightData
    }

    /// Number of culled active lights populated for the current frame.
    pub fn active_light_count(self) -> usize {
        usize::try_from(self.mgr().activeLightCount)
            .unwrap_or(0)
            .min(self.mgr().activeLights.len())
    }

    /// Active culled lights populated for the current frame.
    pub fn active_lights(self) -> &'t [RoomLightWork] {
        let count = self.active_light_count();
        &self.mgr().activeLights[..count]
    }

    /// Active light entry `index`, or `None` when outside the active count.
    pub fn active_light(self, index: usize) -> Option<&'t RoomLightWork> {
        self.active_lights().get(index)
    }

    /// Room light table slot `index` (0..1024), or `None` when out of range.
    pub fn light_slot(self, index: usize) -> Option<&'t RoomLightWork> {
        self.mgr().lights.get(index)
    }

    /// World-space direction vector of directional light `index` (0..8), or `None` when out of range.
    pub fn directional_light_dir(self, index: usize) -> Option<cVec3> {
        let dir = self.mgr()._directionalLightDirsWorld.get(index)?;
        Some(cVec3::new(dir[0], dir[1], dir[2]))
    }

    /// RGBA color of directional light `index` (0..8), or `None` when out of range.
    pub fn directional_light_color(self, index: usize) -> Option<cVec4> {
        let color = self.mgr()._directionalLightColors.get(index)?;
        Some(cVec4::new(color[0], color[1], color[2], color[3]))
    }

    /// Whether a lighting profile transition blend is currently running.
    pub fn is_blending(self) -> bool {
        self.mgr().is_blending()
    }

    /// Remaining frames in the active lighting transition blend.
    pub fn blend_frames_remaining(self) -> f32 {
        self.mgr().blendFramesRemaining
    }

    /// Manual lighting blend progress value.
    pub fn blend_progress(self) -> f32 {
        self.mgr().blendProgress
    }

    /// Whether spotlight shadows are currently enabled.
    pub fn uses_spotlight_shadows(self) -> bool {
        self.mgr().useSpotlightShadows.get()
    }
}
