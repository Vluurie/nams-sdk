//! Read view of the player HUD manager.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::UI::UIPlHudManager;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::ui_call;
use crate::game_globals;
use crate::gameext::threads::CanTouchUi;

/// Read view of the player HUD manager, valid while a UI token is borrowed.
#[derive(Clone, Copy)]
pub struct PlayerHudRef<'t> {
    ptr: NonNull<UIPlHudManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> PlayerHudRef<'t> {
    /// Borrows the player HUD manager for reading on a UI-capable thread.
    pub fn of(_ui: &'t impl CanTouchUi) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().UI_PL_HUD_MANAGER),
            _token: PhantomData,
        }
    }

    fn hud(self) -> &'t UIPlHudManager {
        // SAFETY: `CanTouchUi` prevents concurrent UI task mutation for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the player HUD is currently flagged as shown.
    pub fn is_shown(self) -> bool {
        self.hud().maybe_is_shown.get()
    }

    /// Active objective indicator index tracked by the HUD.
    pub fn purpose_index(self) -> i32 {
        self.hud().purposeIdx
    }

    /// Number of queued item drop notifications pending display.
    pub fn drop_item_count(self) -> i32 {
        self.hud().dropItemCount
    }

    /// Remaining delay in frames before adding the next item drop notification.
    pub fn item_drop_delay_frames(self) -> f32 {
        self.hud().itemDropAddDelayFrames
    }

    /// Number of currently visible HUD log messages.
    pub fn shown_log_message_count(self) -> usize {
        self.hud().shown_log_messages.len()
    }

    /// Whether the player health gauge widget is allocated.
    pub fn has_hp_gauge(self) -> bool {
        !self.hud().uiPlayerHpGauge.is_null()
    }

    /// Whether the player AP gauge widget is allocated.
    pub fn has_ap_gauge(self) -> bool {
        !self.hud().uiPlApGauge.is_null()
    }

    /// Whether the playable quick-item shortcut menu widget is allocated.
    pub fn has_shortcut_menu(self) -> bool {
        !self.hud().pUiShortcutMenuPlayable.is_null()
    }

    /// Whether the damage vignette animation widget is allocated.
    pub fn has_damage_anim(self) -> bool {
        !self.hud().uiDmgAnim.is_null()
    }

    /// Whether the self-destruct countdown timer widget is allocated.
    pub fn has_self_destruct_timer(self) -> bool {
        !self.hud().uiPlayerSuicideTimer.is_null()
    }

    /// Whether the sound spectrum analyzer widget is allocated.
    pub fn has_spectrum_analyzer(self) -> bool {
        !self.hud().uiSpectrumAnalyzers.is_null()
    }

    /// Whether the enemy projectile warning widget is allocated.
    pub fn has_ciws(self) -> bool {
        !self.hud().uiCiws.is_null()
    }
}

impl UIPlHudManager {
    /// Activates the damage HUD widget and records its flag bit.
    #[allow(deprecated)]
    pub fn trigger_damage_hud(&mut self) {
        // SAFETY: `self.huds` is exclusively borrowed.
        unsafe { ui_call(&mut self.huds, 5) };
        self.damage_hud_flags |= 1;
    }
}
