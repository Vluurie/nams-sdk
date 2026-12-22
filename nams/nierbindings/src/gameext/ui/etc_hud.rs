//! The manager behind the HP gauges, the boss gauge and the name tags shown over entities.

use std::ptr::from_ref;

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::UI::UIEtcHudManager;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    EntityHandle_UpdateHackingGaugeHud, UIEtcHudManager_AddHpGaugeRequest,
    UIEtcHudManager_AddTargetIcon, UIEtcHudManager_CanShowFloatingNumber,
    UIHud_SetEntityMarkerMode,
};
use crate::game_globals;
use crate::gameext::threads::CanTouchUi;

impl UIEtcHudManager {
    /// Runs `f` on the manager under the HUD lock; `None` while the HUD takes no requests.
    pub fn with<R>(f: impl FnOnce(&mut UIEtcHudManager) -> R) -> Option<R> {
        if !game_globals().g_UIHudRequestsEnabled.get() {
            return None;
        }
        let manager = &mut *game_globals().g_UIEtcHudManager;
        Some(game_globals().g_UIHudMutex.with(|| f(manager)))
    }

    /// Requests an HP gauge over `handle`, the boss gauge when `boss` is set. It hides 30 s after
    /// the last request; past 40 m it only shows for 2 s after a request.
    pub fn add_hp_gauge_request(&mut self, mut handle: EntityHandle, boss: bool) {
        unsafe { UIEtcHudManager_AddHpGaugeRequest(self, &mut handle, BOOL::from(boss)) }
    }

    /// Whether floating damage or recovery numbers may be shown for `handle` within `max_distance` world units.
    #[allow(deprecated)]
    pub fn can_show_floating_number(&self, mut handle: EntityHandle, max_distance: f32) -> bool {
        if !max_distance.is_finite() {
            return false;
        }
        // SAFETY: `self` is a live `UIEtcHudManager` and the callee only reads camera/entity positions.
        unsafe {
            UIEtcHudManager_CanShowFloatingNumber(
                from_ref(self).cast_mut(),
                &mut handle,
                max_distance,
            )
        }
        .get()
    }
}

impl EntityHandle {
    /// Requests a HUD objective target icon over this entity when HUD requests are enabled.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn request_target_icon(mut self, _ui: &impl CanTouchUi) {
        // SAFETY: the callee checks HUD request enablement, validates the handle, and locks the HUD mutex.
        unsafe { UIEtcHudManager_AddTargetIcon(&mut self) };
    }

    /// Updates the hacking progress gauge HUD for this entity with `progress`, `state`, and `style`.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn update_hacking_gauge_hud(
        mut self,
        _ui: &impl CanTouchUi,
        progress: f32,
        state: i32,
        style: i32,
    ) {
        if !progress.is_finite() {
            return;
        }
        // SAFETY: the callee checks HUD request enablement, validates the handle, and locks the HUD mutex.
        unsafe { EntityHandle_UpdateHackingGaugeHud(&mut self, progress, state, style) };
    }

    /// Sets whether the HUD marker mode is enabled for this entity.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_hud_marker_mode(mut self, _ui: &impl CanTouchUi, enabled: bool) {
        // SAFETY: the callee validates the handle and locks the HUD mutex.
        unsafe { UIHud_SetEntityMarkerMode(&mut self, BOOL::from(enabled)) };
    }
}
