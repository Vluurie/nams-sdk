use crate::CCharArrayExt;
use crate::bindings::BOOL;
use crate::bindings::UI::Layer::{MSGLayerData, MSGRenderParams, cUILayerMessage};
use crate::bindings::UI::cMsgCtrl;
use crate::bindings::funcgen::Funcs::cUILayerMessage_LoadStringByHash;
use crate::gameext::mcd::McdFile;
use core::mem::zeroed;

fn encode_render_align(params: &MSGRenderParams) -> u16 {
    let align_bits = match params.alignMode {
        2 => 0,
        1 => 1,
        0 => 2,
        _ => 3,
    };

    let field1 = (params.unknown_0x4 as u16) & 0x1f;
    let field2 = (params.unknown_0x8 as u16) & 0x3f;
    (align_bits << 11) | (field1 << 6) | field2
}

fn decode_render_align(packed: u16) -> (i32, f32, f32) {
    let raw_align = packed >> 11;
    let align_mode = match raw_align {
        0 => 2,
        1 => 1,
        2 => 0,
        _ => 3,
    };

    let field1 = ((packed as i16) >> 6 & 0x1f) as f32;

    let field2 = ((packed as i16) & 0x3f) as f32;
    (align_mode, field1, field2)
}

impl From<&cUILayerMessage> for MSGLayerData {
    fn from(msg: &cUILayerMessage) -> Self {
        let mut data: MSGLayerData = unsafe { zeroed() };

        data.flags = (u32::from(msg.useEventId.get()) << 31) | ((msg.alphaFlag as u32 & 1) << 30);

        for i in 0..16.min(msg.mcdName.len()) {
            data.mcdName[i] = msg.mcdName[i];
        }

        if msg.useEventId.get() {
            data.eventIds = msg.eventIds;
        } else {
            data.eventIds = msg.seqNumbers;
        }

        data.slotSpacing = msg.slotSpacing;

        data.paragraphIndex = msg.paragraphIndex;

        let anchor_x = msg.anchorX.clamp(0, 15) as u8;
        let anchor_y = (msg.anchorY as u8) & 0xf;
        data.anchorPacked = (anchor_x << 4) | anchor_y;

        data.shadowOffsetX = msg.shadowOffsetX as u8;
        data.shadowOffsetY = msg.shadowOffsetY as u8;
        data.letterSpacing = msg.letterSpacing;
        data.lineSpacing = msg.lineSpacing;

        data.renderAlign0 = encode_render_align(&msg.renderParams[0]);
        data.renderAlign1 = encode_render_align(&msg.renderParams[1]);

        data.color0_r = msg.renderParams[0].color_r as u32;
        data.color0_g = msg.renderParams[0].color_g as u32;
        data.color0_b = msg.renderParams[0].color_b as u32;
        data.color0_a = msg.renderParams[0].color_a as u32;
        data.color1_r = msg.renderParams[1].color_r as u32;
        data.color1_g = msg.renderParams[1].color_g as u32;
        data.color1_b = msg.renderParams[1].color_b as u32;
        data.color1_a = msg.renderParams[1].color_a as u32;

        data
    }
}

/// What a message layer laid out from the messages in its slots: the sizes it measured and the
/// glyphs it batched per texture, which is what it draws from.
#[derive(Clone, Debug, PartialEq)]
pub struct MessageLayout {
    pub total_size: (f32, f32),
    pub line_widths: [f32; 8],
    pub line_heights: [f32; 8],
    pub max_line_height: f32,
    pub letter_counts: [i32; 8],
    pub line_count: i32,
    pub multiple_lines: bool,
    pub calculated_line_widths: [f32; 64],
    /// `(icons, glyphs, texture address)` of every texture batch, in draw order.
    pub batches: Vec<(bool, i32, usize)>,
}

impl cUILayerMessage {
    /// What the layer measured and batched at its last layout, which every render and bounds query redoes; `line_widths` and `line_heights` hold each slot's width and height in turn, and `multiple_lines` is whether a slot after the first holds a message.
    pub fn layout(&self) -> MessageLayout {
        MessageLayout {
            total_size: (self.totalWidth, self.totalHeight),
            line_widths: self.lineWidths,
            line_heights: self.lineHeights,
            max_line_height: self.maxLineHeight,
            letter_counts: self.letterCounts,
            line_count: self.lineCont,
            multiple_lines: self.hasMultipleLines.get(),
            calculated_line_widths: self.lineWidthsCalc,
            batches: self
                .glyphTextures
                .iter()
                .map(|batch| (batch.isIcon.get(), batch.glyphCount, batch.texture as usize))
                .collect(),
        }
    }

