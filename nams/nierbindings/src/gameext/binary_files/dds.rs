//! DDS images, the pictures inside a texture bank.
//!
//! A DDS image is a header in front of its pixel data. The header gives the extent, the mip count
//! and a pixel format; a format the header cannot express is named in an extension after it, which
//! also gives the resource dimension and the array size. A bank entry flagged for an external
//! format takes that extension from its own info block instead. The pixel data holds every
//! subresource back to back: for each array slice, every mip from the largest down.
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

use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_A8_UNORM, DXGI_FORMAT_B5G5R5A1_UNORM, DXGI_FORMAT_B5G6R5_UNORM,
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, DXGI_FORMAT_B8G8R8X8_UNORM,
    DXGI_FORMAT_B8G8R8X8_UNORM_SRGB, DXGI_FORMAT_BC1_UNORM, DXGI_FORMAT_BC1_UNORM_SRGB,
    DXGI_FORMAT_BC2_UNORM, DXGI_FORMAT_BC2_UNORM_SRGB, DXGI_FORMAT_BC3_UNORM,
    DXGI_FORMAT_BC3_UNORM_SRGB, DXGI_FORMAT_BC4_SNORM, DXGI_FORMAT_BC4_UNORM,
    DXGI_FORMAT_BC5_SNORM, DXGI_FORMAT_BC5_UNORM, DXGI_FORMAT_BC7_UNORM,
    DXGI_FORMAT_BC7_UNORM_SRGB, DXGI_FORMAT_G8R8_G8B8_UNORM, DXGI_FORMAT_R8_UNORM,
    DXGI_FORMAT_R8G8_B8G8_UNORM, DXGI_FORMAT_R8G8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM,
    DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R16_FLOAT,
    DXGI_FORMAT_R16_UNORM, DXGI_FORMAT_R16G16_FLOAT, DXGI_FORMAT_R16G16_UNORM,
    DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R16G16B16A16_SNORM,
    DXGI_FORMAT_R16G16B16A16_UNORM, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32G32_FLOAT,
    DXGI_FORMAT_R32G32B32A32_FLOAT, DXGI_FORMAT_UNKNOWN,
};

use crate::bindings::Hw::Texture::WTBTextureInfo;
use crate::gameext::bytes::Reader;

const MAGIC: u32 = u32::from_le_bytes(*b"DDS ");
const FOURCC_DX10: u32 = u32::from_le_bytes(*b"DX10");
const HEADER_SIZE: u32 = 0x7c;
const PIXEL_FORMAT_SIZE: u32 = 0x20;

const HEADER_SIZE_AT: usize = 0x4;
const FLAGS_AT: usize = 0x8;
const HEIGHT_AT: usize = 0xc;
const WIDTH_AT: usize = 0x10;
const DEPTH_AT: usize = 0x18;
const MIP_COUNT_AT: usize = 0x1c;
const PIXEL_FORMAT_AT: usize = 0x4c;
const PF_FLAGS_AT: usize = 0x50;
const FOURCC_AT: usize = 0x54;
const BIT_COUNT_AT: usize = 0x58;
const RED_MASK_AT: usize = 0x5c;
const GREEN_MASK_AT: usize = 0x60;
const BLUE_MASK_AT: usize = 0x64;
const ALPHA_MASK_AT: usize = 0x68;
const CAPS2_AT: usize = 0x70;
const EXT_FORMAT_AT: usize = 0x80;
const EXT_DIMENSION_AT: usize = 0x84;
const EXT_MISC_AT: usize = 0x88;
const EXT_ARRAY_SIZE_AT: usize = 0x8c;
const DATA_AT: usize = 0x80;
const EXTENDED_DATA_AT: usize = 0x94;

const HAS_HEIGHT: u32 = 0x2;
const HAS_DEPTH: u32 = 0x80_0000;
const PF_ALPHA: u32 = 0x2;
const PF_FOURCC: u32 = 0x4;
const PF_RGB: u32 = 0x40;
const PF_LUMINANCE: u32 = 0x2_0000;
const CUBE_MAP: u32 = 0x200;
const ALL_FACES: u32 = 0xfe00;
const MISC_CUBE: u32 = 0x4;

const DIMENSION_1D: u32 = 2;
const DIMENSION_2D: u32 = 3;
const DIMENSION_3D: u32 = 4;

/// D3D11 limits; an image past them fails to create anyway, and staying under them keeps every
/// size computed here in range.
const MAX_EXTENT: u32 = 16384;
const MAX_VOLUME_EXTENT: u32 = 2048;
const MAX_ARRAY: u32 = 2048;
const MAX_MIPS: u32 = 15;

