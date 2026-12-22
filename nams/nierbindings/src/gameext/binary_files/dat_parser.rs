//! The `.dat` archive.
//!
//! A `.dat` is the engine's container format. It stores a set of files behind a header of tables
//! that record the offset, extension, name and size of every file, followed by a hash table over
//! the names. The engine loads an archive into memory unchanged and returns pointers into it. A file
//! is addressed by name, or as the n-th file of an extension, and is searched in the `.dat` first
//! and then in the `.dtt` loaded with it, which holds the data placed in video memory. Objects,
//! grids and rooms are shipped as such pairs.
//!
//! ```text
//!   DAT\0 count │ offsets │ extensions │ names │ sizes │ name hashes │ file 0 │ file 1 │ …
//!
//!   em1000.dat   em1000.wta  em1000_0000.mot  em1000AtkInfo.csv  em1000.bnk  …
//!   em1000.dtt   em1000.wmb  em1000.wtp
//! ```
//!
//! NAMS rebuilds an archive byte for byte with a file replaced or added. A sound area reaches a
//! room's `.dat` this way.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::slice;

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::scenestate::crc32;
use crate::gameext::wmb_parser::Wmb3;

const DAT_MAGIC: &[u8; 4] = b"DAT\0";

const HEADER_SIZE: usize = 32;
const TOTAL_ALIGN: usize = 16;
/// The name table stores 16-bit positions and marks an empty bucket with 0xFFFF.
const MAX_FILE_COUNT: usize = 0xfffe;
const MAX_DATA_ALIGN: usize = 4096;

/// Whether `a` and `b` hold the same bytes, ASCII letters matching in either case.
const fn bytes_eq_ignore_case(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if !a[i].eq_ignore_ascii_case(&b[i]) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `name` is `wanted`, compared as sub-file lookups compare names: ASCII letters match in
/// either case.
const fn name_eq(name: &str, wanted: &str) -> bool {
    bytes_eq_ignore_case(name.as_bytes(), wanted.as_bytes())
}

/// Whether `name` ends with `suffix`, ASCII letters matching in either case.
const fn name_ends_with(name: &str, suffix: &str) -> bool {
    let (name, suffix) = (name.as_bytes(), suffix.as_bytes());
    match name.len().checked_sub(suffix.len()) {
        Some(start) => bytes_eq_ignore_case(name.split_at(start).1, suffix),
        None => false,
    }
}

/// A name a file in an archive can carry: not empty, ASCII, no NUL.
const fn is_valid_name(name: &str) -> bool {
    let name = name.as_bytes();
    let mut i = 0;
    while i < name.len() {
        if !name[i].is_ascii() || name[i] == 0 {
            return false;
        }
        i += 1;
    }
    !name.is_empty()
}

/// Whether `count` records of `size` bytes from `at` lie inside `len` bytes.
const fn table_fits(len: usize, at: usize, count: usize, size: usize) -> bool {
    match count.checked_mul(size) {
        Some(bytes) => match at.checked_add(bytes) {
            Some(end) => end <= len,
            None => false,
        },
        None => false,
    }
}

/// Where the last of the offset, size and name tables of the archive starting `head` ends.
const fn tables_end(head: &[u8]) -> Option<usize> {
    let r = Reader::new(head);
    let (Some(magic), Some(count), Some(offsets_at), Some(names_at), Some(sizes_at)) =
        (r.u32_at(0), r.u32_at(4), r.u32_at(8), r.u32_at(16), r.u32_at(20))
    else {
        return None;
    };
    if magic != u32::from_le_bytes(*DAT_MAGIC) {
        return None;
    }
    let Some(name_length) = r.u32_at(names_at as usize) else {
        return None;
    };
    let count = count as usize;
    let (Some(words), Some(names)) = (count.checked_mul(4), count.checked_mul(name_length as usize))
    else {
        return None;
    };
    let (Some(offsets_end), Some(sizes_end), Some(names_start)) = (
        (offsets_at as usize).checked_add(words),
        (sizes_at as usize).checked_add(words),
        (names_at as usize).checked_add(4),
    ) else {
        return None;
    };
    let Some(names_end) = names_start.checked_add(names) else {
        return None;
    };
    let mut end = offsets_end;
    if sizes_end > end {
        end = sizes_end;
    }
    if names_end > end {
        end = names_end;
    }
    Some(end)
}

/// Directory metadata and borrowed bytes for one file inside a [`DatArchive`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatEntryMeta<'a> {
    pub name: &'a str,
    pub offset: u32,
    pub size: u32,
    pub bytes: &'a [u8],
}

