use crate::bindings::Font::FontAlignFlags;
use crate::bindings::UI::Layer::{TXTLayerData, cUILayerText};
use crate::c_char;
use core::mem::zeroed;

const FLAG_ENABLED: u32 = 0x80000000;
const FLAG_UNKNOWN_0x47: u32 = 0x200000;
const FLAG_UNKNOWN_0x56: u32 = 0x100000;

fn f32_to_i16_pair(val: f32) -> (i16, i16) {
    let bits = val.to_bits();
    (bits as i16, (bits >> 16) as i16)
}

fn i16_pair_to_f32(lo: i16, hi: i16) -> f32 {
    let bits = (lo as u16 as u32) | ((hi as u16 as u32) << 16);
    f32::from_bits(bits)
}

fn flags_to_u32(flags: FontAlignFlags) -> u32 {
    u32::from(flags)
}

fn u64_pair_to_guid_bytes(lower: u64, upper: u64) -> [c_char; 36] {
    let mut bytes = [0u8; 16];
    bytes[0..4].copy_from_slice(&(lower as u32).to_be_bytes());
    bytes[4..6].copy_from_slice(&((lower >> 32) as u16).to_be_bytes());
    bytes[6..8].copy_from_slice(&((lower >> 48) as u16).to_be_bytes());
    bytes[8..16].copy_from_slice(&upper.to_le_bytes());

    let hex_chars = b"0123456789abcdef";
    let mut result = [0i8; 36];

    let mut out_idx = 0;
    for (i, &byte) in bytes.iter().enumerate() {
        result[out_idx] = hex_chars[(byte >> 4) as usize] as c_char;
        result[out_idx + 1] = hex_chars[(byte & 0xf) as usize] as c_char;
        out_idx += 2;
        if i == 3 || i == 5 || i == 7 || i == 9 {
            result[out_idx] = b'-' as c_char;
            out_idx += 1;
        }
    }

    result
}

fn guid_bytes_to_u64_pair(guid: &[c_char; 36]) -> (u64, u64) {
    let mut bytes = [0u8; 16];
    let mut byte_idx = 0;
    let mut char_idx = 0;

    while byte_idx < 16 && char_idx + 1 < 36 {
        let c = guid[char_idx] as u8;
        if c == b'-' {
            char_idx += 1;
            continue;
        }

        let hi = hex_char_to_nibble(c);
        let lo = hex_char_to_nibble(guid[char_idx + 1] as u8);
        bytes[byte_idx] = (hi << 4) | lo;
        byte_idx += 1;
        char_idx += 2;
    }

    let d1 = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let d2 = u16::from_be_bytes([bytes[4], bytes[5]]);
    let d3 = u16::from_be_bytes([bytes[6], bytes[7]]);
    let lower = u64::from(d1) | (u64::from(d2) << 32) | (u64::from(d3) << 48);
    let upper = u64::from_le_bytes([
        bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
    ]);
    (lower, upper)
}

fn hex_char_to_nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    }
}

impl From<&cUILayerText> for TXTLayerData {
    fn from(txt: &cUILayerText) -> Self {
        let flags = flags_to_u32(txt.renderConfig.flags);

        let (pos_x_lo, pos_x_hi) = f32_to_i16_pair(txt.renderConfig.posX);
        let (pos_y_lo, pos_y_hi) = f32_to_i16_pair(txt.renderConfig.posY);

        let mut data: TXTLayerData = unsafe { zeroed() };
        data.guid = u64_pair_to_guid_bytes(txt.font_guid_lower, txt.font_guid_upper);
        data.pos_x_lo = pos_x_lo;
        data.pos_x_hi = pos_x_hi;
        data.pos_y_lo = pos_y_lo;
        data.pos_y_hi = pos_y_hi;
        data.scaleX = txt.renderConfig.scaleX;
        data.scaleY = txt.renderConfig.scaleY;
        data.alignH = u8::from((flags & u32::from(FontAlignFlags::CENTER_X)) != 0);
        data.alignV = u8::from((flags & u32::from(FontAlignFlags::CENTER_Y)) != 0);
        data.offset_align_x = u8::from((flags & u32::from(FontAlignFlags::OFFSET_CENTER_X)) != 0);
        data.offset_align_y = u8::from((flags & u32::from(FontAlignFlags::OFFSET_CENTER_Y)) != 0);
        data.isEnabled = (flags & FLAG_ENABLED) != 0;
        data.unknown_0x45 = txt.renderState.unknown_0x50 != 0;
        data.center_lines = (flags & u32::from(FontAlignFlags::CENTER_LINES)) != 0;
        data.unknown_0x47 = (flags & FLAG_UNKNOWN_0x47) != 0;
        data.renderFlags_pass1 = txt.renderState.renderFlags_pass1;
        data.wrapMode = txt.renderState.wrapMode1 as u8;
        data.unknown_0x4d = txt.renderState.unknown_0x74 != 0;
        data.renderFlags_pass0 = txt.renderState.renderFlags_pass0;
        data.wrapMode2 = txt.renderState.wrapMode2 as u8;
        data.unknown_0x55 = txt.renderState.unknown_0x80;
        data.unknown_0x56 = (flags & FLAG_UNKNOWN_0x56) != 0;
        data.justify = (flags & u32::from(FontAlignFlags::JUSTIFY)) != 0;
        data.auto_shrink = (flags & u32::from(FontAlignFlags::AUTO_SHRINK)) != 0;

        data
    }
}

