//! Levels of detail.
//!
//! A model's WMB groups its meshes into LODs, each a run of meshes under a LOD name and a level.
//! Whether a LOD draws is decided by two switches on the model instance. The LOD name can be
//! switched off, and the level has to be set in the active LOD mask of every camera state of the
//! model; a level of -1 draws regardless of the mask.

use crate::bindings::cModel::cModelWork::{cLod, cMesh2Info, cMeshCameraState};

/// One LOD of a model, with the state of both switches.
#[derive(Clone, Copy)]
pub struct LodEntry {
    pub lod_name_index: i32,
    /// -1 draws regardless of the active mask.
    pub lod_level: i32,
    pub mesh_start: i32,
    pub mesh_count: i32,
    pub name_enabled: bool,
    pub level_visible: bool,
}

fn lods(info: &cMesh2Info) -> &[cLod] {
    let Some(data) = (unsafe { info.model_data.as_ref() }) else {
        return &[];
    };
    let count = usize::try_from(data.m_nLODS).unwrap_or(0);
    if data.m_pLODS.is_null() || count == 0 {
        return &[];
    }
    unsafe { core::slice::from_raw_parts(data.m_pLODS, count) }
}

fn name_flags(info: &mut cMesh2Info) -> &mut [i32] {
    let count = usize::try_from(info.m_nLodNames).unwrap_or(0);
    if info.m_pLodNameEnabled.is_null() || count == 0 {
        return &mut [];
    }
    unsafe { core::slice::from_raw_parts_mut(info.m_pLodNameEnabled, count) }
}

fn camera_states(info: &mut cMesh2Info) -> &mut [cMeshCameraState] {
    let count = usize::try_from(info.m_nMatrixTables).unwrap_or(0);
    if info.m_pMatrixTableStates.is_null() || count == 0 {
        return &mut [];
    }
    unsafe { core::slice::from_raw_parts_mut(info.m_pMatrixTableStates, count) }
}

fn level_visible(info: &mut cMesh2Info, lod_level: i32) -> bool {
    if lod_level < 0 {
        return true;
    }
    let bit = 1u32 << (lod_level as u32 & 0x1f);
    let states = camera_states(info);
    !states.is_empty() && states.iter().all(|s| (s.m_uActiveLodMask & bit) != 0)
}

/// Every LOD this model has, with the state of both switches.
pub fn lod_entries(info: &mut cMesh2Info) -> Vec<LodEntry> {
    let entries: Vec<(i32, i32, i32, i32)> = lods(info)
        .iter()
        .map(|l| {
            (
                l.m_iLodNameIndex,
                l.m_iLodLevel,
                l.m_iMeshStart,
                l.m_nGroupedMeshes,
            )
        })
        .collect();

    entries
        .into_iter()
        .map(|(name_index, level, start, count)| {
            let name_enabled = usize::try_from(name_index)
                .ok()
                .and_then(|i| name_flags(info).get(i).copied())
                .is_none_or(|v| v != 0);
            LodEntry {
                lod_name_index: name_index,
                lod_level: level,
                mesh_start: start,
                mesh_count: count,
                name_enabled,
                level_visible: level_visible(info, level),
            }
        })
        .collect()
}

/// Shows or hides every LOD carrying `lod_name_index`. Sticks until changed again.
pub fn set_lod_name_enabled(info: &mut cMesh2Info, lod_name_index: i32, enabled: bool) {
    let Ok(index) = usize::try_from(lod_name_index) else {
        return;
    };
    if let Some(flag) = name_flags(info).get_mut(index) {
        *flag = i32::from(enabled);
    }
}

/// Shows or hides `lod_level` on every camera of this model. Re-apply each frame to keep it.
pub fn set_lod_level_visible(info: &mut cMesh2Info, lod_level: i32, visible: bool) {
    if lod_level < 0 {
        return;
    }
    let bit = 1u32 << (lod_level as u32 & 0x1f);
    for state in camera_states(info) {
        if visible {
            state.m_uActiveLodMask |= bit;
        } else {
            state.m_uActiveLodMask &= !bit;
        }
    }
}
