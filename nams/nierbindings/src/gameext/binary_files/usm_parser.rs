//! Zero-copy CRI Sofdec2 `.usm` container and `@UTF` table parser.

#![forbid(unsafe_code)]

use crate::gameext::bytes::{Reader, eq_bytes};

/// Fixed byte length of a `.usm` chunk header.
pub const USM_CHUNK_HEADER_SIZE: usize = 32;

/// Container header chunk FourCC (`CRID`).
pub const MAGIC_CRID: [u8; 4] = *b"CRID";

/// Video stream chunk FourCC (`@SFV`).
pub const MAGIC_SFV: [u8; 4] = *b"@SFV";

/// Audio stream chunk FourCC (`@SFA`).
pub const MAGIC_SFA: [u8; 4] = *b"@SFA";

/// Alpha stream chunk FourCC (`@ALP`).
pub const MAGIC_ALP: [u8; 4] = *b"@ALP";

/// Subtitle stream chunk FourCC (`@SBT`).
pub const MAGIC_SBT: [u8; 4] = *b"@SBT";

/// `@UTF` metadata table FourCC.
pub const MAGIC_UTF: [u8; 4] = *b"@UTF";

const USM_SUBHEADER_SIZE: usize = 24;
const UTF_HEADER_SIZE: usize = 32;
const UTF_BASE_OFFSET: usize = 8;
const UTF_MAX_COLUMNS: usize = 256;
const UTF_MAX_ROWS: usize = 65_536;
const UTF_MAX_STRING_LEN: usize = 4096;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Column value type stored inside a CRI `@UTF` table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtfFieldType {
    U8,
    I8,
    U16,
    I16,
    U32,
    I32,
    U64,
    I64,
    F32,
    F64,
    Str,
    Blob,
}

impl UtfFieldType {
    /// Converts a low-nibble `@UTF` type tag into a [`UtfFieldType`].
    pub const fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::U8),
            1 => Some(Self::I8),
            2 => Some(Self::U16),
            3 => Some(Self::I16),
            4 => Some(Self::U32),
            5 => Some(Self::I32),
            6 => Some(Self::U64),
            7 => Some(Self::I64),
            8 => Some(Self::F32),
            9 => Some(Self::F64),
            10 => Some(Self::Str),
            11 => Some(Self::Blob),
            _ => None,
        }
    }

    /// Encoded byte width of this field type in a `@UTF` schema constant or row.
    pub const fn byte_width(self) -> usize {
        match self {
            Self::U8 | Self::I8 => 1,
            Self::U16 | Self::I16 => 2,
            Self::U32 | Self::I32 | Self::F32 | Self::Str => 4,
            Self::U64 | Self::I64 | Self::F64 | Self::Blob => 8,
        }
    }
}

/// Payload category of a `.usm` chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsmChunkType {
    Stream,
    Header,
    SectionEnd,
    Metadata,
    Other(u8),
}

impl UsmChunkType {
    /// Converts a raw chunk data-type byte to a [`UsmChunkType`].
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::Stream,
            1 => Self::Header,
            2 => Self::SectionEnd,
            3 => Self::Metadata,
            other => Self::Other(other),
        }
    }

    /// Raw chunk data-type byte.
    pub const fn raw(self) -> u8 {
        match self {
            Self::Stream => 0,
            Self::Header => 1,
            Self::SectionEnd => 2,
            Self::Metadata => 3,
            Self::Other(raw) => raw,
        }
    }

    /// Display label for this chunk type.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stream => "Stream",
            Self::Header => "Header",
            Self::SectionEnd => "Section End",
            Self::Metadata => "Metadata",
            Self::Other(_) => "Other",
        }
    }
}

/// Parsed 32-byte header of a `.usm` chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsmChunkHeader {
    pub magic: [u8; 4],
    pub chunk_size: usize,
    pub data_offset: usize,
    pub padding_size: usize,
    pub channel: u8,
    pub payload_type: UsmChunkType,
    pub frame_time: u32,
    pub frame_rate: u32,
}

