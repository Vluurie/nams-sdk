use std::cell::Cell;
use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{from_mut, null, null_mut};
use std::slice::from_raw_parts;

use nams_sdk::InitOptions;
use nams_sdk::events::{
    BackBufferView, CameraMode, CameraTickConfig, CharacterInput, CharacterInputResult,
    GraphicsBackend, OnUpdateResult, PresentFrame, ReadRgbaSink, ShaderCreate, ShaderCreateEvent,
    ShaderOverrideError,
};
use windows::core::Interface;

use super::NamsModuleCallbacks;
use crate::loader::with_callback;
use crate::sdk_api::slice_ptr;

thread_local! {
    static CURRENT_BACK_BUFFER: Cell<*const BackBufferView<'static>> = const { Cell::new(null()) };
    static CURRENT_SHADER_CREATE: Cell<*mut c_void> = const { Cell::new(null_mut()) };
}

struct BackBufferGuard(*const BackBufferView<'static>);

impl Drop for BackBufferGuard {
    fn drop(&mut self) {
        CURRENT_BACK_BUFFER.with(|slot| slot.set(self.0));
    }
}

struct ShaderCreateGuard(*mut c_void);

impl Drop for ShaderCreateGuard {
    fn drop(&mut self) {
        CURRENT_SHADER_CREATE.with(|slot| slot.set(self.0));
    }
}

extern "C" fn read_rgba_trampoline(ctx: *mut c_void, sink: ReadRgbaSink) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let view_ptr = CURRENT_BACK_BUFFER.with(Cell::get);
        if view_ptr.is_null() {
            return;
        }
        // SAFETY: `BackBufferGuard` keeps `view_ptr` live for the duration of the callback.
        let view = unsafe { &*view_ptr };
        if let Some(preview) = view.read_rgba() {
            let (ptr, len) = slice_ptr(&preview.rgba);
            sink(ctx, preview.width, preview.height, ptr, len);
        }
    }));
}

extern "C" fn shader_override_trampoline(
    ctx: *mut c_void,
    bytecode: *const u8,
    len: usize,
) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        let active = CURRENT_SHADER_CREATE.with(Cell::get);
        if ctx.is_null() || ctx != active {
            return ShaderOverrideError::Unavailable as u32;
        }
        if bytecode.is_null() || len == 0 {
            return ShaderOverrideError::Empty as u32;
        }
        if len > isize::MAX as usize || (bytecode as usize).checked_add(len).is_none() {
            return ShaderOverrideError::TooLarge as u32;
        }
        let prev = CURRENT_SHADER_CREATE.with(|slot| slot.replace(null_mut()));
        let _guard = ShaderCreateGuard(prev);
        // SAFETY: `ShaderCreateGuard` verified `ctx` is the active stack-local `ShaderCreate` and cleared re-entrancy.
        let shader = unsafe { &mut *ctx.cast::<ShaderCreate<'_>>() };
        // SAFETY: caller guarantees `bytecode` covers `len` readable bytes during this call.
        let bytes = unsafe { from_raw_parts(bytecode, len) };
        match shader.override_bytecode(bytes) {
            Ok(()) => 0,
            Err(err) => err as u32,
        }
    }))
    .unwrap_or(ShaderOverrideError::Unavailable as u32)
}

