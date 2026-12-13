//! The texture bank: WTB, WTA and WTP.
//!
//! A texture bank is a table of textures in front of their DDS images. In a `.wtb` the table and
//! the images share one file. For an object the table is the `.wta` in the `.dat` and the images are
//! the `.wtp` in the `.dtt`, the half of the pair that goes to video memory. Each entry records
//! where its image lies, how it is to be interpreted and, when it has one, the id by which materials
//! refer to it. When an object's archives load, the texture resource manager creates one GPU texture
//! per entry and registers the id in a lookup table shared by every loaded bank. NAMS reads a bank
//! to name the file a loaded texture came from.
//!
//! ```text
//!   em1000.dat ── em1000.wta   WTB\0 │ offsets │ sizes │ flags │ ids │ formats
//!   em1000.dtt ── em1000.wtp   DDS 0 │ DDS 1 │ …
//!
//!   bank entry ──► GPU texture ──► lookup table by id ◄── material
//! ```
#![deny(
    unsafe_code,
    clippy::undocumented_unsafe_blocks,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::unwrap_in_result,
    clippy::get_unwrap
)]

use std::ops::Range;

use crate::bindings::Hw::Texture::Request::DxgiFormat;
use crate::bindings::Hw::Texture::{WTBHeader, WTBTextureInfo};
use crate::gameext::bytes::Reader;

pub const WTB_MAGIC: [u8; 4] = *b"WTB\0";

/// Per-texture flag bits.
///
/// Confirmed values (Hw::cTextureResource::LoadFromWTB decodes these):
///   - bit 5  (`HAS_TEXTURE_ID`): gates reading from the textureIdx array
///   - bit 25 (`USE_EXTERNAL_FORMAT`): take the DXGI format from the `WTBTextureInfo` block
///   - bit 26 (`IS_SRGB`):        BuildContentTextureFromDds promotes the format to its
///     _SRGB sibling (BC1/BC2/BC3/BC7/RGBA8/BGRA8/BGRX8)
///   - bit 27/28/29:              select the format class (`request.format` 4/3/1, default 2)
///   - bit 31 (`CUBE_MAP`):       cube map
///
/// Example real-world compound flags from nier2blender:
///   `0x26000020` = sRGB, external format  (bits 5, 25, 26, 29)
///   `0x22000020` = linear                 (bits 5, 25, 29)
pub mod flags {
    pub const DUMMY_MASK: u32 = 0x3;
    /// Inverted into `TextureLoadRequest::m_bFlagBit1Clear`; the DX11 loader does not read it.
    pub const BIT_1: u32 = 1 << 1;
    pub const HAS_TEXTURE_ID: u32 = 1 << 5;
    /// Registers the texture in the secondary variant list; lookups prefer the default one.
    pub const SECONDARY_VARIANT_LIST: u32 = 1 << 6;
    /// Copied into `TextureLoadRequest::m_uFlagBit30`; the DX11 loader does not read it.
    pub const BIT_30: u32 = 1 << 30;
    pub const USE_EXTERNAL_FORMAT: u32 = 1 << 25;
    pub const IS_SRGB: u32 = 1 << 26;
    pub const FORMAT_CLASS_4: u32 = 1 << 27;
    pub const FORMAT_CLASS_3: u32 = 1 << 28;
    pub const FORMAT_CLASS_1: u32 = 1 << 29;
    pub const CUBE_MAP: u32 = 1 << 31;
}

/// Length of a WTB or WTA header. Its fields follow; every table offset counts from the start of
/// the file, and each table holds one `u32` per texture.
const HEADER_LEN: usize = 0x20;
/// Version; from [`INFO_ARRAY_VERSION`] on the info blocks are an array.
const VERSION_AT: usize = 0x4;
/// Number of textures.
const COUNT_AT: usize = 0x8;
/// Table of where each DDS image starts in the payload.
const OFFSETS_AT: usize = 0xc;
/// Table of each image's length.
const SIZES_AT: usize = 0x10;
/// Table of each texture's [`flags`].
const FLAGS_AT: usize = 0x14;
/// Table of the id each texture registers under; 0 when the file has none.
const IDS_AT: usize = 0x18;
/// The info blocks, or the table of their offsets before [`INFO_ARRAY_VERSION`]; 0 when the file
/// has none.
const INFOS_AT: usize = 0x1c;
/// Length of one texture info block.
const INFO_LEN: usize = 0x14;
/// Version from which the info blocks are an array; earlier files keep a table of their offsets.
const INFO_ARRAY_VERSION: i32 = 3;
/// More textures than any bank holds; a header naming more is taken as broken.
const MAX_TEXTURES: u32 = 0x1_0000;

const _: () = assert!(size_of::<WTBHeader>() == HEADER_LEN);
const _: () = assert!(size_of::<WTBTextureInfo>() == INFO_LEN);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WtbError {
    TooSmall,
    BadMagic,
    OutOfBounds,
}

