use std::ptr::NonNull;

use super::core::LayerType;
use super::handle::{PartMut, PartRef};
use super::layers::msg::MessageLayout;
use crate::bindings::Hw::Graphics::cTexture;
use crate::bindings::Hw::TextLoadManager;
use crate::bindings::UI::Layer::{cUILayerMessage, cUILayerString, cUILayerText};
use crate::bindings::UI::{DialogResult, TextScaleParam, cUIParts};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ConvertLocalizationToWchar, DialogUI_GetDialogResult, GetMiscTexturePtr,
    cUIParts_LoadStringByHash, cUIParts_RenderSTRMsgDynamic, cUIParts_RenderTXTMsgDynamic,
    format_dialog_body, spawn_menu_message_dialog,
};
use crate::gameext::mcd::{McdEvent, McdFile, McdParagraph};
use crate::gameext::scenestate::crc32_ci;
use crate::gameext::threads::CanTouchUi;
use crate::gameext::ui::core::resource_registry;
use crate::gameext::ui::core_menu::message_table;
use crate::{CCharArrayExt, OwnedWstr, c_str, game_globals, zeroed_unchecked};

pub use crate::bindings::UI::TextScaleParam as TextScale;

/// The localization slot menu and dialog strings are looked up in.
pub const MENU_LOC_SLOT: u32 = 0x18;

/// Resolve a localized string by its hash into an owned Rust `String`.
/// Returns `None` if the hash has no entry in the current language.
pub fn localize(hash: u32) -> Option<String> {
    unsafe {
        let w = ConvertLocalizationToWchar(
            game_globals().g_TextLoadManager.as_ptr(),
            hash,
            MENU_LOC_SLOT,
        );
        w.as_ref().map(|w| w.to_string())
    }
}

impl TextLoadManager {
    /// The text with key hash `hash` in loaded text table `bank`, 0 to 37; `None` for a hash of 0, a bank past 37, a table not loaded or a key the table lacks.
    pub fn localize(&mut self, hash: u32, bank: u32) -> Option<String> {
        unsafe { ConvertLocalizationToWchar(self, hash, bank).as_ref() }
            .map(|text| text.to_string())
    }

    /// Returns the loaded misc texture for `handle`, or `None` when unloaded or evicting.
    #[allow(deprecated)]
    pub fn misc_texture_ptr(&mut self, handle: u32) -> Option<NonNull<cTexture>> {
        NonNull::new(unsafe { GetMiscTexturePtr(&mut self.scr_heap_container, handle) })
    }
}

/// Returns the loaded misc texture for `handle`, or `None` when unloaded or evicting.
pub fn misc_texture_ptr(handle: u32) -> Option<NonNull<cTexture>> {
    game_globals().g_TextLoadManager.misc_texture_ptr(handle)
}

/// Resolve a localized string by its DAT string id (e.g. `"CORE_PSV_SKILL_HELP_999"`).
pub fn localize_dat(name: &str) -> Option<String> {
    localize(crc32_ci(name))
}

/// `text` run through the dialog body formatter, which wraps words and fits lines. The buffer it
/// writes into is large enough that it cannot overflow.
pub fn format_body(text: &str) -> String {
    let mut buf = OwnedWstr::with_capacity(text, 0x200);
    unsafe {
        let ptr = buf.as_mut_ptr();
        format_dialog_body(ptr, 0x200, ptr);
    }
    buf.to_string()
}

/// Spawn a menu message dialog showing `text` and return its dialog handle.
/// `dialog_type` selects the button-set (e.g. `1` = OK-only).
pub fn spawn_message_dialog(text: &str, dialog_type: i32) -> i32 {
    let mut wtext = OwnedWstr::from(text);
    unsafe { spawn_menu_message_dialog(wtext.as_mut_ptr(), dialog_type) }
}

/// Read the current result of a spawned dialog by its handle.
pub fn dialog_result(dialog_id: i32) -> DialogResult {
    unsafe { DialogUI_GetDialogResult(dialog_id) }
}

