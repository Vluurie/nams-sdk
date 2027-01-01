//! Game state globals: whether the main loop is in play or loading, and which situation flags are
//! set, a cutscene for example.

use nams_sdk_derive::with_unchecked;

use crate::bindings::Fw::MainSceneState;
use crate::bindings::GameGlobals;
use crate::bindings::Hw::WinFocusFlags;
use crate::bindings::Managers::PauseManagerState;
use crate::bindings::UI::MainMenuTabs::MainMenuTab;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::TeamManagerImplement;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    IsDlcInstalled, IsTrialVersion, PauseMenu_IsInOpeningState, TestWinFocusFlags,
    get_colosseum_score, read_controller_state as game_read_controller_state,
};
use crate::bindings::lib::Game::{
    DBG_FLAGS_BITS_2, DISP_FLAGS_BITS_0, DispFlagSet, GAME_FLAGS_BITS_1, GRAPHIC_FLAGS_BITS_0,
    GRAPHIC_FLAGS_BITS_1, GRAPHIC_FLAGS_BITS_2, GameFlagSets, STA_FLAGS_BITS_0, STA_FLAGS_BITS_1,
    STOP_FLAGS_BITS_0, STOP_FLAGS_BITS_1,
};
use crate::gameext::threads::{CanReadInput, Update};
use crate::{NAMSToString, game_globals};

/// The global flag sets: three words each of state, stop, graphic and game flags.
pub fn game_flags() -> &'static mut GameFlagSets {
    &mut game_globals().g_GameFlagSets
}

/// The scene manager's main state: `STATE_LOADINGSCREEN` while the scene's loading step runs, `STATE_PLAY` while the scene is ticked, then `STATE_FADEOUT_AND_SUSPEND`, `STATE_3` and `CLEANUP` while it is faded out and torn down.
pub fn scene_state() -> MainSceneState {
    game_globals().SCENE_MANAGER.scene_state
}

/// True while `scene_state` is `STATE_LOADINGSCREEN`.
pub fn is_loading() -> bool {
    scene_state() == MainSceneState::STATE_LOADINGSCREEN
}

/// True while `scene_state` is `STATE_PLAY`; false during a loading screen, the fade-out and the cleanup.
pub fn is_playing() -> bool {
    scene_state() == MainSceneState::STATE_PLAY
}

/// Whether the scene update tick is currently running.
pub fn is_scene_ticking() -> bool {
    game_globals().SCENE_MANAGER.is_scene_ticking.get()
}

/// Delta time in seconds recorded by the scene manager for the current frame.
pub fn scene_delta_time() -> f32 {
    game_globals().SCENE_MANAGER.delta_time_sec
}

/// Packed fade color stored on the scene manager.
pub fn scene_fade_color() -> u32 {
    game_globals().SCENE_MANAGER.fade_color
}

/// Identifier of the active scene fade, or a negative sentinel when none is active.
pub fn scene_fade_id() -> i32 {
    game_globals().SCENE_MANAGER.cur_fade_id
}

/// True while the `STA_EVENT` or the `STA_SOFT_EVENT` state flag is set.
pub fn in_cutscene() -> bool {
    (game_flags().STA_FLAGS_0 & (STA_FLAGS_BITS_0::STA_EVENT | STA_FLAGS_BITS_0::STA_SOFT_EVENT))
        .any()
}

fn toggle_flag_bit(word: &mut u32, bit_idx: u32, on: bool) {
    let mask = 0x8000_0000u32 >> (bit_idx & 0x1f);
    if on {
        *word |= mask;
    } else {
        *word &= !mask;
    }
}

/// Current colosseum score.
#[allow(deprecated)]
pub fn colosseum_score() -> i32 {
    // SAFETY: reads the global colosseum score.
    unsafe { get_colosseum_score() }
}

impl GameFlagSets {
    /// Whether every flag of `flags` is set among the first state flags.
    pub fn has_state_flags(&self, flags: STA_FLAGS_BITS_0) -> bool {
        self.STA_FLAGS_0.contains(flags)
    }