/// `?` for const fns.
macro_rules! get {
    ($result:expr) => {
        match $result {
            Ok(value) => value,
            Err(error) => return Err(error),
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DdsError {
    TooSmall,
    BadHeader,
    Unsupported,
    TooLarge,
    Truncated,
}

impl core::fmt::Display for DdsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            DdsError::TooSmall => "image smaller than a DDS header",
            DdsError::BadHeader => "not a DDS header",
            DdsError::Unsupported => "format or dimension that cannot be uploaded",
            DdsError::TooLarge => "extent, array size or mip count past the D3D11 limits",
            DdsError::Truncated => "pixel data shorter than the header describes",
        })
    }
}

impl std::error::Error for DdsError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dimension {
    Texture1D,
    Texture2D,
    Texture3D,
}

/// The extension's fields, from the image or from a bank entry's info block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extension {
    pub format: DXGI_FORMAT,
    pub dimension: u32,
    pub misc: u32,
    pub array_size: u32,
}

impl Extension {
    /// The extension a texture bank entry's info block holds, laid out as in a DDS file: format, resource dimension, misc flags and array size.
    pub const fn of_info(info: &WTBTextureInfo) -> Self {
        Self {
            format: DXGI_FORMAT(info.format.to_repr().cast_signed()),
            dimension: info.resourceDimension,
            misc: info.miscFlag,
            array_size: info.arraySize,
        }
    }
}

/// One mip of one array slice: the bytes D3D reads for it and its pitches.
#[derive(Debug, Clone, Copy)]
pub struct Subresource<'a> {
    pub data: &'a [u8],
    pub row_pitch: u32,
    pub slice_pitch: u32,
}

/// A DDS image whose every subresource lies inside its bytes, at pitches D3D reads in full:
/// `array_size` times `mip_levels` of them. Only [`DdsImage::parse`] makes one.
#[derive(Debug, Clone)]
pub struct DdsImage<'a> {
    dimension: Dimension,
    width: u32,
    height: u32,
    depth: u32,
    mip_levels: u32,
    array_size: u32,
    is_cube: bool,
    format: DXGI_FORMAT,
    subresources: Vec<Subresource<'a>>,
}

impl DdsImage<'_> {
    /// Whether the image is a 1D, 2D or 3D texture; a cube map is 2D.
    pub const fn dimension(&self) -> Dimension {
        self.dimension
    }

    /// The width of the largest mip in pixels.
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// The height of the largest mip in pixels, 1 for a 1D texture.
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// The depth of the largest mip in pixels, 1 unless the image is a 3D texture.
    pub const fn depth(&self) -> u32 {
        self.depth
    }

    /// The number of mips in each array slice, at least 1: a header that gives 0 counts as 1.
    pub const fn mip_levels(&self) -> u32 {
        self.mip_levels
    }

    /// Six per cube.
    pub const fn array_size(&self) -> u32 {
        self.array_size
    }

    /// True for a cube map, whose array size then counts six faces per cube.
    pub const fn is_cube(&self) -> bool {
        self.is_cube
    }

    /// The DXGI pixel format, from the bank entry's or the image's extension when there is one, otherwise from the header's pixel-format block.
    pub const fn format(&self) -> DXGI_FORMAT {
        self.format
    }

    /// Every mip of slice 0, then of slice 1, and so on.
    pub fn subresources(&self) -> &[Subresource<'_>] {
        &self.subresources
    }
}

#[derive(Clone, Copy)]
struct Shape {
    dimension: Dimension,
    width: u32,
    height: u32,
    depth: u32,
    array_size: u32,
    is_cube: bool,
    format: DXGI_FORMAT,
}

#[derive(Clone, Copy)]
enum Pitch {
    /// Bytes per 4x4 block.
    Block(u64),
    Bits(u64),
}