/// Whether any modal UI dialog is open or queued.
pub fn is_dialog_open() -> bool {
    let g = game_globals();
    g.GLOBAL_WORK_WHITE.lifecycleState != 0
        || !g.GLOBAL_WORK_WHITE.work.is_null()
        || g.GLOBAL_WORK_BLACK.state != 0
        || !g.GLOBAL_WORK_BLACK.c_ui_dialog.is_null()
        || !g.GLOBAL_UI_DIALOG_SYSTEM.p_next.is_null()
        || !g.g_DialogReward_sRewardVals.is_empty()
        || *g.g_SystemDialogQueueState != 0
        || *g.g_SystemDialogActiveKind != -1
        || *g.g_SystemDialogNextKind != -1
}

/// Whether the active modal UI dialog is ready to accept confirm or cancel input.
pub fn is_dialog_ready_for_input() -> bool {
    let g = game_globals();
    let white_ready = matches!(g.GLOBAL_WORK_WHITE.lifecycleState, 2 | 3);
    let black_ready = g.GLOBAL_WORK_BLACK.state == 2
        || (g.GLOBAL_WORK_BLACK.state == 3 && g.GLOBAL_WORK_BLACK.sub_state != 0);
    white_ready || black_ready
}

pub const STR_MAX_LEN: usize = 31;

/// The UTF-16 units a TXT layer takes: the font system keeps the count with the terminator in
/// 16 bits.
pub const TXT_MAX_UNITS: usize = u16::MAX as usize - 1;

pub const STR_ALLOWED_CHARS: &[u8] = b"+-0123456789x.:#/,%[]{}";

#[derive(Debug, Clone)]
pub struct NumericString {
    buffer: [u8; 32],
    len: usize,
}

impl NumericString {
    /// Create a new NumericString with validation.
    ///
    /// # Panics
    /// - If the string contains characters not in the allowed set: `+-0123456789x.:#/,%[]{}`
    /// - If `%` is not properly escaped as `%%` (would cause vsprintf crash)
    /// - If the string exceeds 31 characters
    pub fn new(s: &str) -> Self {
        let bytes = s.as_bytes();

        assert!(
            bytes.len() <= STR_MAX_LEN,
            "NumericString: string too long ({} > {})",
            bytes.len(),
            STR_MAX_LEN
        );

        let mut i = 0;
        while i < bytes.len() {
            let byte = bytes[i];

            assert!(
                STR_ALLOWED_CHARS.contains(&byte),
                "NumericString: invalid character '{}' (0x{:02X}) at position {}. Allowed: {}",
                byte as char,
                byte,
                i,
                std::str::from_utf8(STR_ALLOWED_CHARS).unwrap()
            );

            if byte == b'%' {
                assert!(
                    i + 1 < bytes.len() && bytes[i + 1] == b'%',
                    "NumericString: unescaped '%' at position {}. Use '%%' to escape (vsprintf format string)",
                    i
                );
                i += 2;
            } else {
                i += 1;
            }
        }

        let mut buffer = [0u8; 32];
        buffer[..bytes.len()].copy_from_slice(bytes);
        buffer[bytes.len()] = 0;

        Self {
            buffer,
            len: bytes.len(),
        }
    }

    /// `value` in decimal digits, with a leading `-` when negative.
    pub fn from_i32(value: i32) -> Self {
        let s = format!("{}", value);
        Self::from_safe_numeric(&s)
    }

    /// `value` rounded to `decimals` digits after the point and cut to 31 characters; the characters are not checked against [`STR_ALLOWED_CHARS`], so NaN and infinity give `NaN` and `inf`.
    pub fn from_f32(value: f32, decimals: usize) -> Self {
        let s = format!("{:.1$}", value, decimals);
        Self::from_safe_numeric(&s)
    }

    fn from_safe_numeric(s: &str) -> Self {
        let bytes = s.as_bytes();
        let len = bytes.len().min(STR_MAX_LEN);

        let mut buffer = [0u8; 32];
        buffer[..len].copy_from_slice(&bytes[..len]);
        buffer[len] = 0;

        Self { buffer, len }
    }

    /// The characters, without the terminating zero byte.
    pub fn as_bytes(&self) -> &[u8] {
        &self.buffer[..self.len]
    }

    /// The characters followed by their terminating zero byte.
    pub fn as_bytes_with_null(&self) -> &[u8] {
        &self.buffer[..=self.len]
    }

    /// The number of characters, at most 31, without the terminating zero byte.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the string holds no characters.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// A pointer to the zero-terminated characters, valid while this value lives and is not moved.
    pub fn as_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }
}

