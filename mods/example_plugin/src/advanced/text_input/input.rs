use std::sync::Arc;

use nams_sdk::arc_swap::ArcSwapOption;
use nams_sdk::events::{CharacterInput, CharacterInputResult, OnUpdateResult, WndprocEvent};
use nams_sdk::services::host_services;
use nierbindings::bindings::cModel::CharaterController::GamePadButton;
use nierbindings::bindings::cModel::MouseButton;
use nierbindings::game_globals;
use nierbindings::gameext::input::gamepad::PadView;
use nierbindings::gameext::input::{GamepadInput, KeyboardInput, MouseInput};
use nierbindings::gameext::threads::{Scene, Update};
use nierbindings::gameext::ui::menu_input::MenuInput;

use super::{ACTIVE_DIALOG, is_open, toggle_demo};

const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;

const VK_BACK: usize = 0x08;
const VK_RETURN: usize = 0x0D;
const VK_ESCAPE: usize = 0x1B;
const VK_END: usize = 0x23;
const VK_HOME: usize = 0x24;
const VK_LEFT: usize = 0x25;
const VK_RIGHT: usize = 0x27;
const VK_INSERT: usize = 0x2D;
const VK_DELETE: usize = 0x2E;

pub(super) const PAD_SHORTCUT_DEL: u32 = 1 << 0;
pub(super) const PAD_SHORTCUT_SPACE: u32 = 1 << 1;
pub(super) const PAD_SHORTCUT_SUBMIT: u32 = 1 << 2;

#[derive(Clone, Copy)]
pub(super) enum KeyEvent {
    Char(char),
    Backspace,
    Delete,
    Clear,
    Left,
    Right,
    Home,
    End,
    Enter,
    Escape,
}

#[derive(Default)]
pub(super) struct DialogFrameInput {
    pub(super) menu: MenuInput,
    pub(super) pad_shortcuts: u32,
}

static KEY_QUEUE: ArcSwapOption<Vec<KeyEvent>> = ArcSwapOption::const_empty();

/// Window-thread message handler: opens with Insert and captures typing while the dialog is active.
pub fn on_message(ev: &mut WndprocEvent) {
    if !is_open() {
        if ev.msg == WM_KEYDOWN && ev.wparam == VK_INSERT && (ev.lparam & (1 << 30)) == 0 {
            ev.prevent_default(0);
            host_services().tasks.add_task(toggle_demo);
        }
        return;
    }

    match ev.msg {
        WM_CHAR => {
            if let Some(ch) = char::from_u32(ev.wparam as u32) {
                match ch {
                    '\u{0015}' => push_key_event(KeyEvent::Clear),
                    c if !c.is_control() => push_key_event(KeyEvent::Char(c)),
                    _ => {}
                }
            }
            ev.prevent_default(0);
        }
        WM_KEYDOWN => {
            match ev.wparam {
                VK_BACK => push_key_event(KeyEvent::Backspace),
                VK_RETURN => push_key_event(KeyEvent::Enter),
                VK_ESCAPE => push_key_event(KeyEvent::Escape),
                VK_DELETE => push_key_event(KeyEvent::Delete),
                VK_LEFT => push_key_event(KeyEvent::Left),
                VK_RIGHT => push_key_event(KeyEvent::Right),
                VK_HOME => push_key_event(KeyEvent::Home),
                VK_END => push_key_event(KeyEvent::End),
                VK_INSERT if (ev.lparam & (1 << 30)) == 0 => push_key_event(KeyEvent::Escape),
                _ => {}
            }
            ev.prevent_default(0);
        }
        WM_KEYUP => {
            ev.prevent_default(0);
        }
        _ => {}
    }
}

/// Clears keyboard hardware keys while typing so text entry never triggers menu or action hotkeys.
pub fn on_input(update: &mut Update) {
    if !is_open() {
        return;
    }

    let kb = update.keyboard_device_mut();
    let banks = [kb.held, kb.pressed, kb.released, kb.repeat];
    for bank in banks {
        for key in bank.keys() {
            kb.clear(key);
        }
    }
}

/// Captures `MenuInputState` for the dialog and suppresses edges for underlying menus.
pub fn on_pre_update(scene: &mut Scene) -> OnUpdateResult {
    let Some(dialog) = ACTIVE_DIALOG.load_full().filter(|h| h.is_open()) else {
        return OnUpdateResult::Normal;
    };

    let menu = {
        let state = game_globals().menu_input_mut();
        state.release_latches();
        state.read()
    };

    let mut pad_shortcuts = 0u32;
    if let Some(pad) = scene.pad(0, PadView::Focused) {
        if pad.is_repeating(GamePadButton::PAD_X_SQUARE) {
            pad_shortcuts |= PAD_SHORTCUT_DEL;
        }
        if pad.was_pressed(GamePadButton::PAD_Y_TRIANGLE) {
            pad_shortcuts |= PAD_SHORTCUT_SPACE;
        }
        if pad.was_pressed(GamePadButton::PAD_START) {
            pad_shortcuts |= PAD_SHORTCUT_SUBMIT;
        }
    }

    let frame = DialogFrameInput {
        menu,
        pad_shortcuts,
    };
    let _ = dialog.update(move |widget| widget.frame_input = frame);

    game_globals().menu_input_mut().clear_frame_edges();

    let mouse = scene.mouse_mut();
    let no_click = MouseButton::default();
    mouse.pressed = no_click;
    mouse.released = no_click;
    mouse.repeat = no_click;
    mouse.wheel = 0;
    mouse.move_x = 0.0;
    mouse.move_y = 0.0;

    let no_pad = GamePadButton::default();
    for view in [PadView::Raw, PadView::Focused, PadView::PlayerKeys] {
        for pad in scene.pads_mut(view) {
            pad.pressed = no_pad;
            pad.released = no_pad;
            pad.repeat = no_pad;
        }
    }

    OnUpdateResult::Normal
}

/// Blocks player movement, camera, and attacks while the text input dialog is active.
pub fn on_character_input(_input: &mut CharacterInput<'_>) -> CharacterInputResult {
    if is_open() {
        CharacterInputResult::SKIP_MOUSE_INPUT
            | CharacterInputResult::SKIP_KEYBOARD_INPUT
            | CharacterInputResult::SKIP_GAMEPAD_INPUT
    } else {
        CharacterInputResult::NORMAL
    }
}

pub(super) fn push_key_event(event: KeyEvent) {
    KEY_QUEUE.rcu(|current| {
        let mut next = current.as_deref().cloned().unwrap_or_default();
        if next.len() < 128 {
            next.push(event);
        }
        Some(Arc::new(next))
    });
}

pub(super) fn take_key_events() -> Vec<KeyEvent> {
    KEY_QUEUE
        .swap(None)
        .map(|arc| (*arc).clone())
        .unwrap_or_default()
}

pub(super) fn clear_key_events() {
    KEY_QUEUE.swap(None);
}