impl UsmChunkHeader {
    /// Parses a 32-byte `.usm` chunk header from the start of `bytes`.
    pub const fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < USM_CHUNK_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let (
            Some(magic),
            Some(chunk_size_u32),
            Some(data_off_u16),
            Some(pad_u16),
            Some(channel),
            Some(dtype),
            Some(frame_time),
            Some(frame_rate),
        ) = (
            r.array_at::<4>(0),
            r.be_u32_at(4),
            r.be_u16_at(8),
            r.be_u16_at(10),
            r.u8_at(12),
            r.u8_at(15),
            r.be_u32_at(16),
            r.be_u32_at(20),
        )
        else {
            return None;
        };
        let chunk_size = chunk_size_u32 as usize;
        let data_offset = data_off_u16 as usize;
        if chunk_size < USM_SUBHEADER_SIZE || data_offset < USM_SUBHEADER_SIZE {
            return None;
        }
        Some(Self {
            magic,
            chunk_size,
            data_offset,
            padding_size: pad_u16 as usize,
            channel,
            payload_type: UsmChunkType::from_raw(dtype),
            frame_time,
            frame_rate,
        })
    }

    /// Total byte span of the chunk including its 8-byte FourCC and size prefix.
    pub const fn total_size(&self) -> Option<usize> {
        self.chunk_size.checked_add(8)
    }

    /// Remaining bytes in the chunk after the 32-byte header.
    pub const fn remaining_after_header(&self) -> usize {
        self.chunk_size.saturating_sub(USM_SUBHEADER_SIZE)
    }

    /// Extra header bytes between the fixed 32-byte header and payload start.
    pub const fn extra_header_len(&self) -> usize {
        self.data_offset.saturating_sub(USM_SUBHEADER_SIZE)
    }

    /// Unpadded payload length in bytes, or `None` when header spans are inconsistent.
    pub const fn payload_len(&self) -> Option<usize> {
        let rem = self.remaining_after_header();
        let extra = self.extra_header_len();
        let Some(after_extra) = rem.checked_sub(extra) else {
            return None;
        };
        Some(after_extra.saturating_sub(self.padding_size))
    }

    /// Trailing padding bytes to skip after reading [`Self::payload_len`] bytes.
    pub const fn tail_skip_len(&self) -> Option<usize> {
        let rem = self.remaining_after_header();
        let extra = self.extra_header_len();
        let Some(after_extra) = rem.checked_sub(extra) else {
            return None;
        };
        let Some(payload_len) = self.payload_len() else {
            return None;
        };
        Some(after_extra - payload_len)
    }

    /// Whether this chunk carries elementary stream payload (`@SFV`, `@SFA`, `@ALP`, `@SBT`).
    pub const fn is_elementary_stream(&self) -> bool {
        matches!(self.payload_type, UsmChunkType::Stream)
            && (eq_bytes(&self.magic, &MAGIC_SFV)
                || eq_bytes(&self.magic, &MAGIC_SFA)
                || eq_bytes(&self.magic, &MAGIC_ALP)
                || eq_bytes(&self.magic, &MAGIC_SBT))
    }
}

/// Zero-copy view of one chunk inside a [`UsmView`].
#[derive(Clone, Copy, Debug)]
pub struct UsmChunkView<'a> {
    pub offset: usize,
    pub header: UsmChunkHeader,
    pub payload: Option<&'a [u8]>,
}

impl<'a> UsmChunkView<'a> {
    /// Parses the chunk's payload as a `@UTF` metadata table when present and valid.
    pub const fn as_utf_table(&self) -> Option<UtfTableView<'a>> {
        if !matches!(
            self.header.payload_type,
            UsmChunkType::Header | UsmChunkType::Metadata
        ) {
            return None;
        }
        let Some(payload) = self.payload else {
            return None;
        };
        UtfTableView::parse(payload)
    }

    /// Reads the section-end marker string from a `SectionEnd` chunk.
    pub const fn section_end_marker(&self) -> Option<&'a str> {
        if !matches!(self.header.payload_type, UsmChunkType::SectionEnd) {
            return None;
        }
        let Some(payload) = self.payload else {
            return None;
        };
        Reader::new(payload).cstr_until(0, payload.len())
    }
}

/// Zero-copy view over a `.usm` buffer or prefix.
#[derive(Clone, Copy, Debug)]
pub struct UsmView<'a> {
    bytes: &'a [u8],
}

impl<'a> UsmView<'a> {
    /// Validates a `.usm` buffer starting with a `CRID` chunk header.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        let Some(header) = UsmChunkHeader::parse(bytes) else {
            return None;
        };
        if !eq_bytes(&header.magic, &MAGIC_CRID) {
            return None;
        }
        Some(Self { bytes })
    }

    /// Underlying `.usm` byte slice.
    pub const fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Lazy iterator over chunks contained in the buffer.
    pub const fn chunks(&self) -> UsmChunkIter<'a> {
        UsmChunkIter {
            bytes: self.bytes,
            offset: 0,
        }
    }
}

