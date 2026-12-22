use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Bound;

use crate::bindings::sys::MCDFileHeader;
use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::scenestate::crc32_ci;
use crate::shared_state::registry;

use super::model::*;

const HEADER: usize = 40;
const MESSAGE: usize = 16;
const PARAGRAPH: usize = 20;
const LINE: usize = 24;
const SYMBOL: usize = 8;
const GLYPH: usize = 40;
const FONT: usize = 20;
const EVENT: usize = 40;
const EVENT_NAME: usize = 32;
/// Larger than any MCD the files ship; a header whose sections would reach past it is not one.
const MAX_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McdError {
    /// A table or the letters of a line reach past the end of the bytes.
    Truncated,
    /// The header's sections do not follow each other in order within [`MAX_BYTES`].
    BadSections,
}

/// Font and position of one paragraph, as the shipped messages lay them out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParagraphLayout {
    pub font_id: u32,
    pub v_pos: u32,
    pub h_pos: u32,
}

/// A letter as (font id, symbol code).
type FontLetter = (u16, u16);

/// An MCD file as a document: messages of paragraphs of lines of letters, the symbol, glyph and
/// font tables the letters index, and the events that name the messages. Messages can be replaced
/// or added and the file written back as the files ship.
#[derive(Debug, Clone)]
pub struct McdFile {
    messages: Vec<McdMessage>,
    symbols: Vec<McdSymbol>,
    glyphs: Vec<McdGlyph>,
    fonts: Vec<McdFont>,
    events: Vec<McdEvent>,
    modified_hashes: HashSet<u32>,
    /// Kerning the shipped messages use between two letters of a font, keyed by
    /// (font id, previous letter code, letter code).
    pair_kerning: HashMap<(u16, u16, u16), i16>,
    /// The first symbol of each (font id, character), as a scan of `symbols` finds it. Texts are
    /// encoded letter by letter through it: a file has thousands of symbols, and scanning them
    /// for every character made rebuilding the message files take 65 ms whenever a runtime text
    /// changed.
    symbol_of: HashMap<(u32, char), u16>,
    /// The first event of each event hash, as a scan of `events` finds it.
    event_of: HashMap<u32, usize>,
    /// The events of each name, so that the siblings of a name are a range of names.
    events_named: BTreeMap<String, Vec<usize>>,
}

/// The size of the file whose header is `header`, from its section chain: the sections follow
/// each other in order and the events end the file.
fn size_from_header(header: &Reader<'_>) -> Result<usize, McdError> {
    let field = |i: usize| {
        header
            .u32_at(i * 4)
            .map(|v| v as usize)
            .ok_or(McdError::Truncated)
    };
    let msg_off = field(0)?;
    let sym_off = field(2)?;
    let sym_end = sym_off
        .checked_add(field(3)?.checked_mul(SYMBOL).ok_or(McdError::BadSections)?)
        .ok_or(McdError::BadSections)?;
    let gly_off = field(4)?;
    let gly_end = gly_off
        .checked_add(field(5)?.checked_mul(GLYPH).ok_or(McdError::BadSections)?)
        .ok_or(McdError::BadSections)?;
    let fnt_off = field(6)?;
    let fnt_end = fnt_off
        .checked_add(field(7)?.checked_mul(FONT).ok_or(McdError::BadSections)?)
        .ok_or(McdError::BadSections)?;
    let evt_off = field(8)?;
    let evt_end = evt_off
        .checked_add(field(9)?.checked_mul(EVENT).ok_or(McdError::BadSections)?)
        .ok_or(McdError::BadSections)?;
    let ordered = msg_off >= HEADER
        && sym_off >= msg_off
        && sym_end <= gly_off
        && gly_end <= fnt_off
        && fnt_end <= evt_off
        && evt_end <= MAX_BYTES;
    if !ordered {
        return Err(McdError::BadSections);
    }
    Ok(evt_end)
}

