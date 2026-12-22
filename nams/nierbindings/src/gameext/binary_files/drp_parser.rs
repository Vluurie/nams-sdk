//! Binary `.drp` drop and quest reward table view.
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

const DRP_HEADER_SIZE: usize = 0x18;
const DRP_ENTRY_SIZE: usize = 0x08;
const MAGIC_DEM: [u8; 4] = *b"DEM\0";
const MAGIC_DUE: [u8; 4] = *b"DUE\0";
const MAGIC_DBO: [u8; 4] = *b"DBO\0";
const MAGIC_DQR: [u8; 4] = *b"DQR\0";
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Table subtype encoded in the 4-byte `.drp` file magic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrpKind {
    CommonEnemy,
    UniqueEnemy,
    Box,
    QuestReward,
}

impl DrpKind {
    /// Decodes a `.drp` magic tag into a [`DrpKind`].
    pub const fn from_magic(magic: [u8; 4]) -> Option<Self> {
        match magic {
            MAGIC_DEM => Some(Self::CommonEnemy),
            MAGIC_DUE => Some(Self::UniqueEnemy),
            MAGIC_DBO => Some(Self::Box),
            MAGIC_DQR => Some(Self::QuestReward),
            _ => None,
        }
    }

    /// Four-character ASCII tag without trailing NUL.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::CommonEnemy => "DEM",
            Self::UniqueEnemy => "DUE",
            Self::Box => "DBO",
            Self::QuestReward => "DQR",
        }
    }

    /// Human-readable table label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::CommonEnemy => "Common Enemy Drops",
            Self::UniqueEnemy => "Unique Enemy Drops",
            Self::Box => "Box Drops",
            Self::QuestReward => "Quest Rewards",
        }
    }

    const fn min_row_size(self) -> usize {
        match self {
            Self::CommonEnemy => 0x16,
            Self::UniqueEnemy | Self::QuestReward => 0x0E,
            Self::Box => 0x18,
        }
    }
}

/// Weighted reward entry `(value, weight)` in a `.drp` entry pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrpRewardEntry {
    pub value: i32,
    pub weight: i32,
}

/// Reward pool slice and roll counts embedded inside every `.drp` row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrpRewardSet {
    pub first_entry: u16,
    pub item_count: u16,
    pub gold_count: u16,
    pub exp_count: u16,
    pub item_rolls: i8,
    pub gold_rolls: i8,
    pub exp_rolls: i8,
}

/// Decoded row record from a [`DrpView`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrpRow {
    CommonEnemy {
        obj_id: u32,
        set_type: f32,
        min_level: u8,
        max_level: u8,
        reward: DrpRewardSet,
    },
    UniqueEnemy {
        unique_id: u16,
        reward: DrpRewardSet,
    },
    Box {
        obj_id: u32,
        item_table: u16,
        room_id: i32,
        reward: DrpRewardSet,
    },
    QuestReward {
        reward_id: u16,
        reward: DrpRewardSet,
    },
}

impl DrpRow {
    /// Reward pool descriptor attached to this row.
    pub const fn reward(&self) -> DrpRewardSet {
        match *self {
            Self::CommonEnemy { reward, .. }
            | Self::UniqueEnemy { reward, .. }
            | Self::Box { reward, .. }
            | Self::QuestReward { reward, .. } => reward,
        }
    }
}

/// Zero-copy bounds-checked view over a `.drp` drop or reward table.
#[derive(Clone, Copy, Debug)]
pub struct DrpView<'a> {
    bytes: &'a [u8],
    kind: DrpKind,
    version: f32,
    row_table_offset: usize,
    row_size: usize,
    row_count: usize,
    entry_table_offset: usize,
    entry_size: usize,
    entry_count: usize,
}

