use crate::CStrPtr;
use crate::bindings::Hw::Graphics::FadeManager;
use crate::bindings::funcgen::Funcs::{
    FADE_MANAGER_CheckFadeIDIsActive, FADE_MANAGER_SearchFadeIDExistDoneMaybe,
    FadeManager_GetActiveCount, initializeFadeAnimation,
};
use std::ffi::CStr;
use std::mem::transmute_copy;

pub mod bloom;
pub mod compute_buffer;
pub mod compute_context;
pub mod constant_buffer;
pub mod depth_surface;
pub mod display;
pub mod display_mode;
pub mod dx11_compute_context_1;
pub mod dx11_compute_context_2;
pub mod dx11_device_1;
pub mod dx11_device_2;
pub mod dx11_graphic_context_1;
pub mod dx11_graphic_context_2;
pub mod graphics_context;
pub mod graphics_device;
pub mod occlusionquery;
pub mod render_context;
pub mod render_target_impl;
pub mod shader_library;
pub mod texture;
pub mod texture_impl;
pub mod texture_resource_manager;
pub mod vertex_layout;

impl FadeManager {
    /// Fades running right now.
    pub fn active_count() -> i32 {
        unsafe { FadeManager_GetActiveCount() }
    }

    /// Starts a fade from `start_color` to `end_color` (0xAARRGGBB) over `duration` frames of 1/60 s (1/30 s while the global timestep mode is 1) and returns its id; `fade_id` 0 takes a fresh id, an id already fading restarts with the new values, -1 comes back while the fade manager is off or full, and bit 0 of `param` keeps the end colour after the fade ends instead of removing it.
    pub fn start(
        fade_id: i32,
        sort_layer: i32,
        start_color: i32,
        end_color: i32,
        duration: u32,
        name: &CStr,
        param: u32,
    ) -> i32 {
        unsafe {
            initializeFadeAnimation(
                fade_id,
                sort_layer,
                start_color,
                end_color,
                duration,
                name.as_cptr(),
                param,
            )
        }
    }

    /// Whether the fade `fade_id` has reached its end colour or no longer exists; false while it still runs and while the fade manager is off.
    pub fn is_done(fade_id: i32) -> bool {
        unsafe { FADE_MANAGER_SearchFadeIDExistDoneMaybe(fade_id).get() }
    }

    /// Ends the fade `fade_id`, which is removed at the next fade tick; does nothing for an unknown id or while the fade manager is off.
    pub fn finish(fade_id: i32) {
        unsafe { FADE_MANAGER_CheckFadeIDIsActive(fade_id) }
    }
}

pub trait Freeable {
    fn free(&mut self, flag: bool) {
        unsafe {
            transmute_copy::<_, &&extern "C" fn(&mut Self, bool)>(&self)(self, flag);
        }
    }
}

pub trait FreeableU32 {
    fn free(&mut self, flag: u32) {
        unsafe {
            transmute_copy::<_, &&extern "C" fn(&mut Self, u32)>(&self)(self, flag);
        }
    }
}
