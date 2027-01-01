use crate::CStrPtr;
use crate::bindings::BOOL;
use crate::bindings::UI::Layer::{STRLayerData, STRRenderParams, cUILayerString};
use crate::bindings::funcgen::Funcs::cUILayerString_SetText;
use core::mem::zeroed;
use std::ffi::CString;

/// The characters the layer's buffer holds besides the terminator.
const MAX_CHARS: usize = 31;

/// The pivot blend mode as the file stores it from the one the layer holds.
fn pivot_blend_mode_to_file(mode: i32) -> u32 {
    match mode {
        2 => 0,
        1 => 1,
        0 => 2,
        _ => 3,
    }
}

/// The pivot blend mode the layer holds from the one the file stores.
pub(crate) fn pivot_blend_mode_from_file(mode: u32) -> i32 {
    match mode {
        0 => 2,
        1 => 1,
        2 => 0,
        _ => 3,
    }
}

impl From<&cUILayerString> for STRLayerData {
    fn from(s: &cUILayerString) -> Self {
        let mut data: STRLayerData = unsafe { zeroed() };

        data.unknown_0x00 = s.unknown_0x10;
        data.unknown_0x04 = s.unknown_0x14;
        data.anchorH = s.anchorH as u32;
        data.anchorV = s.anchorV as u32;
        data.letterSpacing = s.letterSpacing;
        data.unknown_0x14 = s.lineSpacing.to_bits();
        data.unknown_0x18 = s.unknown_0x38;
        data.fontId = s.fontId;
        data.alphaFlag = s.alphaFlag as u8;

        data.shadowPivotBlendMode = pivot_blend_mode_to_file(s.renderParams0.pivotBlendMode);
        data.mainPivotBlendMode = pivot_blend_mode_to_file(s.renderParams1.pivotBlendMode);
        data.shadowBlendStateIndex = s.renderParams0.blendStateIndex;
        data.mainBlendStateIndex = s.renderParams1.blendStateIndex;

        data.shadow_color_r = s.renderParams0.color_r;
        data.shadow_color_g = s.renderParams0.color_g;
        data.shadow_color_b = s.renderParams0.color_b;
        data.shadow_color_a = s.renderParams0.color_a;

        data.main_color_r = s.renderParams1.color_r;
        data.main_color_g = s.renderParams1.color_g;
        data.main_color_b = s.renderParams1.color_b;
        data.main_color_a = s.renderParams1.color_a;

        data.shadowTextureFlags = s.renderParams0.textureFlags as i16;
        data.mainTextureFlags = s.renderParams1.textureFlags as i16;

        data.shadowOffsetX = s.shadowOffsetX;
        data.shadowOffsetY = s.shadowOffsetY;

        data
    }
}

impl cUILayerString {
    /// Puts the values of an STR entry of a UI file into the layer, the stored pivot blend modes turned into the ones the layer holds; the text and its message controller stay.
    pub fn apply_file_data(&mut self, data: &STRLayerData) {
        self.unknown_0x10 = data.unknown_0x00;
        self.unknown_0x14 = data.unknown_0x04;
        self.anchorH = data.anchorH as i32;
        self.anchorV = data.anchorV as i32;
        self.letterSpacing = data.letterSpacing;
        self.lineSpacing = f32::from_bits(data.unknown_0x14);
        self.unknown_0x38 = data.unknown_0x18;
        self.fontId = data.fontId;
        self.alphaFlag = data.alphaFlag as i32;

        self.renderParams0.pivotBlendMode = pivot_blend_mode_from_file(data.shadowPivotBlendMode);
        self.renderParams0.blendStateIndex = data.shadowBlendStateIndex;
        self.renderParams0.textureFlags = i32::from(data.shadowTextureFlags);
        self.renderParams0.color_r = data.shadow_color_r;
        self.renderParams0.color_g = data.shadow_color_g;
        self.renderParams0.color_b = data.shadow_color_b;
        self.renderParams0.color_a = data.shadow_color_a;

        self.renderParams1.pivotBlendMode = pivot_blend_mode_from_file(data.mainPivotBlendMode);
        self.renderParams1.blendStateIndex = data.mainBlendStateIndex;
        self.renderParams1.textureFlags = i32::from(data.mainTextureFlags);
        self.renderParams1.color_r = data.main_color_r;
        self.renderParams1.color_g = data.main_color_g;
        self.renderParams1.color_b = data.main_color_b;
        self.renderParams1.color_a = data.main_color_a;

        self.shadowOffsetX = data.shadowOffsetX;
        self.shadowOffsetY = data.shadowOffsetY;
    }

