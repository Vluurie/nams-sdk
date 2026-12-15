//! Cascade shadow parameter views.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::Texture::{cShadowParam, cShadowParams};
use crate::bindings::Hw::cVec3;
use crate::game_globals;
use crate::gameext::threads::{Frame, Scene};

/// Owned copy of one cascade shadow parameter set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowParamSnapshot {
    /// Source file index this parameter set came from.
    pub gad_file_index: i32,
    /// Filter number identifying this parameter set.
    pub filter_no: i32,
    /// Camera forward offset applied to the shadow frustum.
    pub shadow_cam_offset: f32,
    /// Four cascade split depths in world units.
    pub split_points: [f32; 4],
    /// Four cascade margin offsets.
    pub margin_offsets: [f32; 4],
    /// Four cascade blur strengths.
    pub blur_strengths: [f32; 4],
    /// Base shadow attenuation value.
    pub nki_shadow_base: f32,
}

impl From<&cShadowParam> for ShadowParamSnapshot {
    fn from(param: &cShadowParam) -> Self {
        Self {
            gad_file_index: param.gadFileIndex,
            filter_no: param.filterNo,
            shadow_cam_offset: param.m_shadowCamOffset,
            split_points: param.m_splitPoint,
            margin_offsets: param.m_marginOffset,
            blur_strengths: param.m_bokeStrength,
            nki_shadow_base: param.m_nkiShadowBase,
        }
    }
}

/// Read view of cascade shadow state safe to inspect while rendering runs.
#[derive(Clone, Copy)]
pub struct ShadowsRef<'t> {
    ptr: NonNull<cShadowParams>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ShadowsRef<'t> {
    /// Borrows cascade shadow state for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().C_SHADOW_PARAM),
            _token: PhantomData,
        }
    }

    /// Borrows cascade shadow state for reading after update and draw finish.
    pub fn of_frame(_frame: &'t Frame<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().C_SHADOW_PARAM),
            _token: PhantomData,
        }
    }

    fn params(self) -> &'t cShadowParams {
        // SAFETY: exposed getters only read fields updated on the frame tick and never mutated by the draw worker.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether cascade shadows are currently enabled.
    pub fn is_enabled(self) -> bool {
        self.params().shadows_enabled.get()
    }

    /// Snapshot of the active shadow parameters before per-frame cascade scaling.
    pub fn current(self) -> ShadowParamSnapshot {
        ShadowParamSnapshot::from(&self.params().current)
    }

    /// Snapshot of the shadow parameters consumed by the renderer.
    pub fn render_output(self) -> ShadowParamSnapshot {
        ShadowParamSnapshot::from(&self.params().renderOutput)
    }

    /// Near clip distance of the shadow projection.
    pub fn near_clip(self) -> f32 {
        self.params().shadowNearClip
    }

    /// Far clip distance of the shadow projection.
    pub fn far_clip(self) -> f32 {
        self.params().shadowFarClip
    }

    /// World origin of the shadow frustum.
    pub fn origin(self) -> cVec3 {
        self.params().shadowOrigin
    }

    /// World-space light direction vector used for shadow casting.
    pub fn light_dir(self) -> cVec3 {
        self.params().shadowLightDir
    }

    /// Remaining frames in the active shadow parameter blend.
    pub fn blend_frames_remaining(self) -> i32 {
        self.params().blendFramesRemaining
    }

    /// World-space minimum and maximum corners of the shadow volume bounds.
    pub fn volume_aabb(self) -> (cVec3, cVec3) {
        let params = self.params();
        (
            params.shadowVolumeAabbMin.into(),
            params.shadowVolumeAabbMax.into(),
        )
    }
}

/// Write view of cascade shadow parameters applied on the next frame tick.
pub struct ShadowsMut<'t> {
    ptr: NonNull<cShadowParams>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> ShadowsMut<'t> {
    /// Borrows cascade shadow parameters for changes on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().C_SHADOW_PARAM),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> ShadowsRef<'_> {
        ShadowsRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn current_mut(&mut self) -> &mut cShadowParam {
        // SAFETY: `&mut Scene` excludes other scene writers and the draw worker only reads `renderOutput`, never `current`.
        unsafe { &mut self.ptr.as_mut().current }
    }

    /// Sets the camera forward offset applied to the shadow frustum.
    pub fn set_shadow_cam_offset(&mut self, offset: f32) {
        self.current_mut().m_shadowCamOffset = offset;
    }

    /// Sets the four cascade split depths in world units.
    pub fn set_split_points(&mut self, splits: [f32; 4]) {
        self.current_mut().m_splitPoint = splits;
    }

    /// Sets the four cascade margin offsets.
    pub fn set_margin_offsets(&mut self, margins: [f32; 4]) {
        self.current_mut().m_marginOffset = margins;
    }

    /// Sets the four cascade blur strengths.
    pub fn set_blur_strengths(&mut self, strengths: [f32; 4]) {
        self.current_mut().m_bokeStrength = strengths;
    }

    /// Sets the base shadow attenuation value.
    pub fn set_nki_shadow_base(&mut self, base: f32) {
        self.current_mut().m_nkiShadowBase = base;
    }

    /// Clears the remaining shadow parameter blend countdown so current parameters hold.
    pub fn stop_blend(&mut self) {
        // SAFETY: `&mut Scene` excludes other scene writers and `blendFramesRemaining` is only read on the frame tick.
        unsafe {
            self.ptr.as_mut().blendFramesRemaining = 0;
        }
    }
}
