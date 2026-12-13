use std::slice;

use crate::gameext::bytes::Reader;

use super::{HEADER_SIZE, MAGIC, TYPE_HEADER_SIZE};

const RECORD_OFFSET_SIZE: usize = 4;
const SLOT_SIZE_AT: usize = 8;
const SLOT_OFFSET_AT: usize = 12;

const _: () = assert!(SLOT_OFFSET_AT + 4 <= TYPE_HEADER_SIZE);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    /// How many records the file holds, at offset 4. Empty files hold none.
    pub record_count: usize,
    /// Where the table of record offsets starts, at offset 8.
    pub offsets_at: usize,
    /// Where the table of slot headers starts, at offset 12.
    pub types_at: usize,
    /// Where the record data starts, at offset 16. The file is never shorter than this.
    pub records_at: usize,
    /// How many slot headers each record has, at offset 24: 27, or 23 in older files.
    pub slot_count: usize,
}

impl Header {
    /// The header at the front of `data`, or `None` when `data` is no effect file.
    pub fn parse(data: &[u8]) -> Option<Self> {
        let r = Reader::new(data);
        if r.bytes_at(0, MAGIC.len())? != MAGIC {
            return None;
        }
        let header = Self {
            record_count: r.u32_at(4)? as usize,
            offsets_at: r.u32_at(8)? as usize,
            types_at: r.u32_at(12)? as usize,
            records_at: r.u32_at(16)? as usize,
            slot_count: r.u32_at(24)? as usize,
        };
        let type_header_size = r.u32_at(20)? as usize;
        (type_header_size == TYPE_HEADER_SIZE).then_some(header)
    }

    /// Where the offset table and the slot header table end.
    pub fn tables_end(&self) -> Option<usize> {
        let offsets_end = self
            .record_count
            .checked_mul(RECORD_OFFSET_SIZE)?
            .checked_add(self.offsets_at)?;
        let types_end = self
            .record_count
            .checked_mul(self.slot_count)?
            .checked_mul(TYPE_HEADER_SIZE)?
            .checked_add(self.types_at)?;
        Some(offsets_end.max(types_end).max(HEADER_SIZE)).filter(|&end| end <= isize::MAX as usize)
    }

    /// The length of the whole file: the furthest end of any slot's data, at least the end of the
    /// tables and the start of the record data. `data` has to hold the file up to
    /// [`Self::tables_end`].
    pub fn file_len(&self, data: &[u8]) -> Option<usize> {
        let tables_end = self.tables_end()?;
        let r = Reader::new(data.get(..tables_end)?);
        let mut end = self.records_at.max(tables_end);
        for record in 0..self.record_count {
            let base = r.u32_at(self.offsets_at + record * RECORD_OFFSET_SIZE)? as usize;
            for slot in 0..self.slot_count {
                let at = self.types_at + (record * self.slot_count + slot) * TYPE_HEADER_SIZE;
                let size = r.u32_at(at + SLOT_SIZE_AT)? as usize;
                if size == 0 {
                    continue;
                }
                let offset = r.u32_at(at + SLOT_OFFSET_AT)? as usize;
                end = end.max(base.checked_add(offset)?.checked_add(size)?);
            }
        }
        Some(end)
    }
}

/// The length of the effect file in `data`, when `data` holds the whole of it.
pub fn whole_len(data: &[u8]) -> Option<usize> {
    Header::parse(data)?
        .file_len(data)
        .filter(|&len| len <= data.len())
}

/// Whether two effect files hold the same records with the same slots at the same places, so they
/// differ at most in the values inside the slots.
pub fn same_layout(a: &[u8], b: &[u8]) -> bool {
    let (Some(header), Some(len)) = (Header::parse(a), whole_len(a)) else {
        return false;
    };
    let Some(tables_end) = header.tables_end() else {
        return false;
    };
    whole_len(b) == Some(len) && a.get(..tables_end) == b.get(..tables_end)
}

/// The length of the effect file at `ptr`, read from its own header, or `None` when `ptr` holds
/// no effect file.
///
/// # Safety
/// `ptr` must point to at least four readable bytes and, when those are the effect magic, to a
/// whole effect file.
pub unsafe fn len_at(ptr: *const u8) -> Option<usize> {
    // SAFETY: the caller promises four readable bytes.
    if unsafe { slice::from_raw_parts(ptr, MAGIC.len()) } != MAGIC {
        return None;
    }
    // SAFETY: an effect file holds its whole header.
    let header = Header::parse(unsafe { slice::from_raw_parts(ptr, HEADER_SIZE) })?;
    // SAFETY: an effect file holds both of its tables, and `tables_end` stays within `isize::MAX`.
    let tables = unsafe { slice::from_raw_parts(ptr, header.tables_end()?) };
    header.file_len(tables)
}