impl McdFile {
    /// Parses an MCD file from `bytes`: its messages with their paragraphs, lines and letters, and its symbol, glyph, font and event tables; `Truncated` when the header, a table or the letters of a line reach past the end of `bytes`.
    pub fn open(bytes: &[u8]) -> Result<Self, McdError> {
        let reader = Reader::new(bytes);
        let field = |i: usize| reader.u32_at(i * 4).ok_or(McdError::Truncated);
        let (msg_off, msg_cnt) = (field(0)?, field(1)?);
        let (sym_off, sym_cnt) = (field(2)?, field(3)?);
        let (gly_off, gly_cnt) = (field(4)?, field(5)?);
        let (fnt_off, fnt_cnt) = (field(6)?, field(7)?);
        let (evt_off, evt_cnt) = (field(8)?, field(9)?);
        let mut file = Self {
            symbols: Self::parse_symbols(&reader, sym_off, sym_cnt)?,
            glyphs: Self::parse_glyphs(&reader, gly_off, gly_cnt)?,
            fonts: Self::parse_fonts(&reader, fnt_off, fnt_cnt)?,
            messages: Self::parse_messages(&reader, msg_off, msg_cnt)?,
            events: Self::parse_events(&reader, evt_off, evt_cnt)?,
            modified_hashes: HashSet::new(),
            pair_kerning: HashMap::new(),
            symbol_of: HashMap::new(),
            event_of: HashMap::new(),
            events_named: BTreeMap::new(),
        };
        file.index();
        file.pair_kerning = file.collect_kerning();
        Ok(file)
    }

    /// Fills the lookups of symbols and events from their tables.
    fn index(&mut self) {
        self.symbol_of.clear();
        for (i, symbol) in self.symbols.iter().enumerate() {
            if let Some(ch) = char::from_u32(u32::from(symbol.char_code)) {
                self.symbol_of
                    .entry((u32::from(symbol.font_id), ch))
                    .or_insert(i as u16);
            }
        }
        self.event_of.clear();
        self.events_named.clear();
        for (i, event) in self.events.iter().enumerate() {
            self.event_of.entry(event.id).or_insert(i);
            self.events_named
                .entry(event.name.clone())
                .or_default()
                .push(i);
        }
    }

    /// The events whose names start with `prefix`, in the order of the table.
    fn events_starting_with(&self, prefix: &str) -> Vec<usize> {
        let mut found: Vec<usize> = self
            .events_named
            .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
            .take_while(|(name, _)| name.starts_with(prefix))
            .flat_map(|(_, events)| events.iter().copied())
            .collect();
        found.sort_unstable();
        found
    }

    /// The first event hashing to `hash`.
    fn event(&self, hash: u32) -> Option<&McdEvent> {
        self.event_of.get(&hash).map(|&i| &self.events[i])
    }

    /// The file a message controller holds in memory, its size taken from its section chain.
    pub fn from_header(header: &MCDFileHeader) -> Result<Self, McdError> {
        let start = (header as *const MCDFileHeader).cast::<u8>();
        // SAFETY: a controller's header starts a whole MCD file the engine loaded; the first
        // forty bytes are the header itself.
        let head = unsafe { std::slice::from_raw_parts(start, HEADER) };
        let size = size_from_header(&Reader::new(head))?;
        // SAFETY: the sections the header records, which are all the engine reads, end the file
        // at `size`.
        Self::open(unsafe { std::slice::from_raw_parts(start, size) })
    }

    /// The messages, in the order an event's message index counts them.
    pub fn messages(&self) -> &[McdMessage] {
        &self.messages
    }

    /// The symbol table a plain letter's code indexes: each symbol's font id, character code and glyph id.
    pub fn symbols(&self) -> &[McdSymbol] {
        &self.symbols
    }

    /// The glyph table: each glyph's texture id and the nine float values the file stores for it.
    pub fn glyphs(&self) -> &[McdGlyph] {
        &self.glyphs
    }

    /// The font table: each font's id and the four float values the file stores for it.
    pub fn fonts(&self) -> &[McdFont] {
        &self.fonts
    }

    /// The event table: each event's id, the index of the message it names and its name.
    pub fn events(&self) -> &[McdEvent] {
        &self.events
    }

    /// The message the event hashing to `event_hash` names.
    pub fn message_by_event(&self, event_hash: u32) -> Option<&McdMessage> {
        let event = self.event(event_hash)?;
        self.messages.get(event.msg_id as usize)
    }

    /// The text of a paragraph, one string per line; `None` when it holds icons or other letters
    /// that are not plain text of the paragraph's font. Letters of the host's own glyphs read as
    /// the characters the host drew them for.
    pub fn paragraph_text(&self, paragraph: &McdParagraph) -> Option<Vec<String>> {
        paragraph
            .lines
            .iter()
            .map(|line| {
                line.letters
                    .iter()
                    .map(|letter| {
                        if letter.code == SPACE {
                            return Some(' ');
                        }
                        if HOST_GLYPHS.contains(&letter.code) {
                            return registry().ui.host_glyph(letter.code);
                        }
                        let symbol = self.symbols.get(letter.code as usize)?;
                        (u32::from(symbol.font_id) == paragraph.font_id)
                            .then(|| char::from_u32(u32::from(symbol.char_code)))
                            .flatten()
                    })
                    .collect::<Option<String>>()
            })
            .collect()
    }