    /// Sets every flag of `flags` among the first state flags when `enabled`, clears them otherwise; the other flags stay as they are.
    pub fn set_state_flags(&mut self, flags: STA_FLAGS_BITS_0, enabled: bool) {
        self.STA_FLAGS_0.set_flag(flags, enabled);
    }

    /// Whether every flag of `flags` is set among the second state flags.
    pub fn has_state_flags_1(&self, flags: STA_FLAGS_BITS_1) -> bool {
        self.STA_FLAGS_1.contains(flags)
    }

    /// Sets every flag of `flags` among the second state flags when `enabled`, clears them otherwise; the other flags stay as they are.
    pub fn set_state_flags_1(&mut self, flags: STA_FLAGS_BITS_1, enabled: bool) {
        self.STA_FLAGS_1.set_flag(flags, enabled);
    }

    /// Whether every flag of `flags` is set among the first stop flags, which hold back parts of
    /// the game such as the player's camera keys.
    pub fn has_stop_flags(&self, flags: STOP_FLAGS_BITS_0) -> bool {
        self.STOP_FLAGS_0.contains(flags)
    }

    /// Sets every flag of `flags` among the first stop flags when `enabled`, clears them otherwise; the other flags stay as they are.
    pub fn set_stop_flags(&mut self, flags: STOP_FLAGS_BITS_0, enabled: bool) {
        self.STOP_FLAGS_0.set_flag(flags, enabled);
    }

    /// Whether every flag of `flags` is set among the second game flags.
    pub fn has_game_flags(&self, flags: GAME_FLAGS_BITS_1) -> bool {
        self.GAME_FLAGS_1.contains(flags)
    }

    /// Sets every flag of `flags` among the second game flags when `enabled`, clears them otherwise; the other flags stay as they are.
    pub fn set_game_flags(&mut self, flags: GAME_FLAGS_BITS_1, enabled: bool) {
        self.GAME_FLAGS_1.set_flag(flags, enabled);
    }

    /// Sets or clears bit `bit_idx` across `STOP_FLAGS_0..=STOP_FLAGS_2`.
    pub fn set_stop_flag_bit(&mut self, bit_idx: u32, on: bool) {
        let mask = 0x8000_0000u32 >> (bit_idx & 0x1f);
        match bit_idx >> 5 {
            0 => self
                .STOP_FLAGS_0
                .set_flag(unsafe { STOP_FLAGS_BITS_0::new_unchecked(mask) }, on),
            1 => self
                .STOP_FLAGS_1
                .set_flag(unsafe { STOP_FLAGS_BITS_1::new_unchecked(mask) }, on),
            2 => toggle_flag_bit(&mut self.STOP_FLAGS_2, bit_idx, on),
            _ => {}
        }
    }

    /// Sets or clears bit `bit_idx` across `STA_FLAGS_0..=STA_FLAGS_2`.
    pub fn set_sta_flag_bit(&mut self, bit_idx: u32, on: bool) {
        let mask = 0x8000_0000u32 >> (bit_idx & 0x1f);
        match bit_idx >> 5 {
            0 => self
                .STA_FLAGS_0
                .set_flag(unsafe { STA_FLAGS_BITS_0::new_unchecked(mask) }, on),
            1 => self
                .STA_FLAGS_1
                .set_flag(unsafe { STA_FLAGS_BITS_1::new_unchecked(mask) }, on),
            2 => toggle_flag_bit(&mut self.STA_FLAGS_2, bit_idx, on),
            _ => {}
        }
    }

    /// Sets or clears bit `bit_idx` across `GRAPHIC_FLAGS_0..=GRAPHIC_FLAGS_2`.
    pub fn set_graphic_flag_bit(&mut self, bit_idx: u32, on: bool) {
        let mask = 0x8000_0000u32 >> (bit_idx & 0x1f);
        match bit_idx >> 5 {
            0 => self
                .GRAPHIC_FLAGS_0
                .set_flag(unsafe { GRAPHIC_FLAGS_BITS_0::new_unchecked(mask) }, on),
            1 => self
                .GRAPHIC_FLAGS_1
                .set_flag(unsafe { GRAPHIC_FLAGS_BITS_1::new_unchecked(mask) }, on),
            2 => self
                .GRAPHIC_FLAGS_2
                .set_flag(unsafe { GRAPHIC_FLAGS_BITS_2::new_unchecked(mask) }, on),
            _ => {}
        }
    }

