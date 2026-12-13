//! Texture identity of a model's meshes: the ids its materials reference, the D3D textures they
//! resolve to, and the Special K checksum of their pixels.
//!
//! The checksum is what texture injection keys replacements by, and it is computed from the
//! uploaded pixels, so there is no id in the model that could be read instead: the texture has to
//! be copied back from the GPU. That is a real stall, so it only happens when asked for.
use std::slice;

use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_STAGING, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};

use crate::bindings::Hw::Graphics::cTexture;
use crate::bindings::Hw::cTextureResourceManager;
use crate::bindings::cModel::cModelWork::{
    cMaterialDrawRecord, cMaterialDrawRecordFlag, cMaterialTextureSlot, cMesh2, cMesh2Info,
};
use crate::game_globals;
use crate::gameext::wmb_parser::Wmb3;

/// Texture slots a material draw record carries.
pub const MATERIAL_TEXTURE_SLOTS: usize = 16;

/// One texture a mesh's material references.
pub struct MeshTexture {
    /// Id the material references, the key of the game's texture registry.
    pub id: u32,
    /// Slot within the material, 0 is usually the albedo map.
    pub slot: usize,
    pub width: u32,
    pub height: u32,
    /// DXGI format of the uploaded texture.
    pub format: u32,
    pub mip_levels: u32,
}

/// Meshes of `model`.
pub fn meshes(model: &cMesh2Info) -> &[cMesh2] {
    let count = usize::try_from(model.cMesh2_n).unwrap_or(0);
    if model.cMesh2_arr.is_null() || count == 0 {
        return &[];
    }
    unsafe { slice::from_raw_parts(model.cMesh2_arr, count) }
}

impl cMesh2Info {
    /// Material draw records of this model, one per material.
    pub fn material_records(&self) -> &[cMaterialDrawRecord] {
        let count = usize::try_from(self.m_nMaterialDrawRecords).unwrap_or(0);
        if self.m_pMaterialDrawRecords.is_null() || count == 0 {
            return &[];
        }
        unsafe { slice::from_raw_parts(self.m_pMaterialDrawRecords, count) }
    }
}

impl cMaterialDrawRecord {
    /// Shader the material is drawn with, e.g. `pbs00_XXXXX`. Empty when unnamed.
    pub fn shader_name(&self) -> String {
        unsafe { self.m_pMaterial.as_ref() }
            .and_then(|material| unsafe { material.m_szShaderName.as_ref() })
            .and_then(|name| name.to_string().ok())
            .unwrap_or_default()
    }

    /// The material's name as stored in the model's WMB file; empty when the record has no material or the name decodes neither as UTF-8 nor as Shift JIS.
    pub fn material_name(&self) -> String {
        unsafe { self.m_pMaterial.as_ref() }
            .and_then(|material| unsafe { material.m_szName.as_ref() })
            .and_then(|name| name.to_string().ok())
            .unwrap_or_default()
    }

    /// Whether the material casts a shadow; ObjectParam `ShadowCast` sets it at spawn.
    pub fn casts_shadow(&self) -> bool {
        self.m_uFlags
            .contains(cMaterialDrawRecordFlag::CASTS_SHADOW)
    }

    /// Lets the material cast a shadow or not, the bit ObjectParam `ShadowCast` writes.
    pub fn set_casts_shadow(&mut self, on: bool) {
        self.m_uFlags
            .set_flag(cMaterialDrawRecordFlag::CASTS_SHADOW, on);
    }

    /// Slots that reference a texture; a zero id means the slot is unused.
    pub fn used_texture_slots(&self) -> impl Iterator<Item = (usize, &cMaterialTextureSlot)> {
        self.m_TextureSlots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.m_uTextureId != 0)
    }
}

impl cTexture {
    /// The D3D texture behind this holder, once it has been uploaded.
    pub fn d3d_texture(&self) -> Option<ID3D11Texture2D> {
        let implementation = unsafe { self.m_pTexture.as_ref() }?;
        unsafe { implementation.m_pViews.as_ref() }?.m_pTexture.clone()
    }
}

/// False when the graphics device exists but holds no Direct3D 11 device, true otherwise, including before the graphics device is created.
pub fn d3d11_available() -> bool {
    let Some(graphics) = (unsafe { game_globals().g_GraphicsGlobals.m_pGraphics.as_ref() }) else {
        return true;
    };
    let Some(device) = (unsafe { graphics.m_pGraphicalDevice.as_ref() }) else {
        return true;
    };
    device.d3d_device.is_some()
}