/// A read-only view of an archive in borrowed bytes; names, offsets and sizes are read from its
/// tables in place.
#[derive(Clone, Copy)]
pub struct DatArchive<'a> {
    data: &'a [u8],
    count: usize,
    offsets_at: usize,
    sizes_at: usize,
    /// Where the first name starts, past the name length.
    names_at: usize,
    name_length: usize,
}

impl<'a> DatArchive<'a> {
    /// The archive in `data`; `None` when `data` is not one, one of its tables reaches past it, or
    /// a name is not UTF-8.
    pub const fn parse(data: &'a [u8]) -> Option<Self> {
        let r = Reader::new(data);
        let Some(magic) = r.u32_at(0) else {
            return None;
        };
        if magic != u32::from_le_bytes(*DAT_MAGIC) {
            return None;
        }
        let (Some(count), Some(offsets_at), Some(names_at), Some(sizes_at)) =
            (r.u32_at(4), r.u32_at(8), r.u32_at(16), r.u32_at(20))
        else {
            return None;
        };
        let Some(name_length) = r.u32_at(names_at as usize) else {
            return None;
        };
        let archive = Self {
            data,
            count: count as usize,
            offsets_at: offsets_at as usize,
            sizes_at: sizes_at as usize,
            names_at: names_at as usize + 4,
            name_length: name_length as usize,
        };
        let len = data.len();
        if !table_fits(len, archive.offsets_at, archive.count, 4)
            || !table_fits(len, archive.sizes_at, archive.count, 4)
            || !table_fits(len, archive.names_at, archive.count, archive.name_length)
        {
            return None;
        }
        let mut index = 0;
        while index < archive.count {
            if archive.name(index).is_none() {
                return None;
            }
            index += 1;
        }
        Some(archive)
    }

    /// The header and tables of the archive `read(len)` returns the first `len` bytes of, without
    /// the files: up to the name length first, then up to the end of the last table.
    pub fn read_tables(mut read: impl FnMut(usize) -> Option<Vec<u8>>) -> Option<Vec<u8>> {
        let header = read(HEADER_SIZE)?;
        let names_at = Reader::new(&header).u32_at(16)? as usize;
        let head = read(names_at.checked_add(4)?.max(HEADER_SIZE))?;
        let end = tables_end(&head)?;
        let tables = if end <= head.len() { head } else { read(end)? };
        DatArchive::parse(&tables).is_some().then_some(tables)
    }

    /// The extension of every file of the archive `head` starts, in table order; `None` when the
    /// extension table reaches past `head`.
    pub fn extensions(head: &[u8]) -> Option<Vec<&str>> {
        let r = Reader::new(head);
        if r.u32_at(0)? != u32::from_le_bytes(*DAT_MAGIC) {
            return None;
        }
        let count = r.u32_at(4)? as usize;
        let at = r.u32_at(12)? as usize;
        if !table_fits(head.len(), at, count, 4) {
            return None;
        }
        (0..count).map(|index| r.cstr_at(at + index * 4, 4)).collect()
    }

    /// The file names in table order.
    pub fn file_names(&self) -> impl ExactSizeIterator<Item = &'a str> + 'a {
        let archive = *self;
        (0..self.count).map(move |index| archive.name(index).unwrap_or_default())
    }

