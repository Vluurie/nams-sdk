//! Binary `.que` quest stage condition table view.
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

const QUE_MAGIC: [u8; 4] = *b"QUE\0";
const QUE_HEADER_SIZE: usize = 0x14;
const QUE_MIN_STRIDE: usize = 0x18;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Display classification of a quest stage condition entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueDisplayType {
    None,
    Item,
    Enemy,
    EnemyVariant,
    Unknown(u8),
}

impl QueDisplayType {
    /// Decodes the raw display-type byte at entry offset `+0x14`.
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::None,
            1 => Self::Item,
            2 => Self::Enemy,
            3 => Self::EnemyVariant,
            other => Self::Unknown(other),
        }
    }

    /// Human-readable label for known display kinds.
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Item => "Item",
            Self::Enemy => "Enemy",
            Self::EnemyVariant => "Enemy Variant",
            Self::Unknown(_) => "Unknown",
        }
    }
}

/// One quest stage condition record decoded from a [`QueView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueEntry {
    pub quest_id: u16,
    pub stage: u8,
    pub condition_type: u8,
    pub item_id: i32,
    pub quantity: i32,
    pub display_type: QueDisplayType,
}

/// Zero-copy bounds-checked view over a `.que` quest condition table.
#[derive(Clone, Copy, Debug)]
pub struct QueView<'a> {
    bytes: &'a [u8],
    version: f32,
    data_offset: usize,
    entry_stride: usize,
    count: usize,
}

impl<'a> QueView<'a> {
    /// Validates a `.que` header and entry table bounds over `bytes`; `None` on bad magic or truncation.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < QUE_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.array_at::<4>(0) else {
            return None;
        };
        match magic {
            QUE_MAGIC => {}
            _ => return None,
        }
        let (Some(version), Some(data_off), Some(stride), Some(count)) = (
            r.f32_at(0x04),
            r.u32_at(0x08),
            r.u32_at(0x0C),
            r.u32_at(0x10),
        ) else {
            return None;
        };
        let data_offset = data_off as usize;
        let entry_stride = stride as usize;
        let count = count as usize;
        if entry_stride < QUE_MIN_STRIDE || !r.fits(data_offset, count, entry_stride) {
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

    /// Format version float at `+0x04`.
    pub const fn version(&self) -> f32 {
        self.version
    }

    /// Byte stride of each condition record.
    pub const fn entry_stride(&self) -> usize {
        self.entry_stride
    }

    /// Number of condition records in the table.
    pub const fn len(&self) -> usize {
        self.count
    }

    /// True when the table holds no condition records.
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Reads condition record `index`, or `None` when out of bounds.
    pub const fn entry(&self, index: usize) -> Option<QueEntry> {
        if index >= self.count {
            return None;
        }
        let Some(delta) = index.checked_mul(self.entry_stride) else {
            return None;
        };
        let Some(at) = self.data_offset.checked_add(delta) else {
            return None;
        };
        let (Some(off_2), Some(off_8), Some(off_c), Some(off_10), Some(off_14)) = (
            at.checked_add(0x02),
            at.checked_add(0x08),
            at.checked_add(0x0C),
            at.checked_add(0x10),
            at.checked_add(0x14),
        ) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (
            Some(quest_id),
            Some(stage),
            Some(condition_type),
            Some(item_id),
            Some(quantity),
            Some(display_raw),
        ) = (
            r.u16_at(at),
            r.u8_at(off_2),
            r.u8_at(off_8),
            r.i32_at(off_c),
            r.i32_at(off_10),
            r.u8_at(off_14),
        )
        else {
            return None;
        };
        Some(QueEntry {
            quest_id,
            stage,
            condition_type,
            item_id,
            quantity,
            display_type: QueDisplayType::from_raw(display_raw),
        })
    }

    /// Lazy iterator over all condition records in file order.
    pub fn entries(&self) -> impl Iterator<Item = QueEntry> + 'a {
        let view = *self;
        (0..self.count).filter_map(move |i| view.entry(i))
    }
}
