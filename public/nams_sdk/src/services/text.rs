use nierbindings::abi::Abi;

/// HUD log messages and UI strings.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct TextApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub register_tmd: extern "C" fn(id: *const u8, id_len: usize, text: *const u8, text_len: usize),
    #[doc(hidden)]
    pub show_log: extern "C" fn(id: *const u8, id_len: usize, duration: f32, icon: u32),
    #[doc(hidden)]
    pub register_mcd_text: extern "C" fn(
        event_name: *const u8,
        event_name_len: usize,
        text: *const u8,
        text_len: usize,
        font_id: u32,
    ),
}

impl TextApi {
    /// Registers `text` under the name `id`, e.g. `"MY_PLUGIN_BATTERY_EMPTY"`.
    pub fn register_tmd(&self, id: &str, text: &str) {
        (self.register_tmd)(id.as_ptr(), id.len(), text.as_ptr(), text.len())
    }

    /// Shows the text registered under `id` as a HUD log message. `duration` is in frames
    /// (60 is one second), `icon` is a
    /// [`sLogCtrlType`](nierbindings::bindings::UI::sLogCtrlType) or raw `u32`.
    pub fn show_log(&self, id: &str, duration: f32, icon: impl Into<u32>) {
        (self.show_log)(id.as_ptr(), id.len(), duration, icon.into())
    }

    /// Registers `text` as a UI string of the active language. UI parts find it through the
    /// hash of `event_name`. `font_id` picks the font size, `u32::MAX` keeps the default font.
    pub fn register_mcd_text(&self, event_name: &str, text: &str, font_id: u32) {
        (self.register_mcd_text)(
            event_name.as_ptr(),
            event_name.len(),
            text.as_ptr(),
            text.len(),
            font_id,
        )
    }
}