    /// Directory entries with name, offset, size and bounded bytes in table order.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = DatEntryMeta<'a>> + 'a {
        let archive = *self;
        (0..self.count).map(move |index| {
            let r = Reader::new(archive.data);
            let name = archive.name(index).unwrap_or_default();
            let offset = r.u32_at(archive.offsets_at + index * 4).unwrap_or(0);
            let size = r.u32_at(archive.sizes_at + index * 4).unwrap_or(0);
            let bytes = archive.file_bytes_at(index).unwrap_or_default();
            DatEntryMeta {
                name,
                offset,
                size,
                bytes,
            }
        })
    }

    /// The first file named `name`, ASCII letters matching in either case.
    pub const fn file_bytes(&self, name: &str) -> Option<&'a [u8]> {
        let mut index = 0;
        while index < self.count {
            match self.name(index) {
                Some(file) if name_eq(file, name) => return self.file_bytes_at(index),
                _ => {}
            }
            index += 1;
        }
        None
    }

    /// The first file whose name ends in `.wmb`, ASCII letters matching in either case, as many bytes as the size table records; `None` when there is none or its data reaches past the archive.
    pub const fn wmb_bytes(&self) -> Option<&'a [u8]> {
        let mut index = 0;
        while index < self.count {
            match self.name(index) {
                Some(file) if name_ends_with(file, ".wmb") => return self.file_bytes_at(index),
                _ => {}
            }
            index += 1;
        }
        None
    }

    /// The file whose data starts `offset` bytes into the archive, as many bytes as the size table
    /// records; also inside the archives it holds, at most `depth` levels down. `None` when no
    /// file starts there.
    pub fn file_at(&self, offset: usize, depth: u32) -> Option<&'a [u8]> {
        let (start, bytes) = self.file_containing(offset)?;
        if start == offset {
            return Some(bytes);
        }
        DatArchive::parse(bytes)?.file_at(offset.checked_sub(start)?, depth.checked_sub(1)?)
    }

    /// The file whose bytes hold `offset`, with where it starts.
    fn file_containing(&self, offset: usize) -> Option<(usize, &'a [u8])> {
        (0..self.count).find_map(|index| {
            let start = Reader::new(self.data).u32_at(self.offsets_at + index * 4)? as usize;
            let bytes = self.file_bytes_at(index)?;
            (offset >= start && offset - start < bytes.len()).then_some((start, bytes))
        })
    }

    /// The name of file `index`.
    const fn name(&self, index: usize) -> Option<&'a str> {
        if index >= self.count {
            return None;
        }
        Reader::new(self.data).cstr_at(self.names_at + index * self.name_length, self.name_length)
    }

    /// The bytes of file `index`, as many as the size table records.
    const fn file_bytes_at(&self, index: usize) -> Option<&'a [u8]> {
        if index >= self.count {
            return None;
        }
        let r = Reader::new(self.data);
        let (Some(start), Some(size)) = (
            r.u32_at(self.offsets_at + index * 4),
            r.u32_at(self.sizes_at + index * 4),
        ) else {
            return None;
        };
        r.bytes_at(start as usize, size as usize)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatError {
    TooSmall,
    BadMagic,
    Truncated(&'static str),
    /// A name that is empty, holds a NUL or a byte outside ASCII.
    BadName(String),
    /// More files than the name table's 16-bit positions reach.
    TooManyFiles(usize),
    /// An archive past the 4 GiB its 32-bit offsets reach.
    TooLarge,
    /// A data alignment that is not a power of two up to 4096.
    BadAlign(usize),
    /// Files whose sizes add up to more than the archive holds, so some of them overlap.
    Overlapping,
}

impl core::fmt::Display for DatError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DatError::TooSmall => write!(f, "buffer smaller than DAT header"),
            DatError::BadMagic => write!(f, "missing DAT\\0 magic"),
            DatError::Truncated(what) => write!(f, "truncated DAT: {what}"),
            DatError::BadName(name) => write!(f, "invalid file name: {name:?}"),
            DatError::TooManyFiles(count) => write!(f, "{count} files, at most 65534 fit"),
            DatError::TooLarge => write!(f, "archive larger than 4 GiB"),
            DatError::BadAlign(align) => write!(f, "invalid data alignment {align}"),
            DatError::Overlapping => write!(f, "file data adds up to more than the archive"),
        }
    }
}

impl std::error::Error for DatError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatEntry {
    pub name: String,
    pub data: Vec<u8>,
}

/// Owned, editable DAT image: parse -> mutate -> [`DatImage::build`].
///
/// [`DatArchive`] stays the zero-copy read-only view over a borrowed buffer;
/// this is the counterpart used when the archive has to be rebuilt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DatImage {
    pub entries: Vec<DatEntry>,
    pub data_align: usize,
    pub total_size: Option<usize>,
}

pub const DEFAULT_DATA_ALIGN: usize = 16;

const fn align_up(value: usize, align: usize) -> usize {
    value.div_ceil(align) * align
}

/// `max(24, 32 - bitlen(n))`, where a single-entry archive counts as two.
const fn pre_hash_shift(count: usize) -> u32 {
    let n = if count <= 1 { count + 1 } else { count } as u32;
    let shift = 32 - (u32::BITS - n.leading_zeros());
    if shift > 24 { shift } else { 24 }
}

fn name_hash(name: &str) -> u32 {
    crc32(&name.to_ascii_lowercase()) & 0x7fff_ffff
}

