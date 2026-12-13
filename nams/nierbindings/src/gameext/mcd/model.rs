/// A letter code at or above this is a control code; the ones below index the symbol table.
pub const CONTROL: u16 = 0x8000;
/// Ends a line's letters.
pub const TERMINATOR: u16 = 0x8000;
/// A space; its kerning slot carries the font id.
pub const SPACE: u16 = 0x8001;
/// Letter codes the host's own glyphs take. No message file uses them: bit 0x4000 sends a letter
/// to the common message file, which has far fewer glyphs, and bit 0x8000 marks control codes.
pub const HOST_GLYPHS: core::ops::Range<u16> = 0x6000..0x8000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McdLetter {
    /// A symbol index, or a control code at or above [`CONTROL`].
    pub code: u16,
    /// The gap to the letter before; the font id for a space.
    pub kerning: i16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct McdLine {
    pub letters: Vec<McdLetter>,
    pub h_spacing: f32,
    pub v_spacing: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct McdParagraph {
    pub lines: Vec<McdLine>,
    pub v_pos: u32,
    pub h_pos: u32,
    pub font_id: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct McdMessage {
    pub paragraphs: Vec<McdParagraph>,
    pub seq_number: u32,
    pub event_id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McdEvent {
    pub id: u32,
    pub msg_id: u32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McdSymbol {
    pub font_id: u16,
    pub char_code: u16,
    pub glyph_id: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct McdGlyph {
    pub texture_id: u32,
    pub u1: f32,
    pub v1: f32,
    pub u2: f32,
    pub v2: f32,
    pub width: f32,
    pub height: f32,
    pub above: f32,
    pub h_spacing: f32,
    pub horizontal: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct McdFont {
    pub id: u32,
    pub width: f32,
    pub height: f32,
    pub h_spacing: f32,
    pub v_spacing: f32,
}