    /// A letter's kerning value is the gap to the letter before it, so the pair table is keyed
    /// by (font, previous letter, letter). The first letter of a message follows the last letter
    /// of the message before it; the first letter of every further line or paragraph and a
    /// letter after a space carry 0.
    fn collect_kerning(&self) -> HashMap<(u16, u16, u16), i16> {
        let mut pairs = HashMap::new();
        let mut prev_message_last: Option<FontLetter> = None;
        for message in &self.messages {
            for (para_index, para) in message.paragraphs.iter().enumerate() {
                let font = para.font_id as u16;
                for (line_index, line) in para.lines.iter().enumerate() {
                    if para_index == 0
                        && line_index == 0
                        && let Some(first) = line.letters.first()
                        && first.code < TERMINATOR
                        && let Some(prev) =
                            prev_message_last.and_then(|prev| self.symbol_in_font(prev, font))
                    {
                        pairs
                            .entry((font, prev, first.code))
                            .or_insert(first.kerning);
                    }
                    for pair in line.letters.windows(2) {
                        if pair[0].code >= TERMINATOR || pair[1].code >= TERMINATOR {
                            continue;
                        }
                        pairs
                            .entry((font, pair[0].code, pair[1].code))
                            .or_insert(pair[1].kerning);
                    }
                }
            }
            prev_message_last = Self::last_letter(message);
        }
        pairs
    }

    /// The last letter of `message`; `None` when it is a space.
    fn last_letter(message: &McdMessage) -> Option<FontLetter> {
        let para = message.paragraphs.last()?;
        let letter = para.lines.last()?.letters.last()?;
        (letter.code < TERMINATOR).then_some((para.font_id as u16, letter.code))
    }

    /// The symbol of `font_id` showing the same character as `letter`.
    fn symbol_in_font(&self, (font, code): FontLetter, font_id: u16) -> Option<u16> {
        if font == font_id {
            return Some(code);
        }
        let ch = char::from_u32(u32::from(self.symbols.get(code as usize)?.char_code))?;
        self.symbol_index(ch, u32::from(font_id))
    }

    /// Kerning of the first letter `code` of a message in `font`, following the last letter
    /// `prev` of the message before it.
    fn message_start_kerning(&self, prev: Option<FontLetter>, font: u16, code: u16) -> i16 {
        prev.and_then(|prev| self.symbol_in_font(prev, font))
            .and_then(|prev| self.pair_kerning.get(&(font, prev, code)))
            .copied()
            .unwrap_or(0)
    }

    /// Kerns the first letter of message `index` against the message before it.
    fn rekern_message_start(&mut self, index: usize) {
        let Some(code) = self
            .messages
            .get(index)
            .and_then(|m| m.paragraphs.first())
            .and_then(|p| p.lines.first())
            .and_then(|l| l.letters.first())
            .map(|letter| letter.code)
            .filter(|&code| code < TERMINATOR)
        else {
            return;
        };
        let font = self.messages[index].paragraphs[0].font_id as u16;
        let prev = index
            .checked_sub(1)
            .and_then(|i| Self::last_letter(&self.messages[i]));
        let kerning = self.message_start_kerning(prev, font, code);
        self.messages[index].paragraphs[0].lines[0].letters[0].kerning = kerning;
    }

    fn symbol_index(&self, ch: char, font_id: u32) -> Option<u16> {
        self.symbol_of.get(&(font_id, ch)).copied()
    }

