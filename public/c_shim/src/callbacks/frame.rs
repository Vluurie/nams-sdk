use std::cell::Cell;
use std::ffi::c_void;
use std::mem::size_of;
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

use super::any_callback;
use crate::loader::{LoadedModule, fold_callbacks, for_each_callback, try_find_callback};
use crate::sdk_api::slice_ptr;

struct BackBufferGuard(*const BackBufferView<'static>);

impl Drop for BackBufferGuard {
    fn drop(&mut self) {
        CURRENT_BACK_BUFFER.with(|slot| slot.set(self.0));
    }
}

struct ShaderCreateState {
    shader: *mut c_void,
    overrides: Vec<Vec<u8>>,
}

struct ShaderCreateGuard(*mut ShaderCreateState);

impl Drop for ShaderCreateGuard {
    fn drop(&mut self) {
        CURRENT_SHADER_CREATE.with(|slot| slot.set(self.0));
    }
}

thread_local! {
    static CURRENT_BACK_BUFFER: Cell<*const BackBufferView<'static>> = const { Cell::new(null()) };
    static CURRENT_SHADER_CREATE: Cell<*mut ShaderCreateState> = const { Cell::new(null_mut()) };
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
        if ctx.is_null() || ctx.cast::<ShaderCreateState>() != active {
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
        // SAFETY: `ShaderCreateGuard` verified `ctx` is the active stack-local `ShaderCreateState` and cleared re-entrancy.
        let state = unsafe { &mut *active };
        // SAFETY: `state.shader` points to the live stack-local `ShaderCreate` for this callback.
        let shader = unsafe { &mut *state.shader.cast::<ShaderCreate<'_>>() };
        // SAFETY: caller guarantees `bytecode` covers `len` readable bytes during this call.
        let bytes = unsafe { from_raw_parts(bytecode, len) };
        match shader.override_bytecode(bytes) {
            Ok(()) => {
                state.overrides.push(bytes.to_vec());
                0
            }
            Err(err) => err as u32,
        }
    }))
    .unwrap_or(ShaderOverrideError::Unavailable as u32)
}

