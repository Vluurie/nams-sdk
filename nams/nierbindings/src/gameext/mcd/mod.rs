//! Message files.
//!
//! An `.mcd` holds the texts of one UI archive: messages of paragraphs of lines of letters, each
//! letter a symbol of a font with its kerning, next to the symbol, glyph and font tables the
//! letters index and the events that name the messages. A `cMsgCtrl` holds one loaded file for an
//! archive and hands its glyphs to the message layers of the UIs built from it, which address
//! their message by event hash.
mod file;
mod model;

pub use file::{McdError, McdFile, ParagraphLayout};
pub use model::{
    CONTROL, HOST_GLYPHS, McdEvent, McdFont, McdGlyph, McdLetter, McdLine, McdMessage,
    McdParagraph, McdSymbol, SPACE, TERMINATOR,
};