impl DatImage {
    /// Copies every file of a `.dat` archive with its name, keeps the archive's size and detects the alignment its files are laid out at (4, 16, 32, 2048 or 4096 bytes); `Err` when it is under 32 bytes, lacks the `DAT\0` magic, a table, name or file reaches past the end, a name is not UTF-8, or the file sizes add up to more than the archive.
    pub fn parse(data: &[u8]) -> Result<Self, DatError> {
        if data.len() < HEADER_SIZE {
            return Err(DatError::TooSmall);
        }
        if data.get(0..4) != Some(DAT_MAGIC.as_slice()) {
            return Err(DatError::BadMagic);
        }

        let r = Reader::new(data);
        let count = r.u32_at(4).ok_or(DatError::Truncated("file count"))? as usize;
        if count == 0 {
            return Ok(Self {
                entries: Vec::new(),
                data_align: DEFAULT_DATA_ALIGN,
                total_size: Some(data.len()),
            });
        }

        let offsets_at = r.u32_at(8).ok_or(DatError::Truncated("offsets ptr"))? as usize;
        let names_at = r.u32_at(16).ok_or(DatError::Truncated("names ptr"))? as usize;
        let sizes_at = r.u32_at(20).ok_or(DatError::Truncated("sizes ptr"))? as usize;
        let hashmap_at = r.u32_at(24).ok_or(DatError::Truncated("hashmap ptr"))? as usize;

        let name_length = r
            .u32_at(names_at)
            .ok_or(DatError::Truncated("name length"))? as usize;
        let names_start = names_at + 4;

        // The tables are read in full before anything is sized from the count.
        let offsets = r
            .u32s_at(offsets_at, count)
            .ok_or(DatError::Truncated("file offset"))?;
        let sizes = r
            .u32s_at(sizes_at, count)
            .ok_or(DatError::Truncated("file size"))?;
        let names_fit = count
            .checked_mul(name_length)
            .and_then(|len| len.checked_add(names_start))
            .is_some_and(|end| end <= data.len());
        if !names_fit {
            return Err(DatError::Truncated("file name"));
        }

        let mut entries = Vec::with_capacity(count);
        let mut copied = 0usize;
        for (i, (&offset, &size)) in offsets.iter().zip(&sizes).enumerate() {
            let (offset, size) = (offset as usize, size as usize);
            copied += size;
            if copied > data.len() {
                return Err(DatError::Overlapping);
            }

            let name_start = names_start + i * name_length;
            let raw = data
                .get(name_start..name_start + name_length)
                .ok_or(DatError::Truncated("file name"))?;
            let end = raw.iter().position(|&b| b == 0).unwrap_or(name_length);
            let name = std::str::from_utf8(&raw[..end]).map_err(|_| {
                DatError::BadName(String::from_utf8_lossy(&raw[..end]).into_owned())
            })?;

            let bytes = data
                .get(offset..offset + size)
                .ok_or(DatError::Truncated("file data"))?;

            entries.push(DatEntry {
                name: name.to_owned(),
                data: bytes.to_vec(),
            });
        }

        let bucket_count = {
            let buckets_at = r.u32_at(hashmap_at + 4).unwrap_or(16) as usize;
            let hashes_at = r.u32_at(hashmap_at + 8).unwrap_or(16) as usize;
            hashes_at.saturating_sub(buckets_at) / 2
        };
        let hashmap_end = hashmap_at + 16 + bucket_count * 2 + count * 4 + count * 2;
        let first_offset = offsets.first().copied().unwrap_or(0) as usize;
        let data_align = [4usize, 16, 32, 2048, 4096]
            .into_iter()
            .find(|&align| {
                let mut cursor = hashmap_end;
                entries.iter().zip(&offsets).all(|(entry, &expected)| {
                    cursor = align_up(cursor, align);
                    let hit = cursor == expected as usize;
                    cursor += entry.data.len();
                    hit
                })
            })
            .unwrap_or(if first_offset % 32 == 0 {
                32
            } else if first_offset % 16 == 0 {
                16
            } else {
                4
            });

        Ok(Self {
            entries,
            data_align,
            total_size: Some(data.len()),
        })
    }

