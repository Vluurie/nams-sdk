use nierbindings::gameext::ui::UiMut;
use nierbindings::gameext::ui::menu_input::{MenuInput, MenuSound};

use super::input::KeyEvent;
use super::layout::{
    ANIM_OSK_BTN_UNFOCUS, ANIM_OSK_CLOSE, ANIM_OSK_OPEN, LAYER_BTN_CANCEL, LAYER_BTN_CONFIRM,
    LAYER_BTN_OSK, LAYER_CARET, LAYER_CURSOR, LAYER_OSK_KEY_BASE, LAYER_OSK_MODE_TEXT,
    LAYER_OSK_PANEL, OSK_KEY_ANIM_FOCUS, OSK_KEY_ANIM_IDLE, OSK_KEY_ANIM_UNFOCUS, OSK_PAGE_HEADERS,
    OSK_PAGES, PART_OSK_LABEL_BASE, hit_layer, hovered_osk_key, play_osk_key_anim, set_layer_text,
    set_layer_visible,
};
use super::widget::{DialogState, TextInputWidget};

impl TextInputWidget {
    pub(super) fn tick_osk(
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

        if let Some(pointer) = input.pointer {
            if input.click {
                if hit_layer(ui, LAYER_BTN_OSK, pointer) {
                    self.begin_osk_close(ui);
                    return;
                }
                if hit_layer(ui, LAYER_BTN_CONFIRM, pointer) {
                    self.clear_osk_keys(ui);
                    self.try_submit(ui);
                    return;
                }
                if hit_layer(ui, LAYER_BTN_CANCEL, pointer) {
                    self.clear_osk_keys(ui);
                    self.begin_close(ui, None);
                    return;
                }
            }

            if let Some((row, col)) = hovered_osk_key(ui, pointer) {
                if row != self.osk_row || col != self.osk_col {
                    self.move_osk_focus(ui, row, col);
                }
                if input.click {
                    self.press_osk_key(ui, row, col);
                    return;
                }
            }
        }

        if input.cancel {
            self.begin_osk_close(ui);
            return;
        }
        if input.prev_page.pressed {
            self.osk_page = (self.osk_page + OSK_PAGES.len() - 1) % OSK_PAGES.len();
            self.osk_labels_dirty = true;
            MenuSound::Cursor.play();
            return;
        }
        if input.next_page.pressed {
            self.osk_page = (self.osk_page + 1) % OSK_PAGES.len();
            self.osk_labels_dirty = true;
            MenuSound::Cursor.play();
            return;
        }

        let mut next_row = self.osk_row;
        let mut next_col = self.osk_col;
        if input.up.repeated {
            next_row = (next_row + 3) % 4;
        } else if input.down.repeated {
            next_row = (next_row + 1) % 4;
        }
        if input.left.repeated {
            next_col = (next_col + 9) % 10;
        } else if input.right.repeated {
            next_col = (next_col + 1) % 10;
        }
        if next_row != self.osk_row || next_col != self.osk_col {
            self.move_osk_focus(ui, next_row, next_col);
        }

        if input.confirm {
            self.press_osk_key(ui, self.osk_row, self.osk_col);
        }
    }

    pub(super) fn press_osk_key(&mut self, ui: &mut UiMut<'_>, row: usize, col: usize) {
        let key = OSK_PAGES[self.osk_page][row][col];
        match key {
            "Aa" => {
                self.osk_page = if self.osk_page == 0 { 1 } else { 0 };
                self.osk_labels_dirty = true;
                MenuSound::Cursor.play();
            }
            "abc" => {
                self.osk_page = 0;
                self.osk_labels_dirty = true;
                MenuSound::Cursor.play();
            }
            "Spc" => {
                self.insert_char(ui, ' ');
                MenuSound::Decide.play();
            }
            "Del" => {
                self.backspace(ui);
                MenuSound::Cancel.play();
            }
            "Clr" => {
                self.text.clear();
                self.cursor = 0;
                self.text_dirty = true;
                self.hide_error(ui);
                MenuSound::Cancel.play();
            }
            "OK" => {
                self.clear_osk_keys(ui);
                self.try_submit(ui);
            }
            label => {
                for ch in label.chars() {
                    self.insert_char(ui, ch);
                }
                MenuSound::Decide.play();
            }
        }
    }

    pub(super) fn begin_osk_open(&mut self, ui: &mut UiMut<'_>) {
        self.clear_osk_keys(ui);
        set_layer_visible(ui, LAYER_OSK_PANEL, true);
        set_layer_visible(ui, LAYER_CURSOR, true);
        set_layer_visible(ui, LAYER_CARET, true);
        ui.play_animation_from_start(ANIM_OSK_OPEN);
        self.osk_row = 1;
        self.osk_col = 0;
        self.state = DialogState::OskOpening;
    }

    pub(super) fn begin_osk_close(&mut self, ui: &mut UiMut<'_>) {
        self.clear_osk_keys(ui);
        ui.play_animation_from_start(ANIM_OSK_BTN_UNFOCUS);
        ui.play_animation_from_start(ANIM_OSK_CLOSE);
        MenuSound::Cancel.play();
        self.state = DialogState::OskClosing;
    }

    pub(super) fn move_osk_focus(&mut self, ui: &mut UiMut<'_>, row: usize, col: usize) {
        play_osk_key_anim(ui, self.osk_row, self.osk_col, OSK_KEY_ANIM_UNFOCUS);
        self.osk_row = row;
        self.osk_col = col;
        play_osk_key_anim(ui, row, col, OSK_KEY_ANIM_FOCUS);
        MenuSound::Cursor.play();
    }

    pub(super) fn focus_osk_key(&self, ui: &mut UiMut<'_>, row: usize, col: usize) {
        play_osk_key_anim(ui, row, col, OSK_KEY_ANIM_FOCUS);
    }

    pub(super) fn clear_osk_keys(&self, ui: &mut UiMut<'_>) {
        for slot in 0..40 {
            if let Some(mut key) = ui.part_by_layer_id_mut(LAYER_OSK_KEY_BASE + slot) {
                key.play_embedded_animation_from_start(OSK_KEY_ANIM_IDLE);
            }
        }
    }

    pub(super) fn sync_osk_labels(&mut self, ui: &mut UiMut<'_>) {
        self.osk_labels_dirty = false;
        set_layer_text(ui, LAYER_OSK_MODE_TEXT, OSK_PAGE_HEADERS[self.osk_page]);
        let page = OSK_PAGES[self.osk_page];
        for (r, row) in page.iter().enumerate() {
            for (c, label) in row.iter().enumerate() {
                let part_idx = PART_OSK_LABEL_BASE + (r * 10 + c) as u32;
                if let Some(mut part) = ui.part_mut(part_idx) {
                    if part.as_ref().text().as_deref() != Some(*label) {
                        part.set_text(label);
                    }
                }
            }
        }
    }
}