impl<'a> DrpView<'a> {
    const fn read_reward_set(r: &Reader<'_>, at: usize) -> Option<DrpRewardSet> {
        let Some(off_2) = at.checked_add(0x02) else {
            return None;
        };
        let Some(off_4) = at.checked_add(0x04) else {
            return None;
        };
        let Some(off_6) = at.checked_add(0x06) else {
            return None;
        };
        let Some(off_8) = at.checked_add(0x08) else {
            return None;
        };
        let Some(off_9) = at.checked_add(0x09) else {
            return None;
        };
        let Some(off_a) = at.checked_add(0x0A) else {
            return None;
        };
        let (
            Some(first_entry),
            Some(item_count),
            Some(gold_count),
            Some(exp_count),
            Some(item_rolls),
            Some(gold_rolls),
            Some(exp_rolls),
        ) = (
            r.u16_at(at),
            r.u16_at(off_2),
            r.u16_at(off_4),
            r.u16_at(off_6),
            r.i8_at(off_8),
            r.i8_at(off_9),
            r.i8_at(off_a),
        )
        else {
            return None;
        };
        Some(DrpRewardSet {
            first_entry,
            item_count,
            gold_count,
            exp_count,
            item_rolls,
            gold_rolls,
            exp_rolls,
        })
    }