impl core::fmt::Display for WtbError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            WtbError::TooSmall => write!(f, "buffer smaller than WTB header"),
            WtbError::BadMagic => write!(f, "missing WTB\\0 magic"),
            WtbError::OutOfBounds => write!(f, "a table, info block or image lies past the data"),
        }
    }
}

impl std::error::Error for WtbError {}

/// The table of a WTB or WTA over the bytes that hold it. Every read is checked against those
/// bytes, so a header naming tables past their end reads nothing.
#[derive(Clone, Copy)]
pub struct WtbView<'a> {
    bytes: &'a [u8],
    version: i32,
    count: u32,
    offsets: usize,
    sizes: usize,
    flags: usize,
    ids: Option<usize>,
    infos: Option<usize>,
}

impl<'a> WtbView<'a> {
    /// The table in `bytes`, the whole file. Fails without the magic, or when a table or an info
    /// block does not fit for the header's texture count.
    pub fn new(bytes: &'a [u8]) -> Result<Self, WtbError> {
        let view = Self::header(bytes)?;
        if view.tables_end()? > bytes.len() || view.infos_end()? > bytes.len() {
            return Err(WtbError::OutOfBounds);
        }
        Ok(view)
    }

    /// The version in the header; from 3 on the info blocks lie in one array, before it behind a table of their offsets.
    pub fn version(&self) -> i32 {
        self.version
    }

    /// The number of textures the header gives, at most 65536.
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Whether the file has an id table.
    pub fn has_ids(&self) -> bool {
        self.ids.is_some()
    }

    /// The [`flags`] bits of texture `index`, `None` when `index` is past the last texture.
    pub fn flags(&self, index: u32) -> Option<u32> {
        self.table_entry(Some(self.flags), index)
    }

    /// The raw id-table entry of texture `index`; None when the file has no id table. The loader
    /// reads it only for textures whose flags carry `HAS_TEXTURE_ID`: see [`Self::registered_id`].
    pub fn id(&self, index: u32) -> Option<u32> {
        self.table_entry(self.ids, index)
    }

    /// The id texture `index` registers under: its id-table entry when its flags carry
    /// `HAS_TEXTURE_ID`; a texture without the flag registers under no id.
    pub fn registered_id(&self, index: u32) -> Option<u32> {
        (self.flags(index)? & flags::HAS_TEXTURE_ID != 0)
            .then(|| self.id(index))
            .flatten()
    }

    /// Where the image of texture `index` lies in the payload.
    pub fn image(&self, index: u32) -> Option<Range<usize>> {
        let start = usize::try_from(self.table_entry(Some(self.offsets), index)?).ok()?;
        let size = usize::try_from(self.table_entry(Some(self.sizes), index)?).ok()?;
        Some(start..start.checked_add(size)?)
    }

    /// A copy of the info block of texture `index`; None when the file has none.
    #[allow(unsafe_code, reason = "the format's constructor is unsafe for every raw value")]
    pub fn info_value(&self, index: u32) -> Option<WTBTextureInfo> {
        let start = self.info_start(index)?;
        let block = Reader::new(self.bytes.get(start..start.checked_add(INFO_LEN)?)?);
        let format = block.u32_at(0x0)?;
        Some(WTBTextureInfo {
            // SAFETY: `c_enum!` makes `DxgiFormat` a `#[repr(C)]` struct over a `u32`, not a Rust
            // enum, so every `u32` is a valid value; a format no variant names stays such a value.
            format: unsafe { DxgiFormat::from_repr(format) },
            resourceDimension: block.u32_at(0x4)?,
            miscFlag: block.u32_at(0x8)?,
            arraySize: block.u32_at(0xc)?,
            miscFlags2: block.u32_at(0x10)?,
        })
    }

    fn header(bytes: &'a [u8]) -> Result<Self, WtbError> {
        if bytes.len() < HEADER_LEN {
            return Err(WtbError::TooSmall);
        }
        let reader = Reader::new(bytes);
        if reader.bytes_at(0, WTB_MAGIC.len()) != Some(WTB_MAGIC.as_slice()) {
            return Err(WtbError::BadMagic);
        }
        let offset = |at| {
            let value = reader.u32_at(at).ok_or(WtbError::TooSmall)?;
            usize::try_from(value).map_err(|_| WtbError::OutOfBounds)
        };
        let optional = |at| offset(at).map(|value| (value != 0).then_some(value));
        let count = reader
            .i32_at(COUNT_AT)
            .and_then(|count| u32::try_from(count).ok())
            .filter(|&count| count <= MAX_TEXTURES)
            .ok_or(WtbError::OutOfBounds)?;
        Ok(Self {
            bytes,
            version: reader.i32_at(VERSION_AT).ok_or(WtbError::TooSmall)?,
            count,
            offsets: offset(OFFSETS_AT)?,
            sizes: offset(SIZES_AT)?,
            flags: offset(FLAGS_AT)?,
            ids: optional(IDS_AT)?,
            infos: optional(INFOS_AT)?,
        })
    }

    fn infos_are_array(&self) -> bool {
        self.version >= INFO_ARRAY_VERSION
    }

