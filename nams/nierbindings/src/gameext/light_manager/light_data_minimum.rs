//! One look, as a `.gad` file describes it and as the light manager blends it.

use crate::bindings::Hw::Texture::{
    CamFrustumParam, DiffusionParam, DirLightAngles, SAO_Param1, SAO_Param2, SSSSS_Param,
    VelocityParam, VleColor, VleParams, VleStepSize, WindParam, Wtr02Param, cLightApplyScale,
    cLightDataMinimum, cLightSaveWork,
};
use crate::bindings::Math::cVec4;
use crate::bindings::funcgen::Funcs::cLightDataMinimum_ctor;
use std::mem::MaybeUninit;

impl DirLightAngles {
    /// Directional light angles in degrees: `horizontal` tilts the light away from the vertical axis, `vertical` turns it around that axis.
    pub fn new(horizontal: f32, vertical: f32) -> Self {
        let mut angles = unsafe { std::mem::zeroed::<Self>() };
        angles.horizontal = horizontal;
        angles.vertical = vertical;
        angles
    }
}

impl cLightDataMinimum {
    /// Light data with only its vtables set (its own, the eight apply scales' and the 64 stored lights'); every value is left uninitialised.
    pub fn new() -> Self {
        let mut instance = MaybeUninit::<Self>::uninit();
        unsafe {
            (*cLightDataMinimum_ctor)(instance.as_mut_ptr());
            instance.assume_init()
        }
    }

    /// The id of the room whose `.gad` file holds the look; the light manager's slots carry it to tell which look a light belongs to.
    pub fn gad_file_index(&self) -> i32 {
        self.gadFileIndex
    }

    /// The look's filter number; with `gad_file_index()` it identifies the look, and the light manager's slots carry both to tell which look a light belongs to.
    pub fn filter_no(&self) -> i32 {
        self.filterNo
    }

    /// Among its bits: 1 sweeps directional light 0's tilt by `dir_angles()[0].horizontal` degrees per frame at normal speed, 128 its heading by `.vertical`, 4 lets this look's ambient occlusion values apply, 16384 hands the shadow cascades to the nearest shadow-casting spot lights.
    pub fn shadow_move(&self) -> i32 {
        self.m_ShadowMove
    }

    /// Sets the bits described at `shadow_move()`.
    pub fn set_shadow_move(&mut self, flags: i32) {
        self.m_ShadowMove = flags;
    }

    /// The four subsurface-scattering blur values the frame sends to the blur pass, z scaled by 0.01 on the way.
    pub fn sssss_param(&self) -> &SSSSS_Param {
        &self.m_SSSSS_Param1
    }

    /// The subsurface-scattering blur values for editing; see `sssss_param()`.
    pub fn sssss_param_mut(&mut self) -> &mut SSSSS_Param {
        &mut self.m_SSSSS_Param1
    }

    pub fn wind_param(&self) -> &WindParam {
        &self.m_windParam
    }

    pub fn wind_param_mut(&mut self) -> &mut WindParam {
        &mut self.m_windParam
    }

    pub fn wind_vec(&self) -> &cVec4 {
        &self.m_windVec
    }

    pub fn set_wind_vec(&mut self, vec: cVec4) {
        self.m_windVec = vec;
    }

    /// Light-shaft settings: x is the distance in meters the sun's shafts reach at least, y the scattering factor g the frame packs as (1-g)², 1+g² and 2g.
    pub fn vle_param(&self) -> &VleParams {
        &self.m_VleParam
    }

    /// The light-shaft settings for editing; see `vle_param()`.
    pub fn vle_param_mut(&mut self) -> &mut VleParams {
        &mut self.m_VleParam
    }

    /// The sun's light-shaft colour (rgb) and strength (intensity), multiplied together with each cascade's step size; a strength of 0 leaves the sun without shafts.
    pub fn vle_color(&self) -> &VleColor {
        &self.m_VleColor
    }