    /// Serialize back into a DAT image.
    ///
    /// Reproduces the game's layout exactly: file data is 16-byte aligned, the
    /// total length is rounded up to 16, and the name-lookup table buckets by
    /// `hash >> pre_hash_shift` with a stable tie-break on the original index.
    pub fn build(&self) -> Result<Vec<u8>, DatError> {
        let count = self.entries.len();
        if count > MAX_FILE_COUNT {
            return Err(DatError::TooManyFiles(count));
        }
        let data_align = match self.data_align {
            0 => DEFAULT_DATA_ALIGN,
            align if align.is_power_of_two() && align <= MAX_DATA_ALIGN => align,
            align => return Err(DatError::BadAlign(align)),
        };
        if let Some(entry) = self.entries.iter().find(|e| !is_valid_name(&e.name)) {
            return Err(DatError::BadName(entry.name.clone()));
        }

        if count == 0 {
            // An empty archive still carries a full header: the three table
            // pointers collapse onto the name-length slot, and a minimal hash
            // map (shift 31 -> a single empty bucket) follows it.
            let total = self.total_size.unwrap_or(64).max(64);
            if u32::try_from(total).is_err() {
                return Err(DatError::TooLarge);
            }
            let mut buf = vec![0u8; total];
            Patch::new(&mut buf)
                .bytes(0, DAT_MAGIC)
                .u32(4, 0)
                .u32(8, 32)
                .u32(12, 32)
                .u32(16, 32)
                .u32(20, 36)
                .u32(24, 36)
                .u32(32, 4)
                .u32(36, 31)
                .u32(40, 16)
                .u32(44, 18)
                .u32(48, 18)
                .u16(52, 0xffff);
            return Ok(buf);
        }

        // Three extension bytes and a NUL per file.
        let extensions: Vec<[u8; 4]> = self
            .entries
            .iter()
            .map(|entry| {
                let mut ext = [0u8; 4];
                if let Some((_, e)) = entry.name.rsplit_once('.') {
                    let e = &e.as_bytes()[..e.len().min(3)];
                    ext[..e.len()].copy_from_slice(e);
                }
                ext
            })
            .collect();
        let extensions_size = count * 4;

        let name_length = self
            .entries
            .iter()
            .map(|e| e.name.len() + 1)
            .max()
            .unwrap_or(1);

        let offsets_at = HEADER_SIZE;
        let extensions_at = offsets_at + count * 4;
        let names_at = extensions_at + extensions_size;
        let sizes_at = align_up(names_at + 4 + count * name_length, 4);
        let hashmap_at = sizes_at + count * 4;

        let shift = pre_hash_shift(count);
        let bucket_count = 1usize << (31 - shift);
        let hashes: Vec<u32> = self.entries.iter().map(|e| name_hash(&e.name)).collect();

        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by_key(|&i| (hashes[i] >> shift, i));

        let mut buckets = vec![0xffff_u16; bucket_count];
        for (position, &i) in order.iter().enumerate() {
            let bucket = (hashes[i] >> shift) as usize;
            if buckets[bucket] == 0xffff {
                buckets[bucket] = position as u16;
            }
        }
        let hashmap_size = 16 + bucket_count * 2 + count * 4 + count * 2;

        let mut offsets = Vec::with_capacity(count);
        let mut cursor = hashmap_at + hashmap_size;
        for entry in &self.entries {
            cursor = align_up(cursor, data_align);
            offsets.push(cursor);
            cursor += entry.data.len();
        }

        let total = match self.total_size {
            Some(size) if size >= cursor => align_up(size, TOTAL_ALIGN),
            _ => align_up(cursor, core::cmp::max(TOTAL_ALIGN, data_align)),
        };
        // Every table position, offset and size below lies inside `total`, so they fit as well.
        if u32::try_from(total).is_err() {
            return Err(DatError::TooLarge);
        }
        let mut buf = vec![0u8; total];

        let mut p = Patch::new(&mut buf);
        p.bytes(0, DAT_MAGIC)
            .u32(4, count as u32)
            .u32(8, offsets_at as u32)
            .u32(12, extensions_at as u32)
            .u32(16, names_at as u32)
            .u32(20, sizes_at as u32)
            .u32(24, hashmap_at as u32)
            .u32(names_at, name_length as u32)
            .u32(hashmap_at, shift)
            .u32(hashmap_at + 4, 16)
            .u32(hashmap_at + 8, (16 + bucket_count * 2) as u32)
            .u32(hashmap_at + 12, (16 + bucket_count * 2 + count * 4) as u32);

        for (i, &offset) in offsets.iter().enumerate() {
            p.u32(offsets_at + i * 4, offset as u32);
        }

        let mut cursor = extensions_at;
        for ext in &extensions {
            p.bytes(cursor, ext);
            cursor += ext.len();
        }

        for (i, entry) in self.entries.iter().enumerate() {
            p.bytes(names_at + 4 + i * name_length, entry.name.as_bytes())
                .u32(sizes_at + i * 4, entry.data.len() as u32);
        }

        let mut cursor = hashmap_at + 16;
        for &bucket in &buckets {
            p.u16(cursor, bucket);
            cursor += 2;
        }
        for &i in &order {
            p.u32(cursor, hashes[i]);
            cursor += 4;
        }
        for &i in &order {
            p.u16(cursor, i as u16);
            cursor += 2;
        }

        for (entry, &offset) in self.entries.iter().zip(&offsets) {
            p.bytes(offset, &entry.data);
        }

        Ok(buf)
    }

