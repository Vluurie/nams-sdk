//! `cModel`: a model standing in the world.
//!
//! The bottom of the class chain, below `cObj`, is the model itself: a transform that says where
//! it stands and which way it faces, and the geometry it is drawn with. The geometry comes from
//! the object's WMB, and whatever one model changes about it is kept per mesh beside that data, so
//! a single copy can hide a part or recolor it without touching the others.

use std::ffi::CString;
use std::mem::{transmute, transmute_copy};
use std::ptr::from_ref;
use std::slice;

use nams_sdk_derive::with_unchecked;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    ModelInfoExt_SetAlpha, cMesh2Info_ModifyAllMaterialFlags, cMesh2Info_SetMeshShow,
    cModel_FacingToPointAngleDifference, cModel_IsBuddyInFrontHemisphere, cModel_IsFacingHighLedge,
    cModel_IsPointInFrontHemisphere, cModel_StorePositionLayoutState,
};
use crate::bindings::{
    BOOL,
    Effect::Enlighten::Geo_GeoGuid,
    Hw::{self, cVec3},
    Math::cVec4,
    cModel::{
        Behavior::{ModelInfo, ModelInfoRef, ModelnfoMode},
        cModel,
        cModelWork::{
            GuidWords, cBoneExt, cMesh2, cMesh2Info, cMesh2InfoFlag, cModelData,
            cModelEnlightenSystemRef,
        },
    },
    func_ptr::Behavior_FinalizeSkeletonAndCollision,
    funcgen::Funcs::{
        GetGridNr, cMesh2Info_SetAllMeshVisibility, cModel_GetMainBone,
        cModelData_GetMeshIndexByName,
    },
    hap::MapResolutionType,
};
use crate::gameext::threads::{CanPlay, Scene};
use crate::{AsCString, CStrPtr};

pub fn get_grid_nr(x: i32, z: i32, lowres: bool) -> u32 {
    unsafe {
        GetGridNr(
            x,
            z,
            if lowres {
                MapResolutionType::LOW
            } else {
                MapResolutionType::HIGH
            },
        )
    }
}

impl cModel {
    // ─── virtual (vtable-dispatched) methods ──────────────────────────────────

    /// `cModel::UpdatePhysics` vtable slot — recomputes the physics/transform state.
    pub fn update_physics(&mut self) {
        unsafe {
            transmute::<Behavior_FinalizeSkeletonAndCollision, unsafe extern "C" fn(*mut cModel)>(
                (&*self.vt).vFinalizeSkeletonAndCollision,
            )(self)
        }
    }

    ///Gets the position of the [cModel]
    #[inline(always)]
    pub const fn get_pos(&self) -> Hw::cVec3 {
        self.model_transform_0x10.position
    }
    /// The model's main bone; models without one hand back their own transform in its place.
    #[allow(deprecated)]
    pub fn main_bone(&mut self) -> &mut cBoneExt {
        unsafe { &mut *cModel_GetMainBone(self) }
    }

    ///Gets the rotation on the Y plane of the [cModel]
    pub const fn get_rot(&self) -> f32 {
        self.model_transform_0x10.rotation.y
    }

    ///Gets the rotation on the Y plane of the [cModel]
    pub const fn get_rot_full(&self) -> cVec3 {
        self.model_transform_0x10.rotation
    }

    /// The model's scale per axis.
    pub const fn get_scale(&self) -> Hw::cVec3 {
        self.model_transform_0x10.scale
    }

    /// Sets the world position of the [cModel]; call [`Self::update_physics`] afterwards when writing after `vPostUpdate` so bones and collision refresh in the same frame.
    pub const fn set_pos(&mut self, pos: Hw::cVec3) {
        self.model_transform_0x10.position = pos;
    }

    ///Sets the rotation on the Y plane of the [cModel]
    pub const fn set_rot(&mut self, rot: f32) {
        self.model_transform_0x10.rotation.y = rot;
    }
    ///Sets the rotation of the [cModel]
    pub const fn set_rot_full(&mut self, rot: Hw::cVec3) {
        self.model_transform_0x10.rotation = rot;
    }

