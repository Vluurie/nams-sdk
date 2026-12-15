use nierbindings::bindings::cModel::CharaterController::CharacterController;
use nierbindings::gameext::threads::{Audio, Draw, Frame, Present, Scene, Update};

use super::InitOptions;
use crate::events::{
    BackBufferView, CameraTickConfig, CharacterInput, CharacterInputResult, OnUpdateResult,
    ShaderCreate, WndprocEvent,
};

impl InitOptions {
    /// Runs every frame on the scene task before the scene tick, the place to change any state
    /// safely, with the scene token every scene-only call takes. Tasks queued with
    /// `nierbindings::gameext::queue_main` run right before it each frame.
    ///
    /// The result decides the frame. When plugins disagree,
    /// [`NoFrame`](OnUpdateResult::NoFrame) wins over
    /// [`NoRender`](OnUpdateResult::NoRender), which wins over
    /// [`Normal`](OnUpdateResult::Normal).
    pub fn set_pre_update(&mut self, handler: fn(&mut Scene) -> OnUpdateResult) {
        self.on_update = Some(handler);
    }

    /// Each frame every object is updated in three passes over all entities: the pre-update
    /// (`vPreUpdate`, where the player reads its inputs), the update (`vUpdate`, where the
    /// player's movement state machine runs) and the post-update (`vPostUpdate`, where pods run
    /// their follow movement). This handler runs on the scene task right before the first pass.
    /// The frame's managers (layout spawning, act events, lock-on) have already run by then.
    pub fn set_on_before_behavior_pre_update(&mut self, handler: fn(&mut Scene)) {
        self.on_before_behavior_pre_update = Some(handler);
    }

    /// Runs on the scene task between the pre-update pass (`vPreUpdate`, including input reading,
    /// auto-chips, and hit detection) and the update pass (`vUpdate`): inputs are populated,
    /// nothing has moved yet. See
    /// [`set_on_before_behavior_pre_update`](Self::set_on_before_behavior_pre_update).
    pub fn set_on_after_behavior_pre_update(&mut self, handler: fn(&mut Scene)) {
        self.on_after_behavior_pre_update = Some(handler);
    }

    /// Runs every frame on the scene task after all entities updated, with `&mut Scene`. Use it for
    /// changes the entity update would overwrite, e.g. mesh visibility.
    pub fn set_on_post_behavior_update(&mut self, handler: fn(&mut Scene)) {
        self.on_post_behavior_update = Some(handler);
    }

    /// Runs on the scene task after the post-update pass (`vPostUpdate`), before animation
    /// managers and the camera manager run. Use this for post-update overrides such as moving a
    /// pod (`BehaviorFunnel::move_to`, or `set_pos` followed by `update_physics`). Later than
    /// [`set_on_post_behavior_update`](Self::set_on_post_behavior_update), which runs between
    /// the update and the post-update pass. See
    /// [`set_on_before_behavior_pre_update`](Self::set_on_before_behavior_pre_update).
    pub fn set_on_after_behavior_post_update(&mut self, handler: fn(&mut Scene)) {
        self.on_after_behavior_post_update = Some(handler);
    }

    /// Runs every frame on the scene task after the whole scene tick, also in frames that are not
    /// rendered, with `&mut Scene`.
    pub fn set_on_post_scene_tick(&mut self, handler: fn(&mut Scene)) {
        self.on_post_scene_tick = Some(handler);
    }

    /// Runs once per present, on the main loop thread after [`set_on_frame`](Self::set_on_frame).
    /// On D3D11 the immediate context is current and the tasks queued with
    /// `nierbindings::gameext::queue_render` run right before it. On D3D12 there is no D3D11
    /// context, and those tasks do not run.
    pub fn set_on_render_tick(&mut self, handler: fn(&Present)) {
        self.on_render_tick = Some(handler);
    }

    /// Runs once per present on the main loop thread, after NAMS drew its overlays into the back
    /// buffer and before the frame is shown, with a view of that back buffer: the frame as the
    /// player sees it.
    pub fn set_on_after_present_draw(&mut self, handler: fn(&Present, &BackBufferView)) {
        self.on_after_present_draw = Some(handler);
    }

    /// Runs on the main loop thread each time the update and the draw job both finished, before
    /// the audio thread is woken.
    pub fn set_on_frame(&mut self, handler: fn(&Frame)) {
        self.on_frame = Some(handler);
    }