    /// The first file named `name`, ASCII letters matching in either case.
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.entries
            .iter()
            .find(|e| name_eq(&e.name, name))
            .map(|e| e.data.as_slice())
    }

    /// The bytes of the first file named `name`, ASCII letters matching in either case, to change in place; `None` when there is none.
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Vec<u8>> {
        self.entries
            .iter_mut()
            .find(|e| name_eq(&e.name, name))
            .map(|e| &mut e.data)
    }

    /// Replace the bytes of the first file named `name`, ASCII letters matching in either case,
    /// or append a new file.
    pub fn set(&mut self, name: &str, data: Vec<u8>) {
        match self.entries.iter_mut().find(|e| name_eq(&e.name, name)) {
            Some(entry) => entry.data = data,
            None => self.entries.push(DatEntry {
                name: name.to_string(),
                data,
            }),
        }
    }

    /// The first file whose name ends with `suffix`, ASCII letters matching in either case; `None` when there is none.
    pub fn find_suffix(&self, suffix: &str) -> Option<&DatEntry> {
        self.entries
            .iter()
            .find(|e| name_ends_with(&e.name, suffix))
    }
}

/// The mesh group names of the `.wmb` in the archive.
///
/// # Safety
/// Every offset the archive's `.wmb` holds stays inside the `.wmb`.
pub unsafe fn outfit_mesh_names(dat_bytes: &[u8]) -> Option<Vec<String>> {
    let archive = DatArchive::parse(dat_bytes)?;
    let wmb = archive.wmb_bytes()?;
    // SAFETY: the start of the archive's `.wmb`, whose offsets the caller vouches for.
    let parsed = unsafe { Wmb3::parse(wmb.as_ptr()) }?;
    Some(
        parsed
            .mesh_group_names()
            .into_iter()
            .map(|s| s.to_string())
            .collect(),
    )
}

/// Recovers the byte length of an in-memory DAT image from its own header tables and returns it
/// as a slice that ends with its last file. Every table access is bounds checked and hard limits
/// reject corrupted headers before a slice is formed.
///
/// # Safety
/// `ptr` is the start of a DAT image that stays alive and unchanged for `'a`, and the image's
/// header tables describe its allocation: the tables and every file they list lie inside it.
pub unsafe fn read_dat_buffer<'a>(ptr: *const u8) -> Option<&'a [u8]> {
    const MAX_FILES: usize = 4096;
    const MAX_TOTAL: usize = 64 * 1024 * 1024;
    if ptr.is_null() {
        return None;
    }
    // SAFETY: the caller vouches for an image whose allocation holds its header.
    let header = unsafe { slice::from_raw_parts(ptr, HEADER_SIZE) };
    if header.get(0..4) != Some(DAT_MAGIC.as_slice()) {
        return None;
    }
    let h = Reader::new(header);
    let count = h.u32_at(4)? as usize;
    if count == 0 || count > MAX_FILES {
        return None;
    }
    let offsets_at = h.u32_at(8)? as usize;
    let sizes_at = h.u32_at(20)? as usize;
    let tables_end = offsets_at.max(sizes_at).checked_add(count * 4)?;
    if tables_end > MAX_TOTAL {
        return None;
    }
    // SAFETY: the caller vouches that the header's tables lie inside the allocation.
    let tables = unsafe { slice::from_raw_parts(ptr, tables_end) };
    let t = Reader::new(tables);
    let mut end = tables_end;
    for i in 0..count {
        let offset = t.u32_at(offsets_at + i * 4)? as usize;
        let size = t.u32_at(sizes_at + i * 4)? as usize;
        end = end.max(offset.checked_add(size)?);
    }
    if end > MAX_TOTAL {
        return None;
    }
    // SAFETY: the caller vouches that every file the tables list lies inside the allocation.
    Some(unsafe { slice::from_raw_parts(ptr, end) })
}