    /// The sun's light-shaft colour for editing; see `vle_color()`.
    pub fn vle_color_mut(&mut self) -> &mut VleColor {
        &mut self.m_VleColor
    }

    /// The four colours the frame sends to the volumetric light's particle texture pass.
    pub fn vle_particle_colors(&self) -> &[cVec4; 4] {
        &self.m_VleParticleColors
    }

    /// The four volumetric particle colours for editing; see `vle_particle_colors()`.
    pub fn vle_particle_colors_mut(&mut self) -> &mut [cVec4; 4] {
        &mut self.m_VleParticleColors
    }

    /// The step length in meters of the sun's light-shaft march in each of the four shadow cascades: a cascade's depth span divided by it gives its step count, and its shaft colour is scaled by it.
    pub fn vle_step_size(&self) -> &VleStepSize {
        &self.m_VleStepSize
    }

    /// The light-shaft step lengths for editing, without the 0.001 floor the setters apply; see `vle_step_size()`.
    pub fn vle_step_size_mut(&mut self) -> &mut VleStepSize {
        &mut self.m_VleStepSize
    }

    /// Minimum allowed VLE step size to prevent division by zero in the game's VLE rendering.
    /// The game calculates: (cascadeEndDist - cascadeStartDist) / vleStepSize
    /// Setting this to 0 causes a crash.
    pub const VLE_STEP_SIZE_MIN: f32 = 0.001;

    /// Safely set VLE step size for a cascade, clamping to minimum to prevent division by zero.
    ///
    /// # Safety
    /// The game's VLE rendering divides by this value. Setting it to 0 causes a crash.
    pub fn set_vle_step_size(&mut self, cascade: usize, value: f32) {
        let clamped = value.max(Self::VLE_STEP_SIZE_MIN);
        match cascade {
            0 => self.m_VleStepSize.cascade0 = clamped,
            1 => self.m_VleStepSize.cascade1 = clamped,
            2 => self.m_VleStepSize.cascade2 = clamped,
            3 => self.m_VleStepSize.cascade3 = clamped,
            _ => {}
        }
    }

    /// Safely set all VLE step sizes at once, clamping to minimum to prevent division by zero.
    pub fn set_vle_step_sizes(
        &mut self,
        cascade0: f32,
        cascade1: f32,
        cascade2: f32,
        cascade3: f32,
    ) {
        self.m_VleStepSize.cascade0 = cascade0.max(Self::VLE_STEP_SIZE_MIN);
        self.m_VleStepSize.cascade1 = cascade1.max(Self::VLE_STEP_SIZE_MIN);
        self.m_VleStepSize.cascade2 = cascade2.max(Self::VLE_STEP_SIZE_MIN);
        self.m_VleStepSize.cascade3 = cascade3.max(Self::VLE_STEP_SIZE_MIN);
    }

    /// The four camera motion-blur values the frame sends to the camera-velocity filter; outside event mode the core look's values are sent instead of these.
    pub fn velocity_param(&self) -> &VelocityParam {
        &self.m_VelocityParam
    }

    /// The camera motion-blur values for editing; see `velocity_param()`.
    pub fn velocity_param_mut(&mut self) -> &mut VelocityParam {
        &mut self.m_VelocityParam
    }

    /// The exposure reference in stops: the eye-adaptation pass gets 0.5 × 2^value, exact for whole stops.
    pub fn reference_luminance(&self) -> f32 {
        self.m_ReferenceLuminance
    }

    /// Sets the exposure reference; on the light manager's current data it is overwritten every frame from the blend target while one is set.
    pub fn set_reference_luminance(&mut self, luminance: f32) {
        self.m_ReferenceLuminance = luminance;
    }

    /// How fast the eye adaptation follows the scene's brightness; for five frames after an adaptation reset the pass gets 100 instead.
    pub fn eye_adaptation_speed(&self) -> f32 {
        self.m_EyeAddaptionSpeed
    }

