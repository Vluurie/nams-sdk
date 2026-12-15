//! Custom UI built from an exported `.uid.xml` layout and driven through [`Widget`].
//!
//! Workflow:
//! 1. Design and preview your layout live in YoRHa Protocol's UI editor (or via its MCP), then
//!    export it as `.uid.xml` (or binary `.uid`).
//! 2. Load the bytes from `<mod_dir>/ui/` for fast iteration without recompiling, and fall back
//!    to `include_bytes!` so the plugin works as a standalone DLL.
//! 3. Compile the layout with `UidFile::open_any(bytes)?.build()` and return it from
//!    `Widget::layout`. Sub-layouts placed under `<mod_dir>/ui/<name>.uid.xml` are also picked
//!    up automatically by NAMS for embedded container layers.

use std::fs;
use std::sync::Arc;

use nams_sdk::abi::{ModInfo, mod_info};
use nams_sdk::arc_swap::ArcSwapOption;
use nams_sdk::services::host_services;
use nams_sdk::tracing::warn;
use nierbindings::bindings::UI::UIGroupMask;
use nierbindings::gameext::ui::core::UIGroupMaskExt;
use nierbindings::gameext::ui::uid::UidFile;
use nierbindings::gameext::ui::{Handle, Tick, UiMut, Widget};

const WIDGET_NAME: &str = "example_status_panel";
const TITLE_LAYER_ID: u32 = 1;
const STATUS_LAYER_ID: u32 = 2;
const OPEN_ANIM: i32 = 0;
const CLOSE_ANIM: i32 = 1;

// Embedded fallback exported from YoRHa Protocol's UI editor; compiled on load via `UidFile`.
const EMBEDDED_PANEL_XML: &[u8] = include_bytes!("../../assets/status_panel.uid.xml");

static PANEL: ArcSwapOption<Handle<StatusPanel>> = ArcSwapOption::const_empty();

/// Opens the panel with `title` and `status`, or requests closing it when already open.
pub fn toggle(title: impl Into<String>, status: impl Into<String>) {
    if let Some(handle) = PANEL.load_full().filter(|h| h.is_open()) {
        let _ = handle.update(StatusPanel::request_close);
        return;
    }
    let Some(layout) = load_layout() else {
        return;
    };
    let panel = StatusPanel {
        layout,
        title: title.into(),
        status: status.into(),
        close_requested: false,
        closing: false,
    };
    PANEL.store(host_services().ui.show(panel).map(Arc::new));
}

/// Updates the body text of the open panel from any thread.
pub fn set_status(status: impl Into<String>) {
    let status = status.into();
    if let Some(handle) = PANEL.load_full().filter(|h| h.is_open()) {
        let _ = handle.update(move |panel| panel.status = status);
    }
}

/// Closes the panel if open.
pub fn close() {
    if let Some(handle) = PANEL.load_full().filter(|h| h.is_open()) {
        let _ = handle.update(StatusPanel::request_close);
    }
    PANEL.store(None);
}

fn load_layout() -> Option<Vec<u8>> {
    // Check `<mod_dir>/ui/status_panel.uid.xml` first so designers can tweak layouts without rebuilding.
    let disk_bytes = mod_info()
        .and_then(ModInfo::mod_dir)
        .map(|dir| dir.join("ui").join("status_panel.uid.xml"))
        .and_then(|path| fs::read(path).ok());

    let raw = disk_bytes.as_deref().unwrap_or(EMBEDDED_PANEL_XML);
    match UidFile::open_any(raw).and_then(|file| file.build().map_err(Into::into)) {
        Ok(bytes) => Some(bytes),
        Err(err) => {
            warn!("example_status_panel layout failed to load: {err}");
            None
        }
    }
}

struct StatusPanel {
    layout: Vec<u8>,
    title: String,
    status: String,
    close_requested: bool,
    closing: bool,
}

impl StatusPanel {
    fn request_close(&mut self) {
        self.close_requested = true;
    }
}

impl Widget for StatusPanel {
    fn name(&self) -> &str {
        WIDGET_NAME
    }

    fn layout(&self) -> Vec<u8> {
        self.layout.clone()
    }

    fn render_groups(&self) -> UIGroupMask {
        UIGroupMask::every()
    }

    fn load(&mut self, ui: &mut UiMut<'_>) -> bool {
        set_layer_text(ui, TITLE_LAYER_ID, &self.title);
        set_layer_text(ui, STATUS_LAYER_ID, &self.status);
        ui.play_animation_from_start(OPEN_ANIM);
        true
    }

    fn tick(&mut self, ui: &mut UiMut<'_>) -> Tick {
        if self.closing {
            return if ui.is_animation_done(CLOSE_ANIM) {
                Tick::Close
            } else {
                Tick::Keep
            };
        }
        if self.close_requested {
            self.closing = true;
            ui.play_animation_from_start(CLOSE_ANIM);
            return Tick::Keep;
        }
        set_layer_text(ui, TITLE_LAYER_ID, &self.title);
        set_layer_text(ui, STATUS_LAYER_ID, &self.status);
        Tick::Keep
    }
}

fn set_layer_text(ui: &mut UiMut<'_>, layer_id: u32, text: &str) {
    let Some(mut part) = ui.part_by_layer_id_mut(layer_id) else {
        return;
    };
    if part.as_ref().text().as_deref() != Some(text) {
        part.set_text(text);
    }
}
