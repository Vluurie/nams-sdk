use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, read_unaligned, write_bytes};

use nierbindings::gameext::frame_capture::{presentation_texture, with_presentation_texture};
use nierbindings::gameext::mesh_textures::game_device;
use nierbindings::gameext::threads::{Present, Scene};
use nierbindings::gameext::{drain_main_tasks, drain_render_tasks};

use crate::events::{
    BackBufferView, CameraTickConfig, OnUpdateResult, PresentFrame, ShaderCreate,
    ShaderCreateEvent, WndprocEvent,
};

use super::{PUBLISH_GAME_VALUES, options, read_sized_event};

fn run_queued_tasks() {
    drain_main_tasks();
    if let Some(publish) = PUBLISH_GAME_VALUES.get() {
        publish();
    }
}

/// Table entry NAMS calls for each window message before it is handled: hands `event` to the
/// `InitOptions::set_on_message` handler. A null or misaligned `event`, or one whose `size` is
/// below this SDK's `WndprocEvent`, is ignored; an unhandled panic exits via the plugin panic hook.
pub extern "C" fn on_message(event: *mut WndprocEvent) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if event.is_null() || !event.is_aligned() {
            return;
        }
        // SAFETY: `event` is non-null and aligned; checking its leading `size` field confirms it
        // covers at least `size_of::<WndprocEvent>()` bytes before forming a mutable reference.
        if (unsafe { read_unaligned(event.cast::<u32>()) } as usize) < size_of::<WndprocEvent>() {
            return;
        }
        // SAFETY: `event` is non-null, aligned, sized, and uniquely borrowed for this callback.
        if let (Some(handler), Some(val)) = (options().on_message, unsafe { event.as_mut() }) {
            handler(val);
        }
    }));
}

/// Table entry NAMS calls once per scene-task frame before the scene update, also during loading
/// screens: runs the tasks this plugin queued with `queue_main`, then the `set_pre_update` handler
/// with the scene token, and returns its `OnUpdateResult` as `u32`; `Normal` without a handler (an
/// unhandled panic exits via the plugin panic hook).
pub extern "C" fn on_update() -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        run_queued_tasks();
        let Some(handler) = options().on_update else {
            return OnUpdateResult::Normal as u32;
        };
        // SAFETY: the loader invokes this callback on the scene task before the scene update.
        unsafe { Scene::with(|scene| handler(scene)) as u32 }
    }))
    .unwrap_or(OnUpdateResult::Normal as u32)
}

/// Table entry NAMS calls once per present: runs the tasks this plugin queued with `queue_render`,
/// then the `set_on_render_tick` handler with the present token. The tasks get the device and context
/// of this thread's presentation texture when one is set, else the D3D11 device in use, and do not run without one.
pub extern "C" fn on_render_tick() {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(texture) = presentation_texture() {
            // SAFETY: `texture` is a valid D3D11 texture interface for the current present call.
            if let Ok(device) = unsafe { texture.GetDevice() }
                && let Ok(context) = unsafe { device.GetImmediateContext() }
            {
                with_presentation_texture(&texture, || {
                    drain_render_tasks(&device, &context);
                    if let Some(handler) = options().on_render_tick {
                        // SAFETY: runs on the present thread during presentation.
                        unsafe { Present::with(|present| handler(present)) };
                    }
                });
                return;
            }
        }
        if let Some((device, context)) = game_device() {
            drain_render_tasks(&device, &context);
        }
        if let Some(handler) = options().on_render_tick {
            // SAFETY: runs on the present thread during presentation.
            unsafe { Present::with(|present| handler(present)) };
        }
    }));
}

/// Table entry NAMS calls before each camera manager tick: a `Some(config)` from the
/// `set_on_camera_tick` handler is written over `out`, cut or zero-padded to the size `out` reports.
/// `None`, a null `out`, or a reported size below 4 bytes leave `out` as it is; an unhandled panic
/// exits via the plugin panic hook.
pub extern "C" fn on_camera_tick(out: *mut CameraTickConfig) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(handler) = options().on_camera_tick else {
            return;
        };
        if out.is_null() {
            return;
        }
        // SAFETY: `out` is non-null and starts with its caller-provided byte size.
        let host_size = unsafe { read_unaligned(out.cast::<u32>()) } as usize;
        if host_size < size_of::<u32>() {
            return;
        }
        let Some(mut cfg) = handler() else {
            return;
        };
        // SAFETY: host provides at least `host_size` writable bytes at `out`.
        unsafe { write_camera_tick_config(out, host_size, &mut cfg) };
    }));
}

/// Writes `cfg` into `out`, truncating or zero-padding to `host_size` bytes.
///
/// # Safety
/// `out` must point to at least `host_size` writable bytes and must not overlap `cfg`.
#[doc(hidden)]
pub unsafe fn write_camera_tick_config(
    out: *mut CameraTickConfig,
    host_size: usize,
    cfg: &mut CameraTickConfig,
) {
    let own_size = size_of::<CameraTickConfig>();
    if host_size >= own_size {
        cfg.size = host_size as u32;
        // SAFETY: `out` holds `host_size >= own_size` writable bytes.
        unsafe {
            copy_nonoverlapping((&raw const *cfg).cast::<u8>(), out.cast::<u8>(), own_size);
            if host_size > own_size {
                write_bytes(out.cast::<u8>().add(own_size), 0, host_size - own_size);
            }
        }
    } else {
        cfg.size = host_size as u32;
        // SAFETY: `out` holds `host_size` writable bytes.
        unsafe { copy_nonoverlapping((&raw const *cfg).cast::<u8>(), out.cast::<u8>(), host_size) };
    }
}

/// Table entry NAMS calls when video memory ran out: returns the bytes the `set_on_vram_exhausted`
/// handler reports freed, which NAMS adds to its own count; 0 without a handler (an unhandled panic
/// exits via the plugin panic hook).
pub extern "C" fn on_vram_exhausted() -> u64 {
    catch_unwind(AssertUnwindSafe(|| {
        options().on_vram_exhausted.map_or(0, |handler| handler())
    }))
    .unwrap_or(0)
}

/// Table entry NAMS calls once per present after its overlays are drawn: builds a `BackBufferView`
/// of `frame` and runs the `set_on_after_present_draw` handler with the present token and that view.
/// A null `frame` or one whose `size` is below 8 bytes runs nothing.
pub extern "C" fn on_after_present_draw(frame: *const PresentFrame) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `frame` points to a valid `PresentFrame` for the duration of the present callback.
        if let Some(handler) = options().on_after_present_draw
            && let Some(view) = unsafe { BackBufferView::from_present_frame(frame) }
        {
            // SAFETY: runs on the present thread during presentation.
            unsafe { Present::with(|present| handler(present, &view)) };
        }
    }));
}

/// Table entry NAMS calls before a shader is compiled: copies `event` up to this SDK's size and runs
/// the `set_on_shader_create` handler with a `ShaderCreate` view of it. A null `event`, one whose
/// `size` is below 16 bytes, or one no view can be made of runs nothing.
pub extern "C" fn on_shader_create(event: *const ShaderCreateEvent) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(handler) = options().on_shader_create else {
            return;
        };
        // SAFETY: host passes a valid `ShaderCreateEvent` starting with its byte size.
        let Some(event) = (unsafe { read_sized_event(event, size_of::<u32>() * 4) }) else {
            return;
        };
        // SAFETY: host keeps every referenced slice and sink context alive for this call.
        if let Some(mut view) = unsafe { ShaderCreate::from_raw(&event) } {
            handler(&mut view);
        }
    }));
}
