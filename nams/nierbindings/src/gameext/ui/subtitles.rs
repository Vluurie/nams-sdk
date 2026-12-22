use crate::bindings::BOOL;
use crate::bindings::UI::{UIPhaseEventList, UISubtitleEvent};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    UIPhaseEventList_SetSubtitleVisible, UIPhaseEventList_SetSubtitleVisibleAnimated,
    UIPhaseEventList_ShowSubtitle,
};
use crate::bindings::lib::Game::STA_FLAGS_BITS_0;
use crate::game_globals;
use crate::gameext::threads::CanTouchUi;
use crate::gameext::ui::handle::UIHandle;

impl UIPhaseEventList {
    /// The event subtitle list.
    pub fn get() -> &'static mut UIPhaseEventList {
        &mut game_globals().g_UIPhaseEventList
    }

    /// Whether a cutscene, event or soft event is running.
    pub fn in_cutscene() -> bool {
        let flags = game_globals().g_GameFlagSets.STA_FLAGS_0;
        flags.contains(STA_FLAGS_BITS_0::STA_MOVIE)
            || flags.contains(STA_FLAGS_BITS_0::STA_EVENT)
            || flags.contains(STA_FLAGS_BITS_0::STA_SOFT_EVENT)
    }

    /// The active subtitle element, or `None` while no caption is on screen.
    /// Valid only for the current caption.
    pub fn subtitle(&mut self) -> Option<&'static mut UISubtitleEvent> {
        unsafe { self.state.ui_subtitle_event.as_mut() }
    }

    /// The caption windows, event and movie, that are live or parked.
    pub fn subtitle_uis(&self, ui: &impl CanTouchUi) -> Vec<UIHandle> {
        [
            UIHandle::find(ui, self.state.ui_subtitle_event),
            UIHandle::find(ui, self.state.ui_subtitle_event_pv),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Whether a caption is currently on screen.
    pub fn has_subtitle(&self) -> bool {
        game_globals()
            .g_GameFlagSets
            .STA_FLAGS_0
            .contains(STA_FLAGS_BITS_0::STA_CAPTION)
    }

    /// Shows or hides the subtitle immediately, creating it if needed.
    pub fn set_subtitle_visible(&mut self, visible: bool) {
        unsafe { UIPhaseEventList_SetSubtitleVisible(self, BOOL::from(visible)) }
    }

    /// Shows or hides the subtitle through its fade animation. Does nothing
    /// while no caption is on screen.
    pub fn set_subtitle_visible_animated(&mut self, visible: bool) {
        unsafe { UIPhaseEventList_SetSubtitleVisibleAnimated(self, BOOL::from(visible)) }
    }

    /// Creates or reveals the subtitle caption and increments its normal or weak reference count.
    #[allow(deprecated)]
    pub fn show_subtitle(&mut self, weak: bool) {
        // SAFETY: `self` is a live `UIPhaseEventList`, exclusively borrowed for the call.
        unsafe { UIPhaseEventList_ShowSubtitle(self, BOOL::from(weak)) };
    }
}