    /// The layer's values as an STR entry of a UI file, the pivot blend modes turned back into the stored ones.
    pub fn to_file_data(&self) -> STRLayerData {
        STRLayerData::from(self)
    }

    /// Where the text sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there.
    pub fn get_anchor(&self) -> (i32, i32) {
        (self.anchorH, self.anchorV)
    }

    /// Sets where the text sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render.
    pub fn set_anchor(&mut self, h: i32, v: i32) {
        self.anchorH = h;
        self.anchorV = v;
    }

    /// The extra space after every letter but the last.
    pub fn get_letter_spacing(&self) -> f32 {
        self.letterSpacing
    }

    /// Sets the extra space after every letter but the last from the next render; while [`Self::get_alpha_flag`] is non-zero the playing animation's keys overwrite it each UI tick.
    pub fn set_letter_spacing(&mut self, spacing: f32) {
        self.letterSpacing = spacing;
    }

    /// The glyph set of the message font the digits come from.
    pub fn get_font_id(&self) -> u32 {
        self.fontId
    }

    /// Picks the glyph set of the message font the layer's characters come from, from the next render.
    pub fn set_font_id(&mut self, font_id: u32) {
        self.fontId = font_id;
    }

    /// Where the shadow pass draws, relative to the main pass.
    pub fn get_shadow_offset(&self) -> (f32, f32) {
        (self.shadowOffsetX, self.shadowOffsetY)
    }

    /// Sets where the shadow pass draws relative to the main pass from the next render.
    pub fn set_shadow_offset(&mut self, x: f32, y: f32) {
        self.shadowOffsetX = x;
        self.shadowOffsetY = y;
    }

    /// The width and height of the text at its last layout, which every render and bounds query redoes, before the part's scale.
    pub fn get_total_size(&self) -> (f32, f32) {
        (self.totalWidth, self.totalHeight)
    }

    /// Non-zero: each UI tick sets the letter spacing, and the unnamed value stored after it, from the playing animation's keys where it has some.
    pub fn get_alpha_flag(&self) -> i32 {
        self.alphaFlag
    }

    /// Makes each UI tick set the letter spacing, and the unnamed value stored after it, from the playing animation's keys (non-zero) or leave them (0).
    pub fn set_alpha_flag(&mut self, flag: i32) {
        self.alphaFlag = flag;
    }

    /// The pivot blend mode, blend state, texture flags and color of the shadow pass, which draws first, at the shadow offset.
    pub fn get_shadow_params(&self) -> &STRRenderParams {
        &self.renderParams0
    }

    /// The pivot blend mode, blend state, texture flags and color of the shadow pass for changes, read at every render.
    pub fn get_shadow_params_mut(&mut self) -> &mut STRRenderParams {
        &mut self.renderParams0
    }

    /// The pivot blend mode, blend state, texture flags and color of the main pass, which draws after the shadow pass at the part's position.
    pub fn get_main_params(&self) -> &STRRenderParams {
        &self.renderParams1
    }

    /// The pivot blend mode, blend state, texture flags and color of the main pass for changes, read at every render.
    pub fn get_main_params_mut(&mut self) -> &mut STRRenderParams {
        &mut self.renderParams1
    }

    /// The RGBA color of the shadow pass, 0 to 1 per channel.
    pub fn get_shadow_color(&self) -> (f32, f32, f32, f32) {
        (
            self.renderParams0.color_r,
            self.renderParams0.color_g,
            self.renderParams0.color_b,
            self.renderParams0.color_a,
        )
    }

