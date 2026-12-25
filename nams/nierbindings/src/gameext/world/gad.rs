//! Graphics adjust manager and post-process filter state views.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::bindings::Hw::GadManager;
use crate::bindings::Hw::Texture::{FilterWork, FilterWorkManager, FogParam};
use crate::bindings::Math::cVec4;
use crate::bindings::UI::HackingFilter;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{GraphicAdjustInfo_GetActive, SetManualFilterOverride};
use crate::bindings::sys::GraphicAdjustInfo;
use crate::game_globals;
use crate::gameext::threads::{Frame, Scene};

impl GraphicAdjustInfo {
    /// Returns the active graphic adjust entry and its room id, if one is active.
    #[allow(deprecated)]
    pub fn active() -> Option<(&'static mut Self, u32)> {
        let mut info = null_mut();
        let mut room_id: *mut u32 = null_mut();
        // SAFETY: `info` and `room_id` are valid output slots written when a non-zero status is returned.
        let found = unsafe { GraphicAdjustInfo_GetActive(&mut info, &mut room_id) };
        if found == 0 {
            return None;
        }
        // SAFETY: non-zero status guarantees `info` points at an active entry.
        unsafe { info.as_mut() }.map(|entry| (entry, room_id.addr() as u32))
    }
}

impl GadManager {
    /// Sets or clears the manual post-process filter override with a blend duration of `transition_secs` seconds.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_manual_filter_override(
        &mut self,
        _scene: &mut Scene<'_>,
        filter: HackingFilter,
        transition_secs: f32,
    ) {
        if !transition_secs.is_finite() {
            return;
        }
        // SAFETY: `self` is a live `GadManager` and `&mut Scene` or caller guarantees exclusive scene access.
        unsafe { SetManualFilterOverride(self, filter, transition_secs.max(0.0)) };
    }
}

/// Owned copy of one fog layer configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogLayerSnapshot {
    /// RGBA fog color applied to geometry.
    pub color: cVec4,
    /// Near distance where fog begins.
    pub near: f32,
    /// Far distance where fog reaches full density.
    pub far: f32,
    /// RGBA fog color applied to background terrain.
    pub scr_color: cVec4,
    /// Layer control bitflags.
    pub flag: u32,
}

impl From<&FogParam> for FogLayerSnapshot {
    fn from(fog: &FogParam) -> Self {
        Self {
            color: fog.color,
            near: fog.fogNear,
            far: fog.fogFar,
            scr_color: fog.scrColor,
            flag: fog.flag,
        }
    }
}

/// Read view of graphics-adjust manager state safe to inspect while rendering runs.
#[derive(Clone, Copy)]
pub struct GadRef<'t> {
    ptr: NonNull<GadManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> GadRef<'t> {
    /// Borrows graphics-adjust state for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_GAD_MANAGER),
            _token: PhantomData,
        }
    }

    /// Borrows graphics-adjust state for reading after update and draw finish.
    pub fn of_frame(_frame: &'t Frame<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_GAD_MANAGER),
            _token: PhantomData,
        }
    }

    fn gad(self) -> &'t GadManager {
        // SAFETY: exposed getters only read frame-updated fields not mutated by the draw worker.
        unsafe { self.ptr.as_ref() }
    }

    /// Accumulated timer in frames tracked by the graphics-adjust manager.
    pub fn frame_timer(self) -> f32 {
        self.gad().frameTimer
    }

    /// Whether deferred shading is enabled.
    pub fn deferred_enabled(self) -> bool {
        self.gad().deferredEnabled.get()
    }

    /// Whether environment reflections are enabled.
    pub fn reflections_enabled(self) -> bool {
        self.gad().reflectionsEnabled.get()
    }

    /// Whether post-process blur is enabled.
    pub fn blur_enabled(self) -> bool {
        self.gad().blurEnabled.get()
    }

    /// Whether ambient occlusion is enabled.
    pub fn sao_enabled(self) -> bool {
        self.gad().saoEnabled.get()
    }

    /// Whether SMAA anti-aliasing is enabled.
    pub fn smaa_enabled(self) -> bool {
        self.gad().smaaEnabled.get()
    }

    /// Texture LOD bias setting index.
    pub fn texture_lod_bias(self) -> i32 {
        self.gad().nTextureQualityLodBias
    }

    /// Shadow quality level setting.
    pub fn shadow_quality(self) -> i32 {
        self.gad().nShadowQuality
    }

    /// Global shadow intensity multiplier.
    pub fn shadow_intensity_factor(self) -> f32 {
        self.gad().shadowIntensityFactor
    }

    /// Current screen fade opacity factor.
    pub fn screen_fade_alpha(self) -> f32 {
        self.gad().screenFadeAlpha
    }

    /// Identifier of the room whose graphics profile is active.
    pub fn active_room_id(self) -> u32 {
        self.gad().activeRoomId
    }

    /// Room identifier derived from the player's current position.
    pub fn player_room_id(self) -> i32 {
        self.gad().roomIdFromPlayerPos
    }

    /// Active graphics-adjust zone identifier.
    pub fn zone_id(self) -> i32 {
        self.gad().zoneID
    }

    /// Active sky dome profile identifier.
    pub fn sky_id(self) -> u32 {
        self.gad().skyId
    }

    /// Active filter index within the room's graphics profile.
    pub fn current_filter_no(self) -> i32 {
        self.gad().currentFilterNo
    }

    /// Target fog filter identifier being blended toward.
    pub fn target_fog_filter_id(self) -> i32 {
        self.gad().targetFogFilterId
    }

    /// Target color-grading LUT identifier being blended toward.
    pub fn target_grading_id(self) -> i32 {
        self.gad().targetGradingId
    }

    /// Target fog LUT identifier being blended toward.
    pub fn target_fog_id(self) -> i32 {
        self.gad().targetFogId
    }

    /// Blend factor between previous and current fog LUT textures.
    pub fn fog_lut_blend_factor(self) -> f32 {
        self.gad().blendFactor_FogLUT
    }

    /// Blend factor between previous and current color-grading LUT textures.
    pub fn grading_blend_factor(self) -> f32 {
        self.gad().blendFactor_Grading
    }

    /// Whether a script or manual filter override is active.
    pub fn is_filter_override_active(self) -> bool {
        self.gad().filterOverrideActive.get()
    }

    /// Whether a cutscene graphics profile is active.
    pub fn is_cutscene_filter_active(self) -> bool {
        self.gad().isCutsceneFilterActive.get()
    }

    /// Whether a manual filter override is active.
    pub fn is_manual_filter_active(self) -> bool {
        self.gad().manualFilterActive.get()
    }

    /// Identifier of the active manual filter preset.
    pub fn manual_filter_type(self) -> i32 {
        self.gad().manualFilterType
    }

    /// Current post-process filter intensity multiplier.
    pub fn filter_intensity(self) -> f32 {
        self.gad().filterIntensity
    }
}