    ///Sets the scale of the [cModel]
    pub const fn set_scale(&mut self, scale: Hw::cVec3) {
        self.model_transform_0x10.scale = scale;
    }

    /// Turns the model to look along `direction` in the ground plane.
    pub fn face(&mut self, direction: cVec3) {
        self.set_rot(direction.yaw());
    }

    /// `offset` (x right, y up, z forward) placed in the world at this model's position and
    /// yaw.
    pub fn local_to_world(&self, offset: cVec3) -> cVec3 {
        self.get_pos() + offset.rotated_yaw(self.get_rot())
    }

    /// Whether `pos` lies in the cone ahead of the model: at most `range` along the facing
    /// (0 = unlimited) and no further sideways than `angle_deg` opens plus `near_radius`.
    pub fn in_forward_cone(
        &self,
        pos: cVec3,
        angle_deg: f32,
        range: f32,
        near_radius: f32,
    ) -> bool {
        let to = pos - self.get_pos();
        let (sin, cos) = self.get_rot().sin_cos();
        let along = to.x * sin + to.z * cos;
        if along < 0.0 || (range > 0.0 && along > range) {
            return false;
        }
        let side = (to.x * cos - to.z * sin).abs();
        side <= along * angle_deg.to_radians().tan() + near_radius
    }
}

impl cMesh2 {
    pub const fn get_color(&self) -> cVec4 {
        self.m_vColor
    }

    pub const fn set_color(&mut self, color: cVec4) {
        self.m_vColor = color;
        self.m_bUpdate = 1;
    }

    /// Whether this mesh is marked visible.
    pub fn is_visible(&self) -> bool {
        self.m_bShow != 0
    }

    /// Shows or hides this mesh.
    pub fn set_visible(&mut self, visible: bool) {
        self.m_bShow = visible as i32;
    }
}

impl ModelInfo {
    pub const fn get_tint(&self) -> cVec4 {
        self.m_vTint
    }

    pub fn set_tint(&mut self, tint: cVec4) {
        self.m_vTint = tint;
        let cur: i32 = unsafe { transmute_copy(&self.flag_0xd0_transparency_related) };
        let tint_bit: i32 = unsafe { transmute_copy(&ModelnfoMode::MAYBE_DITHER_OR_PARTIAL_TRANS) };
        self.flag_0xd0_transparency_related = unsafe { transmute_copy(&(cur | tint_bit)) };
    }
}

impl cModel {
    pub fn set_tint(&mut self, tint: cVec4) -> bool {
        unsafe {
            let Some(model_info) = self.modelInfoExt.p_model_info.as_mut() else {
                return false;
            };
            model_info.set_tint(tint);
            true
        }
    }

    pub fn get_tint(&self) -> Option<cVec4> {
        unsafe { self.modelInfoExt.p_model_info.as_ref() }.map(|m| m.get_tint())
    }

    /// Current tint alpha of this model, or `None` when no `ModelInfo` is attached.
    pub fn alpha(&self) -> Option<f32> {
        self.get_tint().map(|tint| tint.w)
    }

    /// Sets this model's tint alpha without modifying RGB tint channels, returning `false` when no `ModelInfo` is attached.
    #[allow(deprecated)]
    pub fn set_alpha(&mut self, alpha: f32) -> bool {
        // SAFETY: `self` is a live `cModel` and the callee null-checks `p_model_info`.
        unsafe { ModelInfoExt_SetAlpha(&mut self.modelInfoExt.base, alpha) }.get()
    }

    /// Signed yaw angle in radians from this model's facing toward `target_pos`.
    #[allow(deprecated)]
    pub fn angle_to(&self, mut target_pos: cVec3) -> f32 {
        // SAFETY: `self` is a live `cModel`, `target_pos` is a local, and the callee only reads both.
        unsafe { cModel_FacingToPointAngleDifference(from_ref(self).cast_mut(), &mut target_pos) }
    }