    /// The end of the furthest table the header names.
    fn tables_end(&self) -> Result<usize, WtbError> {
        let table_len = self.span(4)?;
        let info_table = self.infos.filter(|_| !self.infos_are_array());
        let tables = [
            Some(self.offsets),
            Some(self.sizes),
            Some(self.flags),
            self.ids,
            info_table,
        ];
        let mut end = HEADER_LEN;
        for table in tables.into_iter().flatten() {
            end = end.max(table.checked_add(table_len).ok_or(WtbError::OutOfBounds)?);
        }
        Ok(end)
    }

    /// The end of the furthest info block; reads the offset table when the file keeps one.
    fn infos_end(&self) -> Result<usize, WtbError> {
        let Some(infos) = self.infos else {
            return Ok(HEADER_LEN);
        };
        if self.infos_are_array() {
            return infos
                .checked_add(self.span(INFO_LEN)?)
                .ok_or(WtbError::OutOfBounds);
        }
        let mut end = HEADER_LEN;
        for index in 0..self.count {
            let start = self.info_start(index).ok_or(WtbError::OutOfBounds)?;
            end = end.max(start.checked_add(INFO_LEN).ok_or(WtbError::OutOfBounds)?);
        }
        Ok(end)
    }

    /// `per_texture` bytes for every texture.
    fn span(&self, per_texture: usize) -> Result<usize, WtbError> {
        usize::try_from(self.count)
            .ok()
            .and_then(|count| count.checked_mul(per_texture))
            .ok_or(WtbError::OutOfBounds)
    }

    fn info_start(&self, index: u32) -> Option<usize> {
        let infos = self.infos?;
        if index >= self.count {
            return None;
        }
        let index = usize::try_from(index).ok()?;
        if self.infos_are_array() {
            infos.checked_add(index.checked_mul(INFO_LEN)?)
        } else {
            let at = infos.checked_add(index.checked_mul(4)?)?;
            usize::try_from(Reader::new(self.bytes).u32_at(at)?).ok()
        }
    }

    fn table_entry(&self, table: Option<usize>, index: u32) -> Option<u32> {
        if index >= self.count {
            return None;
        }
        let at = table?.checked_add(usize::try_from(index).ok()?.checked_mul(4)?)?;
        Reader::new(self.bytes).u32_at(at)
    }
}

/// One texture of a bank, its image taken from the payload.
pub struct WtbTexture<'wtp> {
    pub index: u32,
    pub flags: u32,
    /// The id the texture registers under, 0 when it registers none.
    pub id: u32,
    /// A copy of the texture's info block, when the bank has them.
    pub info: Option<WTBTextureInfo>,
    /// The DDS image, header and pixels.
    pub dds_bytes: &'wtp [u8],
}

/// A bank's table, read from a slice that holds it.
pub struct WtbArchive<'wtb> {
    view: WtbView<'wtb>,
}

impl<'wtb> WtbArchive<'wtb> {
    /// Reads the table of a `.wtb` or `.wta`; `Err` when it is under 32 bytes, lacks the `WTB\0` magic, gives a negative or over-65536 texture count, or names a table or info block past the end.
    pub fn parse(wtb: &'wtb [u8]) -> Result<Self, WtbError> {
        WtbView::new(wtb).map(|view| Self { view })
    }

    /// The bank's table, to read single entries from.
    pub fn view(&self) -> WtbView<'wtb> {
        self.view
    }

    /// The number of textures in the bank.
    pub fn len(&self) -> u32 {
        self.view.count()
    }

    /// True when the bank holds no texture.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Each texture that registers under an id, as its position and that id, in file order.
    pub fn ids(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        (0..self.view.count()).filter_map(|index| Some((index, self.view.registered_id(index)?)))
    }

    /// Position of the texture registered under `id`, for naming which entry of a bank a runtime
    /// texture came from. Of several, the first on the default variant list, which lookups
    /// prefer, else the first on the secondary one.
    pub fn index_of_id(&self, id: u32) -> Option<u32> {
        let secondary = |index: u32| {
            self.view
                .flags(index)
                .is_some_and(|bits| bits & flags::SECONDARY_VARIANT_LIST != 0)
        };
        let matching = || {
            (0..self.view.count()).filter(move |&index| self.view.registered_id(index) == Some(id))
        };
        matching()
            .find(|&index| !secondary(index))
            .or_else(|| matching().next())
    }

    /// Texture `index`, its DDS bytes taken from `wtp` where the table says they lie.
    pub fn texture<'wtp>(&self, index: u32, wtp: &'wtp [u8]) -> Result<WtbTexture<'wtp>, WtbError> {
        let image = self.view.image(index).ok_or(WtbError::OutOfBounds)?;
        Ok(WtbTexture {
            index,
            flags: self.view.flags(index).ok_or(WtbError::OutOfBounds)?,
            id: self.view.registered_id(index).unwrap_or(0),
            info: self.view.info_value(index),
            dds_bytes: wtp.get(image).ok_or(WtbError::OutOfBounds)?,
        })
    }
}