/// Read view of one post-process and fog filter record.
#[derive(Clone, Copy)]
pub struct FilterWorkRef<'t> {
    work: &'t FilterWork,
}

impl<'t> FilterWorkRef<'t> {
    /// Wraps a borrowed filter record for reading.
    pub fn new(work: &'t FilterWork) -> Self {
        Self { work }
    }

    /// Four-word filter feature flag bitmask.
    pub fn flags(self) -> [u32; 4] {
        self.work.flags
    }

    /// Saturation control vector.
    pub fn saturation(self) -> cVec4 {
        self.work.saido
    }

    /// Primary color tint vector.
    pub fn color(self) -> cVec4 {
        self.work.color
    }

    /// Background color tint vector.
    pub fn bg_color(self) -> cVec4 {
        self.work.bgColor
    }

    /// Glare and bloom tint vector.
    pub fn glare_color(self) -> cVec4 {
        self.work.glareColor
    }

    /// Additive color offset vector.
    pub fn add_color(self) -> cVec4 {
        self.work.addColor
    }

    /// Source file index this filter record came from.
    pub fn filter_gad_index(self) -> i32 {
        self.work.filterGadIndex
    }

    /// Filter number identifying this record inside its room profile.
    pub fn filter_no(self) -> i32 {
        self.work.filterNo
    }

    /// HDR dynamic range parameter.
    pub fn hdr_range(self) -> f32 {
        self.work.hdr_range
    }

    /// Base auto-exposure luminance target.
    pub fn kido_base(self) -> f32 {
        self.work.kido_base
    }

    /// Auto-exposure luminance adaptation range.
    pub fn kido_range(self) -> f32 {
        self.work.kido_range
    }

    /// Minimum clamped exposure luminance.
    pub fn kido_min(self) -> f32 {
        self.work.kido_min
    }

    /// Maximum clamped exposure luminance.
    pub fn kido_max(self) -> f32 {
        self.work.kido_max
    }

    /// Saturation range scaling factor.
    pub fn saido_range(self) -> f32 {
        self.work.saido_range
    }

    /// Auto-exposure adaptation speed.
    pub fn kido_speed(self) -> f32 {
        self.work.kido_spd
    }

    /// Snapshot of fog layer `index` (0..16), or `None` when out of range.
    pub fn fog_layer(self, index: usize) -> Option<FogLayerSnapshot> {
        self.work.fogParams.get(index).map(FogLayerSnapshot::from)
    }
}

impl<'t> From<&'t FilterWork> for FilterWorkRef<'t> {
    fn from(work: &'t FilterWork) -> Self {
        Self::new(work)
    }
}

/// Write view of an exclusively borrowed filter record.
pub struct FilterWorkMut<'t> {
    work: &'t mut FilterWork,
}

impl<'t> FilterWorkMut<'t> {
    /// Wraps an exclusively borrowed filter record for changes.
    pub fn new(work: &'t mut FilterWork) -> Self {
        Self { work }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> FilterWorkRef<'_> {
        FilterWorkRef { work: self.work }
    }