    /// Sets the eye-adaptation speed; on the light manager's current data it is overwritten every frame from the blend target while one is set.
    pub fn set_eye_adaptation_speed(&mut self, speed: f32) {
        self.m_EyeAddaptionSpeed = speed;
    }

    /// Ambient occlusion values: x and y go to the pass as they are, z and w set its depth range; they apply only while `shadow_move()` has 4 set or in event mode, otherwise the core look's values are used.
    pub fn sao_param1(&self) -> &SAO_Param1 {
        &self.m_SAO_Param1
    }

    /// The ambient occlusion values for editing; see `sao_param1()`.
    pub fn sao_param1_mut(&mut self) -> &mut SAO_Param1 {
        &mut self.m_SAO_Param1
    }

    /// More ambient occlusion values: x is the depth from the camera in meters where the effect is cut off, y goes to the pass with 0 or less replaced by 1; same look rule as `sao_param1()`.
    pub fn sao_param2(&self) -> &SAO_Param2 {
        &self.m_SAO_Param2
    }

    /// The second ambient occlusion values for editing; see `sao_param2()`.
    pub fn sao_param2_mut(&mut self) -> &mut SAO_Param2 {
        &mut self.m_SAO_Param2
    }

    pub fn dry_ready(&self) -> f32 {
        self.m_DryReady
    }

    pub fn set_dry_ready(&mut self, value: f32) {
        self.m_DryReady = value;
    }

    pub fn dry_speed(&self) -> f32 {
        self.m_DrySpeed
    }

    pub fn set_dry_speed(&mut self, value: f32) {
        self.m_DrySpeed = value;
    }

    /// Strength of the vignette that darkens the screen edges, blended between looks; 0 together with a gradation of 0 turns it off.
    pub fn vignette_intensity(&self) -> f32 {
        self.m_VignettoIntensity
    }

    /// Sets the vignette strength; see `vignette_intensity()`.
    pub fn set_vignette_intensity(&mut self, intensity: f32) {
        self.m_VignettoIntensity = intensity;
    }

    pub fn vignette_gradation(&self) -> f32 {
        self.m_VignettoGradation
    }

    pub fn set_vignette_gradation(&mut self, gradation: f32) {
        self.m_VignettoGradation = gradation;
    }

    pub fn diffusion_param(&self) -> &DiffusionParam {
        &self.m_diffusionParam
    }

    pub fn diffusion_param_mut(&mut self) -> &mut DiffusionParam {
        &mut self.m_diffusionParam
    }

    /// Four frame counts: every unpaused frame each lane of the light manager's `light_anim_accum0()` advances by one over the matching lane, wrapping within -1..1; 0 holds a lane still.
    pub fn water_uv_anim(&self) -> &cVec4 {
        &self.m_WtrUvAnim
    }

    /// Sets the four frame counts described at `water_uv_anim()`.
    pub fn set_water_uv_anim(&mut self, anim: cVec4) {
        self.m_WtrUvAnim = anim;
    }

    /// Four frame counts: every unpaused frame each lane of the light manager's `light_anim_accum1()` advances by one over the matching lane, wrapping within -1..1; 0 holds a lane still.
    pub fn water_normal_anim(&self) -> &cVec4 {
        &self.m_WtrNormalAnim
    }

    /// Sets the four frame counts described at `water_normal_anim()`.
    pub fn set_water_normal_anim(&mut self, anim: cVec4) {
        self.m_WtrNormalAnim = anim;
    }

    pub fn water_normal_tex_seed(&self) -> &cVec4 {
        &self.m_WtrNormalTexSeed
    }

    pub fn set_water_normal_tex_seed(&mut self, seed: cVec4) {
        self.m_WtrNormalTexSeed = seed;
    }

    /// The water surface's values: wave rows for its vertex shader, tiling, colours, translucency, refraction and fog for its pixel shader, and the rates of the light manager's water offsets.
    pub fn water_params(&self) -> &Wtr02Param {
        &self.m_Wtr02Param
    }