impl PartMut<'_> {
    /// Renders `text` on a TXT part.
    pub fn set_text(&mut self, text: &str) {
        self.part_mut().set_text(text);
    }

    /// Loads the localized string `hash` into slot `slot` of a MSG part.
    pub fn load_string_by_hash(&mut self, hash: u32, slot: u32) {
        self.part_mut().load_string_by_hash(hash, slot);
    }

    /// Renders a numeric string on a STR part.
    pub fn render_numeric_string(&mut self, text: &NumericString) {
        self.part_mut().render_numeric_string(text);
    }

    /// How many characters of the part's text are shown; the reveal counts up to it.
    pub fn set_visible_char_count(&mut self, count: i32) {
        self.part_mut().visibleCharCount = count;
    }
}

/// The index of the message controller of the UI archive named `name`, which
/// [`message_table`] and the game's own text setters take; `None` while that archive is not
/// loaded.
pub fn message_index(_ui: &impl CanTouchUi, name: &str) -> Option<i32> {
    let entry = resource_registry()
        .iter()
        .find(|entry| entry.name.to_str().ok() == Some(name))?;
    message_table(entry.index).map(|_| entry.index)
}

/// The message file loaded for the UI archive named `name`, as the message layers naming it read
/// it, texts the host added included; `None` while that archive is not loaded.
pub fn loaded_messages(_ui: &impl CanTouchUi, name: &str) -> Option<McdFile> {
    let entry = resource_registry()
        .iter()
        .find(|entry| entry.name.to_str().ok() == Some(name))?;
    // SAFETY: the token proves a task thread, where controllers and their files are loaded,
    // swapped and freed; the controller of a registry index stays while its archive is loaded.
    let ctrl = message_table(entry.index)?;
    // SAFETY: as above; a controller's header starts the whole file it holds.
    let header = unsafe { ctrl.mcd_file_header.as_ref() }?;
    McdFile::from_header(header).ok()
}

impl PartMut<'_> {
    /// Puts `text` on a STR part through the layer's own setter, which counts the glyphs; the
    /// text is taken as it is, not as a format.
    pub fn set_string(&mut self, text: &str) {
        if let Some(layer) = self.part_mut().layer_as_mut::<cUILayerString>() {
            layer.set_string(text);
        }
    }
}

impl PartRef<'_> {
    /// The text the part shows: a TXT part's laid-out text, a STR part's characters, a MSG
    /// part's messages one per line. `None` for other parts and for a MSG part whose messages
    /// are not plain text.
    pub fn text(&self) -> Option<String> {
        let part = self.part();
        match self.layer_type() {
            LayerType::Txt => part.layer_as::<cUILayerText>()?.get_text(),
            LayerType::Str => Some(part.layer_as::<cUILayerString>()?.get_string()),
            LayerType::Msg => part.layer_as::<cUILayerMessage>()?.get_all_text(),
            _ => None,
        }
    }

    /// Whether the message file a MSG part reads holds the event hashing to `event_hash`.
    pub fn has_message(&self, event_hash: u32) -> bool {
        self.part()
            .layer_as::<cUILayerMessage>()
            .and_then(cUILayerMessage::mcd)
            .is_some_and(|mcd| mcd.message_by_event(event_hash).is_some())
    }

    /// The text of each of the eight message slots of a MSG part, `None` for an empty slot;
    /// empty for other parts.
    pub fn message_texts(&self) -> Vec<Option<String>> {
        let Some(layer) = self.part().layer_as::<cUILayerMessage>() else {
            return Vec::new();
        };
        (0..layer.messageIds.len())
            .map(|slot| layer.get_text(slot))
            .collect()
    }

    /// The event naming the message slot `slot` of a MSG part shows, as the message file its
    /// controller holds has it; `None` for other parts, an empty slot or a message no event
    /// names.
    pub fn shown_event(&self, slot: usize) -> Option<McdEvent> {
        let layer = self.part().layer_as::<cUILayerMessage>()?;
        let message = u32::try_from(*layer.messageIds.get(slot)?).ok()?;
        layer
            .mcd()?
            .events()
            .iter()
            .find(|event| event.msg_id == message)
            .cloned()
    }

    /// The message file the controller of a MSG part holds, texts the host added included;
    /// `None` for other parts.
    pub fn messages(&self) -> Option<McdFile> {
        self.part().layer_as::<cUILayerMessage>()?.mcd()
    }

    /// The paragraph the message in slot `slot` of a MSG part shows, as the message file its
    /// controller holds has it; `None` for other parts and an empty slot.
    pub fn message_paragraph(&self, slot: usize) -> Option<McdParagraph> {
        let layer = self.part().layer_as::<cUILayerMessage>()?;
        let message = usize::try_from(*layer.messageIds.get(slot)?).ok()?;
        let paragraph = usize::try_from(layer.paragraphIndex).ok()?;
        let mcd = layer.mcd()?;
        mcd.messages()
            .get(message)?
            .paragraphs
            .get(paragraph)
            .cloned()
    }

    /// The layout a MSG part made of its messages; `None` for other parts.
    pub fn message_layout(&self) -> Option<MessageLayout> {
        Some(self.part().layer_as::<cUILayerMessage>()?.layout())
    }

    /// Visible width and height of the laid-out text of a TXT part.
    pub fn text_bounds(&self) -> Option<(u32, u32)> {
        self.part().layer_as::<cUILayerText>()?.get_text_bounds()
    }

    /// Total width and height of the laid-out text of a TXT part.
    pub fn total_bounds(&self) -> Option<(u32, u32)> {
        self.part().layer_as::<cUILayerText>()?.get_total_bounds()
    }
}

