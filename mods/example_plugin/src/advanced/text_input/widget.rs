use std::mem::take;
use std::sync::atomic::Ordering;

use nierbindings::bindings::UI::UIGroupMask;
use nierbindings::game_globals;
use nierbindings::gameext::play_sound;
use nierbindings::gameext::ui::core::UIGroupMaskExt;
use nierbindings::gameext::ui::menu_input::{MenuDevice, MenuInput, MenuSound};
use nierbindings::gameext::ui::{Tick, UiMut, Widget};

use super::input::{
    DialogFrameInput, KeyEvent, PAD_SHORTCUT_DEL, PAD_SHORTCUT_SPACE, PAD_SHORTCUT_SUBMIT,
    clear_key_events, take_key_events,
};
use super::layout::{
    ANIM_CANCEL_FOCUS, ANIM_CANCEL_IDLE, ANIM_CANCEL_UNFOCUS, ANIM_CARET_BLINK, ANIM_CLOSE,
    ANIM_CONFIRM_FOCUS, ANIM_CONFIRM_IDLE, ANIM_CONFIRM_UNFOCUS, ANIM_CURSOR_BOB, ANIM_ERROR_HIDE,
    ANIM_ERROR_SHOW, ANIM_FIELD_FOCUS, ANIM_FIELD_UNFOCUS, ANIM_OPEN, ANIM_OSK_BTN_FOCUS,
    ANIM_OSK_BTN_IDLE, ANIM_OSK_BTN_UNFOCUS, ANIM_OSK_CLOSE, ANIM_OSK_CLOSED, ANIM_OSK_OPEN,
    CARET_BASE_X, FOOTER_HINT, LAYER_BTN_CANCEL, LAYER_BTN_CANCEL_TEXT, LAYER_BTN_CONFIRM,
    LAYER_BTN_CONFIRM_TEXT, LAYER_BTN_OSK, LAYER_BTN_OSK_TEXT, LAYER_CARET, LAYER_COUNTER,
    LAYER_CURSOR, LAYER_ERROR_ROOT, LAYER_ERROR_TEXT, LAYER_FOOTER_HINT, LAYER_INPUT_BOX,
    LAYER_INPUT_TEXT, LAYER_LABEL, LAYER_OSK_PANEL, LAYER_ROOT, LAYER_TITLE, RENDER_BUCKET,
    SORT_LAYER_ABOVE_LOADING, TEXT_MAX_WIDTH, TEXT_ORIGIN_X, WIDGET_NAME, Z_ORDER, hit_layer,
    set_layer_text, set_layer_visible,
};
use super::{ACTIVE_DIALOG, DIALOG_OPEN, DoneCallback};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DialogState {
    Opening,
    Editing,
    FocusConfirm,
    FocusCancel,
    FocusOskBtn,
    OskOpening,
    OskActive,
    OskClosing,
    Closing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonSlot {
    Confirm,
    Cancel,
    Osk,
}

impl ButtonSlot {
    fn unfocus_anim(self) -> i32 {
        match self {
            Self::Confirm => ANIM_CONFIRM_UNFOCUS,
            Self::Cancel => ANIM_CANCEL_UNFOCUS,
            Self::Osk => ANIM_OSK_BTN_UNFOCUS,
        }
    }
}

pub(super) struct TextInputWidget {
    pub(super) layout: Vec<u8>,
    pub(super) title: String,
    pub(super) label: String,
    pub(super) text: String,
    pub(super) cursor: usize,
    pub(super) max_len: usize,
    pub(super) state: DialogState,
    pub(super) frame_input: DialogFrameInput,
    pub(super) osk_page: usize,
    pub(super) osk_row: usize,
    pub(super) osk_col: usize,
    pub(super) osk_labels_dirty: bool,
    pub(super) text_dirty: bool,
    pub(super) error_shown: bool,
    pub(super) auto_osk_done: bool,
    pub(super) submitted: Option<String>,
    pub(super) cancel_requested: bool,
    pub(super) on_done: Option<DoneCallback>,
}

impl Drop for TextInputWidget {
    fn drop(&mut self) {
        DIALOG_OPEN.store(false, Ordering::Release);
        ACTIVE_DIALOG.store(None);
        clear_key_events();
        if let Some(cb) = self.on_done.take() {
            cb(self.submitted.take());
        }
    }
}

impl Widget for TextInputWidget {
    fn name(&self) -> &str {
        WIDGET_NAME
    }

    fn layout(&self) -> Vec<u8> {
        self.layout.clone()
    }

    fn z_order(&self) -> i32 {
        Z_ORDER
    }

    fn render_bucket(&self) -> u32 {
        RENDER_BUCKET
    }

    fn render_groups(&self) -> UIGroupMask {
        UIGroupMask::every()
    }

    fn load(&mut self, ui: &mut UiMut<'_>) -> bool {
        if let Some(mut root) = ui.part_by_layer_id_mut(LAYER_ROOT) {
            root.set_sort_layer_recursive(SORT_LAYER_ABOVE_LOADING);
        }
        set_layer_text(ui, LAYER_TITLE, &self.title);
        set_layer_text(ui, LAYER_LABEL, &self.label);
        set_layer_text(ui, LAYER_BTN_CONFIRM_TEXT, "Confirm");
        set_layer_text(ui, LAYER_BTN_CANCEL_TEXT, "Cancel");
        set_layer_text(ui, LAYER_BTN_OSK_TEXT, "Keyboard");
        set_layer_text(ui, LAYER_FOOTER_HINT, FOOTER_HINT);
        set_layer_text(ui, LAYER_ERROR_TEXT, "");
        self.sync_text_and_counter(ui);
        self.sync_osk_labels(ui);

        set_layer_visible(ui, LAYER_ERROR_ROOT, false);
        set_layer_visible(ui, LAYER_OSK_PANEL, false);

        ui.play_animation_from_start(ANIM_OSK_CLOSED);
        ui.play_animation_from_start(ANIM_CONFIRM_IDLE);
        ui.play_animation_from_start(ANIM_CANCEL_IDLE);
        ui.play_animation_from_start(ANIM_OSK_BTN_IDLE);
        ui.play_animation_from_start(ANIM_OPEN);
        ui.play_animation_looped(ANIM_CURSOR_BOB);
        ui.play_animation_looped(ANIM_CARET_BLINK);
        ui.play_animation_from_start(ANIM_FIELD_FOCUS);
        play_sound("core_back_menu_in");
        true
    }

    fn tick(&mut self, ui: &mut UiMut<'_>) -> Tick {
        let frame = take(&mut self.frame_input);
        let input = frame.menu;
        let pad_shortcuts = frame.pad_shortcuts;
        if input.device != MenuDevice::Gamepad {
            game_globals().keep_cursor_free();
        }
        let keys = take_key_events();

        if self.cancel_requested && self.state != DialogState::Closing {
            self.cancel_requested = false;
            self.begin_close(ui, None);
            return Tick::Keep;
        }

        match self.state {
            DialogState::Opening => {
                if ui.is_animation_done(ANIM_OPEN) {
                    set_layer_visible(ui, LAYER_CURSOR, true);
                    set_layer_visible(ui, LAYER_CARET, true);
                    self.state = DialogState::Editing;
                }
            }
            DialogState::Editing => self.tick_editing(ui, &input, &keys, pad_shortcuts),
            DialogState::FocusConfirm => {
                self.tick_focus_button(ui, &input, &keys, ButtonSlot::Confirm)
            }
            DialogState::FocusCancel => {
                self.tick_focus_button(ui, &input, &keys, ButtonSlot::Cancel)
            }
            DialogState::FocusOskBtn => self.tick_focus_button(ui, &input, &keys, ButtonSlot::Osk),
            DialogState::OskOpening => {
                if ui.is_animation_done(ANIM_OSK_OPEN) {
                    self.state = DialogState::OskActive;
                    self.focus_osk_key(ui, self.osk_row, self.osk_col);
                }
            }
            DialogState::OskActive => self.tick_osk(ui, &input, &keys, pad_shortcuts),
            DialogState::OskClosing => {
                if ui.is_animation_done(ANIM_OSK_CLOSE) {
                    set_layer_visible(ui, LAYER_OSK_PANEL, false);
                    set_layer_visible(ui, LAYER_CURSOR, true);
                    set_layer_visible(ui, LAYER_CARET, true);
                    self.state = DialogState::Editing;
                }
            }
            DialogState::Closing => {
                if ui.is_animation_done(ANIM_CLOSE) {
                    return Tick::Close;
                }
            }
        }

        if self.text_dirty {
            self.sync_text_and_counter(ui);
        }
        if self.osk_labels_dirty {
            self.sync_osk_labels(ui);
        }
        self.update_caret_position(ui);

        Tick::Keep
    }
}

impl TextInputWidget {
    pub(super) fn request_cancel(&mut self) {
        self.cancel_requested = true;
    }

    fn tick_editing(
        &mut self,
        ui: &mut UiMut<'_>,
        input: &MenuInput,
        keys: &[KeyEvent],
        pad_shortcuts: u32,
    ) {
        if self.apply_key_events(ui, keys) {
            return;
        }
        if self.apply_pad_shortcuts(ui, pad_shortcuts) {
            return;
        }

        if !self.auto_osk_done && input.device == MenuDevice::Gamepad {
            self.auto_osk_done = true;
            ui.play_animation_from_start(ANIM_OSK_BTN_FOCUS);
            self.begin_osk_open(ui);
            return;
        }

        if let Some(pointer) = input.pointer {
            if input.click {
                if hit_layer(ui, LAYER_BTN_CONFIRM, pointer) {
                    self.try_submit(ui);
                    return;
                }
                if hit_layer(ui, LAYER_BTN_CANCEL, pointer) {
                    self.begin_close(ui, None);
                    return;
                }
                if hit_layer(ui, LAYER_BTN_OSK, pointer) {
                    MenuSound::Decide.play();
                    ui.play_animation_from_start(ANIM_OSK_BTN_FOCUS);
                    self.begin_osk_open(ui);
                    return;
                }
            }
            if input.pointer_moved {
                if hit_layer(ui, LAYER_BTN_CONFIRM, pointer) {
                    self.enter_button_from_editing(ui, ButtonSlot::Confirm);
                    return;
                }
                if hit_layer(ui, LAYER_BTN_CANCEL, pointer) {
                    self.enter_button_from_editing(ui, ButtonSlot::Cancel);
                    return;
                }
                if hit_layer(ui, LAYER_BTN_OSK, pointer) {
                    self.enter_button_from_editing(ui, ButtonSlot::Osk);
                    return;
                }
            }
        }

        if input.cancel {
            self.begin_close(ui, None);
            return;
        }
        if input.confirm {
            self.try_submit(ui);
            return;
        }
        if input.down.pressed {
            self.enter_button_from_editing(ui, ButtonSlot::Confirm);
        }
    }

    fn tick_focus_button(
        &mut self,
        ui: &mut UiMut<'_>,
        input: &MenuInput,
        keys: &[KeyEvent],
        slot: ButtonSlot,
    ) {
        for (idx, &ev) in keys.iter().enumerate() {
            match ev {
                KeyEvent::Escape => {
                    self.begin_close(ui, None);
                    return;
                }
                KeyEvent::Enter => {
                    self.activate_button(ui, slot);
                    return;
                }
                KeyEvent::Char(_) | KeyEvent::Backspace | KeyEvent::Delete => {
                    ui.play_animation_from_start(slot.unfocus_anim());
                    self.return_to_editing(ui);
                    let _ = self.apply_key_events(ui, &keys[idx..]);
                    return;
                }
                _ => {}
            }
        }

        if let Some(pointer) = input.pointer {
            if input.click {
                if hit_layer(ui, LAYER_BTN_CONFIRM, pointer) {
                    if slot != ButtonSlot::Confirm {
                        ui.play_animation_from_start(slot.unfocus_anim());
                    }
                    self.try_submit(ui);
                    return;
                }
                if hit_layer(ui, LAYER_BTN_CANCEL, pointer) {
                    if slot != ButtonSlot::Cancel {
                        ui.play_animation_from_start(slot.unfocus_anim());
                    }
                    self.begin_close(ui, None);
                    return;
                }
                if hit_layer(ui, LAYER_BTN_OSK, pointer) {
                    if slot != ButtonSlot::Osk {
                        ui.play_animation_from_start(slot.unfocus_anim());
                        ui.play_animation_from_start(ANIM_OSK_BTN_FOCUS);
                    }
                    MenuSound::Decide.play();
                    ui.play_animation_from_start(ANIM_FIELD_FOCUS);
                    self.begin_osk_open(ui);
                    return;
                }
                if hit_layer(ui, LAYER_INPUT_BOX, pointer) {
                    ui.play_animation_from_start(slot.unfocus_anim());
                    MenuSound::Cursor.play();
                    self.return_to_editing(ui);
                    return;
                }
            }
            if input.pointer_moved {
                if slot != ButtonSlot::Confirm && hit_layer(ui, LAYER_BTN_CONFIRM, pointer) {
                    self.switch_button(ui, slot, ButtonSlot::Confirm);
                    return;
                }
                if slot != ButtonSlot::Cancel && hit_layer(ui, LAYER_BTN_CANCEL, pointer) {
                    self.switch_button(ui, slot, ButtonSlot::Cancel);
                    return;
                }
                if slot != ButtonSlot::Osk && hit_layer(ui, LAYER_BTN_OSK, pointer) {
                    self.switch_button(ui, slot, ButtonSlot::Osk);
                    return;
                }
                if hit_layer(ui, LAYER_INPUT_BOX, pointer) {
                    ui.play_animation_from_start(slot.unfocus_anim());
                    MenuSound::Cursor.play();
                    self.return_to_editing(ui);
                    return;
                }
            }
        }

        if input.confirm {
            self.activate_button(ui, slot);
            return;
        }
        if input.cancel {
            self.begin_close(ui, None);
            return;
        }
        if input.up.pressed {
            ui.play_animation_from_start(slot.unfocus_anim());
            MenuSound::Cursor.play();
            self.return_to_editing(ui);
            return;
        }
        if input.right.pressed {
            let next = match slot {
                ButtonSlot::Confirm => ButtonSlot::Cancel,
                ButtonSlot::Cancel => ButtonSlot::Osk,
                ButtonSlot::Osk => ButtonSlot::Confirm,
            };
            self.switch_button(ui, slot, next);
            return;
        }
        if input.left.pressed {
            let prev = match slot {
                ButtonSlot::Confirm => ButtonSlot::Osk,
                ButtonSlot::Cancel => ButtonSlot::Confirm,
                ButtonSlot::Osk => ButtonSlot::Cancel,
            };
            self.switch_button(ui, slot, prev);
        }
    }

    pub(super) fn apply_key_events(&mut self, ui: &mut UiMut<'_>, keys: &[KeyEvent]) -> bool {
        for &ev in keys {
            match ev {
                KeyEvent::Char(ch) => self.insert_char(ui, ch),
                KeyEvent::Backspace => self.backspace(ui),
                KeyEvent::Delete => self.delete_forward(ui),
                KeyEvent::Clear => {
                    self.text.clear();
                    self.cursor = 0;
                    self.text_dirty = true;
                    self.hide_error(ui);
                }
                KeyEvent::Left => self.cursor = self.cursor.saturating_sub(1),
                KeyEvent::Right => {
                    let count = self.text.chars().count();
                    if self.cursor < count {
                        self.cursor += 1;
                    }
                }
                KeyEvent::Home => self.cursor = 0,
                KeyEvent::End => self.cursor = self.text.chars().count(),
                KeyEvent::Enter => {
                    self.try_submit(ui);
                    return true;
                }
                KeyEvent::Escape => {
                    self.begin_close(ui, None);
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn apply_pad_shortcuts(&mut self, ui: &mut UiMut<'_>, bits: u32) -> bool {
        if bits & PAD_SHORTCUT_DEL != 0 {
            self.backspace(ui);
            MenuSound::Cancel.play();
        }
        if bits & PAD_SHORTCUT_SPACE != 0 {
            self.insert_char(ui, ' ');
            MenuSound::Cursor.play();
        }
        if bits & PAD_SHORTCUT_SUBMIT != 0 {
            self.try_submit(ui);
            return true;
        }
        false
    }

    pub(super) fn insert_char(&mut self, ui: &mut UiMut<'_>, ch: char) {
        if self.text.chars().count() >= self.max_len {
            MenuSound::Cancel.play();
            return;
        }
        let byte_idx = char_to_byte(&self.text, self.cursor);
        self.text.insert(byte_idx, ch);
        self.cursor += 1;
        self.text_dirty = true;
        self.hide_error(ui);
    }

    pub(super) fn backspace(&mut self, ui: &mut UiMut<'_>) {
        if self.cursor == 0 {
            return;
        }
        let remove_at = self.cursor - 1;
        let start = char_to_byte(&self.text, remove_at);
        let end = char_to_byte(&self.text, self.cursor);
        self.text.replace_range(start..end, "");
        self.cursor = remove_at;
        self.text_dirty = true;
        self.hide_error(ui);
    }

    fn delete_forward(&mut self, ui: &mut UiMut<'_>) {
        let count = self.text.chars().count();
        if self.cursor >= count {
            return;
        }
        let start = char_to_byte(&self.text, self.cursor);
        let end = char_to_byte(&self.text, self.cursor + 1);
        self.text.replace_range(start..end, "");
        self.text_dirty = true;
        self.hide_error(ui);
    }

    pub(super) fn try_submit(&mut self, ui: &mut UiMut<'_>) {
        if self.text.trim().is_empty() {
            self.show_error(ui, "Please enter at least one character.");
            return;
        }
        MenuSound::Decide.play();
        let value = self.text.clone();
        self.begin_close(ui, Some(value));
    }

    fn show_error(&mut self, ui: &mut UiMut<'_>, message: &str) {
        set_layer_text(ui, LAYER_ERROR_TEXT, message);
        set_layer_visible(ui, LAYER_ERROR_ROOT, true);
        if !self.error_shown {
            ui.play_animation_from_start(ANIM_ERROR_SHOW);
            self.error_shown = true;
        }
        MenuSound::Cancel.play();
    }

    pub(super) fn hide_error(&mut self, ui: &mut UiMut<'_>) {
        if self.error_shown {
            ui.play_animation_from_start(ANIM_ERROR_HIDE);
            self.error_shown = false;
        }
    }

    fn enter_button_from_editing(&mut self, ui: &mut UiMut<'_>, target: ButtonSlot) {
        ui.play_animation_from_start(ANIM_FIELD_UNFOCUS);
        set_layer_visible(ui, LAYER_CARET, false);
        set_layer_visible(ui, LAYER_CURSOR, false);
        MenuSound::Cursor.play();
        self.focus_button(ui, target);
    }

    fn switch_button(&mut self, ui: &mut UiMut<'_>, from: ButtonSlot, to: ButtonSlot) {
        ui.play_animation_from_start(from.unfocus_anim());
        MenuSound::Cursor.play();
        self.focus_button(ui, to);
    }

    fn focus_button(&mut self, ui: &mut UiMut<'_>, target: ButtonSlot) {
        match target {
            ButtonSlot::Confirm => {
                ui.play_animation_from_start(ANIM_CONFIRM_FOCUS);
                self.state = DialogState::FocusConfirm;
            }
            ButtonSlot::Cancel => {
                ui.play_animation_from_start(ANIM_CANCEL_FOCUS);
                self.state = DialogState::FocusCancel;
            }
            ButtonSlot::Osk => {
                ui.play_animation_from_start(ANIM_OSK_BTN_FOCUS);
                self.state = DialogState::FocusOskBtn;
            }
        }
    }

    fn activate_button(&mut self, ui: &mut UiMut<'_>, slot: ButtonSlot) {
        match slot {
            ButtonSlot::Confirm => self.try_submit(ui),
            ButtonSlot::Cancel => self.begin_close(ui, None),
            ButtonSlot::Osk => {
                MenuSound::Decide.play();
                ui.play_animation_from_start(ANIM_FIELD_FOCUS);
                self.begin_osk_open(ui);
            }
        }
    }

    fn return_to_editing(&mut self, ui: &mut UiMut<'_>) {
        set_layer_visible(ui, LAYER_CURSOR, true);
        set_layer_visible(ui, LAYER_CARET, true);
        ui.play_animation_from_start(ANIM_FIELD_FOCUS);
        self.state = DialogState::Editing;
    }

    pub(super) fn begin_close(&mut self, ui: &mut UiMut<'_>, submitted: Option<String>) {
        if submitted.is_none() {
            MenuSound::Cancel.play();
        }
        self.submitted = submitted;
        set_layer_visible(ui, LAYER_CARET, false);
        set_layer_visible(ui, LAYER_CURSOR, false);
        ui.play_animation_from_start(ANIM_CLOSE);
        play_sound("core_back_menu_out");
        self.state = DialogState::Closing;
    }

    fn sync_text_and_counter(&mut self, ui: &mut UiMut<'_>) {
        self.text_dirty = false;
        set_layer_text(ui, LAYER_INPUT_TEXT, &self.text);
        let counter = format!("{}/{}", self.text.chars().count(), self.max_len);
        if let Some(mut part) = ui.part_by_layer_id_mut(LAYER_COUNTER) {
            part.set_string(&counter);
        }
    }

    fn update_caret_position(&self, ui: &mut UiMut<'_>) {
        let total_width = ui
            .part_by_layer_id_mut(LAYER_INPUT_TEXT)
            .and_then(|part| part.as_ref().text_bounds())
            .map_or(0.0, |(w, _)| w as f32);
        let char_count = self.text.chars().count();
        let prefix_width = if char_count == 0 || self.cursor == 0 {
            0.0
        } else if self.cursor >= char_count {
            total_width
        } else {
            total_width * (self.cursor as f32 / char_count as f32)
        };
        let caret_x = (TEXT_ORIGIN_X + prefix_width + 4.0)
            .clamp(TEXT_ORIGIN_X, TEXT_ORIGIN_X + TEXT_MAX_WIDTH);
        if let Some(mut caret) = ui.part_by_layer_id_mut(LAYER_CARET) {
            caret.set_position(caret_x - CARET_BASE_X, 0.0, 0.0);
        }
    }
}

fn char_to_byte(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(byte_idx, _)| byte_idx)
}