    fn parse_symbols(r: &Reader<'_>, off: u32, cnt: u32) -> Result<Vec<McdSymbol>, McdError> {
        if !r.fits(off as usize, cnt as usize, SYMBOL) {
            return Err(McdError::Truncated);
        }
        (0..cnt as usize)
            .map(|i| {
                let at = off as usize + i * SYMBOL;
                Some(McdSymbol {
                    font_id: r.u16_at(at)?,
                    char_code: r.u16_at(at + 2)?,
                    glyph_id: r.u32_at(at + 4)?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(McdError::Truncated)
    }

    fn parse_glyphs(r: &Reader<'_>, off: u32, cnt: u32) -> Result<Vec<McdGlyph>, McdError> {
        if !r.fits(off as usize, cnt as usize, GLYPH) {
            return Err(McdError::Truncated);
        }
        (0..cnt as usize)
            .map(|i| {
                let at = off as usize + i * GLYPH;
                let f = |n: usize| r.f32_at(at + 4 + n * 4);
                Some(McdGlyph {
                    texture_id: r.u32_at(at)?,
                    u1: f(0)?,
                    v1: f(1)?,
                    u2: f(2)?,
                    v2: f(3)?,
                    width: f(4)?,
                    height: f(5)?,
                    above: f(6)?,
                    h_spacing: f(7)?,
                    horizontal: f(8)?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(McdError::Truncated)
    }

    fn parse_fonts(r: &Reader<'_>, off: u32, cnt: u32) -> Result<Vec<McdFont>, McdError> {
        if !r.fits(off as usize, cnt as usize, FONT) {
            return Err(McdError::Truncated);
        }
        (0..cnt as usize)
            .map(|i| {
                let at = off as usize + i * FONT;
                Some(McdFont {
                    id: r.u32_at(at)?,
                    width: r.f32_at(at + 4)?,
                    height: r.f32_at(at + 8)?,
                    h_spacing: r.f32_at(at + 12)?,
                    v_spacing: r.f32_at(at + 16)?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(McdError::Truncated)
    }

    fn parse_messages(r: &Reader<'_>, off: u32, cnt: u32) -> Result<Vec<McdMessage>, McdError> {
        if !r.fits(off as usize, cnt as usize, MESSAGE) {
            return Err(McdError::Truncated);
        }
        let lines = |line_off: usize, line_cnt: usize| -> Option<Vec<McdLine>> {
            if !r.fits(line_off, line_cnt, LINE) {
                return None;
            }
            (0..line_cnt)
                .map(|l| {
                    let at = line_off + l * LINE;
                    let letters_off = r.u32_at(at)? as usize;
                    let words = r.u32_at(at + 8)? as usize;
                    // A line holds `words` 16-bit words: pairs of code and kerning, then the
                    // terminator word.
                    let letter_count = words.saturating_sub(1) / 2;
                    if !r.fits(letters_off, letter_count, 4) {
                        return None;
                    }
                    let letters = (0..letter_count)
                        .map(|k| {
                            let at = letters_off + k * 4;
                            Some(McdLetter {
                                code: r.u16_at(at)?,
                                kerning: r.i16_at(at + 2)?,
                            })
                        })
                        .collect::<Option<Vec<_>>>()?;
                    Some(McdLine {
                        letters,
                        h_spacing: r.f32_at(at + 16)?,
                        v_spacing: r.f32_at(at + 20)?,
                    })
                })
                .collect()
        };
        let paragraphs = |para_off: usize, para_cnt: usize| -> Option<Vec<McdParagraph>> {
            if !r.fits(para_off, para_cnt, PARAGRAPH) {
                return None;
            }
            (0..para_cnt)
                .map(|p| {
                    let at = para_off + p * PARAGRAPH;
                    Some(McdParagraph {
                        lines: lines(r.u32_at(at)? as usize, r.u32_at(at + 4)? as usize)?,
                        v_pos: r.u32_at(at + 8)?,
                        h_pos: r.u32_at(at + 12)?,
                        font_id: r.u32_at(at + 16)?,
                    })
                })
                .collect()
        };
        (0..cnt as usize)
            .map(|m| {
                let at = off as usize + m * MESSAGE;
                Some(McdMessage {
                    paragraphs: paragraphs(r.u32_at(at)? as usize, r.u32_at(at + 4)? as usize)?,
                    seq_number: r.u32_at(at + 8)?,
                    event_id: r.u32_at(at + 12)?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(McdError::Truncated)
    }

    fn parse_events(r: &Reader<'_>, off: u32, cnt: u32) -> Result<Vec<McdEvent>, McdError> {
        if !r.fits(off as usize, cnt as usize, EVENT) {
            return Err(McdError::Truncated);
        }
        (0..cnt as usize)
            .map(|i| {
                let at = off as usize + i * EVENT;
                Some(McdEvent {
                    id: r.u32_at(at)?,
                    msg_id: r.u32_at(at + 4)?,
                    name: r.cstr_at(at + 8, EVENT_NAME).unwrap_or("").to_owned(),
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(McdError::Truncated)
    }

    /// Encodes `text` into letters of `font_id` through the symbol table, kerning each letter
    /// against the one before. `prev_message_last` is the letter the first letter follows: the
    /// last letter of the message before, for the first line of a message only. Characters the
    /// font has no symbol for are dropped.
    fn text_to_letters(
        &self,
        text: &str,
        font_id: u32,
        prev_message_last: Option<FontLetter>,
    ) -> Vec<McdLetter> {
        let chars: Vec<char> = text.chars().collect();
        let mut out = Vec::with_capacity(chars.len() + 1);
        for (i, &ch) in chars.iter().enumerate() {
            if ch == ' ' {
                out.push(McdLetter {
                    code: SPACE,
                    kerning: font_id as i16,
                });
                continue;
            }
            if let Some(idx) = self.symbol_index(ch, font_id) {
                let font = font_id as u16;
                let kerning = if out.is_empty() {
                    self.message_start_kerning(prev_message_last, font, idx)
                } else {
                    i.checked_sub(1)
                        .and_then(|p| self.symbol_index(chars[p], font_id))
                        .and_then(|prev_idx| self.pair_kerning.get(&(font, prev_idx, idx)))
                        .copied()
                        .unwrap_or(0)
                };
                out.push(McdLetter { code: idx, kerning });
            }
        }
        out
    }

    /// Count of `text` characters that have a symbol for `font_id`.
    fn encodable_chars(&self, text: &str, font_id: u32) -> usize {
        text.chars()
            .filter(|c| *c != ' ')
            .filter(|ch| self.symbol_index(*ch, font_id).is_some())
            .count()
    }

    /// Picks the font covering the most characters of `texts`, preferring `preferred` on ties.
    /// `None` when a non-blank line would end up with no letter, which the layout cannot take.
    pub fn pick_font(&self, texts: &[&str], preferred: u32) -> Option<u32> {
        let mut ids: Vec<u32> = self.fonts.iter().map(|f| f.id).collect();
        ids.sort_unstable();
        ids.dedup();
        if let Some(pos) = ids.iter().position(|&id| id == preferred) {
            ids.remove(pos);
            ids.insert(0, preferred);
        }
        let mut best: Option<(u32, usize)> = None;
        for id in ids {
            let coverage: usize = texts.iter().map(|t| self.encodable_chars(t, id)).sum();
            if best.is_none_or(|(_, b)| coverage > b) {
                best = Some((id, coverage));
            }
        }
        let (best, _) = best?;
        self.can_render(texts, best).then_some(best)
    }

    /// Whether every non-blank line of `texts` keeps at least one letter in `font_id`.
    pub fn can_render(&self, texts: &[&str], font_id: u32) -> bool {
        texts
            .iter()
            .filter(|t| t.chars().any(|c| c != ' '))
            .all(|t| self.encodable_chars(t, font_id) > 0)
    }

    /// The paragraph layout a message for `event_name` holding `lines` takes. A message the file
    /// has for the event keeps its own layout. A new one takes the layout of a message whose
    /// event name shares the prefix of `event_name` up to its last `_`: the one whose weakest
    /// paragraph font draws the most characters of `lines`, and of those the one with the most
    /// paragraphs (so `CORE_ITEM_NAME_8600` follows the two-paragraph `CORE_ITEM_NAME_000`, not a
    /// one-paragraph sibling). Each UI layer reads a fixed paragraph index, so a new message
    /// needs every paragraph its sibling has.
    pub fn template_layout(
        &self,
        event_name: &str,
        lines: &[&str],
    ) -> Option<Vec<ParagraphLayout>> {
        let hash = crc32_ci(event_name);
        let layout_of = |message: &McdMessage| -> Vec<ParagraphLayout> {
            message
                .paragraphs
                .iter()
                .map(|p| ParagraphLayout {
                    font_id: p.font_id,
                    v_pos: p.v_pos,
                    h_pos: p.h_pos,
                })
                .collect()
        };
        let own = self
            .event(hash)
            .and_then(|e| self.messages.get(e.msg_id as usize))
            .map(layout_of)
            .filter(|layout| !layout.is_empty());
        if own.is_some() {
            return own;
        }
        let prefix = &event_name[..event_name.rfind('_')? + 1];
        // The characters of `lines` a font draws, counted once per font: many siblings share
        // a font, and a plugin's texts are often siblings of each other.
        let mut drawn_in: HashMap<u32, usize> = HashMap::new();
        let mut drawn_in_font = |font_id: u32| -> usize {
            *drawn_in.entry(font_id).or_insert_with(|| {
                lines
                    .iter()
                    .map(|line| self.encodable_chars(line, font_id))
                    .sum()
            })
        };
        // The last of the siblings with the highest (characters its weakest font draws,
        // paragraphs), as `max_by_key` picks.
        let mut best: Option<(&McdMessage, (usize, usize))> = None;
        for message in self
            .events_starting_with(prefix)
            .into_iter()
            .filter_map(|i| self.messages.get(self.events[i].msg_id as usize))
            .filter(|message| !message.paragraphs.is_empty())
        {
            let drawn = message
                .paragraphs
                .iter()
                .map(|p| drawn_in_font(p.font_id))
                .min()
                .unwrap_or(0);
            let key = (drawn, message.paragraphs.len());
            if best.is_none_or(|(_, best_key)| key >= best_key) {
                best = Some((message, key));
            }
        }
        best.map(|(message, _)| layout_of(message))
    }

    /// Replaces or adds the message for `event_name` and returns its event hash. The message gets
    /// one paragraph per entry of `layout`, each holding `lines`.
    pub fn add_entry(
        &mut self,
        event_name: &str,
        layout: &[ParagraphLayout],
        lines: &[&str],
    ) -> u32 {
        let paragraphs = self.entry_paragraphs(event_name, layout, lines);
        self.add_paragraphs(event_name, paragraphs)
    }

    /// The paragraphs [`Self::add_entry`] writes for `event_name`: one per entry of `layout`,
    /// each holding `lines` in the symbols of its font.
    pub fn entry_paragraphs(
        &self,
        event_name: &str,
        layout: &[ParagraphLayout],
        lines: &[&str],
    ) -> Vec<McdParagraph> {
        let msg_id = self
            .message_index(crc32_ci(event_name))
            .unwrap_or(self.messages.len());
        let prev_message_last = msg_id
            .checked_sub(1)
            .and_then(|i| Self::last_letter(&self.messages[i]));
        layout
            .iter()
            .enumerate()
            .map(|(para_index, para)| {
                let font_h_spacing = self
                    .fonts
                    .iter()
                    .find(|f| f.id == para.font_id)
                    .map(|f| f.h_spacing)
                    .unwrap_or(0.0);
                McdParagraph {
                    lines: lines
                        .iter()
                        .enumerate()
                        .map(|(line_index, text)| McdLine {
                            letters: self.text_to_letters(
                                text,
                                para.font_id,
                                if para_index == 0 && line_index == 0 {
                                    prev_message_last
                                } else {
                                    None
                                },
                            ),
                            h_spacing: font_h_spacing,
                            v_spacing: 0.0,
                        })
                        .collect(),
                    v_pos: para.v_pos,
                    h_pos: para.h_pos,
                    font_id: para.font_id,
                }
            })
            .collect()
    }

    /// The message index the event hashing to `hash` names, when the file has that message.
    fn message_index(&self, hash: u32) -> Option<usize> {
        self.event(hash)
            .map(|e| e.msg_id as usize)
            .filter(|&msg_id| msg_id < self.messages.len())
    }

    /// Whether `font_id` has a symbol for every character of `texts` but spaces.
    pub fn covers(&self, texts: &[&str], font_id: u32) -> bool {
        texts
            .iter()
            .flat_map(|text| text.chars())
            .filter(|ch| *ch != ' ')
            .all(|ch| self.symbol_index(ch, font_id).is_some())
    }

    /// Replaces or adds the message for `event_name` with `paragraphs` as they are and returns
    /// its event hash.
    pub fn add_paragraphs(&mut self, event_name: &str, paragraphs: Vec<McdParagraph>) -> u32 {
        let hash: u32 = crc32_ci(event_name);
        let existing = self.message_index(hash);
        let msg_id = existing.unwrap_or(self.messages.len());
        let message = McdMessage {
            paragraphs,
            seq_number: existing.map_or(msg_id as u32, |i| self.messages[i].seq_number),
            event_id: hash,
        };
        match existing {
            Some(msg_id) => {
                self.messages[msg_id] = message;
                self.rekern_message_start(msg_id + 1);
            }
            None => {
                self.messages.push(message);
                let name: String = event_name.chars().take(EVENT_NAME - 1).collect();
                self.event_of.entry(hash).or_insert(self.events.len());
                self.events_named
                    .entry(name.clone())
                    .or_default()
                    .push(self.events.len());
                self.events.push(McdEvent {
                    id: hash,
                    msg_id: msg_id as u32,
                    name,
                });
            }
        }
        self.modified_hashes.insert(hash);
        hash
    }

    /// Event hashes `add_entry` replaced or added.
    pub fn modified_hashes(&self) -> &HashSet<u32> {
        &self.modified_hashes
    }

    /// Writes the file in the order the shipped files use: header, letters, messages, paragraphs, lines,
    /// symbols, glyphs, fonts, events.
    pub fn build(&self) -> Vec<u8> {
        let total_paras: usize = self.messages.iter().map(|m| m.paragraphs.len()).sum();
        let total_lines: usize = self
            .messages
            .iter()
            .flat_map(|m| &m.paragraphs)
            .map(|p| p.lines.len())
            .sum();
        let total_letter_bytes: usize = self
            .messages
            .iter()
            .flat_map(|m| &m.paragraphs)
            .flat_map(|p| &p.lines)
            .map(|l| l.letters.len() * 4 + 2)
            .sum();
        let letters_off = HEADER;
        let letters_end = letters_off + total_letter_bytes;
        let after_letter_pad = if letters_end % 4 == 0 { 4 } else { 2 };
        let msg_off = letters_end + after_letter_pad;
        let para_off = msg_off + self.messages.len() * MESSAGE + 4;
        let line_off = para_off + total_paras * PARAGRAPH + 4;
        let sym_off = line_off + total_lines * LINE + 4;
        let gly_off = sym_off + self.symbols.len() * SYMBOL + 4;
        let fnt_off = gly_off + self.glyphs.len() * GLYPH + 4;
        let evt_off = fnt_off + self.fonts.len() * FONT + 4;
        let total = evt_off + self.events.len() * EVENT;

        let mut out = vec![0u8; total];
        let mut p = Patch::new(&mut out);
        for (i, value) in [
            msg_off,
            self.messages.len(),
            sym_off,
            self.symbols.len(),
            gly_off,
            self.glyphs.len(),
            fnt_off,
            self.fonts.len(),
            evt_off,
            self.events.len(),
        ]
        .into_iter()
        .enumerate()
        {
            p.u32(i * 4, value as u32);
        }

        let mut letter_at = letters_off;
        let mut line_at = line_off;
        let mut para_at = para_off;
        for (m, msg) in self.messages.iter().enumerate() {
            let at = msg_off + m * MESSAGE;
            p.u32(at, para_at as u32)
                .u32(at + 4, msg.paragraphs.len() as u32)
                .u32(at + 8, msg.seq_number)
                .u32(at + 12, msg.event_id);
            for para in &msg.paragraphs {
                p.u32(para_at, line_at as u32)
                    .u32(para_at + 4, para.lines.len() as u32)
                    .u32(para_at + 8, para.v_pos)
                    .u32(para_at + 12, para.h_pos)
                    .u32(para_at + 16, para.font_id);
                para_at += PARAGRAPH;
                for line in &para.lines {
                    let words = line.letters.len() as u32 * 2 + 1;
                    p.u32(line_at, letter_at as u32)
                        .u32(line_at + 4, 0)
                        .u32(line_at + 8, words)
                        .u32(line_at + 12, words)
                        .f32(line_at + 16, line.h_spacing)
                        .f32(line_at + 20, line.v_spacing);
                    line_at += LINE;
                    for letter in &line.letters {
                        p.u16(letter_at, letter.code)
                            .i16(letter_at + 2, letter.kerning);
                        letter_at += 4;
                    }
                    p.u16(letter_at, TERMINATOR);
                    letter_at += 2;
                }
            }
        }
        for (i, sym) in self.symbols.iter().enumerate() {
            let at = sym_off + i * SYMBOL;
            p.u16(at, sym.font_id)
                .u16(at + 2, sym.char_code)
                .u32(at + 4, sym.glyph_id);
        }
        for (i, g) in self.glyphs.iter().enumerate() {
            let at = gly_off + i * GLYPH;
            p.u32(at, g.texture_id).f32s(
                at + 4,
                &[
                    g.u1,
                    g.v1,
                    g.u2,
                    g.v2,
                    g.width,
                    g.height,
                    g.above,
                    g.h_spacing,
                    g.horizontal,
                ],
            );
        }
        for (i, f) in self.fonts.iter().enumerate() {
            let at = fnt_off + i * FONT;
            p.u32(at, f.id)
                .f32s(at + 4, &[f.width, f.height, f.h_spacing, f.v_spacing]);
        }
        for (i, evt) in self.events.iter().enumerate() {
            let at = evt_off + i * EVENT;
            p.u32(at, evt.id).u32(at + 4, evt.msg_id);
            let name = evt.name.as_bytes();
            p.bytes(at + 8, &name[..name.len().min(EVENT_NAME)]);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    /// A file of `fonts` fonts with `per_font` symbols each and `events` messages.
    fn synthetic(fonts: u32, per_font: u32, events: u32) -> McdFile {
        let mut file = McdFile {
            messages: Vec::new(),
            symbols: Vec::new(),
            glyphs: Vec::new(),
            fonts: (1..=fonts)
                .map(|id| McdFont {
                    id,
                    width: 20.0,
                    height: 30.0 + id as f32,
                    h_spacing: 1.0,
                    v_spacing: 0.0,
                })
                .collect(),
            events: Vec::new(),
            modified_hashes: HashSet::new(),
            pair_kerning: HashMap::new(),
            symbol_of: HashMap::new(),
            event_of: HashMap::new(),
            events_named: BTreeMap::new(),
        };
        for font in 1..=fonts {
            for code in 0..per_font {
                file.symbols.push(McdSymbol {
                    font_id: font as u16,
                    char_code: (0x21 + code) as u16,
                    glyph_id: 0,
                });
            }
        }
        file.index();
        for i in 0..events {
            let layout = [ParagraphLayout {
                font_id: 1 + i % fonts,
                v_pos: 0,
                h_pos: 0,
            }];
            file.add_entry(
                &format!("SAMPLE_TEXT_{i}"),
                &layout,
                &["Some sample text"],
            );
        }
        McdFile::open(&file.build()).unwrap()
    }

    /// The symbol a scan of the table finds, as the lookup replaced it.
    fn scanned_symbol(file: &McdFile, ch: char, font_id: u32) -> Option<u16> {
        file.symbols
            .iter()
            .position(|s| {
                u32::from(s.font_id) == font_id
                    && char::from_u32(u32::from(s.char_code)) == Some(ch)
            })
            .map(|i| i as u16)
    }

    #[test]
    fn the_lookups_find_what_a_scan_finds() {
        let mut file = synthetic(3, 300, 50);
        // A character twice in one font: the first one counts, as in the scan.
        file.symbols.push(McdSymbol {
            font_id: 2,
            char_code: 0x41,
            glyph_id: 7,
        });
        file.index();
        for font in 0..=4 {
            for code in 0x1f..0x170 {
                let ch = char::from_u32(code).unwrap();
                assert_eq!(file.symbol_index(ch, font), scanned_symbol(&file, ch, font));
            }
        }
        for prefix in ["", "SAMPLE_TEXT_1", "SAMPLE_", "CUSTOM_", "SAMPLE_TEXT_49"] {
            let scanned: Vec<usize> = (0..file.events.len())
                .filter(|&i| file.events[i].name.starts_with(prefix))
                .collect();
            assert_eq!(file.events_starting_with(prefix), scanned, "{prefix}");
        }
        let hash = crc32_ci("SAMPLE_TEXT_7");
        assert_eq!(
            file.message_index(hash),
            file.events
                .iter()
                .find(|e| e.id == hash)
                .map(|e| e.msg_id as usize)
        );
        let added = file.add_entry(
            "CUSTOM_NEW_TEXT",
            &[ParagraphLayout {
                font_id: 1,
                v_pos: 0,
                h_pos: 0,
            }],
            &["New"],
        );
        assert_eq!(file.message_index(added), Some(file.messages.len() - 1));
    }

    /// Of siblings that draw a text equally well with as many paragraphs, the last one is the
    /// template, as `max_by_key` picked it before the counts were kept per font.
    #[test]
    fn the_last_of_equal_siblings_is_the_template() {
        let mut file = synthetic(3, 100, 0);
        let para = |font_id, v_pos| ParagraphLayout {
            font_id,
            v_pos,
            h_pos: 0,
        };
        file.add_entry("ROW_A", &[para(1, 1)], &["x"]);
        file.add_entry("ROW_B", &[para(2, 2)], &["x"]);
        file.add_entry("ROW_C", &[para(3, 3), para(1, 4)], &["x"]);
        file.add_entry("ROW_D", &[para(1, 5)], &["x"]);
        assert_eq!(
            file.template_layout("ROW_NEW", &["abc"]),
            Some(vec![para(3, 3), para(1, 4)])
        );
        file.add_entry("ROW_E", &[para(2, 6), para(2, 7)], &["x"]);
        assert_eq!(
            file.template_layout("ROW_NEW", &["abc"]),
            Some(vec![para(2, 6), para(2, 7)])
        );
    }

    /// Rebuilding a message file with 2000 added entries stays fast without quadratic symbol scans.
    #[test]
    fn a_file_takes_two_thousand_texts_quickly() {
        let mut file = synthetic(4, 2000, 3000);
        let lines = ["Sample diagnostic message line for layout and encoding test"];
        let started = Instant::now();
        for i in 0..2000 {
            let name = format!("CUSTOM_ENTRY_{i:03}");
            let picked = file.pick_font(&lines, 1).unwrap();
            let layout = file.template_layout(&name, &lines).unwrap_or_else(|| {
                vec![ParagraphLayout {
                    font_id: picked,
                    v_pos: 0,
                    h_pos: 0,
                }]
            });
            assert!(layout.iter().all(|para| file.covers(&lines, para.font_id)));
            file.add_entry(&name, &layout, &lines);
        }
        let built = file.build();
        let took = started.elapsed();
        assert!(McdFile::open(&built).is_ok());
        assert!(
            took < Duration::from_secs(2),
            "2000 texts took {took:?}"
        );
    }
}
