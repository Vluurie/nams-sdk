//! Small RGBA preview of a loaded texture.
//!
//! Reading a 2048 square top mip back from the GPU costs four megabytes and a stall; a preview
//! needs none of that. A mip near the requested size is copied instead, which is a few kilobytes,
//! and decoded once it is copied out. NieR ships BC1, BC3 and plain BGRA textures, so those are what is
//! handled here.

use std::slice;

use windows::Win32::Graphics::Direct3D11::{
    D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};

use crate::bindings::Hw::Graphics::cTexture;
use crate::bindings::Hw::cTextureResourceManager;
use crate::gameext::mesh_textures::describe;
use crate::gameext::tasks::queue_render;
use crate::gameext::texture_dds_dump::texture_to_dds;
use windows::core::Interface;

pub type PreviewDone = Box<dyn FnOnce(Option<TexturePreview>) + Send>;
pub type DdsDone = Box<dyn FnOnce(Result<Vec<u8>, String>) + Send>;

#[derive(Clone, Copy, Debug)]
pub struct TextureDescription {
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub mip_levels: u32,
}

pub struct TextureSource {
    pub description: TextureDescription,
    pub identity: usize,
    reader: Box<dyn FnOnce(u32, PreviewDone) + Send>,
    exporter: Box<dyn FnOnce(DdsDone) + Send>,
}





fn lookup_backend_source(_views: usize) -> Option<TextureSource> {
    None
}

impl TextureSource {
    /// A source for a texture of `description`: [`Self::queue`] hands its target size and callback to `reader`, [`Self::queue_dds`] its callback to `exporter`.
    pub fn new(
        description: TextureDescription,
        identity: usize,
        reader: impl FnOnce(u32, PreviewDone) + Send + 'static,
        exporter: impl FnOnce(DdsDone) + Send + 'static,
    ) -> Self {
        Self {
            description,
            identity,
            reader: Box::new(reader),
            exporter: Box::new(exporter),
        }
    }

    /// Starts the preview read of this source with `target` and `done`; a Direct3D 11 source reads on the render thread the smallest mip whose longest side is still at least `target` pixels (else the top mip) and calls `done` there, with `None` for an unsupported format or a failed read.
    pub fn queue(self, target: u32, done: impl FnOnce(Option<TexturePreview>) + Send + 'static) {
        (self.reader)(target, Box::new(done));
    }

    /// Starts the `.dds` export of this source; `done` gets the file bytes or the error text, and a Direct3D 11 source exports on the render thread through [`texture_to_dds`].
    pub fn queue_dds(self, done: impl FnOnce(Result<Vec<u8>, String>) + Send + 'static) {
        (self.exporter)(Box::new(done));
    }

    /// A source over a Direct3D 11 texture whose previews and exports run on the render thread; its identity is the texture's interface address.
    pub fn d3d11(texture: ID3D11Texture2D) -> Self {
        let desc = describe(&texture);
        let identity = texture.as_raw().addr();
        let export = TextureHandover(texture.clone());
        let texture = TextureHandover(texture);
        Self::new(
            TextureDescription {
                width: desc.Width,
                height: desc.Height,
                format: desc.Format.0.cast_unsigned(),
                mip_levels: desc.MipLevels,
            },
            identity,
            move |target, done| TexturePreview::queue(texture.into_inner(), target, done),
            move |done| {
                queue_render(move |device, context| {
                    done(texture_to_dds(device, context, &export.into_inner()))
                })
            },
        )
    }
}

impl cTexture {
    /// A preview source for this texture: over its Direct3D 11 texture when it has one, otherwise what the active host backend returns for its views; `None` when neither gives one.
    pub fn preview_source(&self) -> Option<TextureSource> {
        if let Some(texture) = self.d3d_texture() {
            return Some(TextureSource::d3d11(texture));
        }
        let texture = unsafe { self.m_pTexture.as_ref() }?;
        lookup_backend_source(texture.m_pViews.addr())
    }
}

impl cTextureResourceManager {
    /// The preview source of the texture registered under `id`; `None` while the texture manager is not running, for id 0, or when nothing is registered under `id`.
    pub fn preview_source_by_id(id: u32) -> Option<TextureSource> {
        let manager = Self::lock()?;
        let held = manager.registered_texture(id)?;
        unsafe { held.as_ptr().as_ref() }?.preview_source()
    }
}

