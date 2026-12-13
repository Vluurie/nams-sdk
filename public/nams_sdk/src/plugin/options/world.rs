use nierbindings::bindings::Fw::MainSceneState;
use nierbindings::bindings::Hw::GridLoaderSlot;
use nierbindings::bindings::UI::cPF::MainMenuData;
use nierbindings::bindings::hap::cRoomReadInfo;
use nierbindings::gameext::threads::{Loader, Scene};

use super::InitOptions;
use crate::events::FileEvent;

impl InitOptions {
    /// Runs on a switch between the top-level states: loading screen (`STATE_LOADINGSCREEN`),
    /// gameplay (`STATE_PLAY`), the fade-out before a scene is left
    /// (`STATE_FADEOUT_AND_SUSPEND`), `STATE_3`, and the teardown of a scene (`CLEANUP`). The
    /// handler gets the previous and the new state. Use it to know when gameplay resumes or a
    /// loading screen begins, instead of polling the state every frame.
    pub fn set_on_scene_state_changed(&mut self, handler: fn(MainSceneState, MainSceneState)) {
        self.on_scene_state_changed = Some(handler);
    }

    /// Runs during a loading screen in each frame in which the built-in tick decided the screen
    /// can end; it is not called in the other frames. Return `false` to keep the screen up for
    /// this frame, for instance until data of your own has finished loading; it ends only when
    /// that tick and every plugin return `true`.
    pub fn set_on_loading_screen_tick(&mut self, handler: fn() -> bool) {
        self.on_loading_screen_tick = Some(handler);
    }

    /// Runs when the current scene is torn down, on a phase change and on the return to the
    /// title screen, in the scene's last step. The scene's entities were already destroyed
    /// during the fade-out before it, so do not touch objects you kept. Drop everything you hold
    /// that refers to entities or to the current map here.
    pub fn set_on_scene_cleanup(&mut self, handler: fn(&mut Scene)) {
        self.on_scene_cleanup = Some(handler);
    }

    /// Runs on entering another section of the story or map: the phase (a chapter, a dungeon,
    /// the title screen) or the subphase within it. The handler gets the phase group and the
    /// hash of the subphase name, the two values of `currentGlobalePhase`.
    pub fn set_on_subphase_changed(&mut self, handler: fn(i32, u32)) {
        self.on_subphase_changed = Some(handler);
    }

    /// Runs when the textures and models of a map grid finished loading, on the loader thread.
    pub fn set_on_grid_loaded(&mut self, handler: fn(&Loader, &mut GridLoaderSlot)) {
        self.on_grid_loaded = Some(handler);
    }

    /// Runs when a part of the map (a room, i.e. one streamed grid) was unloaded, with the room.
    /// Objects that lived in it are gone.
    pub fn set_on_room_unload(&mut self, handler: fn(&mut cRoomReadInfo)) {
        self.on_room_unload = Some(handler);
    }

    /// Runs once per load when a file finished reading, with the file and its bytes. The file
    /// manager is locked during the call: do not wait for another thread in it.
    pub fn set_on_file_read_end(&mut self, handler: fn(&FileEvent)) {
        self.on_file_read_end = Some(handler);
    }

    /// Runs before a loaded file's bytes are freed, with the file. Pointers into the bytes are
    /// invalid after the call, and a request for the file made in it is dropped. The file
    /// manager is locked during the call: do not wait for another thread in it. Files still
    /// loaded at shutdown are freed without it.
    pub fn set_on_file_release(&mut self, handler: fn(&FileEvent)) {
        self.on_file_release = Some(handler);
    }

    /// Runs when a requested file does not exist, with the file; it has no bytes. The file
    /// manager is locked during the call: do not wait for another thread in it.
    pub fn set_on_file_not_found(&mut self, handler: fn(&FileEvent)) {
        self.on_file_not_found = Some(handler);
    }

    /// Runs after the Ruby scripting engine compiled a script and NAMS added its own Ruby
    /// methods to it. The moment to add Ruby methods of your own, so HAP scripts can call them.
    pub fn set_on_mruby_script_loaded(&mut self, handler: fn()) {
        self.on_mruby_script_loaded = Some(handler);
    }

    /// Runs before a background music track starts, with the track's name (`BGM_…`) and the
    /// flags passed along. Return `false` to keep the track from playing.
    pub fn set_on_background_music(&mut self, handler: fn(&str, i32) -> bool) {
        self.on_background_music = Some(handler);
    }

    /// Runs when the title menu switches to `UIMainState::STARTING_TRANSITION_OUT` because the
    /// player picked the entry that leaves it, with the menu. The menu goes on from whatever
    /// state the handler leaves in it.
    pub fn set_on_title_menu_transition_out(&mut self, handler: fn(&mut MainMenuData)) {
        self.on_title_menu_transition_out = Some(handler);
    }

    /// Runs in the save-IO tick right before a save slot is written to disk, with the slot index.
    /// Store what belongs to that slot now through [`SaveApi`](crate::services::SaveApi); there is
    /// no [`Scene`] token here, so read only your own plugin state (e.g. atomics) rather than
    /// touching scene, entity, or HUD objects.
    pub fn set_on_save_write(&mut self, handler: fn(i32)) {
        self.on_save_write = Some(handler);
    }

    /// Runs in the save-IO tick after a save slot finished loading (typically during scene
    /// cleanup, before the new scene or HUD exists), with the slot index. Read your sections of
    /// that slot back through [`SaveApi`](crate::services::SaveApi) into plugin state (e.g.
    /// atomics); defer any scene, entity, or HUD work to a `&mut Scene` callback such as
    /// `set_pre_update`.
    pub fn set_on_save_loaded(&mut self, handler: fn(i32)) {
        self.on_save_loaded = Some(handler);
    }
}
