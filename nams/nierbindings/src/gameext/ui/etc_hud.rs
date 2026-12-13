//! The manager behind the HP gauges, the boss gauge and the name tags shown over entities.

use crate::bindings::BOOL;
use crate::bindings::UI::UIEtcHudManager;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::funcgen::Funcs::UIEtcHudManager_AddHpGaugeRequest;
use crate::game_globals;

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
}