/// The device and context the game renders with.
pub fn game_device() -> Option<(ID3D11Device, ID3D11DeviceContext)> {
    if !d3d11_available() {
        return None;
    }
    let graphics = unsafe { game_globals().g_GraphicsGlobals.m_pGraphics.as_ref() }?;
    let target = unsafe { graphics.display.active_target_container.as_ref() }?;
    Some((
        target.d3d_device_0x10.clone()?,
        target.d3d_device_context_0x8.clone()?,
    ))
}

/// Description of an uploaded texture.
pub fn describe(texture: &ID3D11Texture2D) -> D3D11_TEXTURE2D_DESC {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    unsafe { texture.GetDesc(&mut desc) };
    desc
}

/// Special K checksum of the texture's top mip, the key texture injection replaces by.
///
/// Copies the mip back from the GPU, so this stalls the device: call it for one texture the user
/// asked about, never in a per-frame path. The immediate context is not free threaded, so the
/// caller must already be on the render thread; queue the work with `queue_render` otherwise.
pub fn special_k_hash(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    texture: &ID3D11Texture2D,
) -> Option<u32> {
    let mut desc = describe(texture);
    desc.MipLevels = 1;
    desc.ArraySize = 1;
    desc.Usage = D3D11_USAGE_STAGING;
    desc.BindFlags = 0;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
    desc.MiscFlags = 0;
    desc.SampleDesc.Count = 1;
    desc.SampleDesc.Quality = 0;

    let mut staging: Option<ID3D11Texture2D> = None;
    unsafe { device.CreateTexture2D(&desc, None, Some(&mut staging)) }.ok()?;
    let staging = staging?;

    unsafe { context.CopySubresourceRegion(&staging, 0, 0, 0, 0, texture, 0, None) };

    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    unsafe { context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)) }.ok()?;
    let hash = (!mapped.pData.is_null()).then(|| unsafe {
        crate::gameext::texture_hash::special_k(
            mapped.pData,
            desc.Width,
            desc.Height,
            mapped.RowPitch,
            desc.Format.0 as u32,
        )
    });
    unsafe { context.Unmap(&staging, 0) };
    hash
}

/// Material records the mesh at `mesh_index` is drawn with. The link lives in the model's WMB:
/// each LOD record names, per batch, the mesh group it belongs to and the material it uses, so the
/// records are picked by those indices instead of taking the whole model's set. `mesh_index` is
/// also the mesh group index: `cMesh2_arr` is the array `wmbGroupedMesh::m_uMeshGroupIndex` points
/// into, which is how `SubmitLodMeshesForRender` finds a batch's mesh. Falls back to every record
/// when the WMB is unavailable or names no material for the mesh.
pub fn material_records_of_mesh(model: &cMesh2Info, mesh_index: usize) -> Vec<&cMaterialDrawRecord> {
    let records = model.material_records();
    let indices = unsafe { model.model_data.as_ref() }
        .and_then(|data| unsafe { Wmb3::parse(data.m_pWMB) })
        .map(|wmb| wmb.materials_of_mesh_group(mesh_index))
        .unwrap_or_default();
    if indices.is_empty() {
        return records.iter().collect();
    }
    let picked: Vec<&cMaterialDrawRecord> = indices
        .iter()
        .filter_map(|&index| records.get(index as usize))
        .collect();
    if picked.is_empty() {
        records.iter().collect()
    } else {
        picked
    }
}

/// Every texture the given material records reference, with the id and the uploaded size.
pub fn textures_of<'a>(records: impl IntoIterator<Item = &'a cMaterialDrawRecord>) -> Vec<MeshTexture> {
    let mut out = Vec::new();
    for record in records {
        for (slot_index, slot) in record.used_texture_slots() {
            if out
                .iter()
                .any(|existing: &MeshTexture| existing.id == slot.m_uTextureId)
            {
                continue;
            }
            let Some(texture) = cTextureResourceManager::d3d_texture_by_id(slot.m_uTextureId)
            else {
                out.push(MeshTexture {
                    id: slot.m_uTextureId,
                    slot: slot_index,
                    width: 0,
                    height: 0,
                    format: 0,
                    mip_levels: 0,
                });
                continue;
            };
            let desc = describe(&texture);
            out.push(MeshTexture {
                id: slot.m_uTextureId,
                slot: slot_index,
                width: desc.Width,
                height: desc.Height,
                format: desc.Format.0 as u32,
                mip_levels: desc.MipLevels,
            });
        }
    }
    out
}