impl<'a> DdsImage<'a> {
    /// `image` is the whole DDS file. `external` is the bank entry's extension when its flags ask
    /// for one; otherwise the image's own extension or header describes it.
    pub fn parse(image: &'a [u8], external: Option<Extension>) -> Result<Self, DdsError> {
        let (shape, data_at, mip_levels) = header(image, external)?;
        let pitch = checked_pitch(&shape, mip_levels)?;
        let data = image.get(data_at..).ok_or(DdsError::TooSmall)?;
        let count = shape
            .array_size
            .checked_mul(mip_levels)
            .and_then(|count| usize::try_from(count).ok())
            .ok_or(DdsError::TooLarge)?;

        let mut subresources = Vec::with_capacity(count);
        let mut at = 0usize;
        for _ in 0..shape.array_size {
            let mut extent = [shape.width, shape.height, shape.depth].map(u64::from);
            for _ in 0..mip_levels {
                let [width, height, depth] = extent;
                let (row, slice) = pitch.sizes(width, height).ok_or(DdsError::TooLarge)?;
                let end = slice
                    .checked_mul(depth)
                    .and_then(|len| usize::try_from(len).ok())
                    .and_then(|len| at.checked_add(len))
                    .ok_or(DdsError::TooLarge)?;
                subresources.push(Subresource {
                    data: data.get(at..end).ok_or(DdsError::Truncated)?,
                    row_pitch: u32::try_from(row).map_err(|_| DdsError::TooLarge)?,
                    slice_pitch: u32::try_from(slice).map_err(|_| DdsError::TooLarge)?,
                });
                at = end;
                extent = extent.map(|e| (e / 2).max(1));
            }
        }

        Ok(Self {
            dimension: shape.dimension,
            width: shape.width,
            height: shape.height,
            depth: shape.depth,
            mip_levels,
            array_size: shape.array_size,
            is_cube: shape.is_cube,
            format: shape.format,
            subresources,
        })
    }
}

const fn field(r: &Reader<'_>, at: usize) -> Result<u32, DdsError> {
    match r.u32_at(at) {
        Some(value) => Ok(value),
        None => Err(DdsError::TooSmall),
    }
}

/// The image's shape, where its pixel data starts, and its mip count.
const fn header(image: &[u8], external: Option<Extension>) -> Result<(Shape, usize, u32), DdsError> {
    if image.len() < DATA_AT {
        return Err(DdsError::TooSmall);
    }
    let r = Reader::new(image);
    if get!(field(&r, 0)) != MAGIC
        || get!(field(&r, HEADER_SIZE_AT)) != HEADER_SIZE
        || get!(field(&r, PIXEL_FORMAT_AT)) != PIXEL_FORMAT_SIZE
    {
        return Err(DdsError::BadHeader);
    }
    let extended = get!(field(&r, PF_FLAGS_AT)) & PF_FOURCC != 0
        && get!(field(&r, FOURCC_AT)) == FOURCC_DX10
        && image.len() >= EXTENDED_DATA_AT;
    let shape = match external {
        Some(extension) => get!(described(&r, extension)),
        None if extended => get!(described(&r, get!(own_extension(&r)))),
        None => get!(legacy(&r)),
    };
    let mips = get!(field(&r, MIP_COUNT_AT));
    let data_at = if extended { EXTENDED_DATA_AT } else { DATA_AT };
    Ok((shape, data_at, if mips == 0 { 1 } else { mips }))
}

const fn own_extension(r: &Reader<'_>) -> Result<Extension, DdsError> {
    Ok(Extension {
        format: DXGI_FORMAT(get!(field(r, EXT_FORMAT_AT)).cast_signed()),
        dimension: get!(field(r, EXT_DIMENSION_AT)),
        misc: get!(field(r, EXT_MISC_AT)),
        array_size: get!(field(r, EXT_ARRAY_SIZE_AT)),
    })
}

/// The shape an extension describes, with the header's extent.
const fn described(r: &Reader<'_>, extension: Extension) -> Result<Shape, DdsError> {
    let flags = get!(field(r, FLAGS_AT));
    let mut shape = Shape {
        dimension: Dimension::Texture2D,
        width: get!(field(r, WIDTH_AT)),
        height: get!(field(r, HEIGHT_AT)),
        depth: 1,
        array_size: extension.array_size,
        is_cube: false,
        format: extension.format,
    };
    match extension.dimension {
        DIMENSION_1D => {
            if flags & HAS_HEIGHT != 0 && shape.height != 1 {
                return Err(DdsError::Unsupported);
            }
            shape.dimension = Dimension::Texture1D;
            shape.height = 1;
        }
        DIMENSION_2D if extension.misc & MISC_CUBE != 0 => {
            shape.array_size = match extension.array_size.checked_mul(6) {
                Some(faces) => faces,
                None => return Err(DdsError::TooLarge),
            };
            shape.is_cube = true;
        }
        DIMENSION_2D => {}
        DIMENSION_3D => {
            if flags & HAS_DEPTH == 0 || extension.array_size > 1 {
                return Err(DdsError::Unsupported);
            }
            shape.dimension = Dimension::Texture3D;
            shape.depth = get!(field(r, DEPTH_AT));
        }
        _ => return Err(DdsError::Unsupported),
    }
    Ok(shape)
}

