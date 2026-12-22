//! Motion clip `.mot` header view.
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

const MOT_MAGIC: &[u8; 4] = b"mot\0";
const MOT_HEADER_SIZE: usize = 0x2C;

/// Zero-copy read-only view of a `.mot` clip header over borrowed bytes.
#[derive(Clone, Copy, Debug)]
pub struct MotView<'a> {
    bytes: &'a [u8],
    version: u32,
    flags: u16,
    frame_count: u16,
    records_offset: u32,
    record_count: u32,
    name: &'a str,
}

impl<'a> MotView<'a> {
    /// Validates a `.mot` header in `bytes`; `None` when the magic is wrong or the buffer is truncated.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < MOT_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.u32_at(0) else {
            return None;
        };
        if magic != u32::from_le_bytes(*MOT_MAGIC) {
            return None;
        }
        let (
            Some(version),
            Some(flags),
            Some(frame_count),
            Some(records_offset),
            Some(record_count),
        ) = (
            r.u32_at(0x04),
            r.u16_at(0x08),
            r.u16_at(0x0A),
            r.u32_at(0x0C),
            r.u32_at(0x10),
        )
        else {
            return None;
        };
        let name = match r.cstr_at(0x18, 16) {
            Some(name) => name,
            None => "",
        };
        Some(Self {
            bytes,
            version,
            flags,
            frame_count,
            records_offset,
            record_count,
            name,
        })
    }

    /// Underlying borrowed `.mot` bytes.
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Header format version.
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Clip header flags.
    pub const fn flags(&self) -> u16 {
        self.flags
    }

    /// Number of animation frames in the clip.
    pub const fn frame_count(&self) -> u16 {
        self.frame_count
    }

    /// Byte offset of the track record table.
    pub const fn records_offset(&self) -> u32 {
        self.records_offset
    }

    /// Number of track records in the clip.
    pub const fn record_count(&self) -> u32 {
        self.record_count
    }

    /// Borrowed ASCII clip name stored in the header.
    pub const fn name(&self) -> &'a str {
        self.name
    }
}