impl cUIParts {
    /// Set text on a TXT layer.
    ///
    /// # Arguments
    /// * `text` - The text to render (will be converted to UTF-16)
    pub fn set_text(&mut self, text: &str) {
        if self.get_layer_type() != LayerType::Txt {
            return;
        }

        let mut scale_param: TextScaleParam = unsafe { zeroed_unchecked() };
        scale_param.scaleX = 0.0;
        scale_param.scaleY = 0.0;
        self.set_text_scaled(text, &mut scale_param);
    }

    /// Set text on a TXT layer with scale parameters
    ///
    /// # Arguments
    /// * `text` - The text to render (will be converted to UTF-16)
    /// * `scale_param` - Scale parameters
    ///
    /// The font system counts the characters and the terminator in 16 bits, so text past
    /// [`TXT_MAX_UNITS`] UTF-16 units is cut off there.
    #[allow(deprecated)]
    pub fn set_text_scaled(&mut self, text: &str, scale_param: &mut TextScaleParam) {
        if self.get_layer_type() != LayerType::Txt {
            return;
        }

        let units: String = char::decode_utf16(text.encode_utf16().take(TXT_MAX_UNITS))
            .map_while(Result::ok)
            .collect();
        let mut wstr = crate::OwnedWstr::from(units);

        unsafe {
            cUIParts_RenderTXTMsgDynamic(self, wstr.as_mut_ptr(), 0, scale_param);
        }
    }

    /// Load a localized string by its hash on a MSG layer
    ///
    /// # Arguments
    /// * `hash` - The string hash to load
    /// * `slot` - The slot index - mostly 0
    pub fn load_string_by_hash(&mut self, hash: u32, slot: u32) {
        if self.get_layer_type() != LayerType::Msg {
            return;
        }

        unsafe {
            cUIParts_LoadStringByHash(self, hash, slot);
        }
    }

    /// Load a localized string by hash into the default slot
    pub fn load_localized_string(&mut self, hash: u32) {
        self.load_string_by_hash(hash, 0);
    }

    /// Whether the part is a TXT, MSG or STR layer.
    pub fn is_text_layer(&self) -> bool {
        matches!(
            self.get_layer_type(),
            LayerType::Txt | LayerType::Msg | LayerType::Str
        )
    }

    /// Render dynamic numeric text on a STR layer
    ///
    /// Uses CORE_MESSAGES_CTRL MCD font which only supports: `+-0123456789x.:#/,%[]{}`
    ///
    /// # Arguments
    /// * `text` - A validated NumericString containing only allowed characters
    pub fn render_numeric_string(&mut self, text: &NumericString) {
        if self.get_layer_type() != LayerType::Str {
            return;
        }

        // SAFETY: `text` is NUL-terminated and only read by `cUIParts_RenderSTRMsgDynamic`.
        unsafe {
            cUIParts_RenderSTRMsgDynamic(self, text.as_ptr().cast::<c_str>().cast_mut());
        }
    }
}
