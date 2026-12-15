use nierbindings::bindings::Fw::MainSceneState;
use nierbindings::bindings::Hw::GridLoaderSlot;
use nierbindings::bindings::UI::cPF::MainMenuData;
use nierbindings::bindings::hap::cRoomReadInfo;
use nierbindings::gameext::threads::{Loader, Scene};

use super::InitOptions;
use crate::events::FileEvent;

impl InitOptions {
    /// Runs on the scene task on a switch between [`MainSceneState`] values, with the previous and
    /// new state.
    pub fn set_on_scene_state_changed(&mut self, handler: fn(MainSceneState, MainSceneState)) {
        self.on_scene_state_changed = Some(handler);
    }

    /// Runs on the scene task during a loading screen in each frame in which the built-in tick
    /// decided the screen can end. Return `false` to keep the screen up for this frame.
    pub fn set_on_loading_screen_tick(&mut self, handler: fn() -> bool) {
        self.on_loading_screen_tick = Some(handler);
    }

    /// Runs on the scene task with `&mut Scene` when the current scene is torn down, on a phase
    /// change and on return to the title screen. Entities are already destroyed; drop any per-scene
    /// state here.
    pub fn set_on_scene_cleanup(&mut self, handler: fn(&mut Scene)) {
        self.on_scene_cleanup = Some(handler);
    }

    /// Runs on the scene task when entering another phase group or subphase, with the phase group
    /// and subphase name CRC.
    pub fn set_on_subphase_changed(&mut self, handler: fn(i32, u32)) {
        self.on_subphase_changed = Some(handler);
    }

    /// Runs on the grid loader thread with `&Loader` when the textures and models of a map grid
    /// finish loading.
    pub fn set_on_grid_loaded(&mut self, handler: fn(&Loader, &mut GridLoaderSlot)) {
        self.on_grid_loaded = Some(handler);
    }

    /// Runs on the scene task when a streamed room grid is unloaded. Objects that lived in it are
    /// gone.
    pub fn set_on_room_unload(&mut self, handler: fn(&mut cRoomReadInfo)) {
        self.on_room_unload = Some(handler);
    }

    /// Runs on the main loop / file-manager thread once per load when a file finishes reading. The
    /// file manager lock is held during this call: do not block on another thread.
    pub fn set_on_file_read_end(&mut self, handler: fn(&FileEvent)) {
        self.on_file_read_end = Some(handler);
    }

    /// Runs on the main loop / file-manager thread before a loaded file's bytes are freed. The
    /// file manager lock is held during this call: do not block on another thread.
    pub fn set_on_file_release(&mut self, handler: fn(&FileEvent)) {
        self.on_file_release = Some(handler);
    }

    /// Runs on the main loop / file-manager thread when a requested file does not exist in the
    /// mounted file system. The file manager lock is held during this call.
    pub fn set_on_file_not_found(&mut self, handler: fn(&FileEvent)) {
        self.on_file_not_found = Some(handler);
    }

    /// Runs on the scene task after the Ruby scripting runtime compiles a script and NAMS registers
    /// its built-in Ruby methods.
    pub fn set_on_mruby_script_loaded(&mut self, handler: fn()) {
        self.on_mruby_script_loaded = Some(handler);
    }

    /// Runs on the caller thread (scene task or gameplay worker) before a background music track
    /// starts, with the track name (`BGM_…`) and flags. Return `false` to suppress the track.
    pub fn set_on_background_music(&mut self, handler: fn(&str, i32) -> bool) {
        self.on_background_music = Some(handler);
    }

    /// Runs on the scene task when the title menu transitions out.
    pub fn set_on_title_menu_transition_out(&mut self, handler: fn(&mut MainMenuData)) {
        self.on_title_menu_transition_out = Some(handler);
    }

    /// Runs on the save-IO tick right before a save slot is written to disk, with the slot index.
    pub fn set_on_save_write(&mut self, handler: fn(i32)) {
        self.on_save_write = Some(handler);
    }

    /// Runs on the save-IO tick after a save slot finishes loading, with the slot index.
    pub fn set_on_save_loaded(&mut self, handler: fn(i32)) {
        self.on_save_loaded = Some(handler);
    }
}