/// Iterator over [`UsmChunkView`] entries in a [`UsmView`].
#[derive(Clone, Copy, Debug)]
pub struct UsmChunkIter<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Iterator for UsmChunkIter<'a> {
    type Item = UsmChunkView<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let rest = self.bytes.get(self.offset..)?;
        let header = UsmChunkHeader::parse(rest)?;
        let offset = self.offset;
        let Some(chunk_end) = header
            .total_size()
            .and_then(|total| offset.checked_add(total))
        else {
            self.offset = self.bytes.len();
            return None;
        };
        let payload = if chunk_end <= self.bytes.len()
            && let Some(pstart) = offset
                .checked_add(8)
                .and_then(|v| v.checked_add(header.data_offset))
            && let Some(pend) = chunk_end.checked_sub(header.padding_size)
            && pstart <= pend
        {
            self.bytes.get(pstart..pend)
        } else {
            None
        };
        if chunk_end > self.bytes.len() {
            self.offset = self.bytes.len();
        } else {
            self.offset = chunk_end;
        }
        Some(UsmChunkView {
            offset,
            header,
            payload,
        })
    }
}

/// Borrowed cell value decoded from a `@UTF` table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UtfValueRef<'a> {
    None,
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    U64(u64),
    I64(i64),
    F32(f32),
    F64(f64),
    Str(&'a str),
    Blob(&'a [u8]),
}

impl<'a> UtfValueRef<'a> {
    /// Non-negative integer value widened to `u64`, or `None` for non-integers or negatives.
    pub const fn as_u64(self) -> Option<u64> {
        match self {
            Self::U8(v) => Some(v as u64),
            Self::I8(v) if v >= 0 => Some(v as u64),
            Self::U16(v) => Some(v as u64),
            Self::I16(v) if v >= 0 => Some(v as u64),
            Self::U32(v) => Some(v as u64),
            Self::I32(v) if v >= 0 => Some(v as u64),
            Self::U64(v) => Some(v),
            Self::I64(v) if v >= 0 => Some(v as u64),
            _ => None,
        }
    }

    /// Non-negative integer value narrowed to `u32`, or `None` when out of range.
    pub const fn as_u32(self) -> Option<u32> {
        match self.as_u64() {
            Some(v) if v <= u32::MAX as u64 => Some(v as u32),
            _ => None,
        }
    }

    /// String slice when this cell holds a string value.
    pub const fn as_str(self) -> Option<&'a str> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }

    /// Raw byte slice when this cell holds a binary blob value.
    pub const fn as_blob(self) -> Option<&'a [u8]> {
        match self {
            Self::Blob(b) => Some(b),
            _ => None,
        }
    }
}

/// Column schema entry inside a [`UtfTableView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtfColumnRef<'a> {
    pub index: usize,
    pub name: Option<&'a str>,
    pub storage: u8,
    pub field_type: UtfFieldType,
    constant_offset: Option<usize>,
    row_offset: usize,
}

impl<'a> UtfColumnRef<'a> {
    /// Whether this column stores a value per row.
    pub const fn is_per_row(&self) -> bool {
        (self.storage & 0x40) != 0
    }

    /// Whether this column stores one constant value in the schema header.
    pub const fn is_constant(&self) -> bool {
        (self.storage & 0x20) != 0 && (self.storage & 0x40) == 0
    }
}

/// Zero-copy view over a CRI `@UTF` metadata table.
#[derive(Clone, Copy, Debug)]
pub struct UtfTableView<'a> {
    bytes: &'a [u8],
    rows_base: usize,
    strings_base: usize,
    data_base: usize,
    table_name_offset: u32,
    col_count: usize,
    row_size: usize,
    row_count: usize,
}

