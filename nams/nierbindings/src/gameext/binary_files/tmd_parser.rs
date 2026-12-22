//! Localized `.tmd` UTF-16LE string table view.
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

const TMD_HEADER_SIZE: usize = 4;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Zero-copy view of one key-value text record inside a [`TmdView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TmdEntryView<'a> {
    id_bytes: &'a [u8],
    text_bytes: &'a [u8],
}

impl<'a> TmdEntryView<'a> {
    /// Raw UTF-16LE bytes of the entry identifier.
    pub const fn id_bytes(&self) -> &'a [u8] {
        self.id_bytes
    }

    /// Raw UTF-16LE bytes of the localized string.
    pub const fn text_bytes(&self) -> &'a [u8] {
        self.text_bytes
    }

    /// Entry identifier decoded as UTF-8 up to the first NUL unit.
    pub fn id(&self) -> String {
        decode_utf16_le(self.id_bytes)
    }

    /// Localized string decoded as UTF-8 up to the first NUL unit.
    pub fn text(&self) -> String {
        decode_utf16_le(self.text_bytes)
    }
}

/// Lazy iterator over borrowed [`TmdEntryView`] records in file order.
#[derive(Clone, Debug)]
pub struct TmdEntries<'a> {
    reader: Reader<'a>,
    remaining: usize,
}

impl<'a> TmdEntries<'a> {
    /// Advances to the next validated entry in table order; `None` at end or on truncation.
    pub const fn next_entry(&mut self) -> Option<TmdEntryView<'a>> {
        let Some(next_remaining) = self.remaining.checked_sub(1) else {
            return None;
        };
        let Some(id_units) = self.reader.u32() else {
            return None;
        };
        let Some(id_len) = (id_units as usize).checked_mul(2) else {
            return None;
        };
        let Some(id_bytes) = self.reader.bytes(id_len) else {
            return None;
        };
        let Some(text_units) = self.reader.u32() else {
            return None;
        };
        let Some(text_len) = (text_units as usize).checked_mul(2) else {
            return None;
        };
        let Some(text_bytes) = self.reader.bytes(text_len) else {
            return None;
        };
        self.remaining = next_remaining;
        Some(TmdEntryView {
            id_bytes,
            text_bytes,
        })
    }
}

impl<'a> Iterator for TmdEntries<'a> {
    type Item = TmdEntryView<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_entry()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for TmdEntries<'_> {
    fn len(&self) -> usize {
        self.remaining
    }
}

impl FusedIterator for TmdEntries<'_> {}

/// Zero-copy read-only view of a `.tmd` string table over borrowed bytes.
#[derive(Clone, Copy, Debug)]
pub struct TmdView<'a> {
    bytes: &'a [u8],
    count: usize,
}

impl<'a> TmdView<'a> {
    /// Validates every entry span in `bytes` without allocating; `None` when truncated.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        let Some(count) = Reader::new(bytes).u32_at(0) else {
            return None;
        };
        let count = count as usize;
        let mut iter = TmdEntries {
            reader: Reader::at(bytes, TMD_HEADER_SIZE),
            remaining: count,
        };
        while iter.remaining > 0 {
            if iter.next_entry().is_none() {
                return None;
            }
        }
        Some(Self { bytes, count })
    }

    /// Number of text entries in the table.
    pub const fn len(&self) -> usize {
        self.count
    }

    /// True when the table holds no entries.
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Lazy iterator over all entries in table order.
    pub const fn entries(&self) -> TmdEntries<'a> {
        TmdEntries {
            reader: Reader::at(self.bytes, TMD_HEADER_SIZE),
            remaining: self.count,
        }
    }
}