    /// Validates a `.drp` header and both table spans over `bytes`; `None` on bad magic or truncation.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < DRP_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.array_at::<4>(0) else {
            return None;
        };
        let Some(kind) = DrpKind::from_magic(magic) else {
            return None;
        };
        let (
            Some(version),
            Some(row_off),
            Some(row_sz),
            Some(entry_sz),
            Some(row_cnt),
            Some(entry_cnt),
        ) = (
            r.f32_at(0x04),
            r.u32_at(0x08),
            r.u32_at(0x0C),
            r.u32_at(0x10),
            r.u16_at(0x14),
            r.u16_at(0x16),
        )
        else {
            return None;
        };
        let row_table_offset = row_off as usize;
        let row_size = row_sz as usize;
        let entry_size = entry_sz as usize;
        let row_count = row_cnt as usize;
        let entry_count = entry_cnt as usize;
        if row_size < kind.min_row_size() || entry_size < DRP_ENTRY_SIZE {
            return None;
        }
        if !r.fits(row_table_offset, row_count, row_size) {
            return None;
        }
        let Some(rows_bytes) = row_count.checked_mul(row_size) else {
            return None;
        };
        let Some(entry_table_offset) = row_table_offset.checked_add(rows_bytes) else {
            return None;
        };
        if !r.fits(entry_table_offset, entry_count, entry_size) {
            return None;
        }
        Some(Self {
            bytes,
            kind,
            version,
            row_table_offset,
            row_size,
            row_count,
            entry_table_offset,
            entry_size,
            entry_count,
        })
    }

    /// Table subtype identified by the header magic.
    pub const fn kind(&self) -> DrpKind {
        self.kind
    }

    /// File format version float at `+0x04`.
    pub const fn version(&self) -> f32 {
        self.version
    }

    /// Number of rows in the primary lookup table.
    pub const fn row_count(&self) -> usize {
        self.row_count
    }

    /// Byte stride of each primary row.
    pub const fn row_size(&self) -> usize {
        self.row_size
    }

    /// Number of reward entries in the flat entry pool.
    pub const fn entry_count(&self) -> usize {
        self.entry_count
    }

    /// Byte stride of each reward entry.
    pub const fn entry_size(&self) -> usize {
        self.entry_size
    }

    /// Reads row `index`, or `None` when out of bounds.
    pub const fn row(&self, index: usize) -> Option<DrpRow> {
        if index >= self.row_count {
            return None;
        }
        let Some(delta) = index.checked_mul(self.row_size) else {
            return None;
        };
        let Some(at) = self.row_table_offset.checked_add(delta) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        match self.kind {
            DrpKind::CommonEnemy => {
                let (Some(off_4), Some(off_8), Some(off_9), Some(off_a)) = (
                    at.checked_add(0x04),
                    at.checked_add(0x08),
                    at.checked_add(0x09),
                    at.checked_add(0x0A),
                ) else {
                    return None;
                };
                let (Some(obj_id), Some(set_type), Some(min_level), Some(max_level), Some(reward)) = (
                    r.u32_at(at),
                    r.f32_at(off_4),
                    r.u8_at(off_8),
                    r.u8_at(off_9),
                    Self::read_reward_set(&r, off_a),
                ) else {
                    return None;
                };
                Some(DrpRow::CommonEnemy {
                    obj_id,
                    set_type,
                    min_level,
                    max_level,
                    reward,
                })
            }
            DrpKind::UniqueEnemy => {
                let Some(off_2) = at.checked_add(0x02) else {
                    return None;
                };
                let (Some(unique_id), Some(reward)) = (r.u16_at(at), Self::read_reward_set(&r, off_2))
                else {
                    return None;
                };
                Some(DrpRow::UniqueEnemy { unique_id, reward })
            }
            DrpKind::Box => {
                let (Some(off_4), Some(off_8), Some(off_c)) =
                    (at.checked_add(0x04), at.checked_add(0x08), at.checked_add(0x0C))
                else {
                    return None;
                };
                let (Some(obj_id), Some(item_table), Some(room_id), Some(reward)) = (
                    r.u32_at(at),
                    r.u16_at(off_4),
                    r.i32_at(off_8),
                    Self::read_reward_set(&r, off_c),
                ) else {
                    return None;
                };
                Some(DrpRow::Box {
                    obj_id,
                    item_table,
                    room_id,
                    reward,
                })
            }
            DrpKind::QuestReward => {
                let Some(off_2) = at.checked_add(0x02) else {
                    return None;
                };
                let (Some(reward_id), Some(reward)) = (r.u16_at(at), Self::read_reward_set(&r, off_2))
                else {
                    return None;
                };
                Some(DrpRow::QuestReward { reward_id, reward })
            }
        }
    }

    /// Lazy iterator over all decoded rows in table order.
    pub fn rows(&self) -> impl Iterator<Item = DrpRow> + 'a {
        let view = *self;
        (0..self.row_count).filter_map(move |i| view.row(i))
    }

    /// Reads reward entry `index` from the flat pool, or `None` when out of bounds.
    pub const fn entry(&self, index: usize) -> Option<DrpRewardEntry> {
        if index >= self.entry_count {
            return None;
        }
        let Some(delta) = index.checked_mul(self.entry_size) else {
            return None;
        };
        let Some(at) = self.entry_table_offset.checked_add(delta) else {
            return None;
        };
        let Some(off_4) = at.checked_add(0x04) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (Some(value), Some(weight)) = (r.i32_at(at), r.i32_at(off_4)) else {
            return None;
        };
        Some(DrpRewardEntry { value, weight })
    }

    /// Lazy iterator over every reward entry in the flat pool.
    pub fn entries(&self) -> impl Iterator<Item = DrpRewardEntry> + 'a {
        let view = *self;
        (0..self.entry_count).filter_map(move |i| view.entry(i))
    }

    fn slice_entries(&self, start: usize, count: usize) -> impl Iterator<Item = DrpRewardEntry> + 'a {
        let view = *self;
        let end = start.saturating_add(count).min(self.entry_count);
        let start = start.min(end);
        (start..end).filter_map(move |i| view.entry(i))
    }

    /// Item reward entries referenced by `set`.
    pub fn reward_items(&self, set: DrpRewardSet) -> impl Iterator<Item = DrpRewardEntry> + 'a {
        self.slice_entries(set.first_entry as usize, set.item_count as usize)
    }

    /// Gold reward entries referenced by `set`.
    pub fn reward_gold(&self, set: DrpRewardSet) -> impl Iterator<Item = DrpRewardEntry> + 'a {
        let start = (set.first_entry as usize).saturating_add(set.item_count as usize);
        self.slice_entries(start, set.gold_count as usize)
    }

    /// Experience reward entries referenced by `set`.
    pub fn reward_exp(&self, set: DrpRewardSet) -> impl Iterator<Item = DrpRewardEntry> + 'a {
        let start = (set.first_entry as usize)
            .saturating_add(set.item_count as usize)
            .saturating_add(set.gold_count as usize);
        self.slice_entries(start, set.exp_count as usize)
    }
}