impl<'a> UtfTableView<'a> {
    /// Validates a `@UTF` table header, column schema, and row bounds over `bytes`.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < UTF_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.array_at::<4>(0) else {
            return None;
        };
        if !eq_bytes(&magic, &MAGIC_UTF) {
            return None;
        }
        let (
            Some(rows_off),
            Some(strings_off),
            Some(data_off),
            Some(table_name_offset),
            Some(col_count_u16),
            Some(row_size_u16),
            Some(row_count_u32),
        ) = (
            r.be_u32_at(8),
            r.be_u32_at(12),
            r.be_u32_at(16),
            r.be_u32_at(20),
            r.be_u16_at(24),
            r.be_u16_at(26),
            r.be_u32_at(28),
        )
        else {
            return None;
        };
        let col_count = col_count_u16 as usize;
        let row_size = row_size_u16 as usize;
        let row_count = row_count_u32 as usize;
        if col_count > UTF_MAX_COLUMNS || row_count > UTF_MAX_ROWS {
            return None;
        }
        let (Some(rows_base), Some(strings_base), Some(data_base)) = (
            UTF_BASE_OFFSET.checked_add(rows_off as usize),
            UTF_BASE_OFFSET.checked_add(strings_off as usize),
            UTF_BASE_OFFSET.checked_add(data_off as usize),
        ) else {
            return None;
        };
        if strings_base > bytes.len() {
            return None;
        }
        if !r.fits(rows_base, row_count, row_size) {
            return None;
        }

        let mut pos = UTF_HEADER_SIZE;
        let mut row_cursor = 0usize;
        let mut idx = 0usize;
        while idx < col_count {
            let Some(flags) = r.u8_at(pos) else {
                return None;
            };
            let Some(next) = pos.checked_add(1) else {
                return None;
            };
            pos = next;
            let storage = flags & 0xF0;
            let Some(field_type) = UtfFieldType::from_raw(flags & 0x0F) else {
                return None;
            };
            let width = field_type.byte_width();
            if (storage & 0x10) != 0 {
                if r.be_u32_at(pos).is_none() {
                    return None;
                }
                let Some(next) = pos.checked_add(4) else {
                    return None;
                };
                pos = next;
            }
            if (storage & 0x40) != 0 {
                let Some(next_row) = row_cursor.checked_add(width) else {
                    return None;
                };
                if next_row > row_size {
                    return None;
                }
                row_cursor = next_row;
            } else if (storage & 0x20) != 0 {
                if r.bytes_at(pos, width).is_none() {
                    return None;
                }
                let Some(next) = pos.checked_add(width) else {
                    return None;
                };
                pos = next;
            }
            idx += 1;
        }

        Some(Self {
            bytes,
            rows_base,
            strings_base,
            data_base,
            table_name_offset,
            col_count,
            row_size,
            row_count,
        })
    }

    const fn read_string(&self, offset: u32) -> &'a str {
        let Some(at) = self.strings_base.checked_add(offset as usize) else {
            return "";
        };
        match Reader::new(self.bytes).cstr_until(at, UTF_MAX_STRING_LEN) {
            Some(s) => s,
            None => "",
        }
    }

    const fn decode_value(&self, pos: usize, field_type: UtfFieldType) -> Option<UtfValueRef<'a>> {
        let r = Reader::new(self.bytes);
        match field_type {
            UtfFieldType::U8 => match r.u8_at(pos) {
                Some(v) => Some(UtfValueRef::U8(v)),
                None => None,
            },
            UtfFieldType::I8 => match r.i8_at(pos) {
                Some(v) => Some(UtfValueRef::I8(v)),
                None => None,
            },
            UtfFieldType::U16 => match r.be_u16_at(pos) {
                Some(v) => Some(UtfValueRef::U16(v)),
                None => None,
            },
            UtfFieldType::I16 => match r.be_i16_at(pos) {
                Some(v) => Some(UtfValueRef::I16(v)),
                None => None,
            },
            UtfFieldType::U32 => match r.be_u32_at(pos) {
                Some(v) => Some(UtfValueRef::U32(v)),
                None => None,
            },
            UtfFieldType::I32 => match r.be_i32_at(pos) {
                Some(v) => Some(UtfValueRef::I32(v)),
                None => None,
            },
            UtfFieldType::U64 => match r.be_u64_at(pos) {
                Some(v) => Some(UtfValueRef::U64(v)),
                None => None,
            },
            UtfFieldType::I64 => match r.be_i64_at(pos) {
                Some(v) => Some(UtfValueRef::I64(v)),
                None => None,
            },
            UtfFieldType::F32 => match r.be_f32_at(pos) {
                Some(v) => Some(UtfValueRef::F32(v)),
                None => None,
            },
            UtfFieldType::F64 => match r.be_f64_at(pos) {
                Some(v) => Some(UtfValueRef::F64(v)),
                None => None,
            },
            UtfFieldType::Str => match r.be_u32_at(pos) {
                Some(off) => Some(UtfValueRef::Str(self.read_string(off))),
                None => None,
            },
            UtfFieldType::Blob => {
                let Some(len_pos) = pos.checked_add(4) else {
                    return None;
                };
                let (Some(blob_off), Some(blob_len)) = (r.be_u32_at(pos), r.be_u32_at(len_pos))
                else {
                    return None;
                };
                let Some(start) = self.data_base.checked_add(blob_off as usize) else {
                    return Some(UtfValueRef::Blob(&[]));
                };
                match r.bytes_at(start, blob_len as usize) {
                    Some(slice) => Some(UtfValueRef::Blob(slice)),
                    None => Some(UtfValueRef::Blob(&[])),
                }
            }
        }
    }

    const fn step_column(
        &self,
        index: usize,
        pos: usize,
        row_cursor: usize,
    ) -> Option<(UtfColumnRef<'a>, usize, usize)> {
        let r = Reader::new(self.bytes);
        let Some(flags) = r.u8_at(pos) else {
            return None;
        };
        let Some(mut cur) = pos.checked_add(1) else {
            return None;
        };
        let storage = flags & 0xF0;
        let Some(field_type) = UtfFieldType::from_raw(flags & 0x0F) else {
            return None;
        };
        let width = field_type.byte_width();
        let name = if (storage & 0x10) != 0 {
            let Some(name_off) = r.be_u32_at(cur) else {
                return None;
            };
            let Some(next) = cur.checked_add(4) else {
                return None;
            };
            cur = next;
            Some(self.read_string(name_off))
        } else {
            None
        };
        let (constant_offset, row_offset, next_row_cursor) = if (storage & 0x40) != 0 {
            let Some(next_row) = row_cursor.checked_add(width) else {
                return None;
            };
            (None, row_cursor, next_row)
        } else if (storage & 0x20) != 0 {
            let const_at = cur;
            let Some(next) = cur.checked_add(width) else {
                return None;
            };
            cur = next;
            (Some(const_at), row_cursor, row_cursor)
        } else {
            (None, row_cursor, row_cursor)
        };
        Some((
            UtfColumnRef {
                index,
                name,
                storage,
                field_type,
                constant_offset,
                row_offset,
            },
            cur,
            next_row_cursor,
        ))
    }

    /// Table name from the `@UTF` string pool.
    pub const fn name(&self) -> &'a str {
        self.read_string(self.table_name_offset)
    }

    /// Number of columns defined in this table.
    pub const fn column_count(&self) -> usize {
        self.col_count
    }

    /// Number of rows stored in this table.
    pub const fn row_count(&self) -> usize {
        self.row_count
    }

    /// Column definition at `index`, or `None` when out of bounds.
    pub const fn column(&self, index: usize) -> Option<UtfColumnRef<'a>> {
        if index >= self.col_count {
            return None;
        }
        let mut pos = UTF_HEADER_SIZE;
        let mut row_cursor = 0usize;
        let mut i = 0usize;
        while i <= index {
            let Some((col, next_pos, next_row)) = self.step_column(i, pos, row_cursor) else {
                return None;
            };
            if i == index {
                return Some(col);
            }
            pos = next_pos;
            row_cursor = next_row;
            i += 1;
        }
        None
    }

    /// Finds the first column whose name matches `col_name`.
    pub const fn find_column(&self, col_name: &str) -> Option<UtfColumnRef<'a>> {
        let target = col_name.as_bytes();
        let mut pos = UTF_HEADER_SIZE;
        let mut row_cursor = 0usize;
        let mut i = 0usize;
        while i < self.col_count {
            let Some((col, next_pos, next_row)) = self.step_column(i, pos, row_cursor) else {
                return None;
            };
            if let Some(name) = col.name
                && eq_bytes(name.as_bytes(), target)
            {
                return Some(col);
            }
            pos = next_pos;
            row_cursor = next_row;
            i += 1;
        }
        None
    }

    /// Lazy iterator over all column definitions in order.
    pub const fn columns(&self) -> UtfColumnIter<'a> {
        UtfColumnIter {
            table: *self,
            index: 0,
            pos: UTF_HEADER_SIZE,
            row_cursor: 0,
        }
    }

    /// Row view at `row_index`, or `None` when out of bounds.
    pub const fn row(&self, row_index: usize) -> Option<UtfRowRef<'a>> {
        if row_index >= self.row_count {
            return None;
        }
        let Some(offset) = row_index.checked_mul(self.row_size) else {
            return None;
        };
        let Some(row_start) = self.rows_base.checked_add(offset) else {
            return None;
        };
        Some(UtfRowRef {
            table: *self,
            row_index,
            row_start,
        })
    }

    /// Lazy iterator over all rows in the table.
    pub fn rows(&self) -> impl Iterator<Item = UtfRowRef<'a>> + 'a {
        let table = *self;
        (0..self.row_count).filter_map(move |i| table.row(i))
    }
}