/// The shape a header without an extension describes.
const fn legacy(r: &Reader<'_>) -> Result<Shape, DdsError> {
    let format = get!(legacy_format(r));
    if format.0 == DXGI_FORMAT_UNKNOWN.0 {
        return Err(DdsError::Unsupported);
    }
    let mut shape = Shape {
        dimension: Dimension::Texture2D,
        width: get!(field(r, WIDTH_AT)),
        height: get!(field(r, HEIGHT_AT)),
        depth: 1,
        array_size: 1,
        is_cube: false,
        format,
    };
    if get!(field(r, FLAGS_AT)) & HAS_DEPTH != 0 {
        shape.dimension = Dimension::Texture3D;
        shape.depth = get!(field(r, DEPTH_AT));
        return Ok(shape);
    }
    let caps2 = get!(field(r, CAPS2_AT));
    if caps2 & CUBE_MAP != 0 {
        if caps2 & ALL_FACES != ALL_FACES {
            return Err(DdsError::Unsupported);
        }
        shape.array_size = 6;
        shape.is_cube = true;
    }
    Ok(shape)
}

/// The format a header's pixel-format block names; unknown for any other block.
const fn legacy_format(r: &Reader<'_>) -> Result<DXGI_FORMAT, DdsError> {
    let flags = get!(field(r, PF_FLAGS_AT));
    let bits = get!(field(r, BIT_COUNT_AT));
    let masks = (
        get!(field(r, RED_MASK_AT)),
        get!(field(r, GREEN_MASK_AT)),
        get!(field(r, BLUE_MASK_AT)),
        get!(field(r, ALPHA_MASK_AT)),
    );
    Ok(if flags & PF_RGB != 0 {
        match (bits, masks) {
            (16, (0x7c00, 0x3e0, 0x1f, 0x8000)) => DXGI_FORMAT_B5G5R5A1_UNORM,
            (16, (0xf800, 0x7e0, 0x1f, 0)) => DXGI_FORMAT_B5G6R5_UNORM,
            (32, (0xff, 0xff00, 0xff_0000, 0xff00_0000)) => DXGI_FORMAT_R8G8B8A8_UNORM,
            (32, (0xff_0000, 0xff00, 0xff, 0xff00_0000)) => DXGI_FORMAT_B8G8R8A8_UNORM,
            (32, (0xff_0000, 0xff00, 0xff, 0)) => DXGI_FORMAT_B8G8R8X8_UNORM,
            (32, (0x3ff0_0000, 0xf_fc00, 0x3ff, 0xc000_0000)) => DXGI_FORMAT_R10G10B10A2_UNORM,
            (32, (0xffff, 0xffff_0000, 0, 0)) => DXGI_FORMAT_R16G16_UNORM,
            (32, (0xffff_ffff, 0, 0, 0)) => DXGI_FORMAT_R32_FLOAT,
            _ => DXGI_FORMAT_UNKNOWN,
        }
    } else if flags & PF_LUMINANCE != 0 {
        match (bits, masks) {
            (8, (0xff, 0, 0, 0)) => DXGI_FORMAT_R8_UNORM,
            (16, (0xffff, 0, 0, 0)) => DXGI_FORMAT_R16_UNORM,
            (16, (0xff, 0, 0, 0xff00)) => DXGI_FORMAT_R8G8_UNORM,
            _ => DXGI_FORMAT_UNKNOWN,
        }
    } else if flags & PF_ALPHA != 0 {
        if bits == 8 { DXGI_FORMAT_A8_UNORM } else { DXGI_FORMAT_UNKNOWN }
    } else if flags & PF_FOURCC != 0 {
        match &get!(field(r, FOURCC_AT)).to_le_bytes() {
            b"DXT1" => DXGI_FORMAT_BC1_UNORM,
            b"DXT2" | b"DXT3" => DXGI_FORMAT_BC2_UNORM,
            b"DXT4" | b"DXT5" => DXGI_FORMAT_BC3_UNORM,
            b"ATI1" | b"BC4U" => DXGI_FORMAT_BC4_UNORM,
            b"BC4S" => DXGI_FORMAT_BC4_SNORM,
            b"ATI2" | b"BC5U" => DXGI_FORMAT_BC5_UNORM,
            b"BC5S" => DXGI_FORMAT_BC5_SNORM,
            b"RGBG" => DXGI_FORMAT_R8G8_B8G8_UNORM,
            b"GRGB" => DXGI_FORMAT_G8R8_G8B8_UNORM,
            [36, 0, 0, 0] => DXGI_FORMAT_R16G16B16A16_UNORM,
            [110, 0, 0, 0] => DXGI_FORMAT_R16G16B16A16_SNORM,
            [111, 0, 0, 0] => DXGI_FORMAT_R16_FLOAT,
            [112, 0, 0, 0] => DXGI_FORMAT_R16G16_FLOAT,
            [113, 0, 0, 0] => DXGI_FORMAT_R16G16B16A16_FLOAT,
            [114, 0, 0, 0] => DXGI_FORMAT_R32_FLOAT,
            [115, 0, 0, 0] => DXGI_FORMAT_R32G32_FLOAT,
            [116, 0, 0, 0] => DXGI_FORMAT_R32G32B32A32_FLOAT,
            _ => DXGI_FORMAT_UNKNOWN,
        }
    } else {
        DXGI_FORMAT_UNKNOWN
    })
}