    /// The water surface's values for editing; see `water_params()`.
    pub fn water_params_mut(&mut self) -> &mut Wtr02Param {
        &mut self.m_Wtr02Param
    }

    /// The eight directional lights' angles in degrees: `horizontal` tilts a light away from the vertical axis, `vertical` turns it around that axis.
    pub fn dir_angles(&self) -> &[DirLightAngles; 8] {
        &self.m_DirAng
    }

    /// The eight directional lights' angles for editing; see `dir_angles()`.
    pub fn dir_angles_mut(&mut self) -> &mut [DirLightAngles; 8] {
        &mut self.m_DirAng
    }

    /// Directional light `index`'s angles in degrees, `None` for 8 or more.
    pub fn get_dir_angle(&self, index: usize) -> Option<&DirLightAngles> {
        self.m_DirAng.get(index)
    }

    /// Sets how far directional light `index` is tilted away from the vertical axis, in degrees; 8 or more does nothing.
    pub fn set_dir_angle_horizontal(&mut self, index: usize, angle_degrees: f32) {
        if index < 8 {
            self.m_DirAng[index].horizontal = angle_degrees;
        }
    }

    /// Sets how far directional light `index` is turned around the vertical axis, in degrees; 8 or more does nothing.
    pub fn set_dir_angle_vertical(&mut self, index: usize, angle_degrees: f32) {
        if index < 8 {
            self.m_DirAng[index].vertical = angle_degrees;
        }
    }

    /// The eight directional lights' colours (rgb) and intensities (w); the frame lights with rgb × w.
    pub fn dir_colors(&self) -> &[cVec4; 8] {
        &self.m_DirCol
    }

    /// The eight directional lights' colours for editing; see `dir_colors()`.
    pub fn dir_colors_mut(&mut self) -> &mut [cVec4; 8] {
        &mut self.m_DirCol
    }

    /// Directional light `index`'s colour (rgb) and intensity (w), `None` for 8 or more.
    pub fn get_dir_color(&self, index: usize) -> Option<&cVec4> {
        self.m_DirCol.get(index)
    }

    /// Sets directional light `index`'s colour (rgb) and intensity (w); 8 or more does nothing.
    pub fn set_dir_color(&mut self, index: usize, color: cVec4) {
        if index < 8 {
            self.m_DirCol[index] = color;
        }
    }

    pub fn dir_apply_flags(&self) -> &[i32; 8] {
        &self.m_DirApplyFlag
    }

    pub fn dir_apply_flags_mut(&mut self) -> &mut [i32; 8] {
        &mut self.m_DirApplyFlag
    }

    pub fn dir_apply_groups(&self) -> &[u8; 8] {
        &self.m_DirApplyGroup
    }

    pub fn dir_apply_groups_mut(&mut self) -> &mut [u8; 8] {
        &mut self.m_DirApplyGroup
    }

    pub fn dir_apply_scales(&self) -> &[cLightApplyScale; 8] {
        &self.m_DirApplyScale
    }

    pub fn dir_apply_scales_mut(&mut self) -> &mut [cLightApplyScale; 8] {
        &mut self.m_DirApplyScale
    }

    /// The main camera's near (x) and far (y) clip distances in meters, applied to it when a look is put in force in event mode.
    pub fn cam_frustum_param(&self) -> &CamFrustumParam {
        &self.m_CamFrustumParam
    }

    /// The camera clip distances for editing; see `cam_frustum_param()`.
    pub fn cam_frustum_param_mut(&mut self) -> &mut CamFrustumParam {
        &mut self.m_CamFrustumParam
    }

    pub fn alpha_shadow_lv(&self) -> f32 {
        self.m_AlphaShadowLV
    }

    pub fn set_alpha_shadow_lv(&mut self, level: f32) {
        self.m_AlphaShadowLV = level;
    }

    pub fn dof_type(&self) -> i32 {
        self.m_dofType
    }