    /// Sets or clears bit `bit_idx` across `GAME_FLAGS_1..=GAME_FLAGS_2`.
    pub fn set_game_flag_bit(&mut self, bit_idx: u32, on: bool) {
        let mask = 0x8000_0000u32 >> (bit_idx & 0x1f);
        match bit_idx >> 5 {
            0 => self
                .GAME_FLAGS_1
                .set_flag(unsafe { GAME_FLAGS_BITS_1::new_unchecked(mask) }, on),
            1 => toggle_flag_bit(&mut self.GAME_FLAGS_2, bit_idx, on),
            _ => {}
        }
    }
}

impl DispFlagSet {
    /// Sets or clears bit `bit_idx` across `DISP_FLAGS_0..=DISP_FLAGS_1`.
    pub fn set_disp_flag_bit(&mut self, bit_idx: u32, on: bool) {
        let mask = 0x8000_0000u32 >> (bit_idx & 0x1f);
        match bit_idx >> 5 {
            0 => self
                .DISP_FLAGS_0
                .set_flag(unsafe { DISP_FLAGS_BITS_0::new_unchecked(mask) }, on),
            1 => toggle_flag_bit(&mut self.DISP_FLAGS_1, bit_idx, on),
            _ => {}
        }
    }
}

/// Whether it is safe to read player data (position, transform, etc.).
/// Returns false during loading screens, title/START phase, and
/// loading phases (0xFXX) — except the debug room (0xFA0/START).
pub fn can_read_player_data() -> bool {
    let globals = game_globals();
    let scene_state = globals.SCENE_MANAGER.scene_state;
    if scene_state != MainSceneState::STATE_PLAY {
        return false;
    }
    let phase_group = globals.currentGlobalePhase.phaseGroup;
    let subphase = &globals.currentGlobalePhase.subPhase;
    let is_debug_room = phase_group == 0xFA0 && subphase.to_string() == "START";
    (phase_group & 0xF00) != 0xF00 || is_debug_room
}

/// Whether primitive overlays can be drawn in the current state.
/// Returns false during loading phases `0xFXX` (except the debug room `0xFA0/START`),
/// cutscenes, loading screens, and non-map menu tabs.
pub fn can_render_primitives() -> bool {
    let globals = game_globals();
    let phase_group = globals.currentGlobalePhase.phaseGroup;
    let subphase = &globals.currentGlobalePhase.subPhase;
    let sta_flags = globals.g_GameFlagSets.STA_FLAGS_0;
    let is_loading = globals.SCENE_MANAGER.scene_state == MainSceneState::STATE_LOADINGSCREEN;
    let is_menu_blocking =
        *globals.g_Menu_State_Open && *globals.curMainMenuTab != MainMenuTab::Map;

    let is_debug_room = phase_group == 0xFA0 && subphase.to_string() == "START";
    let is_renderable_phase = (phase_group & 0xF00) != 0xF00 || is_debug_room;

    let is_not_playing_phase_event = !sta_flags.contains(STA_FLAGS_BITS_0::STA_EVENT)
        && !sta_flags.contains(STA_FLAGS_BITS_0::STA_SOFT_EVENT);
    !is_loading && !is_menu_blocking && is_renderable_phase && is_not_playing_phase_event
}

/// Whether player input is currently disabled.
pub fn input_disabled() -> bool {
    game_globals().DISABLE_INPUT.get()
}

/// Whether the HUD is drawn: the scene is in play, UI updates are not paused and no UI fade is
/// active.
pub fn hud_shown() -> bool {
    let globals = game_globals();
    globals.SCENE_MANAGER.scene_state == MainSceneState::STATE_PLAY
        && !*globals.g_UIUpdatePaused
        && globals.g_UIFadeState.isActive == 0
}

