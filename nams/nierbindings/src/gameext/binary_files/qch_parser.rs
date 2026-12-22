//! Binary `.qch` quest-to-chapter availability table view.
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

const QCH_MAGIC: [u8; 4] = *b"QCH\0";
const QCH_HEADER_SIZE: usize = 0x14;
const QCH_MIN_STRIDE: usize = 0x82;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Number of per-chapter availability entries stored on each quest record.
pub const QCH_CHAPTER_SLOTS: usize = 128;

/// Playable route availability tag stored per chapter on a quest record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QchRouteKind {
    None,
    Route2B,
    Route9S,
    RouteA2,
    Shared,
    Unknown(u8),
}

impl QchRouteKind {
    /// Decodes a raw chapter availability byte into a [`QchRouteKind`].
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::None,
            1 => Self::Route2B,
            2 => Self::Route9S,
            3 => Self::RouteA2,
            4 => Self::Shared,
            other => Self::Unknown(other),
        }
    }

    /// Short display label for known availability variants.
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "-",
            Self::Route2B => "2B",
            Self::Route9S => "9S",
            Self::RouteA2 => "A2",
            Self::Shared => "Shared",
            Self::Unknown(_) => "Unknown",
        }
    }
}

/// Zero-copy view of one quest record inside a [`QchView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QchEntryRef<'a> {
    pub quest_id: u16,
    chapter_routes: &'a [u8],
}

impl<'a> QchEntryRef<'a> {
    /// Raw per-chapter availability byte slice indexed by chapter index.
    pub const fn chapter_routes(&self) -> &'a [u8] {
        self.chapter_routes
    }

    /// Availability classification for `chapter_index`, or `None` when out of range.
    pub const fn route_for_chapter(&self, chapter_index: usize) -> Option<QchRouteKind> {
        let Some(raw) = Reader::new(self.chapter_routes).u8_at(chapter_index) else {
            return None;
        };
        Some(QchRouteKind::from_raw(raw))
    }

    /// Lazy iterator over all chapter indices where this quest has non-zero availability.
    pub fn active_chapters(&self) -> impl Iterator<Item = (usize, QchRouteKind)> + 'a {
        self.chapter_routes
            .iter()
            .enumerate()
            .filter_map(|(chapter_index, &raw)| {
                if raw == 0 {
                    None
                } else {
                    Some((chapter_index, QchRouteKind::from_raw(raw)))
                }
            })
    }
}

/// Zero-copy bounds-checked view over a `.qch` quest-to-chapter table.
#[derive(Clone, Copy, Debug)]
pub struct QchView<'a> {
    bytes: &'a [u8],
    version: f32,
    data_offset: usize,
    entry_stride: usize,
    count: usize,
}

impl<'a> QchView<'a> {
    /// Validates a `.qch` header and entry table bounds over `bytes`; `None` on bad magic or truncation.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < QCH_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.array_at::<4>(0) else {
            return None;
        };
        match magic {
            QCH_MAGIC => {}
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
        if entry_stride < QCH_MIN_STRIDE || !r.fits(data_offset, count, entry_stride) {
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

    /// Number of quest records in the table.
    pub const fn len(&self) -> usize {
        self.count
    }

    /// True when the table holds no records.
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Decodes quest record `index`, or `None` when out of bounds.
    pub const fn get(&self, index: usize) -> Option<QchEntryRef<'a>> {
        if index >= self.count {
            return None;
        }
        let Some(offset) = index.checked_mul(self.entry_stride) else {
            return None;
        };
        let Some(at) = self.data_offset.checked_add(offset) else {
            return None;
        };
        let Some(routes_at) = at.checked_add(2) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (Some(quest_id), Some(chapter_routes)) =
            (r.u16_at(at), r.bytes_at(routes_at, QCH_CHAPTER_SLOTS))
        else {
            return None;
        };
        Some(QchEntryRef {
            quest_id,
            chapter_routes,
        })
    }

    /// Lazy iterator over all quest records in table order.
    pub fn entries(&self) -> impl Iterator<Item = QchEntryRef<'a>> + 'a {
        let view = *self;
        (0..self.count).filter_map(move |i| view.get(i))
    }
}
