use nierbindings::gameext::ui::UiMut;

pub(super) const WIDGET_NAME: &str = "example_text_input";
pub(super) const OSK_KEY_UID_NAME: &str = "osk_key";
pub(super) const DEFAULT_MAX_LEN: usize = 64;
pub(super) const Z_ORDER: i32 = 1100;
pub(super) const RENDER_BUCKET: u32 = 79;
pub(super) const SORT_LAYER_ABOVE_LOADING: u8 = 0x6d;

pub(super) const LAYER_TITLE: u32 = 1;
pub(super) const LAYER_LABEL: u32 = 2;
pub(super) const LAYER_INPUT_TEXT: u32 = 3;
pub(super) const LAYER_CARET: u32 = 4;
pub(super) const LAYER_COUNTER: u32 = 5;
pub(super) const LAYER_FOOTER_HINT: u32 = 6;
pub(super) const LAYER_INPUT_BOX: u32 = 10;
pub(super) const LAYER_BTN_OSK: u32 = 14;
pub(super) const LAYER_BTN_OSK_TEXT: u32 = 19;
pub(super) const LAYER_BTN_CONFIRM: u32 = 20;
pub(super) const LAYER_BTN_CONFIRM_TEXT: u32 = 25;
pub(super) const LAYER_BTN_CANCEL: u32 = 30;
pub(super) const LAYER_BTN_CANCEL_TEXT: u32 = 35;
pub(super) const LAYER_ERROR_ROOT: u32 = 36;
pub(super) const LAYER_ERROR_TEXT: u32 = 38;
pub(super) const LAYER_CURSOR: u32 = 40;
pub(super) const LAYER_OSK_MODE_TEXT: u32 = 44;
pub(super) const LAYER_OSK_PANEL: u32 = 45;
pub(super) const LAYER_OSK_KEY_BASE: u32 = 50;
pub(super) const LAYER_ROOT: u32 = 99;
pub(super) const PART_OSK_LABEL_BASE: u32 = 96;

pub(super) const ANIM_OPEN: i32 = 0;
pub(super) const ANIM_CLOSE: i32 = 1;
pub(super) const ANIM_ERROR_SHOW: i32 = 2;
pub(super) const ANIM_ERROR_HIDE: i32 = 3;
pub(super) const ANIM_FIELD_FOCUS: i32 = 4;
pub(super) const ANIM_FIELD_UNFOCUS: i32 = 5;
pub(super) const ANIM_CURSOR_BOB: i32 = 6;
pub(super) const ANIM_CARET_BLINK: i32 = 7;
pub(super) const ANIM_CONFIRM_FOCUS: i32 = 10;
pub(super) const ANIM_CONFIRM_UNFOCUS: i32 = 11;
pub(super) const ANIM_CANCEL_FOCUS: i32 = 12;
pub(super) const ANIM_CANCEL_UNFOCUS: i32 = 13;
pub(super) const ANIM_OSK_BTN_FOCUS: i32 = 14;
pub(super) const ANIM_OSK_BTN_UNFOCUS: i32 = 15;
pub(super) const ANIM_OSK_OPEN: i32 = 16;
pub(super) const ANIM_OSK_CLOSE: i32 = 17;
pub(super) const ANIM_OSK_CLOSED: i32 = 18;
pub(super) const ANIM_CONFIRM_IDLE: i32 = 20;
pub(super) const ANIM_CANCEL_IDLE: i32 = 21;
pub(super) const ANIM_OSK_BTN_IDLE: i32 = 22;

pub(super) const OSK_KEY_ANIM_FOCUS: i32 = 0;
pub(super) const OSK_KEY_ANIM_UNFOCUS: i32 = 1;
pub(super) const OSK_KEY_ANIM_IDLE: i32 = 2;

pub(super) const TEXT_ORIGIN_X: f32 = -224.0;
pub(super) const TEXT_MAX_WIDTH: f32 = 456.0;
pub(super) const CARET_BASE_X: f32 = 56.0;

pub(super) const FOOTER_HINT: &str =
    "[Type] Edit   [Enter] Confirm   [Esc] Cancel   [Keyboard] Pad Input";

pub(super) const EMBEDDED_DIALOG_XML: &[u8] = include_bytes!("../../../assets/text_input.uid.xml");
pub(super) const EMBEDDED_OSK_KEY_XML: &[u8] = include_bytes!("../../../assets/osk_key.uid.xml");

pub(super) const OSK_PAGES: [&[[&str; 10]; 4]; 3] = [
    &[
        ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
        ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"],
        ["a", "s", "d", "f", "g", "h", "j", "k", "l", "-"],
        ["Aa", "z", "x", "c", "v", "b", "n", "m", ".", ":"],
    ],
    &[
        ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
        ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
        ["A", "S", "D", "F", "G", "H", "J", "K", "L", "_"],
        ["Aa", "Z", "X", "C", "V", "B", "N", "M", "/", "@"],
    ],
    &[
        ["!", "@", "#", "$", "%", "^", "&", "*", "(", ")"],
        ["-", "_", "=", "+", "[", "]", "{", "}", "\\", "|"],
        [";", ":", "'", "\"", ",", ".", "<", ">", "/", "?"],
        ["abc", "~", "`", "Spc", "Del", "Clr", ".", ":", "/", "OK"],
    ],
];

pub(super) const OSK_PAGE_HEADERS: [&str; 3] = [
    "MODE: abc   [LB/RB] Case / Sym   [X] Del   [Y] Space   [Start] OK",
    "MODE: ABC   [LB/RB] Case / Sym   [X] Del   [Y] Space   [Start] OK",
    "MODE: !@#   [LB/RB] Case / Sym   [X] Del   [Y] Space   [Start] OK",
];

pub(super) fn hit_layer(ui: &mut UiMut<'_>, layer_id: u32, pointer: (f32, f32)) -> bool {
    ui.part_by_layer_id_mut(layer_id)
        .is_some_and(|part| part.as_ref().contains_pointer(pointer))
}

pub(super) fn hovered_osk_key(ui: &mut UiMut<'_>, pointer: (f32, f32)) -> Option<(usize, usize)> {
    for slot in 0u32..40 {
        if hit_layer(ui, LAYER_OSK_KEY_BASE + slot, pointer) {
            return Some(((slot / 10) as usize, (slot % 10) as usize));
        }
    }
    None
}

pub(super) fn play_osk_key_anim(ui: &mut UiMut<'_>, row: usize, col: usize, anim: i32) {
    let slot = (row * 10 + col) as u32;
    if let Some(mut key) = ui.part_by_layer_id_mut(LAYER_OSK_KEY_BASE + slot) {
        key.play_embedded_animation_from_start(anim);
    }
}

pub(super) fn set_layer_visible(ui: &mut UiMut<'_>, layer_id: u32, visible: bool) {
    if let Some(mut part) = ui.part_by_layer_id_mut(layer_id) {
        part.set_visible(visible);
    }
}

pub(super) fn set_layer_text(ui: &mut UiMut<'_>, layer_id: u32, text: &str) {
    let Some(mut part) = ui.part_by_layer_id_mut(layer_id) else {
        return;
    };
    if part.as_ref().text().as_deref() != Some(text) {
        part.set_text(text);
    }
}