/// Decoded preview, ready to be handed to a UI as raw pixels.
pub struct TexturePreview {
    pub width: u32,
    pub height: u32,
    /// Tightly packed RGBA, four bytes per pixel.
    pub rgba: Vec<u8>,
}

const BC1: u32 = 71;
const BC1_SRGB: u32 = 72;
const BC2: u32 = 74;
const BC2_SRGB: u32 = 75;
const BC3: u32 = 77;
const BC3_SRGB: u32 = 78;
const BGRA8: u32 = 87;
const BGRA8_SRGB: u32 = 91;
const RGBA8: u32 = 28;
const RGBA8_SRGB: u32 = 29;
const R8: u32 = 61;
const A8: u32 = 65;
const R10G10B10A2: u32 = 24;

/// Whether a preview can be produced for this DXGI format.
pub fn is_supported(format: u32) -> bool {
    matches!(
        format,
        BC1 | BC1_SRGB
            | BC2
            | BC2_SRGB
            | BC3
            | BC3_SRGB
            | BGRA8
            | BGRA8_SRGB
            | RGBA8
            | RGBA8_SRGB
            | R8
            | A8
            | R10G10B10A2
    )
}

/// Decodes one mip held in `data`, rows `row_pitch` bytes apart, into tightly packed RGBA; `None` for a zero side or one above 16384, a format other than BC1, BC2, BC3, 8-bit RGBA/BGRA, R10G10B10A2, R8 or A8, a pitch below the row size, or too little data.
pub fn decode_bytes(
    data: &[u8],
    row_pitch: u32,
    width: u32,
    height: u32,
    format: u32,
) -> Option<TexturePreview> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let (rows, row_bytes) = match format {
        BC1 | BC1_SRGB => (height.div_ceil(4), width.div_ceil(4).checked_mul(8)?),
        BC2 | BC2_SRGB | BC3 | BC3_SRGB => (height.div_ceil(4), width.div_ceil(4).checked_mul(16)?),
        BGRA8 | BGRA8_SRGB | RGBA8 | RGBA8_SRGB | R10G10B10A2 => (height, width.checked_mul(4)?),
        R8 | A8 => (height, width),
        _ => return None,
    };
    if row_pitch < row_bytes {
        return None;
    }
    let needed = usize::try_from(rows.checked_sub(1)?)
        .ok()?
        .checked_mul(usize::try_from(row_pitch).ok()?)?
        .checked_add(usize::try_from(row_bytes).ok()?)?;
    if data.len() < needed {
        return None;
    }
    let rgba = unsafe { decode(data.as_ptr(), row_pitch, width, height, format) }?;
    Some(TexturePreview {
        width,
        height,
        rgba,
    })
}

/// The mip whose longest side is closest to `target` without falling below it, so the preview is
/// never upscaled from something smaller than asked for.
fn pick_mip(desc: &D3D11_TEXTURE2D_DESC, target: u32) -> u32 {
    let mut mip = 0;
    let levels = desc.MipLevels.max(1);
    while mip + 1 < levels {
        let side = (desc.Width.max(desc.Height) >> (mip + 1)).max(1);
        if side < target {
            break;
        }
        mip += 1;
    }
    mip
}

/// A preview of `texture` no larger than roughly `target` pixels on its longest side.
///
/// Copies one mip back from the GPU, so this belongs in a path the user asked for, never in a
/// per-frame one. Returns `None` when the format is not one of the handled ones.
pub fn preview(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    texture: &ID3D11Texture2D,
    target: u32,
) -> Option<TexturePreview> {
    let desc = describe(texture);
    if !is_supported(desc.Format.0 as u32) || desc.Width == 0 || desc.Height == 0 {
        return None;
    }
    read_level(device, context, texture, &desc, pick_mip(&desc, target))
}

/// A texture on its way to the render thread.
struct TextureHandover(ID3D11Texture2D);

// SAFETY: D3D11 resources are free threaded: their reference counts and the device calls on them
// may come from any thread. Only the immediate context is not, and the render thread alone uses it.
unsafe impl Send for TextureHandover {}

impl TextureHandover {
    fn into_inner(self) -> ID3D11Texture2D {
        self.0
    }
}