    /// Sets the saturation control vector.
    pub fn set_saturation(&mut self, saturation: cVec4) {
        self.work.saido = saturation;
    }

    /// Sets the primary color tint vector.
    pub fn set_color(&mut self, color: cVec4) {
        self.work.color = color;
    }

    /// Sets the background color tint vector.
    pub fn set_bg_color(&mut self, color: cVec4) {
        self.work.bgColor = color;
    }

    /// Sets the glare and bloom tint vector.
    pub fn set_glare_color(&mut self, color: cVec4) {
        self.work.glareColor = color;
    }

    /// Sets the additive color offset vector.
    pub fn set_add_color(&mut self, color: cVec4) {
        self.work.addColor = color;
    }

    /// Sets the HDR dynamic range parameter.
    pub fn set_hdr_range(&mut self, range: f32) {
        self.work.hdr_range = range;
    }

    /// Updates base, range, min, max, and speed auto-exposure parameters.
    pub fn set_kido_params(&mut self, base: f32, range: f32, min: f32, max: f32, speed: f32) {
        self.work.kido_base = base;
        self.work.kido_range = range;
        self.work.kido_min = min;
        self.work.kido_max = max;
        self.work.kido_spd = speed;
    }

    /// Writes `layer` into fog slot `index` (0..16), returning false when out of range.
    pub fn set_fog_layer(&mut self, index: usize, layer: FogLayerSnapshot) -> bool {
        let Some(dst) = self.work.fogParams.get_mut(index) else {
            return false;
        };
        dst.color = layer.color;
        dst.fogNear = layer.near;
        dst.fogFar = layer.far;
        dst.scrColor = layer.scr_color;
        dst.flag = layer.flag;
        true
    }
}

impl<'t> From<&'t mut FilterWork> for FilterWorkMut<'t> {
    fn from(work: &'t mut FilterWork) -> Self {
        Self::new(work)
    }
}

/// Read view of the active post-process and fog blend manager.
#[derive(Clone, Copy)]
pub struct FilterManagerRef<'t> {
    ptr: NonNull<FilterWorkManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> FilterManagerRef<'t> {
    /// Borrows the filter manager for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&game_globals().g_FilterGlobalWork.m_WorkManager),
            _token: PhantomData,
        }
    }

    /// Borrows the filter manager for reading after update and draw finish.
    pub fn of_frame(_frame: &'t Frame<'_>) -> Self {
        Self {
            ptr: NonNull::from(&game_globals().g_FilterGlobalWork.m_WorkManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t FilterWorkManager {
        // SAFETY: filter work manager records are only updated during the frame tick after draw completes.
        unsafe { self.ptr.as_ref() }
    }

    /// Blended filter record consumed by rendering shaders.
    pub fn render_output(self) -> FilterWorkRef<'t> {
        FilterWorkRef::new(&self.mgr().renderOutput)
    }

    /// Current target filter record.
    pub fn current(self) -> FilterWorkRef<'t> {
        FilterWorkRef::new(&self.mgr().current)
    }

    /// Previous filter record prior to the active blend.
    pub fn previous(self) -> FilterWorkRef<'t> {
        FilterWorkRef::new(&self.mgr().previous)
    }

    /// Normalized blend progress from 0 to 1.
    pub fn blend_progress(self) -> f32 {
        self.mgr().blendProgress
    }

    /// Elapsed blend time in frames.
    pub fn blend_frame(self) -> f32 {
        self.mgr().blendFrame
    }

    /// Total blend duration in frames.
    pub fn blend_duration(self) -> f32 {
        self.mgr().blendDuration
    }

    /// Current blend interpolation weight.
    pub fn blend_factor(self) -> f32 {
        self.mgr().blendFactor
    }

    /// Computed HDR exposure scale factor.
    pub fn hdr_scale_factor(self) -> f32 {
        self.mgr().hdrScaleFactor
    }

    /// Reciprocal of the active HDR dynamic range.
    pub fn inv_hdr_range(self) -> f32 {
        self.mgr().invHdrRange
    }

    /// Current auto-exposure luminance offset.
    pub fn kido_offset(self) -> f32 {
        self.mgr().kidoOffset
    }

    /// Whether the camera or player is inside a primitive filter area.
    pub fn is_inside_primitive_area(self) -> bool {
        self.mgr().isInsidePrimitiveArea.get()
    }

    /// Filter identifier selected by the active area volume.
    pub fn area_filter_id(self) -> u32 {
        self.mgr().areaFilterId
    }

    /// Sub-filter identifier selected by the active area volume.
    pub fn area_sub_filter_id(self) -> u32 {
        self.mgr().areaSubFilterId
    }

    /// Whether the filter manager has been initialized.
    pub fn is_initialized(self) -> bool {
        self.mgr().initialized.get()
    }
}