    pub fn set_dof_type(&mut self, dof_type: i32) {
        self.m_dofType = dof_type;
    }

    /// Which of the eight directional lights (0..7) casts the sun shadows and is the main light in the material constants and the bounced light.
    pub fn shadow_dir_idx(&self) -> u8 {
        self.m_ShadowDirIdx
    }

    /// Picks which directional light casts the sun shadows; see `shadow_dir_idx()`.
    pub fn set_shadow_dir_idx(&mut self, idx: u8) {
        self.m_ShadowDirIdx = idx;
    }

    pub fn enlighten_light_idx(&self) -> u8 {
        self.m_EnlightenLightIdx
    }

    pub fn set_enlighten_light_idx(&mut self, idx: u8) {
        self.m_EnlightenLightIdx = idx;
    }

    pub fn back_light_rate(&self) -> f32 {
        self.m_backLightRate
    }

    pub fn set_back_light_rate(&mut self, rate: f32) {
        self.m_backLightRate = rate;
    }

    pub fn lightmap_shadow_pow(&self) -> &[f32; 3] {
        &self.m_LightMapShadowPow
    }

    pub fn lightmap_shadow_pow_mut(&mut self) -> &mut [f32; 3] {
        &mut self.m_LightMapShadowPow
    }

    pub fn lightmap_shadow_pow2(&self) -> &[f32; 3] {
        &self.m_LightMapShadowPow2
    }

    pub fn lightmap_shadow_pow2_mut(&mut self) -> &mut [f32; 3] {
        &mut self.m_LightMapShadowPow2
    }

    /// The albedo colour (rgb, 0..1) the bounced-light system paints over the lighting systems that belong to no model, read when a room's lighting systems load.
    pub fn enl_dummy_cube_color(&self) -> &cVec4 {
        &self.m_EnlDummyCubeColor
    }

    /// Sets the albedo colour described at `enl_dummy_cube_color()`.
    pub fn set_enl_dummy_cube_color(&mut self, color: cVec4) {
        self.m_EnlDummyCubeColor = color;
    }

    /// The look's 64 stored lights; those with 1 set in their `flag()` are put into the light manager's slots when the look is read.
    pub fn room_light_work(&self) -> &[cLightSaveWork; 64] {
        &self.m_RoomLightWork
    }

    /// The look's 64 stored lights for editing; see `room_light_work()`.
    pub fn room_light_work_mut(&mut self) -> &mut [cLightSaveWork; 64] {
        &mut self.m_RoomLightWork
    }

    /// Stored light `index` of the look, `None` for 64 or more.
    pub fn get_room_light(&self, index: usize) -> Option<&cLightSaveWork> {
        self.m_RoomLightWork.get(index)
    }

    /// Stored light `index` for editing, `None` for 64 or more.
    pub fn get_room_light_mut(&mut self, index: usize) -> Option<&mut cLightSaveWork> {
        self.m_RoomLightWork.get_mut(index)
    }

    /// Same array as `room_light_work()`: all 64 stored lights, spot lights included.
    pub fn point_lights(&self) -> &[cLightSaveWork; 64] {
        &self.m_RoomLightWork
    }

    /// Same array as `room_light_work_mut()`: all 64 stored lights, spot lights included.
    pub fn point_lights_mut(&mut self) -> &mut [cLightSaveWork; 64] {
        &mut self.m_RoomLightWork
    }

    /// Same as `get_room_light()`: stored light `index` of any type, `None` for 64 or more.
    pub fn get_point_light(&self, index: usize) -> Option<&cLightSaveWork> {
        self.m_RoomLightWork.get(index)
    }

    /// Same as `get_room_light_mut()`: stored light `index` of any type, `None` for 64 or more.
    pub fn get_point_light_mut(&mut self, index: usize) -> Option<&mut cLightSaveWork> {
        self.m_RoomLightWork.get_mut(index)
    }
}

impl Default for cLightDataMinimum {
    fn default() -> Self {
        Self::new()
    }
}