/// Iterator over [`UtfColumnRef`] entries in a [`UtfTableView`].
#[derive(Clone, Copy, Debug)]
pub struct UtfColumnIter<'a> {
    table: UtfTableView<'a>,
    index: usize,
    pos: usize,
    row_cursor: usize,
}

impl<'a> Iterator for UtfColumnIter<'a> {
    type Item = UtfColumnRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.table.col_count {
            return None;
        }
        let (col, next_pos, next_row) =
            self.table
                .step_column(self.index, self.pos, self.row_cursor)?;
        self.index += 1;
        self.pos = next_pos;
        self.row_cursor = next_row;
        Some(col)
    }
}

/// Zero-copy view of one row inside a [`UtfTableView`].
#[derive(Clone, Copy, Debug)]
pub struct UtfRowRef<'a> {
    table: UtfTableView<'a>,
    row_index: usize,
    row_start: usize,
}

impl<'a> UtfRowRef<'a> {
    /// Zero-based index of this row within its table.
    pub const fn index(&self) -> usize {
        self.row_index
    }

    /// Reads the value for `col` in this row.
    pub const fn cell(&self, col: UtfColumnRef<'a>) -> Option<UtfValueRef<'a>> {
        if col.is_per_row() {
            let Some(at) = self.row_start.checked_add(col.row_offset) else {
                return None;
            };
            self.table.decode_value(at, col.field_type)
        } else if let Some(const_at) = col.constant_offset {
            self.table.decode_value(const_at, col.field_type)
        } else {
            Some(UtfValueRef::None)
        }
    }

    /// Reads the value of the named column in this row.
    pub const fn get(&self, col_name: &str) -> Option<UtfValueRef<'a>> {
        let Some(col) = self.table.find_column(col_name) else {
            return None;
        };
        self.cell(col)
    }

