//! Cutscene subtitle `.smd` UTF-16LE table view.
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

use crate::gameext::bytes::{Reader, decode_utf16_le};

const SMD_HEADER_SIZE: usize = 4;
const SMD_ID_BYTES: usize = 0x40 * 2;
const SMD_ID_GAP: usize = 8;
const SMD_TEXT_BYTES: usize = 0x400 * 2;
const SMD_ENTRY_SIZE: usize = SMD_ID_BYTES + SMD_ID_GAP + SMD_TEXT_BYTES;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Zero-copy view of one subtitle record inside an [`SmdView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmdEntryView<'a> {
    id_bytes: &'a [u8],
    subtitle_id: i32,
    text_bytes: &'a [u8],
}

impl<'a> SmdEntryView<'a> {
    /// Raw UTF-16LE bytes of the fixed-width identifier field.
    pub const fn id_bytes(&self) -> &'a [u8] {
        self.id_bytes
    }

    /// Subtitle identifier stored with the record.
    pub const fn subtitle_id(&self) -> i32 {
        self.subtitle_id
    }

    /// Raw UTF-16LE bytes of the fixed-width text field.
    pub const fn text_bytes(&self) -> &'a [u8] {
        self.text_bytes
    }

    /// Identifier decoded as UTF-8 up to the first NUL unit.
    pub fn id(&self) -> String {
        decode_utf16_le(self.id_bytes)
    }

    /// Subtitle text decoded as UTF-8 up to the first NUL unit.
    pub fn text(&self) -> String {
        decode_utf16_le(self.text_bytes)
    }
}

/// Zero-copy read-only view of an `.smd` subtitle table over borrowed bytes.
#[derive(Clone, Copy, Debug)]
pub struct SmdView<'a> {
    bytes: &'a [u8],
    count: usize,
}

impl<'a> SmdView<'a> {
    /// Validates the table header and record span over `bytes`; `None` when truncated.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        let Some(count) = Reader::new(bytes).u32_at(0) else {
            return None;
        };
        let count = count as usize;
        let Some(span) = count.checked_mul(SMD_ENTRY_SIZE) else {
            return None;
        };
        let Some(total) = span.checked_add(SMD_HEADER_SIZE) else {
            return None;
        };
        if total > bytes.len() {
            return None;
        }
        Some(Self { bytes, count })
    }

    /// Number of subtitle records in the table.
    pub const fn len(&self) -> usize {
        self.count
    }

    /// True when the table holds no records.
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Borrowed view of record `index`, or `None` when out of bounds.
    pub const fn get(&self, index: usize) -> Option<SmdEntryView<'a>> {
        if index >= self.count {
            return None;
        }
        let Some(offset) = index.checked_mul(SMD_ENTRY_SIZE) else {
            return None;
        };
        let Some(at) = offset.checked_add(SMD_HEADER_SIZE) else {
            return None;
        };
        let Some(id_end) = at.checked_add(SMD_ID_BYTES) else {
            return None;
        };
        let Some(text_start) = id_end.checked_add(SMD_ID_GAP) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (Some(id_bytes), Some(subtitle_id), Some(text_bytes)) = (
            r.bytes_at(at, SMD_ID_BYTES),
            r.i32_at(id_end),
            r.bytes_at(text_start, SMD_TEXT_BYTES),
        ) else {
            return None;
        };
        Some(SmdEntryView {
            id_bytes,
            subtitle_id,
            text_bytes,
        })
    }

    /// Lazy iterator over every record in table order.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = SmdEntryView<'a>> + 'a {
        let view = *self;
        (0..self.count).map(move |index| {
            view.get(index).unwrap_or(SmdEntryView {
                id_bytes: &[],
                subtitle_id: 0,
                text_bytes: &[],
            })
        })
    }
}