pub(super) fn register(options: &mut InitOptions, cb: &NamsModuleCallbacks) {
    if cb.on_dll_main.is_some() {
        options.set_on_dll_main(|| {
            let _ = with_callback(|c| c.on_dll_main, |f| f());
        });
    }
    if cb.on_init.is_some() {
        options.set_on_init(|_| {
            let _ = with_callback(|c| c.on_init, |f| f());
        });
    }
    if cb.on_heaps_ready.is_some() {
        options.set_on_heaps_ready(|| {
            let _ = with_callback(|c| c.on_heaps_ready, |f| f());
        });
    }
    if cb.on_shutdown.is_some() {
        options.set_on_shutdown(|| {
            let _ = with_callback(|c| c.on_shutdown, |f| f());
        });
    }
    if cb.on_update.is_some() {
        options.set_pre_update(|_| {
            with_callback(|c| c.on_update, |f| OnUpdateResult::from_raw(f()))
                .unwrap_or(OnUpdateResult::Normal)
        });
    }
    if cb.on_before_behavior_pre_update.is_some() {
        options.set_on_before_behavior_pre_update(|_| {
            let _ = with_callback(|c| c.on_before_behavior_pre_update, |f| f());
        });
    }
    if cb.on_after_behavior_pre_update.is_some() {
        options.set_on_after_behavior_pre_update(|_| {
            let _ = with_callback(|c| c.on_after_behavior_pre_update, |f| f());
        });
    }
    if cb.on_post_behavior_update.is_some() {
        options.set_on_post_behavior_update(|_| {
            let _ = with_callback(|c| c.on_post_behavior_update, |f| f());
        });
    }
    if cb.on_after_behavior_post_update.is_some() {
        options.set_on_after_behavior_post_update(|_| {
            let _ = with_callback(|c| c.on_after_behavior_post_update, |f| f());
        });
    }
    if cb.on_post_scene_tick.is_some() {
        options.set_on_post_scene_tick(|_| {
            let _ = with_callback(|c| c.on_post_scene_tick, |f| f());
        });
    }
    if cb.on_render_tick.is_some() {
        options.set_on_render_tick(|_| {
            let _ = with_callback(|c| c.on_render_tick, |f| f());
        });
    }
    if cb.on_after_present_draw.is_some() {
        options.set_on_after_present_draw(|_, view| {
            let _ = with_callback(
                |c| c.on_after_present_draw,
                |f| {
                    let (texture, device, queue_or_context) = match view.backend() {
                        GraphicsBackend::D3d11 => match view.d3d11() {
                            Some(d) => (d.texture.as_raw(), d.device.as_raw(), d.context.as_raw()),
                            None => (null_mut(), null_mut(), null_mut()),
                        },
                        GraphicsBackend::D3d12 => match view.d3d12() {
                            Some(d) => (d.texture.as_raw(), d.device.as_raw(), d.queue.as_raw()),
                            None => (null_mut(), null_mut(), null_mut()),
                        },
                        _ => (null_mut(), null_mut(), null_mut()),
                    };
                    let frame = PresentFrame::new(
                        view.backend(),
                        view.width(),
                        view.height(),
                        texture,
                        device,
                        queue_or_context,
                        Some(read_rgba_trampoline),
                    );
                    let ptr = (view as *const BackBufferView<'_>).cast::<BackBufferView<'static>>();
                    let prev = CURRENT_BACK_BUFFER.with(|slot| slot.replace(ptr));
                    let _guard = BackBufferGuard(prev);
                    f(&frame);
                },
            );
        });
    }
    if cb.on_frame.is_some() {
        options.set_on_frame(|_| {
            let _ = with_callback(|c| c.on_frame, |f| f());
        });
    }
    if cb.on_draw.is_some() {
        options.set_on_draw(|_| {
            let _ = with_callback(|c| c.on_draw, |f| f());
        });
    }
    if cb.on_audio.is_some() {
        options.set_on_audio(|_| {
            let _ = with_callback(|c| c.on_audio, |f| f());
        });
    }
    if cb.on_camera_tick.is_some() {
        options.set_on_camera_tick(|| {
            with_callback(
                |c| c.on_camera_tick,
                |f| {
                    let mut cfg = CameraTickConfig::new(CameraMode::Gameplay, 0, false);
                    if f(&mut cfg) { Some(cfg) } else { None }
                },
            )
            .flatten()
        });
    }
    if cb.on_camera_tick_after.is_some() {
        options.set_on_camera_tick_after(|_| {
            let _ = with_callback(|c| c.on_camera_tick_after, |f| f());
        });
    }
    if cb.on_swapchain_resize_pre.is_some() {
        options.set_on_swapchain_resize_pre(|| {
            let _ = with_callback(|c| c.on_swapchain_resize_pre, |f| f());
        });
    }
    if cb.on_swapchain_resize_post.is_some() {
        options.set_on_swapchain_resize_post(|| {
            let _ = with_callback(|c| c.on_swapchain_resize_post, |f| f());
        });
    }
    if cb.on_vram_exhausted.is_some() {
        options.set_on_vram_exhausted(|| {
            with_callback(|c| c.on_vram_exhausted, |f| f()).unwrap_or(0)
        });
    }
    if cb.on_shader_create.is_some() {
        options.set_on_shader_create(|shader| {
            let _ = with_callback(
                |c| c.on_shader_create,
                |f| {
                    let stage = shader.stage();
                    let backend = shader.backend();
                    let overridden = shader.is_overridden();
                    let (name_ptr, name_len) =
                        shader.name().map_or((null(), 0), |s| slice_ptr(s.as_bytes()));
                    let (bytecode_ptr, bytecode_len) = slice_ptr(shader.bytecode());
                    let (source_ptr, source_len) = slice_ptr(shader.source_bytecode());
                    let ctx = from_mut(shader).cast::<c_void>();
                    let prev = CURRENT_SHADER_CREATE.with(|slot| slot.replace(ctx));
                    let _guard = ShaderCreateGuard(prev);
                    let event = ShaderCreateEvent::new(
                        stage,
                        backend,
                        overridden,
                        name_ptr,
                        name_len,
                        bytecode_ptr,
                        bytecode_len,
                        source_ptr,
                        source_len,
                        Some(shader_override_trampoline),
                        ctx,
                    );
                    f(&event);
                },
            );
        });
    }
    if cb.on_message.is_some() {
        options.set_on_message(|event| {
            let _ = with_callback(|c| c.on_message, |f| f(event));
        });
    }
    if cb.on_input.is_some() {
        options.set_on_input(|_| {
            let _ = with_callback(|c| c.on_input, |f| f());
        });
    }
    if cb.on_character_input.is_some() {
        options.set_on_character_input(|input: &mut CharacterInput<'_>| {
            with_callback(
                |c| c.on_character_input,
                |f| {
                    let ctrl = from_mut(input.input).cast::<c_void>();
                    CharacterInputResult::from_raw(f(input.handle.handle, input.kind, ctrl))
                },
            )
            .unwrap_or(CharacterInputResult::NORMAL)
        });
    }
    if cb.on_after_handle_buttons.is_some() {
        options.set_on_after_handle_buttons(|controller| {
            let _ = with_callback(
                |c| c.on_after_handle_buttons,
                |f| f(from_mut(controller).cast::<c_void>()),
            );
        });
    }
}