impl TexturePreview {
    /// Queues a [`preview`] of `texture` on the render queue, from any thread; `done` gets it on
    /// the render thread once it is read back.
    pub fn queue(
        texture: ID3D11Texture2D,
        target: u32,
        done: impl FnOnce(Option<Self>) + Send + 'static,
    ) {
        let texture = TextureHandover(texture);
        queue_render(move |device, context| {
            done(preview(device, context, &texture.into_inner(), target));
        });
    }
}

/// The whole top mip at full resolution.
pub fn full(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    texture: &ID3D11Texture2D,
) -> Option<TexturePreview> {
    let desc = describe(texture);
    if !is_supported(desc.Format.0 as u32) || desc.Width == 0 || desc.Height == 0 {
        return None;
    }
    read_level(device, context, texture, &desc, 0)
}

fn read_level(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    texture: &ID3D11Texture2D,
    desc: &D3D11_TEXTURE2D_DESC,
    mip: u32,
) -> Option<TexturePreview> {
    let width = (desc.Width >> mip).max(1);
    let height = (desc.Height >> mip).max(1);

    let mut staging_desc = *desc;
    staging_desc.Width = width;
    staging_desc.Height = height;
    staging_desc.MipLevels = 1;
    staging_desc.ArraySize = 1;
    staging_desc.Usage = D3D11_USAGE_STAGING;
    staging_desc.BindFlags = 0;
    staging_desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    staging_desc.MiscFlags = 0;
    staging_desc.SampleDesc.Count = 1;
    staging_desc.SampleDesc.Quality = 0;

    let mut staging: Option<ID3D11Texture2D> = None;
    unsafe { device.CreateTexture2D(&staging_desc, None, Some(&mut staging)) }.ok()?;
    let staging = staging?;

    // The whole mip, named explicitly: a staging texture of one mip has no subresource to
    // match the source's, so the copy is addressed by box rather than by index alone.
    let region = D3D11_BOX {
        left: 0,
        top: 0,
        front: 0,
        right: width,
        bottom: height,
        back: 1,
    };
    unsafe {
        context.CopySubresourceRegion(&staging, 0, 0, 0, 0, texture, mip, Some(&region));
    }

    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    unsafe { context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)) }.ok()?;
    let rgba = if mapped.pData.is_null() {
        None
    } else {
        unsafe {
            decode(
                mapped.pData as *const u8,
                mapped.RowPitch,
                width,
                height,
                desc.Format.0 as u32,
            )
        }
    };
    unsafe { context.Unmap(&staging, 0) };

    rgba.map(|rgba| TexturePreview {
        width,
        height,
        rgba,
    })
}

/// # Safety
/// `data` must be readable for `height` rows of `row_pitch` bytes.
unsafe fn decode(
    data: *const u8,
    row_pitch: u32,
    width: u32,
    height: u32,
    format: u32,
) -> Option<Vec<u8>> {
    let mut out = vec![0u8; (width as usize) * (height as usize) * 4];
    match format {
        BC1 | BC1_SRGB => unsafe { decode_bc1(data, row_pitch, width, height, &mut out) },
        BC2 | BC2_SRGB => unsafe { decode_bc2(data, row_pitch, width, height, &mut out) },
        BC3 | BC3_SRGB => unsafe { decode_bc3(data, row_pitch, width, height, &mut out) },
        BGRA8 | BGRA8_SRGB => unsafe {
            decode_linear(data, row_pitch, width, height, &mut out, 4, true)
        },
        RGBA8 | RGBA8_SRGB => unsafe {
            decode_linear(data, row_pitch, width, height, &mut out, 4, false)
        },
        R8 => unsafe { decode_r8(data, row_pitch, width, height, &mut out) },
        A8 => unsafe { decode_a8(data, row_pitch, width, height, &mut out) },
        R10G10B10A2 => unsafe { decode_r10g10b10a2(data, row_pitch, width, height, &mut out) },
        _ => return None,
    }
    Some(out)
}

unsafe fn decode_r10g10b10a2(
    data: *const u8,
    row_pitch: u32,
    width: u32,
    height: u32,
    out: &mut [u8],
) {
    for y in 0..height as usize {
        let row = unsafe { data.add(y * row_pitch as usize) };
        for x in 0..width as usize {
            let src = unsafe { slice::from_raw_parts(row.add(x * 4), 4) };
            let v = u32::from_le_bytes([src[0], src[1], src[2], src[3]]);
            let dst = (y * width as usize + x) * 4;
            out[dst] = ((v & 1023) >> 2) as u8;
            out[dst + 1] = (((v >> 10) & 1023) >> 2) as u8;
            out[dst + 2] = (((v >> 20) & 1023) >> 2) as u8;
            out[dst + 3] = 255;
        }
    }
}