    pub fn apply_file_data(&mut self, data: &MSGLayerData) {
        self.anchorX = i32::from(data.anchorPacked >> 4);

        self.anchorY = (data.anchorPacked as i8 as i32) & 0xf;

        self.letterSpacing = data.letterSpacing;
        self.lineSpacing = data.lineSpacing;

        self.alphaFlag = ((data.flags >> 30) & 1) as i32;

        self.shadowOffsetX = (data.shadowOffsetX as i8) as f32;
        self.shadowOffsetY = (data.shadowOffsetY as i8) as f32;

        self.useEventId = BOOL::from((data.flags >> 31) != 0);
        self.paragraphIndex = data.paragraphIndex;

        let (align0, f1_0, f2_0) = decode_render_align(data.renderAlign0);
        self.renderParams[0].alignMode = align0;
        self.renderParams[0].unknown_0x4 = f1_0;
        self.renderParams[0].unknown_0x8 = f2_0;
        self.renderParams[0].color_r = data.color0_r as f32;
        self.renderParams[0].color_g = data.color0_g as f32;
        self.renderParams[0].color_b = data.color0_b as f32;
        self.renderParams[0].color_a = data.color0_a as f32;

        let (align1, f1_1, f2_1) = decode_render_align(data.renderAlign1);
        self.renderParams[1].alignMode = align1;
        self.renderParams[1].unknown_0x4 = f1_1;
        self.renderParams[1].unknown_0x8 = f2_1;
        self.renderParams[1].color_r = data.color1_r as f32;
        self.renderParams[1].color_g = data.color1_g as f32;
        self.renderParams[1].color_b = data.color1_b as f32;
        self.renderParams[1].color_a = data.color1_a as f32;

        if self.useEventId.get() {
            self.eventIds = data.eventIds;
        } else {
            self.seqNumbers = data.eventIds;
        }

        self.slotSpacing = data.slotSpacing;
    }

    pub fn to_file_data(&self) -> MSGLayerData {
        MSGLayerData::from(self)
    }

    /// Where the text sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there; along x each line is placed on its own unless a slot after the first holds a message.
    pub fn get_anchor(&self) -> (i32, i32) {
        (self.anchorX, self.anchorY)
    }

    /// The extra space after every letter but the last of a line.
    pub fn get_letter_spacing(&self) -> f32 {
        self.letterSpacing
    }

    /// The extra space between two lines of a slot.
    pub fn get_line_spacing(&self) -> f32 {
        self.lineSpacing
    }

    /// Where the shadow pass (pass 0) draws, relative to the main pass (pass 1).
    pub fn get_shadow_offset(&self) -> (f32, f32) {
        (self.shadowOffsetX, self.shadowOffsetY)
    }

    /// The width and height of the text at its last layout, which every render and bounds query redoes, before the part's scale: the slots' widths side by side with their spacing, and the height of the first slot's lines.
    pub fn get_total_size(&self) -> (f32, f32) {
        (self.totalWidth, self.totalHeight)
    }

    pub fn get_max_line_height(&self) -> f32 {
        self.maxLineHeight
    }

    /// The number of lines all slots laid out at the last layout.
    pub fn get_line_count(&self) -> i32 {
        self.lineCont
    }

    /// How many letters the layer draws, all of them when the top bit is set; while [`Self::get_alpha_flag`] is 0 each UI tick sets it from the part's letter-by-letter reveal, or to `u32::MAX` without one.
    pub fn get_visible_letter_count(&self) -> u32 {
        self.visibleLetterCount
    }

    /// Whether the slots name their messages by event hash ([`Self::get_event_ids`]) instead of by sequence number ([`Self::get_seq_numbers`]).
    pub fn uses_event_ids(&self) -> bool {
        self.useEventId.get()
    }

    /// The event hash each of the eight slots names in the UI file, turned into the slots' messages when the layer gets its message controller while [`Self::uses_event_ids`] is on; loading a message into a slot leaves them as they are.
    pub fn get_event_ids(&self) -> &[u32; 8] {
        &self.eventIds
    }

    /// The message sequence number each of the eight slots names in the UI file, turned into the slots' messages when the layer gets its message controller while [`Self::uses_event_ids`] is off.
    pub fn get_seq_numbers(&self) -> &[u32; 8] {
        &self.seqNumbers
    }

    /// Per slot, the space [`Self::get_total_size`]'s width adds before that slot's text; the first entry is unused and loads as 0.
    pub fn get_slot_spacing(&self) -> &[f32; 8] {
        &self.slotSpacing
    }

    /// Which paragraph of each slot's message the layer shows.
    pub fn get_paragraph_index(&self) -> i32 {
        self.paragraphIndex
    }

