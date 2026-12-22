//! Binary `.cha` chapter table view.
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

use crate::gameext::bytes::Reader;

const CHA_MAGIC: [u8; 4] = *b"SCH\0";
const CHA_HEADER_SIZE: usize = 0x14;
const CHA_MIN_STRIDE: usize = 0x50;
const CHA_NAME_OFFSET: usize = 0x0E;
const CHA_NAME_LEN: usize = 66;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Playable character bitmask flags in a chapter entry.
pub const CHA_CHAR_2B: u32 = 1 << 0;
/// Playable character bitmask flag for 9S.
pub const CHA_CHAR_9S: u32 = 1 << 1;
/// Playable character bitmask flag for A2.
pub const CHA_CHAR_A2: u32 = 1 << 2;

/// Story route tag stored on a chapter entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChaRoute {
    RouteA,
    RouteB,
    RouteAB,
    RouteCD,
    Unknown(u8),
}

impl ChaRoute {
    /// Decodes a raw chapter route byte into a [`ChaRoute`].
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::RouteA,
            1 => Self::RouteB,
            2 => Self::RouteAB,
            3 => Self::RouteCD,
            other => Self::Unknown(other),
        }
    }

    /// Short display label for known route variants.
    pub const fn label(self) -> &'static str {
        match self {
            Self::RouteA => "A",
            Self::RouteB => "B",
            Self::RouteAB => "A/B",
            Self::RouteCD => "C/D",
            Self::Unknown(_) => "Unknown",
        }
    }
}

/// Zero-copy view of one chapter record inside a [`ChaView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChaEntryRef<'a> {
    pub index: u8,
    pub major: u8,
    pub sub: u8,
    pub leaf: u8,
    pub route: ChaRoute,
    pub characters: u32,
    pub phase: i16,
    name_bytes: &'a [u8],
}

impl<'a> ChaEntryRef<'a> {
    /// Raw fixed-width name byte slice.
    pub const fn name_bytes(&self) -> &'a [u8] {
        self.name_bytes
    }

    /// NUL-terminated chapter name when valid UTF-8.
    pub const fn name(&self) -> Option<&'a str> {
        Reader::new(self.name_bytes).cstr_until(0, self.name_bytes.len())
    }
}

/// Zero-copy bounds-checked view over a `.cha` chapter table.
#[derive(Clone, Copy, Debug)]
pub struct ChaView<'a> {
    bytes: &'a [u8],
    version: f32,
    data_offset: usize,
    entry_stride: usize,
    count: usize,
}

impl<'a> ChaView<'a> {
    /// Validates a `.cha` header and entry table bounds over `bytes`; `None` on bad magic or truncation.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < CHA_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.array_at::<4>(0) else {
            return None;
        };
        match magic {
            CHA_MAGIC => {}
            _ => return None,
        }
        let (Some(version), Some(data_off), Some(stride), Some(count)) = (
            r.f32_at(0x04),
            r.u32_at(0x08),
            r.u32_at(0x0C),
            r.u16_at(0x10),
        ) else {
            return None;
        };
        let data_offset = data_off as usize;
        let entry_stride = stride as usize;
        let count = count as usize;
        if entry_stride < CHA_MIN_STRIDE || !r.fits(data_offset, count, entry_stride) {
            return None;
        }
        Some(Self {
            bytes,
            version,
            data_offset,
            entry_stride,
            count,
        })
    }

    /// Format version float from the header.
    pub const fn version(&self) -> f32 {
        self.version
    }

    /// Byte offset where entry records begin.
    pub const fn data_offset(&self) -> usize {
        self.data_offset
    }

    /// Byte stride between consecutive entry records.
    pub const fn entry_stride(&self) -> usize {
        self.entry_stride
    }

    /// Number of chapter records in the table.
    pub const fn len(&self) -> usize {
        self.count
    }

    /// True when the table holds no records.
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Decodes chapter record `index`, or `None` when out of bounds.
    pub const fn get(&self, index: usize) -> Option<ChaEntryRef<'a>> {
        if index >= self.count {
            return None;
        }
        let Some(offset) = index.checked_mul(self.entry_stride) else {
            return None;
        };
        let Some(at) = self.data_offset.checked_add(offset) else {
            return None;
        };
        let (
            Some(off_major),
            Some(off_sub),
            Some(off_leaf),
            Some(off_route),
            Some(off_chars),
            Some(off_phase),
            Some(off_name),
        ) = (
            at.checked_add(1),
            at.checked_add(2),
            at.checked_add(3),
            at.checked_add(4),
            at.checked_add(8),
            at.checked_add(12),
            at.checked_add(CHA_NAME_OFFSET),
        )
        else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (
            Some(entry_index),
            Some(major),
            Some(sub),
            Some(leaf),
            Some(route_raw),
            Some(characters),
            Some(phase),
            Some(name_bytes),
        ) = (
            r.u8_at(at),
            r.u8_at(off_major),
            r.u8_at(off_sub),
            r.u8_at(off_leaf),
            r.u8_at(off_route),
            r.u32_at(off_chars),
            r.i16_at(off_phase),
            r.bytes_at(off_name, CHA_NAME_LEN),
        )
        else {
            return None;
        };
        Some(ChaEntryRef {
            index: entry_index,
            major,
            sub,
            leaf,
            route: ChaRoute::from_raw(route_raw),
            characters,
            phase,
            name_bytes,
        })
    }

    /// Lazy iterator over all chapter records in table order.
    pub fn entries(&self) -> impl Iterator<Item = ChaEntryRef<'a>> + 'a {
        let view = *self;
        (0..self.count).filter_map(move |i| view.get(i))
    }
}