unsafe fn decode_linear(
    data: *const u8,
    row_pitch: u32,
    width: u32,
    height: u32,
    out: &mut [u8],
    stride: usize,
    swap_rb: bool,
) {
    for y in 0..height as usize {
        let row = unsafe { data.add(y * row_pitch as usize) };
        for x in 0..width as usize {
            let src = unsafe { slice::from_raw_parts(row.add(x * stride), 4) };
            let dst = (y * width as usize + x) * 4;
            if swap_rb {
                out[dst] = src[2];
                out[dst + 1] = src[1];
                out[dst + 2] = src[0];
            } else {
                out[dst] = src[0];
                out[dst + 1] = src[1];
                out[dst + 2] = src[2];
            }
            out[dst + 3] = src[3];
        }
    }
}

unsafe fn decode_r8(data: *const u8, row_pitch: u32, width: u32, height: u32, out: &mut [u8]) {
    for y in 0..height as usize {
        let row = unsafe { data.add(y * row_pitch as usize) };
        for x in 0..width as usize {
            let value = unsafe { *row.add(x) };
            let dst = (y * width as usize + x) * 4;
            out[dst] = value;
            out[dst + 1] = value;
            out[dst + 2] = value;
            out[dst + 3] = 255;
        }
    }
}

/// Alpha only: the byte is the alpha, over white so the shape shows on a dark background.
unsafe fn decode_a8(data: *const u8, row_pitch: u32, width: u32, height: u32, out: &mut [u8]) {
    for y in 0..height as usize {
        let row = unsafe { data.add(y * row_pitch as usize) };
        for x in 0..width as usize {
            let dst = (y * width as usize + x) * 4;
            out[dst..dst + 3].fill(255);
            out[dst + 3] = unsafe { *row.add(x) };
        }
    }
}

/// Colour half of a BC block: two endpoints in 565 plus two bits of interpolation per texel.
/// When the first endpoint does not exceed the second the block carries one bit of alpha, which
/// only BC1 uses; the later formats store alpha separately and always take the four colour case.
fn bc_colours(block: &[u8], opaque: bool) -> ([[u8; 4]; 4], bool) {
    let c0 = u16::from_le_bytes([block[0], block[1]]);
    let c1 = u16::from_le_bytes([block[2], block[3]]);
    let expand = |c: u16| -> [u8; 4] {
        let r = ((c >> 11) & 0x1f) as u32;
        let g = ((c >> 5) & 0x3f) as u32;
        let b = (c & 0x1f) as u32;
        [
            ((r * 255 + 15) / 31) as u8,
            ((g * 255 + 31) / 63) as u8,
            ((b * 255 + 15) / 31) as u8,
            255,
        ]
    };
    let a = expand(c0);
    let b = expand(c1);
    let four = opaque || c0 > c1;
    let mut table = [a, b, [0; 4], [0; 4]];
    if four {
        for i in 0..3 {
            table[2][i] = ((2 * a[i] as u32 + b[i] as u32 + 1) / 3) as u8;
            table[3][i] = ((a[i] as u32 + 2 * b[i] as u32 + 1) / 3) as u8;
        }
        table[2][3] = 255;
        table[3][3] = 255;
    } else {
        for i in 0..3 {
            table[2][i] = ((a[i] as u32 + b[i] as u32) / 2) as u8;
            table[3][i] = 0;
        }
        table[2][3] = 255;
        table[3][3] = 0;
    }
    (table, four)
}

fn put_colours(
    block: &[u8],
    opaque: bool,
    bx: usize,
    by: usize,
    width: u32,
    height: u32,
    out: &mut [u8],
) {
    let (table, _) = bc_colours(block, opaque);
    let bits = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    for row in 0..4 {
        for col in 0..4 {
            let x = bx + col;
            let y = by + row;
            if x >= width as usize || y >= height as usize {
                continue;
            }
            let index = ((bits >> (2 * (row * 4 + col))) & 3) as usize;
            let dst = (y * width as usize + x) * 4;
            out[dst..dst + 4].copy_from_slice(&table[index]);
        }
    }
}