    /// Lazy iterator over `(column, value)` pairs for this row.
    pub fn cells(&self) -> impl Iterator<Item = (UtfColumnRef<'a>, UtfValueRef<'a>)> + 'a {
        let row = *self;
        self.table
            .columns()
            .filter_map(move |col| row.cell(col).map(|val| (col, val)))
    }
}

/// Canonical display name for a Sofdec2 video codec id.
pub const fn video_codec_name(code: u32) -> Option<&'static str> {
    match code {
        1 => Some("Sofdec.Prime"),
        5 => Some("H.264"),
        9 => Some("VP9"),
        _ => None,
    }
}

/// Elementary stream file extension for a Sofdec2 video codec id.
pub const fn video_codec_extension(code: u32) -> &'static str {
    match code {
        1 => "m2v",
        5 => "h264",
        9 => "ivf",
        _ => "bin",
    }
}

/// Canonical display name for a Sofdec2 audio codec id.
pub const fn audio_codec_name(code: u32) -> Option<&'static str> {
    match code {
        2 => Some("ADX"),
        4 => Some("HCA"),
        _ => None,
    }
}

/// Elementary stream file extension for a Sofdec2 audio codec id.
pub const fn audio_codec_extension(code: u32) -> &'static str {
    match code {
        2 => "adx",
        4 => "hca",
        _ => "bin",
    }
}

/// Canonical display name for a Sofdec2 alpha mode id.
pub const fn alpha_type_name(code: u32) -> Option<&'static str> {
    match code {
        0 => Some("Opaque"),
        1 => Some("Full Alpha"),
        2 => Some("3-Step Alpha"),
        3 => Some("32-bit Alpha"),
        4 => Some("1-bit Alpha"),
        5 => Some("2-bit Alpha"),
        6 => Some("3-bit Alpha"),
        7 => Some("4-bit Alpha"),
        _ => None,
    }
}

/// Canonical display name for a Sofdec2 color space id.
pub const fn color_space_name(code: u32) -> Option<&'static str> {
    match code {
        0 => Some("BT.601 Limited"),
        1 => Some("BT.601 Full Range"),
        _ => None,
    }
}
