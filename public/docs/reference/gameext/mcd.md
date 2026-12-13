# `nierbindings::gameext::mcd`

_Generated from the comments in the source._

## `nierbindings::gameext::mcd`

Message files.

### `file.rs`

Source: [file.rs](../../../../nams/nierbindings/src/gameext/mcd/file.rs) (re-exported from `nierbindings::gameext::mcd`)

| Item | What it does |
| --- | --- |
| `enum McdError` |  |
| `struct ParagraphLayout` | Font and position of one paragraph, as the shipped messages lay them out. |
| `struct McdFile` | An MCD file as a document: messages of paragraphs of lines of letters, the symbol, glyph and font tables the letters index, and the events that name the messages. Messages can be replaced or added and the file written back as the files ship. |
| `fn McdFile::open(bytes: &[u8]) -> Result<Self, McdError>` | Parses an MCD file from `bytes`: its messages with their paragraphs, lines and letters, and its symbol, glyph, font and event tables; `Truncated` when the header, a table or the letters of a line reach past the end of `bytes`. |
| `fn McdFile::from_header(header: &MCDFileHeader) -> Result<Self, McdError>` | The file a message controller holds in memory, its size taken from its section chain. |
| `fn McdFile::messages(&self) -> &[McdMessage]` | The messages, in the order an event's message index counts them. |
| `fn McdFile::symbols(&self) -> &[McdSymbol]` | The symbol table a plain letter's code indexes: each symbol's font id, character code and glyph id. |
| `fn McdFile::glyphs(&self) -> &[McdGlyph]` | The glyph table: each glyph's texture id and the nine float values the file stores for it. |
| `fn McdFile::fonts(&self) -> &[McdFont]` | The font table: each font's id and the four float values the file stores for it. |
| `fn McdFile::events(&self) -> &[McdEvent]` | The event table: each event's id, the index of the message it names and its name. |
| `fn McdFile::message_by_event(&self, event_hash: u32) -> Option<&McdMessage>` | The message the event hashing to `event_hash` names. |
| `fn McdFile::paragraph_text(&self, paragraph: &McdParagraph) -> Option<Vec<String>>` | The text of a paragraph, one string per line; `None` when it holds icons or other letters that are not plain text of the paragraph's font. Letters of the host's own glyphs read as the characters the host drew them for. |
| `fn McdFile::pick_font(&self, texts: &[&str], preferred: u32) -> Option<u32>` | Picks the font covering the most characters of `texts`, preferring `preferred` on ties. `None` when a non-blank line would end up with no letter, which the layout cannot take. |
| `fn McdFile::can_render(&self, texts: &[&str], font_id: u32) -> bool` | Whether every non-blank line of `texts` keeps at least one letter in `font_id`. |
| `fn McdFile::template_layout(&self, event_name: &str, lines: &[&str]) -> Option<Vec<ParagraphLayout>>` | The paragraph layout a message for `event_name` holding `lines` takes. A message the file has for the event keeps its own layout. A new one takes the layout of a message whose event name shares the prefix of `event_name` up to its last `_`: the one whose weakest paragraph font draws the most characters of `lines`, and of those the one with the most paragraphs (so `CORE_ITEM_NAME_8600` follows the two-paragraph `CORE_ITEM_NAME_000`, not a one-paragraph sibling). Each UI layer reads a fixed paragraph index, so a new message needs every paragraph its sibling has. |
| `fn McdFile::add_entry(&mut self, event_name: &str, layout: &[ParagraphLayout], lines: &[&str]) -> u32` | Replaces or adds the message for `event_name` and returns its event hash. The message gets one paragraph per entry of `layout`, each holding `lines`. |
| `fn McdFile::entry_paragraphs(&self, event_name: &str, layout: &[ParagraphLayout], lines: &[&str]) -> Vec<McdParagraph>` | The paragraphs `Self::add_entry` writes for `event_name`: one per entry of `layout`, each holding `lines` in the symbols of its font. |
| `fn McdFile::covers(&self, texts: &[&str], font_id: u32) -> bool` | Whether `font_id` has a symbol for every character of `texts` but spaces. |
| `fn McdFile::add_paragraphs(&mut self, event_name: &str, paragraphs: Vec<McdParagraph>) -> u32` | Replaces or adds the message for `event_name` with `paragraphs` as they are and returns its event hash. |
| `fn McdFile::modified_hashes(&self) -> &HashSet<u32>` | Event hashes `add_entry` replaced or added. |
| `fn McdFile::build(&self) -> Vec<u8>` | Writes the file in the order the shipped files use: header, letters, messages, paragraphs, lines, symbols, glyphs, fonts, events. |

### `model.rs`

Source: [model.rs](../../../../nams/nierbindings/src/gameext/mcd/model.rs) (re-exported from `nierbindings::gameext::mcd`)

| Item | What it does |
| --- | --- |
| `const CONTROL` | A letter code at or above this is a control code; the ones below index the symbol table. |
| `const TERMINATOR` | Ends a line's letters. |
| `const SPACE` | A space; its kerning slot carries the font id. |
| `const HOST_GLYPHS` | Letter codes the host's own glyphs take. No message file uses them: bit 0x4000 sends a letter to the common message file, which has far fewer glyphs, and bit 0x8000 marks control codes. |
| `struct McdLetter` |  |
| `struct McdLine` |  |
| `struct McdParagraph` |  |
| `struct McdMessage` |  |
| `struct McdEvent` |  |
| `struct McdSymbol` |  |
| `struct McdGlyph` |  |
| `struct McdFont` |  |