/// Alpha half of BC3: two endpoints plus three bits of interpolation per texel, the same scheme
/// BC4 uses for a single channel.
fn bc_alpha(block: &[u8]) -> ([u8; 8], u64) {
    let a0 = block[0];
    let a1 = block[1];
    let mut table = [0u8; 8];
    table[0] = a0;
    table[1] = a1;
    if a0 > a1 {
        for i in 0..6 {
            table[2 + i] = (((6 - i as u32) * a0 as u32 + (1 + i as u32) * a1 as u32) / 7) as u8;
        }
    } else {
        for i in 0..4 {
            table[2 + i] = (((4 - i as u32) * a0 as u32 + (1 + i as u32) * a1 as u32) / 5) as u8;
        }
        table[6] = 0;
        table[7] = 255;
    }
    let mut bits = 0u64;
    for (i, byte) in block[2..8].iter().enumerate() {
        bits |= (*byte as u64) << (8 * i);
    }
    (table, bits)
}

unsafe fn for_each_block(
    data: *const u8,
    row_pitch: u32,
    width: u32,
    height: u32,
    block_bytes: usize,
    mut f: impl FnMut(&[u8], usize, usize),
) {
    let blocks_x = width.div_ceil(4) as usize;
    let blocks_y = height.div_ceil(4) as usize;
    for by in 0..blocks_y {
        let row = unsafe { data.add(by * row_pitch as usize) };
        for bx in 0..blocks_x {
            let block = unsafe { slice::from_raw_parts(row.add(bx * block_bytes), block_bytes) };
            f(block, bx * 4, by * 4);
        }
    }
}

unsafe fn decode_bc1(data: *const u8, row_pitch: u32, width: u32, height: u32, out: &mut [u8]) {
    unsafe {
        for_each_block(data, row_pitch, width, height, 8, |block, x, y| {
            put_colours(block, false, x, y, width, height, out);
        })
    }
}

unsafe fn decode_bc2(data: *const u8, row_pitch: u32, width: u32, height: u32, out: &mut [u8]) {
    unsafe {
        for_each_block(data, row_pitch, width, height, 16, |block, x, y| {
            put_colours(&block[8..], true, x, y, width, height, out);
            for row in 0..4 {
                let pair = u16::from_le_bytes([block[row * 2], block[row * 2 + 1]]);
                for col in 0..4 {
                    let px = x + col;
                    let py = y + row;
                    if px >= width as usize || py >= height as usize {
                        continue;
                    }
                    let nibble = ((pair >> (4 * col)) & 0xf) as u8;
                    out[(py * width as usize + px) * 4 + 3] = nibble * 17;
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{BC1, RGBA8, decode_bytes};

    #[test]
    fn byte_decoder_respects_padding_and_rejects_short_rows() {
        let bytes = [1, 2, 3, 4, 99, 99, 99, 99, 5, 6, 7, 8];
        let preview = decode_bytes(&bytes, 8, 1, 2, RGBA8).unwrap();
        assert_eq!(preview.rgba, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(decode_bytes(&bytes[..11], 8, 1, 2, RGBA8).is_none());
        assert!(decode_bytes(&bytes, 3, 1, 2, RGBA8).is_none());
    }

    #[test]
    fn byte_decoder_handles_partial_bc_rows_without_overread() {
        let bytes = [0u8; 16];
        let preview = decode_bytes(&bytes, 8, 3, 7, BC1).unwrap();
        assert_eq!(preview.rgba.len(), 3 * 7 * 4);
        assert!(decode_bytes(&bytes[..15], 8, 3, 7, BC1).is_none());
        assert!(decode_bytes(&bytes, 8, 0, 7, BC1).is_none());
    }
}

unsafe fn decode_bc3(data: *const u8, row_pitch: u32, width: u32, height: u32, out: &mut [u8]) {
    unsafe {
        for_each_block(data, row_pitch, width, height, 16, |block, x, y| {
            put_colours(&block[8..], true, x, y, width, height, out);
            let (table, bits) = bc_alpha(block);
            for row in 0..4 {
                for col in 0..4 {
                    let px = x + col;
                    let py = y + row;
                    if px >= width as usize || py >= height as usize {
                        continue;
                    }
                    let index = ((bits >> (3 * (row * 4 + col))) & 7) as usize;
                    out[(py * width as usize + px) * 4 + 3] = table[index];
                }
            }
        })
    }
}