/// The pitch rule for `shape`'s format, once its extent, array size and mip count are within
/// the limits.
const fn checked_pitch(shape: &Shape, mips: u32) -> Result<Pitch, DdsError> {
    let max = match shape.dimension {
        Dimension::Texture3D => MAX_VOLUME_EXTENT,
        Dimension::Texture1D | Dimension::Texture2D => MAX_EXTENT,
    };
    if shape.width == 0 || shape.height == 0 || shape.depth == 0 || shape.array_size == 0 {
        return Err(DdsError::Unsupported);
    }
    if shape.width > max
        || shape.height > max
        || shape.depth > max
        || shape.array_size > MAX_ARRAY
        || mips > MAX_MIPS
    {
        return Err(DdsError::TooLarge);
    }
    match pitch_of(shape.format) {
        Some(pitch) => Ok(pitch),
        None => Err(DdsError::Unsupported),
    }
}

/// None for the two packed 4:2:2 formats, sized as zero bytes per row, and for formats with no
/// known size: D3D would read their rows past the pitch the table gives.
const fn pitch_of(format: DXGI_FORMAT) -> Option<Pitch> {
    Some(match format.0 {
        // BC1, BC4
        70..=72 | 79..=81 => Pitch::Block(8),
        // BC2, BC3, BC5, BC6H, BC7
        73..=78 | 82..=84 | 94..=99 => Pitch::Block(16),
        1..=4 => Pitch::Bits(128),
        5..=8 => Pitch::Bits(96),
        9..=22 => Pitch::Bits(64),
        23..=47 | 67 | 87..=93 => Pitch::Bits(32),
        48..=59 | 85 | 86 => Pitch::Bits(16),
        60..=65 => Pitch::Bits(8),
        66 => Pitch::Bits(1),
        _ => return None,
    })
}

impl Pitch {
    /// Row and slice pitch of a `width` x `height` mip.
    const fn sizes(self, width: u64, height: u64) -> Option<(u64, u64)> {
        let (row, rows) = match self {
            Pitch::Block(bytes) => {
                let (Some(wide), Some(tall)) = (width.checked_add(3), height.checked_add(3)) else {
                    return None;
                };
                let Some(row) = (wide / 4).checked_mul(bytes) else {
                    return None;
                };
                (row, tall / 4)
            }
            Pitch::Bits(bits) => {
                let Some(row_bits) = bits.checked_mul(width) else {
                    return None;
                };
                let Some(row_bits) = row_bits.checked_add(7) else {
                    return None;
                };
                (row_bits / 8, height)
            }
        };
        match row.checked_mul(rows) {
            Some(slice) => Some((row, slice)),
            None => None,
        }
    }
}

/// The sRGB variant of `format`, for an image a bank entry flags as sRGB.
pub const fn srgb_variant(format: DXGI_FORMAT) -> DXGI_FORMAT {
    match format {
        DXGI_FORMAT_R8G8B8A8_UNORM => DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
        DXGI_FORMAT_BC1_UNORM => DXGI_FORMAT_BC1_UNORM_SRGB,
        DXGI_FORMAT_BC2_UNORM => DXGI_FORMAT_BC2_UNORM_SRGB,
        DXGI_FORMAT_BC3_UNORM => DXGI_FORMAT_BC3_UNORM_SRGB,
        DXGI_FORMAT_B8G8R8A8_UNORM => DXGI_FORMAT_B8G8R8A8_UNORM_SRGB,
        DXGI_FORMAT_B8G8R8X8_UNORM => DXGI_FORMAT_B8G8R8X8_UNORM_SRGB,
        DXGI_FORMAT_BC7_UNORM => DXGI_FORMAT_BC7_UNORM_SRGB,
        other => other,
    }
}