    /// Non-zero: each UI tick sets the letter and line spacing from the playing animation's keys where it has some; 0: each UI tick sets [`Self::get_visible_letter_count`] from the part's letter-by-letter reveal.
    pub fn get_alpha_flag(&self) -> i32 {
        self.alphaFlag
    }

    /// Whether a slot after the first held a message at the last layout, which also keeps lines from being placed one by one; one slot of several lines gives `false`.
    pub fn has_multiple_lines(&self) -> bool {
        self.hasMultipleLines.get()
    }

    /// The width and height of slots 0 to 3 at the last layout, interleaved `[w0, h0, w1, h1, w2, h2, w3, h3]`: the widest line, and the lines' heights with the line spacing between them.
    pub fn get_line_widths(&self) -> &[f32; 8] {
        &self.lineWidths
    }

    /// The width and height of slots 4 to 7 at the last layout, interleaved `[w4, h4, w5, h5, w6, h6, w7, h7]`: the widest line, and the lines' heights with the line spacing between them.
    pub fn get_line_heights(&self) -> &[f32; 8] {
        &self.lineHeights
    }

    /// How many letters each of the eight slots laid out at the last layout.
    pub fn get_letter_counts(&self) -> &[i32; 8] {
        &self.letterCounts
    }

    /// The RGBA color, 0 to 1 per channel, of pass `slot`: 0 the shadow pass drawn at the shadow offset, 1 the main pass; `None` for any other value.
    pub fn get_color(&self, slot: usize) -> Option<(f32, f32, f32, f32)> {
        let params = self.renderParams.get(slot)?;
        Some((
            params.color_r,
            params.color_g,
            params.color_b,
            params.color_a,
        ))
    }

    /// The draw settings of pass `slot` (0 the shadow pass, 1 the main pass), `None` for any other value: `alignMode` is the pass's pivot blend mode, and `unknown_0x4` and `unknown_0x8` are read as integers, its blend state and texture flags.
    pub fn get_render_params(&self, slot: usize) -> Option<&MSGRenderParams> {
        self.renderParams.get(slot)
    }

    /// Sets where the text sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render.
    pub fn set_anchor(&mut self, x: i32, y: i32) {
        self.anchorX = x;
        self.anchorY = y;
    }

    /// Sets the extra space after every letter but the last of a line from the next layout; while [`Self::get_alpha_flag`] is non-zero the playing animation's keys overwrite it each UI tick.
    pub fn set_letter_spacing(&mut self, spacing: f32) {
        self.letterSpacing = spacing;
    }

    /// Sets the extra space between two lines of a slot from the next layout; while [`Self::get_alpha_flag`] is non-zero the playing animation's keys overwrite it each UI tick.
    pub fn set_line_spacing(&mut self, spacing: f32) {
        self.lineSpacing = spacing;
    }

    /// Sets where the shadow pass (pass 0) draws relative to the main pass from the next render.
    pub fn set_shadow_offset(&mut self, x: f32, y: f32) {
        self.shadowOffsetX = x;
        self.shadowOffsetY = y;
    }

    /// Makes each UI tick set the letter and line spacing from the playing animation's keys (non-zero), or set the visible letter count from the part's letter-by-letter reveal (0).
    pub fn set_alpha_flag(&mut self, flag: i32) {
        self.alphaFlag = flag;
    }

    /// Picks which paragraph of each slot's message the layer shows from the next layout; a slot whose message has no such paragraph shows nothing.
    pub fn set_paragraph_index(&mut self, index: i32) {
        self.paragraphIndex = index;
    }

    /// Sets how many letters the layer draws (all with the top bit set); while [`Self::get_alpha_flag`] is 0 the next UI tick replaces it.
    pub fn set_visible_letter_count(&mut self, count: u32) {
        self.visibleLetterCount = count;
    }

    /// Sets the RGBA color, 0 to 1 per channel, of pass `slot` (0 the shadow pass, 1 the main pass) from the next render; any other `slot` does nothing.
    pub fn set_color(&mut self, slot: usize, r: f32, g: f32, b: f32, a: f32) {
        if let Some(params) = self.renderParams.get_mut(slot) {
            params.color_r = r;
            params.color_g = g;
            params.color_b = b;
            params.color_a = a;
        }
    }

    /// Sets the pivot blend mode of pass `slot` (0 the shadow pass, 1 the main pass) from the next render, the pass drawing only for 0, 1 and 2; any other `slot` does nothing.
    pub fn set_align_mode(&mut self, slot: usize, mode: i32) {
        if let Some(params) = self.renderParams.get_mut(slot) {
            params.alignMode = mode;
        }
    }