    /// Runs at the end of each draw job, on the draw job's thread, while the update runs at the
    /// same time.
    pub fn set_on_draw(&mut self, handler: fn(&Draw)) {
        self.on_draw = Some(handler);
    }

    /// Runs every frame on the audio thread.
    pub fn set_on_audio(&mut self, handler: fn(&Audio)) {
        self.on_audio = Some(handler);
    }

    /// Runs on the scene task before the camera manager ticks. Return `Some(config)` to override
    /// the active camera mode, or `None` to leave the camera untouched; when several plugins return
    /// `Some`, the last plugin in load order decides.
    pub fn set_on_camera_tick(&mut self, handler: fn() -> Option<CameraTickConfig>) {
        self.on_camera_tick = Some(handler);
    }

    /// Runs on the scene task after the camera manager in frames where the camera is updated, with
    /// `&mut Scene` (skipped while a menu shows a model or the equipment page is open).
    pub fn set_on_camera_tick_after(&mut self, handler: fn(&mut Scene)) {
        self.on_camera_tick_after = Some(handler);
    }

    /// Runs on the main loop thread when the window size or resolution changes, before the back
    /// buffers are recreated. Release every texture or view created from the old back buffers.
    pub fn set_on_swapchain_resize_pre(&mut self, handler: fn()) {
        self.on_swapchain_resize_pre = Some(handler);
    }

    /// Runs on the main loop thread after the back buffers are recreated for the new window size
    /// or resolution. Recreate what you released in
    /// [`set_on_swapchain_resize_pre`](Self::set_on_swapchain_resize_pre).
    pub fn set_on_swapchain_resize_post(&mut self, handler: fn()) {
        self.on_swapchain_resize_post = Some(handler);
    }

    /// Runs on the main loop thread when video memory runs out while a render target or swapchain
    /// is created. Free GPU memory you can live without and return the bytes freed.
    pub fn set_on_vram_exhausted(&mut self, handler: fn() -> u64) {
        self.on_vram_exhausted = Some(handler);
    }

    /// Runs before a vertex, pixel, or compute shader is compiled on D3D11 or D3D12 (may run on
    /// startup or asset-loading worker threads). Inspect metadata or bytecode, or call
    /// [`ShaderCreate::override_bytecode`] to validate and substitute replacement bytecode.
    ///
    /// ```ignore
    /// use nams_sdk::prelude::*;
    ///
    /// plugin_config!("my_shader_mod", |options| {
    ///     options.set_on_shader_create(on_shader_create);
    /// });
    ///
    /// fn on_shader_create(shader: &mut ShaderCreate) {
    ///     if shader.stage() == ShaderStage::Pixel && shader.name() == Some("SaoMain") {
    ///         let _ = shader.override_bytecode(include_bytes!("my_sao_main.pso"));
    ///     }
    /// }
    /// ```
    pub fn set_on_shader_create(&mut self, handler: fn(&mut ShaderCreate)) {
        self.on_shader_create = Some(handler);
    }

    /// Runs on the main loop (window) thread for each window message before it is handled, except
    /// `WM_SETCURSOR` and Alt+F4. [`WndprocEvent::prevent_default`] swallows the message: the
    /// window procedure returns the result passed to it, and plugins after this one do not see it.
    pub fn set_on_message(&mut self, handler: fn(&mut WndprocEvent)) {
        self.on_message = Some(handler);
    }

    /// Runs every frame on the main loop thread with `&mut Update` after the keyboard, mouse, and
    /// pads are read. Changes made through `keyboard_device_mut`, `mouse_device_mut`, or
    /// `pad_device_mut` apply to the whole frame.
    pub fn set_on_input(&mut self, handler: fn(&mut Update)) {
        self.on_input = Some(handler);
    }

    /// Runs every frame on gameplay worker threads (`Lane`), in parallel across characters, before
    /// each character's input is processed. Do not touch scene-only globals here. A skip returned
    /// by any plugin counts.
    pub fn set_on_character_input(
        &mut self,
        handler: fn(&mut CharacterInput) -> CharacterInputResult,
    ) {
        self.on_character_input = Some(handler);
    }

    /// Runs every frame on gameplay workers (`Lane`) during `vPreUpdate` (before auto-chips) right
    /// after button and key presses are read into the character controller. To clear or gate
    /// actions on the scene task after auto-chips, use
    /// [`set_on_after_behavior_pre_update`](Self::set_on_after_behavior_pre_update).
    pub fn set_on_after_handle_buttons(&mut self, handler: fn(&mut CharacterController)) {
        self.on_after_handle_buttons = Some(handler);
    }
}