/// Checks if the script event mode is on
pub fn event_mode_on() -> bool {
    game_globals()
        .g_GameFlagSets
        .STA_FLAGS_0
        .contains(STA_FLAGS_BITS_0::STA_SCRIPT_EVENT_MODE)
}

/// Whether a fast travel is in progress.
pub fn fast_travel_active() -> bool {
    game_globals()
        .g_GameFlagSets
        .STA_FLAGS_0
        .contains(STA_FLAGS_BITS_0::STA_FAST_TRAVEL)
}

/// Whether enemy wait mode is active (debug wait flag or scripted wait status flag).
pub fn enemies_wait_active() -> bool {
    let gg = game_globals();
    gg.g_DebugFlags
        .DBG_FLAGS_2
        .contains(DBG_FLAGS_BITS_2::DBG_EM_WAIT_MODE)
        || gg
            .g_GameFlagSets
            .STA_FLAGS_1
            .contains(STA_FLAGS_BITS_1::STA_EM_WAIT)
}

/// Window focus bits of `mask` that are currently set.
#[allow(deprecated)]
pub fn test_win_focus_flags(mask: WinFocusFlags) -> WinFocusFlags {
    unsafe { TestWinFocusFlags(mask) }
}

/// Whether the pause manager is in its open-menu or its equipment-options state.
#[with_unchecked]
pub fn pause_or_equip_menu_open(_input: &impl CanReadInput) -> bool {
    // SAFETY: caller upholds thread invariants for reading the pause-manager state scalar.
    let state = unsafe {
        *((*GameGlobals::ptr()).SET_PAUSE_MENU_OPTION.as_ptr() as *const PauseManagerState)
    };
    state == PauseManagerState::STATE_OPEN_MENU || state == PauseManagerState::STATE_EQUIP_OPTIONS
}

/// Whether the pause manager is in its open-menu, system-interference or pause state.
#[allow(deprecated)]
pub fn pause_menu_active() -> bool {
    unsafe { PauseMenu_IsInOpeningState() != 0 }
}

/// Whether the game window has been asked to close.
pub fn window_close_requested() -> bool {
    test_win_focus_flags(WinFocusFlags::WIN_FOCUS_CLOSE_REQUESTED).any()
}

///Sets players to be displayed into ghost state or not based on `enabled`
pub fn set_ghost_state(enabled: bool) {
    game_globals()
        .g_GameFlagSets
        .GAME_FLAGS_1
        .set_flag(GAME_FLAGS_BITS_1::GAME_HACKING_HUMANOID, enabled);
}

/// Polls the pads again into [`pad_device`](crate::gameext::input::GamepadInput::pad_device).
pub fn read_controller_state(_update: &mut Update) {
    unsafe {
        game_read_controller_state();
    }
}

/// Whether the downloadable content is installed.
#[allow(deprecated)]
pub fn is_dlc_installed() -> bool {
    // SAFETY: read-only flag query.
    unsafe { IsDlcInstalled() }.get()
}

/// Active scene tick counter value.
pub fn scene_tick_counter() -> u32 {
    *game_globals().SCENE_TICK_GLOBAL
}

/// Current main character model object identifier.
pub fn main_char_model_index() -> eObj {
    *game_globals().MAIN_CHAR_MODEL_INDEX
}

/// Active team manager instance, if allocated.
pub fn team_manager() -> Option<&'static mut TeamManagerImplement> {
    let ptr = *game_globals().g_TeamManagerImplement;
    // SAFETY: global points to the scene-owned team manager when non-null.
    unsafe { ptr.as_mut() }
}


impl GameGlobals {
    /// Whether this build is running in trial mode.
    #[allow(deprecated)]
    pub fn is_trial_version(&self) -> bool {
        // SAFETY: read-only flag query.
        unsafe { IsTrialVersion() != 0 }
    }
}