    /// Sets the RGBA color of the shadow pass, 0 to 1 per channel, from the next render.
    pub fn set_shadow_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.renderParams0.color_r = r;
        self.renderParams0.color_g = g;
        self.renderParams0.color_b = b;
        self.renderParams0.color_a = a;
    }

    /// The RGBA color of the main pass, 0 to 1 per channel.
    pub fn get_main_color(&self) -> (f32, f32, f32, f32) {
        (
            self.renderParams1.color_r,
            self.renderParams1.color_g,
            self.renderParams1.color_b,
            self.renderParams1.color_a,
        )
    }

    /// Sets the RGBA color of the main pass, 0 to 1 per channel, from the next render.
    pub fn set_main_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.renderParams1.color_r = r;
        self.renderParams1.color_g = g;
        self.renderParams1.color_b = b;
        self.renderParams1.color_a = a;
    }

    /// The text the layer holds, each byte read as one character; with the number placeholder on, laying it out may have turned a `1` in it into `#`.
    pub fn get_string(&self) -> String {
        if self.str_len == 0 {
            return String::new();
        }

        let len = (self.str_len as usize).min(self.chars.len());
        self.chars[..len]
            .iter()
            .map(|c| *c as u8 as char)
            .take_while(|&c| c != '\0')
            .collect()
    }

    /// Puts `s` into the layer and counts its glyphs; characters past
    /// the buffer are dropped, and a text holding a NUL changes nothing.
    pub fn set_string(&mut self, s: &str) {
        let mut end = s.len().min(MAX_CHARS);
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        let Ok(text) = CString::new(&s[..end]) else {
            return;
        };
        // SAFETY: the text fits the layer's buffer with its terminator, which is all the setter
        // requires of it.
        unsafe { cUILayerString_SetText(self, text.as_cptr()) };
    }

    /// The number of characters of the text, counted when it was set.
    pub fn get_string_length(&self) -> usize {
        self.str_len as usize
    }

    /// The number of characters of the text other than spaces, counted when it was set.
    pub fn get_non_space_char_count(&self) -> u32 {
        self.non_space_char_count
    }

    /// Whether the layer holds any text.
    pub fn has_string(&self) -> bool {
        self.str_len > 0
    }

    /// Whether laying out the text turns its first `1` into `#` when the text holds no `#`, no digit comes before that `1` and it is not the last character.
    pub fn uses_number_placeholder(&self) -> bool {
        self.useNumberPlaceholder.get()
    }

    /// Turns on or off the `1` to `#` replacement [`Self::uses_number_placeholder`] describes, from the next layout.
    pub fn set_use_number_placeholder(&mut self, use_placeholder: bool) {
        self.useNumberPlaceholder = BOOL::from(use_placeholder);
    }

    /// The pivot blend mode of the shadow pass, as the layer holds it.
    pub fn get_shadow_pivot_blend_mode(&self) -> i32 {
        self.renderParams0.pivotBlendMode
    }

    /// Sets the pivot blend mode of the shadow pass from the next render; the pass draws only for 0, 1 and 2.
    pub fn set_shadow_pivot_blend_mode(&mut self, mode: i32) {
        self.renderParams0.pivotBlendMode = mode;
    }

    /// The pivot blend mode of the main pass, as the layer holds it; the pass draws only for 0, 1 and 2.
    pub fn get_main_pivot_blend_mode(&self) -> i32 {
        self.renderParams1.pivotBlendMode
    }

    /// Sets the pivot blend mode of the main pass from the next render; the pass draws only for 0, 1 and 2.
    pub fn set_main_pivot_blend_mode(&mut self, mode: i32) {
        self.renderParams1.pivotBlendMode = mode;
    }

    /// Whether the shadow pass's pivot blend mode is not 0; the pass draws for 0, 1 and 2 and is skipped for any other value, so this does not tell whether it draws.
    pub fn is_shadow_enabled(&self) -> bool {
        self.renderParams0.pivotBlendMode != 0
    }

    /// Whether the main pass's pivot blend mode is not 0; the pass draws for 0, 1 and 2 and is skipped for any other value, so this does not tell whether it draws.
    pub fn is_main_enabled(&self) -> bool {
        self.renderParams1.pivotBlendMode != 0
    }
}