impl cUILayerText {
    pub fn apply_file_data(&mut self, data: &TXTLayerData) {
        let (lower, upper) = guid_bytes_to_u64_pair(&data.guid);
        self.font_guid_lower = lower;
        self.font_guid_upper = upper;

        self.renderConfig.posX = i16_pair_to_f32(data.pos_x_lo, data.pos_x_hi);
        self.renderConfig.posY = i16_pair_to_f32(data.pos_y_lo, data.pos_y_hi);
        self.renderConfig.scaleX = data.scaleX;
        self.renderConfig.scaleY = data.scaleY;

        let mut flags = 0u32;
        if data.alignH != 0 {
            flags |= u32::from(FontAlignFlags::CENTER_X);
        }
        if data.alignV != 0 {
            flags |= u32::from(FontAlignFlags::CENTER_Y);
        }
        if data.offset_align_x != 0 {
            flags |= u32::from(FontAlignFlags::OFFSET_CENTER_X);
        }
        if data.offset_align_y != 0 {
            flags |= u32::from(FontAlignFlags::OFFSET_CENTER_Y);
        }
        if data.isEnabled {
            flags |= FLAG_ENABLED;
        }
        if data.center_lines {
            flags |= u32::from(FontAlignFlags::CENTER_LINES);
        }
        if data.unknown_0x47 {
            flags |= FLAG_UNKNOWN_0x47;
        }
        if data.unknown_0x56 {
            flags |= FLAG_UNKNOWN_0x56;
        }
        if data.justify {
            flags |= u32::from(FontAlignFlags::JUSTIFY);
        }
        if data.auto_shrink {
            flags |= u32::from(FontAlignFlags::AUTO_SHRINK);
        }
        self.renderConfig.flags = unsafe { FontAlignFlags::new_unchecked(flags) };

        self.renderState.unknown_0x50 = data.unknown_0x45 as u8;
        self.renderState.renderFlags_pass1 = data.renderFlags_pass1;
        self.renderState.unknown_0x74 = data.unknown_0x4d as u8;
        self.renderState.wrapMode1 = data.wrapMode as i32;
        self.renderState.renderFlags_pass0 = data.renderFlags_pass0;
        self.renderState.unknown_0x80 = data.unknown_0x55;
        self.renderState.wrapMode2 = data.wrapMode2 as i32;
    }

    pub fn to_file_data(&self) -> TXTLayerData {
        TXTLayerData::from(self)
    }

    /// The characters of the layer's text layout up to the first NUL, each UTF-16 unit taken alone (surrogate halves dropped); `None` without a layout, empty when it has no character data.
    pub fn get_text(&self) -> Option<String> {
        use crate::bindings::Font::FontCharData;

        let impl_ = unsafe { self.font_layout_work._impl.as_ref() }?;
        let count = impl_.charCount as usize;

        if count == 0 {
            return Some(String::new());
        }

        let char_data_ptr_addr: *const usize = &impl_.charDataArray as *const _ as *const usize;
        let char_data_ptr: *const FontCharData =
            unsafe { *char_data_ptr_addr } as *const FontCharData;

        if char_data_ptr.is_null() || (char_data_ptr as usize) < 0x10000 {
            return Some(String::new());
        }

        let chars = unsafe { std::slice::from_raw_parts(char_data_ptr, count) };

        let text: String = chars
            .iter()
            .take_while(|c| c.character.0 != 0)
            .filter_map(|c| char::from_u32(c.character.0 as u32))
            .collect();

        Some(text)
    }

    /// The number of characters in the layer's text layout, 0 without a layout.
    pub fn get_char_count(&self) -> usize {
        unsafe {
            self.font_layout_work
                ._impl
                .as_ref()
                .map(|i| i.charCount as usize)
                .unwrap_or(0)
        }
    }

    /// The number of lines in the layer's text layout, 0 without a layout.
    pub fn get_line_count(&self) -> u16 {
        unsafe {
            self.font_layout_work
                ._impl
                .as_ref()
                .map(|i| i.lineCount)
                .unwrap_or(0)
        }
    }

    /// The width and height the layer's bounds take from its text layout, before the part's scale; `None` without a layout.
    pub fn get_text_bounds(&self) -> Option<(u32, u32)> {
        let impl_ = unsafe { self.font_layout_work._impl.as_ref() }?;
        Some((impl_.visibleWidth, impl_.visibleHeight))
    }

    /// The width and height covering every character of the layer's text layout; `None` without a layout.
    pub fn get_total_bounds(&self) -> Option<(u32, u32)> {
        let impl_ = unsafe { self.font_layout_work._impl.as_ref() }?;
        Some((impl_.totalBoundsWidth, impl_.totalBoundsHeight))
    }

    /// Whether the layer holds a finished text layout.
    pub fn has_text(&self) -> bool {
        !self.font_layout_work._impl.is_null() && self.font_layout_work.isInitialized.get()
    }
}
