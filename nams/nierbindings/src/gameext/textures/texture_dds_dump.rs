//! Full-resolution readback of a loaded texture into an injection-ready `.dds`
//! byte stream: native format, every mip and array slice, DX10 header.

use std::slice;

use crate::gameext::mesh_textures::describe;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
    D3D11_RESOURCE_MISC_TEXTURECUBE, D3D11_USAGE_STAGING, ID3D11Device, ID3D11DeviceContext,
    ID3D11Texture2D,
};

const DDS_MAGIC: u32 = 0x2053_4444;
const DDSD_CAPS: u32 = 0x1;
const DDSD_HEIGHT: u32 = 0x2;
const DDSD_WIDTH: u32 = 0x4;
const DDSD_PIXELFORMAT: u32 = 0x1000;
const DDSD_MIPMAPCOUNT: u32 = 0x2_0000;
const DDSD_LINEARSIZE: u32 = 0x8_0000;
const DDPF_FOURCC: u32 = 0x4;
const FOURCC_DX10: u32 = u32::from_le_bytes(*b"DX10");
const DDSCAPS_COMPLEX: u32 = 0x8;
const DDSCAPS_TEXTURE: u32 = 0x1000;
const DDSCAPS_MIPMAP: u32 = 0x40_0000;
const DDSCAPS2_CUBEMAP_ALL: u32 = 0xfe00;
const DDS_DIMENSION_TEXTURE2D: u32 = 3;
const DDS_MISC_TEXTURECUBE: u32 = 0x4;

/// Bytes per 4x4 block for the BC families, or per pixel otherwise, together
/// with the block edge (4 or 1). Formats the game never ships are rejected
/// instead of guessed.
fn format_block(format: u32) -> Result<(u32, u32), String> {
    match format {
        70..=72 | 79..=81 => Ok((4, 8)),
        73..=78 | 82..=84 | 94..=99 => Ok((4, 16)),
        27..=32 | 87..=91 => Ok((1, 4)),
        60..=64 => Ok((1, 1)),
        other => Err(format!("unsupported DXGI format {other}")),
    }
}

fn mip_data_size(width: u32, height: u32, block_edge: u32, block_bytes: u32) -> (u32, u32) {
    if block_edge == 4 {
        (height.div_ceil(4), width.div_ceil(4) * block_bytes)
    } else {
        (height, width * block_bytes)
    }
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// Copies `texture` back from the GPU into `.dds` file bytes with a DX10 header, every array slice with all its mips in the texture's own DXGI format; stalls until the copy is done, and fails for multisampled textures and for formats other than BC1 to BC7, 32-bit RGBA/BGRA and single-channel 8-bit.
pub fn texture_to_dds(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    texture: &ID3D11Texture2D,
) -> Result<Vec<u8>, String> {
    let desc = describe(texture);
    if desc.SampleDesc.Count > 1 {
        return Err("multisampled texture".to_string());
    }
    let format = desc.Format.0 as u32;
    let (block_edge, block_bytes) = format_block(format)?;
    let mips = desc.MipLevels.max(1);
    let slices = desc.ArraySize.max(1);
    let is_cube = desc.MiscFlags & D3D11_RESOURCE_MISC_TEXTURECUBE.0 as u32 != 0;

    let mut staging_desc = desc;
    staging_desc.Usage = D3D11_USAGE_STAGING;
    staging_desc.BindFlags = 0;
    staging_desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    staging_desc.MiscFlags = 0;
    let mut staging: Option<ID3D11Texture2D> = None;
    unsafe { device.CreateTexture2D(&staging_desc, None, Some(&mut staging)) }
        .map_err(|e| format!("staging texture: {e}"))?;
    let staging = staging.ok_or("staging texture missing")?;
    unsafe { context.CopyResource(&staging, texture) };

    let (mip0_rows, mip0_row_bytes) = mip_data_size(desc.Width, desc.Height, block_edge, block_bytes);
    let mut out = Vec::new();
    push_u32(&mut out, DDS_MAGIC);
    push_u32(&mut out, 124);
    let mut flags = DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH | DDSD_PIXELFORMAT | DDSD_LINEARSIZE;
    if mips > 1 {
        flags |= DDSD_MIPMAPCOUNT;
    }
    push_u32(&mut out, flags);
    push_u32(&mut out, desc.Height);
    push_u32(&mut out, desc.Width);
    push_u32(&mut out, mip0_rows * mip0_row_bytes);
    push_u32(&mut out, 1);
    push_u32(&mut out, mips);
    for _ in 0..11 {
        push_u32(&mut out, 0);
    }
    push_u32(&mut out, 32);
    push_u32(&mut out, DDPF_FOURCC);
    push_u32(&mut out, FOURCC_DX10);
    for _ in 0..5 {
        push_u32(&mut out, 0);
    }
    let mut caps = DDSCAPS_TEXTURE;
    if mips > 1 || slices > 1 {
        caps |= DDSCAPS_COMPLEX | DDSCAPS_MIPMAP;
    }
    push_u32(&mut out, caps);
    push_u32(&mut out, if is_cube { DDSCAPS2_CUBEMAP_ALL } else { 0 });
    push_u32(&mut out, 0);
    push_u32(&mut out, 0);
    push_u32(&mut out, 0);
    push_u32(&mut out, format);
    push_u32(&mut out, DDS_DIMENSION_TEXTURE2D);
    push_u32(&mut out, if is_cube { DDS_MISC_TEXTURECUBE } else { 0 });
    push_u32(&mut out, if is_cube { slices / 6 } else { slices });
    push_u32(&mut out, 0);

    for slice in 0..slices {
        for mip in 0..mips {
            let sub = mip + slice * mips;
            let width = (desc.Width >> mip).max(1);
            let height = (desc.Height >> mip).max(1);
            let (rows, row_bytes) = mip_data_size(width, height, block_edge, block_bytes);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            unsafe { context.Map(&staging, sub, D3D11_MAP_READ, 0, Some(&mut mapped)) }
                .map_err(|e| format!("map subresource {sub}: {e}"))?;
            if mapped.pData.is_null() {
                unsafe { context.Unmap(&staging, sub) };
                return Err(format!("subresource {sub} mapped null"));
            }
            for row in 0..rows {
                let src = unsafe { (mapped.pData as *const u8).add((row * mapped.RowPitch) as usize) };
                let row_slice = unsafe { slice::from_raw_parts(src, row_bytes as usize) };
                out.extend_from_slice(row_slice);
            }
            unsafe { context.Unmap(&staging, sub) };
        }
    }
    Ok(out)
}
