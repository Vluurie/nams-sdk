//! Binary `.ptd` Korean particle batchim classification table view.
#![forbid(unsafe_code)]
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::unwrap_in_result,
    clippy::get_unwrap
)]

use std::iter::FusedIterator;

use crate::gameext::bytes::{Reader, decode_utf16_le};

const PTD_MAGIC: [u8; 4] = *b"PTD\0";
const PTD_HEADER_SIZE: usize = 8;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Korean batchim class used to select postpositional particles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PtdBatchimClass {
    Vowel,
    Consonant,
    Rieul,
    Unknown(u32),
}

impl PtdBatchimClass {
    /// Decodes the raw batchim class integer.
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            0 => Self::Vowel,
            1 => Self::Consonant,
            2 => Self::Rieul,
            other => Self::Unknown(other),
        }
    }

    /// Raw numeric value stored in the file.
    pub const fn raw(self) -> u32 {
        match self {
            Self::Vowel => 0,
            Self::Consonant => 1,
            Self::Rieul => 2,
            Self::Unknown(raw) => raw,
        }
    }

    /// Human-readable label for known classes.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Vowel => "Vowel",
            Self::Consonant => "Consonant",
            Self::Rieul => "Rieul",
            Self::Unknown(_) => "Unknown",
        }
    }
}

/// Zero-copy view of one length-prefixed UTF-16LE particle entry in a [`PtdView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PtdEntryView<'a> {
    text_bytes: &'a [u8],
    utf16_units: u32,
    batchim_class: PtdBatchimClass,
}

impl<'a> PtdEntryView<'a> {
    /// Raw UTF-16LE byte slice (including any trailing NUL unit).
    pub const fn text_bytes(&self) -> &'a [u8] {
        self.text_bytes
    }

    /// Declared UTF-16 code unit count (including trailing NUL).
    pub const fn utf16_units(&self) -> u32 {
        self.utf16_units
    }

    /// First UTF-16 code unit of the entry, if present.
    pub const fn first_code_unit(&self) -> Option<u16> {
        Reader::new(self.text_bytes).u16_at(0)
    }

    /// Batchim class attached to this character or suffix.
    pub const fn batchim_class(&self) -> PtdBatchimClass {
        self.batchim_class
    }

    /// Entry text decoded as UTF-8 up to the first NUL unit.
    pub fn text(&self) -> String {
        decode_utf16_le(self.text_bytes)
    }
}

/// Lazy iterator over borrowed [`PtdEntryView`] records in table order.
#[derive(Clone, Debug)]
pub struct PtdEntries<'a> {
    reader: Reader<'a>,
    remaining: usize,
}

impl<'a> PtdEntries<'a> {
    /// Advances to the next validated entry; `None` at end or on truncation.
    pub const fn next_entry(&mut self) -> Option<PtdEntryView<'a>> {
        let Some(next_remaining) = self.remaining.checked_sub(1) else {
            return None;
        };
        let Some(utf16_units) = self.reader.u32() else {
            return None;
        };
        let Some(byte_len) = (utf16_units as usize).checked_mul(2) else {
            return None;
        };
        let Some(text_bytes) = self.reader.bytes(byte_len) else {
            return None;
        };
        let Some(class_raw) = self.reader.u32() else {
            return None;
        };
        self.remaining = next_remaining;
        Some(PtdEntryView {
            text_bytes,
            utf16_units,
            batchim_class: PtdBatchimClass::from_raw(class_raw),
        })
    }
}

impl<'a> Iterator for PtdEntries<'a> {
    type Item = PtdEntryView<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_entry()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for PtdEntries<'_> {
    fn len(&self) -> usize {
        self.remaining
    }
}

impl FusedIterator for PtdEntries<'_> {}

/// Zero-copy read-only view of a `.ptd` particle classification file over borrowed bytes.
#[derive(Clone, Copy, Debug)]
pub struct PtdView<'a> {
    bytes: &'a [u8],
    char_count: usize,
    suffix_offset: usize,
    suffix_count: usize,
}

impl<'a> PtdView<'a> {
    /// Validates the header and both variable-length UTF-16LE tables in `bytes`; `None` on bad magic or truncation.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < PTD_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.array_at::<4>(0) else {
            return None;
        };
        match magic {
            PTD_MAGIC => {}
            _ => return None,
        }
        let Some(char_cnt) = r.u32_at(4) else {
            return None;
        };
        let char_count = char_cnt as usize;
        let mut iter = PtdEntries {
            reader: Reader::at(bytes, PTD_HEADER_SIZE),
            remaining: char_count,
        };
        while iter.remaining > 0 {
            if iter.next_entry().is_none() {
                return None;
            }
        }
        let Some(suffix_cnt) = iter.reader.u32() else {
            return None;
        };
        let suffix_offset = iter.reader.pos();
        let suffix_count = suffix_cnt as usize;
        let mut suffix_iter = PtdEntries {
            reader: iter.reader,
            remaining: suffix_count,
        };
        while suffix_iter.remaining > 0 {
            if suffix_iter.next_entry().is_none() {
                return None;
            }
        }
        Some(Self {
            bytes,
            char_count,
            suffix_offset,
            suffix_count,
        })
    }

    /// Number of single-character entries in Table 1.
    pub const fn char_count(&self) -> usize {
        self.char_count
    }

    /// Number of suffix-string entries in Table 2.
    pub const fn suffix_count(&self) -> usize {
        self.suffix_count
    }

    /// Lazy iterator over Table 1 single-character entries.
    pub const fn char_entries(&self) -> PtdEntries<'a> {
        PtdEntries {
            reader: Reader::at(self.bytes, PTD_HEADER_SIZE),
            remaining: self.char_count,
        }
    }

    /// Lazy iterator over Table 2 suffix-string entries.
    pub const fn suffix_entries(&self) -> PtdEntries<'a> {
        PtdEntries {
            reader: Reader::at(self.bytes, self.suffix_offset),
            remaining: self.suffix_count,
        }
    }
}