    /// Whether `point` lies strictly in front of this model's horizontal facing hemisphere.
    #[allow(deprecated)]
    pub fn is_point_in_front_hemisphere(&self, mut point: cVec3) -> bool {
        // SAFETY: `self` is a live `cModel`, `point` is a local, and the callee only reads both.
        unsafe { cModel_IsPointInFrontHemisphere(from_ref(self).cast_mut(), &mut point) }.get()
    }

    /// Whether the played character's active buddy (or Pascal fallback) lies in this model's front hemisphere.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn is_buddy_in_front_hemisphere(&self, _scene: &Scene<'_>) -> bool {
        // SAFETY: `self` is a live `cModel` and `&Scene` guarantees safe read access to player and buddy entities.
        unsafe { cModel_IsBuddyInFrontHemisphere(from_ref(self).cast_mut()) }.get()
    }

    /// Whether a probe 1 m forward and 2 m up finds a drop greater than 10 m ahead of this model.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn is_facing_high_ledge(&self, _token: &impl CanPlay) -> bool {
        // SAFETY: `self` is a live `cModel` and caller upholds the thread invariant.
        unsafe { cModel_IsFacingHighLedge(from_ref(self).cast_mut()) }.get()
    }

    /// Saves this model's current XYZ position into its layout state properties (`trans_X`/`Y`/`Z`).
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn store_position_layout_state(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `cModel` and caller upholds the thread invariant.
        unsafe { cModel_StorePositionLayoutState(self) };
    }

    /// Adds `offset` to this model's world position.
    pub fn offset_position(&mut self, offset: cVec3) {
        self.model_transform_0x10.position.add_assign(&offset);
    }
}

impl cMesh2Info {
    /// The model's meshes, empty while it has none.
    pub fn meshes(&self) -> &[cMesh2] {
        unsafe {
            let Some(first) = self.cMesh2_arr.as_ref() else {
                return &[];
            };
            if self.cMesh2_n <= 0 {
                return &[];
            }
            slice::from_raw_parts(first as *const cMesh2, self.cMesh2_n as usize)
        }
    }

    /// The model's meshes for changes, empty while it has none.
    pub fn meshes_mut(&mut self) -> &mut [cMesh2] {
        unsafe {
            let Some(first) = self.cMesh2_arr.as_mut() else {
                return &mut [];
            };
            if self.cMesh2_n <= 0 {
                return &mut [];
            }
            slice::from_raw_parts_mut(first as *mut cMesh2, self.cMesh2_n as usize)
        }
    }

    /// Shows or hides every mesh of the model.
    pub fn set_all_visible(&mut self, visible: bool) {
        unsafe { cMesh2Info_SetAllMeshVisibility(self, visible as i32) }
    }

    /// Shows or hides the first mesh named exactly `name`; nothing happens without model data or when no mesh has that name.
    pub fn set_mesh_visible(&mut self, name: &str, visible: bool) {
        unsafe {
            let Some(model_data) = self.model_data.as_ref() else {
                return;
            };
            let idx = model_data.get_mesh_index_by_name(name);
            if idx < 0 || idx >= self.cMesh2_n {
                return;
            }
            if let Some(mesh) = self.meshes_mut().get_mut(idx as usize) {
                mesh.m_bShow = visible as i32;
            }
        }
    }

    /// Shows or hides every mesh whose name contains `substr` as a substring.
    #[allow(deprecated)]
    pub fn set_meshes_matching_visible(&mut self, substr: &str, visible: bool) {
        let Ok(c_name) = CString::new(substr) else {
            return;
        };
        // SAFETY: `self` is a live `cMesh2Info` and `c_name` is a NUL-terminated string valid for the call.
        unsafe { cMesh2Info_SetMeshShow(self, c_name.as_cptr(), BOOL::from(visible)) };
    }

    /// Hides the first mesh of each name in `names`, skipping names the model lacks.
    pub fn hide_meshes(&mut self, names: &[&str]) {
        for name in names {
            self.set_mesh_visible(name, false);
        }
    }

    /// Shows the first mesh of each name in `names`, skipping names the model lacks.
    pub fn show_meshes(&mut self, names: &[&str]) {
        for name in names {
            self.set_mesh_visible(name, true);
        }
    }