pub(super) fn register(options: &mut InitOptions, modules: &[LoadedModule]) {
    if any_callback(modules, |c| c.on_dll_main.is_some()) {
        options.set_on_dll_main(|| {
            for_each_callback(|c| c.on_dll_main, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_init.is_some()) {
        options.set_on_init(|_| {
            for_each_callback(|c| c.on_init, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_heaps_ready.is_some()) {
        options.set_on_heaps_ready(|| {
            for_each_callback(|c| c.on_heaps_ready, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_shutdown.is_some()) {
        options.set_on_shutdown(|| {
            for_each_callback(|c| c.on_shutdown, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_update.is_some()) {
        options.set_pre_update(|_| {
            fold_callbacks(
                OnUpdateResult::Normal,
                |c| c.on_update,
                |acc, f| match (acc, OnUpdateResult::from_raw(f())) {
                    (OnUpdateResult::NoFrame, _) | (_, OnUpdateResult::NoFrame) => {
                        OnUpdateResult::NoFrame
                    }
                    (OnUpdateResult::NoRender, _) | (_, OnUpdateResult::NoRender) => {
                        OnUpdateResult::NoRender
                    }
                    _ => OnUpdateResult::Normal,
                },
            )
        });
    }
    if any_callback(modules, |c| c.on_before_behavior_pre_update.is_some()) {
        options.set_on_before_behavior_pre_update(|_| {
            for_each_callback(|c| c.on_before_behavior_pre_update, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_after_behavior_pre_update.is_some()) {
        options.set_on_after_behavior_pre_update(|_| {
            for_each_callback(|c| c.on_after_behavior_pre_update, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_post_behavior_update.is_some()) {
        options.set_on_post_behavior_update(|_| {
            for_each_callback(|c| c.on_post_behavior_update, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_after_behavior_post_update.is_some()) {
        options.set_on_after_behavior_post_update(|_| {
            for_each_callback(|c| c.on_after_behavior_post_update, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_post_scene_tick.is_some()) {
        options.set_on_post_scene_tick(|_| {
            for_each_callback(|c| c.on_post_scene_tick, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_render_tick.is_some()) {
        options.set_on_render_tick(|_| {
            for_each_callback(|c| c.on_render_tick, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_after_present_draw.is_some()) {
        options.set_on_after_present_draw(|_, view| {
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
            for_each_callback(|c| c.on_after_present_draw, |f| f(&frame));
        });
    }
    if any_callback(modules, |c| c.on_frame.is_some()) {
        options.set_on_frame(|_| {
            for_each_callback(|c| c.on_frame, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_draw.is_some()) {
        options.set_on_draw(|_| {
            for_each_callback(|c| c.on_draw, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_audio.is_some()) {
        options.set_on_audio(|_| {
            for_each_callback(|c| c.on_audio, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_camera_tick.is_some()) {
        options.set_on_camera_tick(|| {
            let mut cfg = CameraTickConfig::new(CameraMode::Gameplay, 0, false);
            let mut overridden = false;
            for_each_callback(
                |c| c.on_camera_tick,
                |f| {
                    let mut candidate = cfg;
                    candidate.size = size_of::<CameraTickConfig>() as u32;
                    if f(&mut candidate) {
                        candidate.size = size_of::<CameraTickConfig>() as u32;
                        cfg = candidate;
                        overridden = true;
                    }
                },
            );
            overridden.then_some(cfg)
        });
    }
    if any_callback(modules, |c| c.on_camera_tick_after.is_some()) {
        options.set_on_camera_tick_after(|_| {
            for_each_callback(|c| c.on_camera_tick_after, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_swapchain_resize_pre.is_some()) {
        options.set_on_swapchain_resize_pre(|| {
            for_each_callback(|c| c.on_swapchain_resize_pre, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_swapchain_resize_post.is_some()) {
        options.set_on_swapchain_resize_post(|| {
            for_each_callback(|c| c.on_swapchain_resize_post, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_vram_exhausted.is_some()) {
        options.set_on_vram_exhausted(|| {
            fold_callbacks(0u64, |c| c.on_vram_exhausted, |acc, f| {
                acc.saturating_add(f())
            })
        });
    }
    if any_callback(modules, |c| c.on_shader_create.is_some()) {
        options.set_on_shader_create(|shader| {
            let stage = shader.stage();
            let backend = shader.backend();
            let (name_ptr, name_len) =
                shader.name().map_or((null(), 0), |s| slice_ptr(s.as_bytes()));
            let (source_ptr, source_len) = slice_ptr(shader.source_bytecode());
            let initial_bytecode = slice_ptr(shader.bytecode());
            let mut state = ShaderCreateState {
                shader: from_mut(shader).cast::<c_void>(),
                overrides: Vec::new(),
            };
            for_each_callback(
                |c| c.on_shader_create,
                |f| {
                    let (bytecode_ptr, bytecode_len) = state
                        .overrides
                        .last()
                        .map_or(initial_bytecode, |bytes| slice_ptr(bytes));
                    // SAFETY: `state.shader` stays live for the whole `on_shader_create` call.
                    let overridden = unsafe { &*state.shader.cast::<ShaderCreate<'_>>() }
                        .is_overridden();
                    let state_ptr = from_mut(&mut state);
                    let prev = CURRENT_SHADER_CREATE.with(|slot| slot.replace(state_ptr));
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
                        state_ptr.cast::<c_void>(),
                    );
                    f(&event);
                },
            );
        });
    }
    if any_callback(modules, |c| c.on_message.is_some()) {
        options.set_on_message(|event| {
            let _ = try_find_callback(
                |c| c.on_message,
                |f| {
                    if event.prevented {
                        return Some(());
                    }
                    f(event);
                    event.prevented.then_some(())
                },
            );
        });
    }
    if any_callback(modules, |c| c.on_input.is_some()) {
        options.set_on_input(|_| {
            for_each_callback(|c| c.on_input, |f| f());
        });
    }
    if any_callback(modules, |c| c.on_character_input.is_some()) {
        options.set_on_character_input(|input: &mut CharacterInput<'_>| {
            let ctrl = from_mut(input.input).cast::<c_void>();
            let combined = fold_callbacks(0u32, |c| c.on_character_input, |acc, f| {
                acc | f(input.handle.handle, input.kind, ctrl)
            });
            CharacterInputResult::from_raw(combined)
        });
    }
    if any_callback(modules, |c| c.on_after_handle_buttons.is_some()) {
        options.set_on_after_handle_buttons(|controller| {
            let ctrl = from_mut(controller).cast::<c_void>();
            for_each_callback(|c| c.on_after_handle_buttons, |f| f(ctrl));
        });
    }
}
