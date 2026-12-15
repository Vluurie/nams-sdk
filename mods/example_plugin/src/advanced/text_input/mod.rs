//! Styled text input dialog with an interactive 40-key on-screen keyboard.
//!
//! Built from exported `text_input.uid.xml`, `osk_key.uid.xml`, and `text_input.flow`.
//! Supports keyboard typing (`WM_CHAR`), mouse hover/click, and gamepad navigation
//! (D-Pad/stick, `LB`/`RB` pages, `X` backspace, `Y` space, `Start` confirm).

mod input;
mod layout;
mod osk;
mod widget;

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use nams_sdk::abi::{ModInfo, mod_info};
use nams_sdk::arc_swap::ArcSwapOption;
use nams_sdk::services::{ModMenuCard, ModMenuText, host_services};
use nams_sdk::tracing::{info, warn};
use nierbindings::gameext::ui::Handle;
use nierbindings::gameext::ui::uid::UidFile;
use nierbindings::shared_state::registry;

pub use input::{on_character_input, on_input, on_message, on_pre_update};

use input::{DialogFrameInput, clear_key_events};
use layout::{
    DEFAULT_MAX_LEN, EMBEDDED_DIALOG_XML, EMBEDDED_OSK_KEY_XML, OSK_KEY_UID_NAME, WIDGET_NAME,
};
use widget::{DialogState, TextInputWidget};

const CARD_TITLE: ModMenuText = ModMenuText::new("Example Plugin");
const CARD_SUBTITLE: ModMenuText = ModMenuText::new("UI & input demos");
const CARD_OPEN_TEXT_INPUT: ModMenuText = ModMenuText::new("Open Text Entry");
const CARD_OPEN_TEXT_INPUT_INFO: ModMenuText = ModMenuText::new(
    "Opens the custom text input dialog with on-screen keyboard (or press Insert).",
);

pub type DoneCallback = Box<dyn FnOnce(Option<String>) + Send + 'static>;

static ACTIVE_DIALOG: ArcSwapOption<Handle<TextInputWidget>> = ArcSwapOption::const_empty();
static DIALOG_OPEN: AtomicBool = AtomicBool::new(false);

/// Registers the embedded key tile layout and adds a Mod Menu button to open the demo dialog.
pub fn register() {
    register_osk_key_uid();
    let card = ModMenuCard::new(CARD_TITLE)
        .subtitle(CARD_SUBTITLE)
        .button(CARD_OPEN_TEXT_INPUT, toggle_demo)
        .info(CARD_OPEN_TEXT_INPUT_INFO);
    host_services().mod_menu.add(card);
}

/// Whether the text input dialog is open.
pub fn is_open() -> bool {
    DIALOG_OPEN.load(Ordering::Acquire)
}

/// Opens the demo text input dialog, or closes it if already open.
pub fn toggle_demo() {
    if let Some(handle) = ACTIVE_DIALOG.load_full().filter(|h| h.is_open()) {
        let _ = handle.update(TextInputWidget::request_cancel);
        return;
    }
    open(
        "TEXT ENTRY",
        "Enter Text",
        "",
        DEFAULT_MAX_LEN,
        Some(Box::new(|result| match result {
            Some(text) => {
                info!("text input submitted: {text:?}");
                let notice = format!("Entered: {text}");
                host_services()
                    .text
                    .register_tmd("EXAMPLE_TEXT_INPUT_RESULT", &notice);
                host_services()
                    .text
                    .show_log("EXAMPLE_TEXT_INPUT_RESULT", 240.0, 0u32);
            }
            None => info!("text input cancelled"),
        })),
    );
}

/// Opens a text input dialog and invokes `on_done` with `Some(text)` on confirm or `None` on cancel.
pub fn open(
    title: impl Into<String>,
    label: impl Into<String>,
    initial: impl Into<String>,
    max_len: usize,
    on_done: Option<DoneCallback>,
) {
    if ACTIVE_DIALOG.load_full().is_some_and(|h| h.is_open()) {
        return;
    }
    register_osk_key_uid();
    let Some(layout) = compile_uid("text_input.uid.xml", EMBEDDED_DIALOG_XML) else {
        return;
    };
    let max_len = max_len.clamp(1, 256);
    let initial: String = initial.into().chars().take(max_len).collect();
    let cursor = initial.chars().count();
    clear_key_events();
    DIALOG_OPEN.store(true, Ordering::Release);

    let widget = TextInputWidget {
        layout,
        title: title.into(),
        label: label.into(),
        text: initial,
        cursor,
        max_len,
        state: DialogState::Opening,
        frame_input: DialogFrameInput::default(),
        osk_page: 0,
        osk_row: 1,
        osk_col: 0,
        osk_labels_dirty: true,
        text_dirty: true,
        error_shown: false,
        auto_osk_done: false,
        submitted: None,
        cancel_requested: false,
        on_done,
    };

    match host_services().ui.show(widget) {
        Some(handle) => ACTIVE_DIALOG.store(Some(Arc::new(handle))),
        None => {
            DIALOG_OPEN.store(false, Ordering::Release);
            warn!("failed to show example_text_input widget");
        }
    }
}

/// Closes the active dialog immediately if open.
pub fn close() {
    if let Some(handle) = ACTIVE_DIALOG.swap(None) {
        handle.close();
    }
    DIALOG_OPEN.store(false, Ordering::Release);
    clear_key_events();
}

fn register_osk_key_uid() {
    if let Some(bytes) = compile_uid("osk_key.uid.xml", EMBEDDED_OSK_KEY_XML) {
        registry().ui.register_uid(OSK_KEY_UID_NAME, &bytes);
    }
}

fn compile_uid(file_name: &str, fallback: &[u8]) -> Option<Vec<u8>> {
    let disk = mod_info()
        .and_then(ModInfo::mod_dir)
        .map(|dir| dir.join("ui").join(file_name))
        .and_then(|path| fs::read(path).ok());
    let raw = disk.as_deref().unwrap_or(fallback);
    match UidFile::open_any(raw).and_then(|file| file.build().map_err(Into::into)) {
        Ok(bytes) => Some(bytes),
        Err(err) => {
            warn!("{WIDGET_NAME}: failed to compile {file_name}: {err}");
            None
        }
    }
}