    /// The name of the message file whose controller the layer got when the UI was created; `None` when it is not UTF-8.
    pub fn get_mcd_name(&self) -> Option<&str> {
        self.mcdName.to_str().ok()
    }

    /// The message controller the layer takes its messages and glyphs from, `None` without one.
    pub fn get_msg_ctrl(&self) -> Option<&cMsgCtrl> {
        unsafe { self.msg_ctrl.as_ref() }
    }

    /// The message controller the layer takes its messages and glyphs from, for changes; `None` without one.
    pub fn get_msg_ctrl_mut(&mut self) -> Option<&mut cMsgCtrl> {
        unsafe { self.msg_ctrl.as_mut() }
    }

    /// Shows in slot `slot` (0 to 7) the message of the event hashing to `event_hash` from the next layout; `false` changing nothing without a message controller or for a slot past 7, and `false` with the slot emptied when no message has that event.
    pub fn load_string_by_hash(&mut self, slot: u32, event_hash: u32) -> bool {
        unsafe { cUILayerMessage_LoadStringByHash(self, slot, event_hash) }.get()
    }

    /// Shows in slot 0 the message of the event hashing to `event_hash`; [`Self::load_string_by_hash`] gives the cases.
    pub fn load_string(&mut self, event_hash: u32) -> bool {
        self.load_string_by_hash(0, event_hash)
    }

    /// How many letters all slots laid out at the last layout.
    pub fn get_total_letter_count(&self) -> i32 {
        self.letterCounts.iter().sum()
    }

    /// The visible letter count over the letters laid out at the last layout, 1 without letters; far above 1 while the count holds the all-letters value.
    pub fn get_typewriter_progress(&self) -> f32 {
        let total = self.get_total_letter_count();
        if total > 0 {
            self.visibleLetterCount as f32 / total as f32
        } else {
            1.0
        }
    }

    /// Sets the visible letter count to `progress` (clamped to 0..1) of the letters laid out at the last layout; while [`Self::get_alpha_flag`] is 0 the next UI tick replaces it.
    pub fn set_typewriter_progress(&mut self, progress: f32) {
        let total = self.get_total_letter_count();
        let clamped = progress.clamp(0.0, 1.0);
        self.visibleLetterCount = (total as f32 * clamped) as u32;
    }

    /// Sets the visible letter count to the letters laid out at the last layout; while [`Self::get_alpha_flag`] is 0 the next UI tick replaces it.
    pub fn show_all_text(&mut self) {
        self.visibleLetterCount = self.get_total_letter_count() as u32;
    }

    /// Sets the visible letter count to 0 so no letter draws; while [`Self::get_alpha_flag`] is 0 the next UI tick replaces it.
    pub fn hide_all_text(&mut self) {
        self.visibleLetterCount = 0;
    }

    /// Whether the visible letter count reaches the letters laid out at the last layout, the all-letters value included.
    pub fn is_text_complete(&self) -> bool {
        self.visibleLetterCount >= self.get_total_letter_count() as u32
    }

    /// The message file the layer's controller holds, as the layout reads it.
    pub fn mcd(&self) -> Option<McdFile> {
        let header = unsafe { self.msg_ctrl.as_ref()?.mcd_file_header.as_ref() }?;
        McdFile::from_header(header).ok()
    }

    /// The lines of the paragraph the layer shows for `slot`, from the message loaded into it;
    /// `None` while the slot holds no message or the paragraph is not plain text of its font.
    pub fn get_text(&self, slot: usize) -> Option<String> {
        let message = usize::try_from(*self.messageIds.get(slot)?).ok()?;
        let paragraph = usize::try_from(self.paragraphIndex).ok()?;
        let mcd = self.mcd()?;
        let paragraph = mcd.messages().get(message)?.paragraphs.get(paragraph)?;
        Some(mcd.paragraph_text(paragraph)?.join("\n"))
    }

    /// The text the layer shows for slot 0; `None` in the cases [`Self::get_text`] lists.
    pub fn get_text_slot0(&self) -> Option<String> {
        self.get_text(0)
    }

    /// The texts of every slot that holds a message, in slot order, one per line.
    pub fn get_all_text(&self) -> Option<String> {
        let texts: Vec<String> = (0..self.messageIds.len())
            .filter_map(|slot| self.get_text(slot))
            .collect();
        (!texts.is_empty()).then(|| texts.join("\n"))
    }

    /// Whether the layer has a message controller and laid out at least one letter at its last layout.
    pub fn has_text(&self) -> bool {
        !self.msg_ctrl.is_null() && self.letterCounts.iter().any(|&c| c > 0)
    }
}
