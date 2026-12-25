//! The options menu wrapper code.

use std::ffi::CStr;
use std::mem::MaybeUninit;
use std::ptr::from_mut;

use crate::bindings::BOOL;
use crate::bindings::UI::{
    OptionCategory, OptionId, OptionWidgetType, SettingsMenuState, SettingsMenuSubState,
    UIAnimState, UIOptionMenu, UIOptionMenuItemCategory, UIOptionMenuItemHead, VisibilityFlags,
    cUIMessageWindowManager,
};
use crate::bindings::app::UISettingsMenuManager;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ExecCommandEx, UIOptionMenu_SetRowCount, UIOptionMenu_SnapCursorToSlot,
    UIOptionMenuItemCategory_ctor, UIOptionMenuItemCategory_dtor,
    UIOptionMenuItemHead_SetEnabled, UIOptionMenuItemHead_SetLabel,
    UIOptionMenuItemHead_SetSliderValue, UIOptionMenuItemHead_SetWidgetType,
    UIOptionMenuItemHead_ShowSliderBar, UISettingsMenuManager_ApplyOption,
    UISettingsMenuManager_EnterCategory,
    UISettingsMenuManager_RefreshVisibleRows, UISettingsMenuManager_UpdateRowHelpText,
    UISettingsMenuManager_WasCancelPressed, UISettingsMenuManager_WasDecidePressed,
    UISettingsMenuManager_WasDownPressed, UISettingsMenuManager_WasUpPressed,
};
use crate::bindings::hap::crc;
use crate::gameext::threads::CanTouchUi;
use crate::{CStrPtr, game_globals};

const OPTION_CATEGORY_COUNT: usize = 6;

/// The settings menu manager, readable while the token is borrowed.
pub fn settings_menu(_ui: &impl CanTouchUi) -> &UISettingsMenuManager {
    &game_globals().UISettingsMenuManager
}

/// Sets the title of the open menu to text `key` of message table `msg_table`.
#[allow(deprecated)]
pub fn set_menu_title(key: &CStr, msg_table: i32) {
    unsafe { ExecCommandEx(key.as_cptr(), msg_table) }
}

#[allow(deprecated)]
impl UISettingsMenuManager {
    /// The options menu widget, `None` while the menu is not built.
    pub fn option_menu(&self) -> Option<&UIOptionMenu> {
        unsafe { self.option_menu.as_ref() }
    }

    /// The options menu widget, `None` while the menu is not built.
    pub fn option_menu_mut(&mut self) -> Option<&mut UIOptionMenu> {
        unsafe { self.option_menu.as_mut() }
    }

    /// Fills the eight visible rows of `category` from row `first_row` and scrolls the
    /// scrollbar there.
    pub fn refresh_visible_rows(&mut self, category: OptionCategory, first_row: i32) {
        if usize::from(category) < OPTION_CATEGORY_COUNT {
            unsafe { UISettingsMenuManager_RefreshVisibleRows(self, category, first_row) }
        }
    }

    /// Shows the help text of the selected row; does nothing when that row does not exist.
    pub fn update_row_help_text(&mut self) {
        let index = usize::from(self.selected_category);
        let globals = game_globals();
        let has_rows = globals
            .g_OptionMenuSchema
            .get(index)
            .is_some_and(|rows| !rows.is_null());
        let count = globals.g_OptionMenuRowCounts.get(index).copied().unwrap_or(0);
        if has_rows && (0..count).contains(&self.selected_row) {
            unsafe { UISettingsMenuManager_UpdateRowHelpText(self) }
        }
    }

    /// Shows the rows of `category` from its first row, as confirming the category does.
    pub fn enter_category(&mut self, category: OptionCategory) {
        if usize::from(category) < OPTION_CATEGORY_COUNT {
            unsafe { UISettingsMenuManager_EnterCategory(self, category) }
        }
    }

    /// Applies the current value of `option_id`.
    pub fn apply_option(&mut self, option_id: OptionId) {
        // SAFETY: `self` is exclusively borrowed and valid for the option apply call.
        unsafe { UISettingsMenuManager_ApplyOption(self, option_id) };
    }

    /// Whether confirm was pressed this frame; a click counts only on the selected entry.
    pub fn was_decide_pressed(&mut self, allow: bool) -> bool {
        unsafe { UISettingsMenuManager_WasDecidePressed(self, BOOL::from(allow)).get() }
    }

    /// Whether cancel or a right click was pressed this frame; `false` ignores the press.
    pub fn was_cancel_pressed(&mut self, allow: bool) -> bool {
        unsafe { UISettingsMenuManager_WasCancelPressed(self, BOOL::from(allow)).get() }
    }

    /// Whether up was pressed or repeats this frame, or a queued up press waits.
    pub fn was_up_pressed(&mut self, allow: bool, use_queued: bool) -> bool {
        unsafe {
            UISettingsMenuManager_WasUpPressed(self, BOOL::from(allow), BOOL::from(use_queued))
                .get()
        }
    }

    /// Whether down was pressed or repeats this frame, or a queued down press waits.
    pub fn was_down_pressed(&mut self, allow: bool, use_queued: bool) -> bool {
        unsafe {
            UISettingsMenuManager_WasDownPressed(self, BOOL::from(allow), BOOL::from(use_queued))
                .get()
        }
    }
}