    pub fn set_mesh_color(&mut self, name: &str, color: cVec4) -> bool {
        unsafe {
            let Some(model_data) = self.model_data.as_ref() else {
                return false;
            };
            let idx = model_data.get_mesh_index_by_name(name);
            if idx < 0 || idx >= self.cMesh2_n {
                return false;
            }
            let Some(mesh) = self.meshes_mut().get_mut(idx as usize) else {
                return false;
            };
            mesh.set_color(color);
            true
        }
    }

    /// Whether frustum culling is enabled on this mesh info.
    pub fn is_frustum_culling_enabled(&self) -> bool {
        self.m_Flags.contains(cMesh2InfoFlag::FRUSTUM_CULLING)
    }

    /// Enables or disables frustum culling on this mesh info.
    pub fn set_frustum_culling(&mut self, enabled: bool) {
        self.m_Flags
            .set_flag(cMesh2InfoFlag::FRUSTUM_CULLING, enabled);
    }

    /// Shows or hides the mesh at `index`, returning `false` when `index` is out of range.
    pub fn set_mesh_visible_at(&mut self, index: usize, visible: bool) -> bool {
        let Some(mesh) = self.meshes_mut().get_mut(index) else {
            return false;
        };
        mesh.set_visible(visible);
        true
    }

    /// Hides the mesh at each index in `indices`, skipping out-of-range indices.
    pub fn hide_meshes_at(&mut self, indices: &[usize]) {
        for &index in indices {
            self.set_mesh_visible_at(index, false);
        }
    }

    /// Shows the mesh at each index in `indices`, skipping out-of-range indices.
    pub fn show_meshes_at(&mut self, indices: &[usize]) {
        for &index in indices {
            self.set_mesh_visible_at(index, true);
        }
    }

    /// Copies per-mesh visibility flags pairwise from `src` into this mesh info.
    pub fn copy_mesh_visibility_from(&mut self, src: &cMesh2Info) {
        for (src_mesh, dst_mesh) in src.meshes().iter().zip(self.meshes_mut().iter_mut()) {
            dst_mesh.m_bShow = src_mesh.m_bShow;
        }
    }

    /// Enables or disables shadow casting across all material draw records of this mesh info.
    #[allow(deprecated)]
    pub fn set_all_materials_cast_shadow(&mut self, enable: bool) {
        // SAFETY: `self` is a live `cMesh2Info` whose material draw records are valid for the loop.
        unsafe { cMesh2Info_ModifyAllMaterialFlags(self, BOOL::from(enable)) };
    }
}

impl cModelData {
    /// Index of the first mesh named exactly `name`, case included; -1 when no mesh has that name.
    pub fn get_mesh_index_by_name(&self, name: &str) -> i32 {
        unsafe { cModelData_GetMeshIndexByName(transmute_copy(&self), name.as_cstring().as_cptr()) }
    }

    /// The Enlighten systems this WMB references, by GUID.
    pub fn enlighten_systems(&self) -> &[cModelEnlightenSystemRef] {
        let count = usize::try_from(self.m_nEnlightenSystems).unwrap_or(0);
        if self.m_pEnlightenSystems.is_null() || count == 0 {
            return &[];
        }
        unsafe { slice::from_raw_parts(self.m_pEnlightenSystems, count) }
    }
}

impl GuidWords {
    /// WMB stores the GUID as four words; the Enlighten meta compares `(w0<<32|w1, w2<<32|w3)`.
    pub fn to_guid(&self) -> Geo_GeoGuid {
        Geo_GeoGuid {
            lo: (u64::from(self.w0) << 32) | u64::from(self.w1),
            hi: (u64::from(self.w2) << 32) | u64::from(self.w3),
        }
    }
}

impl ModelInfoRef {
    /// Sets the tint alpha on this model info.
    #[allow(deprecated)]
    pub fn set_alpha(&mut self, alpha: f32) -> bool {
        // SAFETY: `self` is a live `ModelInfoRef`.
        unsafe { ModelInfoExt_SetAlpha(self, alpha) }.get()
    }
}