#[allow(deprecated)]
impl UIOptionMenuItemCategory {
    /// A category tile on the heap, built by its constructor and linked to no part yet.
    pub fn new_boxed() -> Box<Self> {
        let mut tile = Box::<Self>::new_zeroed();
        unsafe {
            UIOptionMenuItemCategory_ctor(tile.as_mut_ptr());
            tile.assume_init()
        }
    }

    /// Runs the destructor of a tile from [`Self::new_boxed`] and frees it.
    pub fn destroy_boxed(mut tile: Box<Self>) {
        unsafe {
            UIOptionMenuItemCategory_dtor(&mut *tile);
            drop(Box::from_raw(Box::into_raw(tile).cast::<MaybeUninit<Self>>()));
        }
    }

    /// Readies the tile in its linked part as closed and unselected; `false` when that failed.
    pub fn on_load(&mut self) -> bool {
        unsafe {
            let on_load = (*self.vt).work_vt.vOnLoad;
            on_load(from_mut(self).cast()) != 0
        }
    }

    /// Runs one frame of the tile: show and hide, highlight, open pose and label reveal.
    pub fn tick(&mut self) {
        unsafe {
            let tick = (*self.vt).work_vt.vTick;
            tick(from_mut(self).cast());
        }
    }
}

#[allow(deprecated)]
impl UIOptionMenu {
    /// Shows `row_count` row slots, at most eight, and sets the scrollbar for `row_count` rows.
    pub fn set_row_count(&mut self, row_count: i32) {
        unsafe { UIOptionMenu_SetRowCount(self, row_count) }
    }

    /// Puts the cursor on visible row `slot` without the moving animation.
    pub fn snap_cursor_to_slot(&mut self, slot: i32) {
        unsafe { UIOptionMenu_SnapCursorToSlot(self, slot) }
    }
}

impl UISettingsMenuManager {
    /// Whether the wakeup setup sequence is currently running.
    pub fn is_wakeup_active(&self) -> bool {
        self.wakeup_active.get()
    }

    /// Whether wakeup setup is active, idle on `step`, and ready for input.
    pub fn wakeup_step_ready(&self, step: i32, windows: &cUIMessageWindowManager) -> bool {
        self.wakeup_active.get()
            && self.state == SettingsMenuState::Active
            && !self.option_menu_slider_group.is_null()
            && !self.option_menu.is_null()
            && !self.core_menu_item_pulldown.is_null()
            && windows.all_idle()
            && self.wakeup_busy == 0
            && !self.wakeup_wait_script.get()
            && self.wakeup_countdown <= 0
            && self.wakeup_step == step
    }

    /// Whether the settings menu is active in `sub_state`.
    pub fn is_active_sub_state(&self, sub_state: SettingsMenuSubState) -> bool {
        self.state == SettingsMenuState::Active && self.sub_state == sub_state
    }

    /// The value the menu shows for `id`.
    pub fn value(&self, id: OptionId) -> i32 {
        self.values.get(usize::from(id)).copied().unwrap_or(0)
    }

    /// Sets the value the menu shows for `id`.
    pub fn set_value(&mut self, id: OptionId, value: i32) {
        if let Some(slot) = self.values.get_mut(usize::from(id)) {
            *slot = value;
        }
    }

    /// Whether the row of `id` can be edited in this menu.
    pub fn is_option_enabled(&self, id: OptionId) -> bool {
        self.enabled
            .get(usize::from(id))
            .is_some_and(|enabled| enabled.get())
    }

    /// Lets the row of `id` be edited, or greys it out and refuses the confirm on it.
    pub fn set_option_enabled(&mut self, id: OptionId, enabled: bool) {
        if let Some(slot) = self.enabled.get_mut(usize::from(id)) {
            *slot = BOOL::from(enabled);
        }
    }
}

#[allow(deprecated)]
impl UIOptionMenuItemHead {
    /// Shows the row as a list, a slider, a scroll list or a button.
    pub fn set_widget_type(&mut self, widget_type: OptionWidgetType) {
        unsafe { UIOptionMenuItemHead_SetWidgetType(self, widget_type) }
    }

    /// Shows `value` of `step_count` steps on the slider; a `default_value` below 0 hides the
    /// default mark.
    pub fn set_slider_value(&mut self, value: i32, step_count: i32, default_value: i32) {
        unsafe { UIOptionMenuItemHead_SetSliderValue(self, value, step_count, default_value) }
    }

    /// Shows or hides the slider bar.
    pub fn show_slider_bar(&mut self, show: bool) {
        unsafe { UIOptionMenuItemHead_ShowSliderBar(self, BOOL::from(show)) }
    }

    /// Greys the row out when `false`.
    pub fn set_enabled(&mut self, enabled: bool) {
        unsafe { UIOptionMenuItemHead_SetEnabled(self, BOOL::from(enabled)) }
    }

    /// Sets the row's name to text `label` of message table `msg_table`; `extra_width` takes
    /// that much more room from the name.
    pub fn set_label(&mut self, label: crc, msg_table: i32, extra_width: f32) {
        unsafe { UIOptionMenuItemHead_SetLabel(self, u32::from(label), msg_table, extra_width) }
    }

    /// Hides the row, or shows it again.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = BOOL::from(hidden);
        if hidden {
            self.uiState = UIAnimState::HIDDEN;
            self.flag_visibilty_related_0x58 &= !VisibilityFlags::VISIBLE;
            self.isEnabled = BOOL::FALSE;
        } else {
            self.flag_visibilty_related_0x58 |= VisibilityFlags::VISIBLE;
        }
    }
}
