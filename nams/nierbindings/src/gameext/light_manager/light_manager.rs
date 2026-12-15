//! The light manager itself: the look it is showing, the blend toward the next one, and the slot
//! table of the lights lit this frame.

use crate::bindings::Hw::Texture::{RoomLightWork, cLightDataMinimum};
use crate::bindings::Hw::cLightManager;
use crate::bindings::Math::cVec4;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::HasActiveVolumetricLight;

impl cLightManager {
    /// Whether a light with volumetric scattering is lit.
    #[allow(deprecated)]
    pub fn volumetric_light_active() -> bool {
        unsafe { HasActiveVolumetricLight().get() }
    }

    /// The light data the frame is drawn with, for editing; a running blend keeps adding its steps to it and copies the target in whole when it ends.
    pub fn current_light_data_mut(&mut self) -> &mut cLightDataMinimum {
        &mut self.currentLightData
    }

    /// The light data the frame is drawn with; while a blend runs it is stepped toward the blend target every frame.
    pub fn current_light_data(&self) -> &cLightDataMinimum {
        &self.currentLightData
    }

    /// The running blend's per-frame steps, (target − current) / frames left, added to the current light data every frame.
    pub fn blend_deltas(&self) -> &cLightDataMinimum {
        &self.blendDeltas
    }

    /// The running blend's per-frame steps for editing; see `blend_deltas()`.
    pub fn blend_deltas_mut(&mut self) -> &mut cLightDataMinimum {
        &mut self.blendDeltas
    }

    /// The look the running blend started from, `None` when unset; once a blend ends it is the look reached.
    pub fn blend_source(&self) -> Option<&cLightDataMinimum> {
        unsafe { self.blendSource.as_ref() }
    }

    /// The look the running blend started from, for editing; see `blend_source()`.
    pub fn blend_source_mut(&mut self) -> Option<&mut cLightDataMinimum> {
        unsafe { self.blendSource.as_mut() }
    }

    /// The look the current light data is blending toward, `None` when unset.
    pub fn blend_target(&self) -> Option<&cLightDataMinimum> {
        unsafe { self.blendTarget.as_ref() }
    }

    /// The look the current light data is blending toward, for editing; `None` when unset.
    pub fn blend_target_mut(&mut self) -> Option<&mut cLightDataMinimum> {
        unsafe { self.blendTarget.as_mut() }
    }

    /// A manual blend position: while it is above 0 and a target is set, the current data is derived from the target every frame instead of being stepped toward it.
    pub fn blend_progress(&self) -> f32 {
        self.blendProgress
    }

    /// Frames left in the running blend: every frame the steps are added and it drops by one, and at 0 or below the target is copied in whole.
    pub fn blend_frames_remaining(&self) -> f32 {
        self.blendFramesRemaining
    }

    /// Sets how many more frames the steps are added before the target is copied in whole; the steps are not recomputed.
    pub fn set_blend_frames_remaining(&mut self, frames: f32) {
        self.blendFramesRemaining = frames;
    }

    /// Ends the running blend on the next frame while `blend_progress()` is 0: one last step is added, then the target, when set, is copied in whole.
    pub fn stop_blend(&mut self) {
        self.blendFramesRemaining = 0.001;
    }

    /// True while more than 0.001 frames of the running blend are left.
    pub fn is_blending(&self) -> bool {
        self.blendFramesRemaining > 0.001
    }

    /// Slot `index` of the 1024-slot light table, taken or free; `None` for 1024 or more.
    pub fn get_light(&self, index: usize) -> Option<&RoomLightWork> {
        self.lights.get(index)
    }

    /// Slot `index` for editing, `None` for 1024 or more; changes show once the lit-light list is rebuilt from the slots the next frame.
    pub fn get_light_mut(&mut self, index: usize) -> Option<&mut RoomLightWork> {
        self.lights.get_mut(index)
    }

    /// Entry `index` of this frame's lit-light list (copies of the slots that passed culling, with their view-space positions); entries past the frame's count hold stale data.
    pub fn get_activeLight(&self, index: usize) -> Option<&RoomLightWork> {
        self.activeLights.get(index)
    }

    /// Entry `index` of this frame's lit-light list for editing, of any light type, not only spot lights; the list is rebuilt from the slots every frame.
    pub fn get_spotlight_mut(&mut self, index: usize) -> Option<&mut RoomLightWork> {
        self.activeLights.get_mut(index)
    }

    /// The whole table of 1024 light slots, taken or free.
    pub fn lights(&self) -> &[RoomLightWork; 1024] {
        &self.lights
    }

    /// This frame's lit-light list, rebuilt every frame from the slots that pass the distance and view culling; only the entries up to the frame's count are current.
    pub fn activeLights(&self) -> &[RoomLightWork; 1024] {
        &self.activeLights
    }

    /// World-space direction of directional light `index` as computed this frame from its angles; panics for 8 or more.
    pub fn directional_light_dir(&self, index: usize) -> [f32; 3] {
        let dirs = self._directionalLightDirsWorld.as_flattened();
        [dirs[index * 3], dirs[index * 3 + 1], dirs[index * 3 + 2]]
    }

    /// Colour of directional light `index` as computed this frame, the look's rgb times its w with w kept; panics for 8 or more.
    pub fn directional_light_color(&self, index: usize) -> cVec4 {
        let c = &self._directionalLightColors.as_flattened()[index * 4..][..4];
        cVec4::new(c[0], c[1], c[2], c[3])
    }

    /// Up to four shadow-casting spot lights picked this frame, nearest to the camera first, each as its number among the frame's spot lights; `u32::MAX` marks an empty entry.
    pub fn spot_shadow_no(&self) -> [u32; 4] {
        self.spotShadowNo
    }

    /// The three light-animation offsets `light_anim_accum0()`, `light_anim_accum1()` and `light_anim_accum2()`, in that order.
    pub fn light_accumulators(&self) -> (&cVec4, &cVec4, &cVec4) {
        (
            &self.lightAnimAccum0,
            &self.lightAnimAccum1,
            &self.lightAnimAccum2,
        )
    }

    /// Overwrites the three light-animation offsets `light_anim_accum0()`, `light_anim_accum1()` and `light_anim_accum2()`.
    pub fn set_light_accumulators(&mut self, accum0: cVec4, accum1: cVec4, accum2: cVec4) {
        self.lightAnimAccum0 = accum0;
        self.lightAnimAccum1 = accum1;
        self.lightAnimAccum2 = accum2;
    }

    /// Four running offsets: every unpaused frame with a controlled player each lane advances by one over the matching lane of the current light data's `water_uv_anim()` and wraps within -1..1.
    pub fn light_anim_accum0(&self) -> &cVec4 {
        &self.lightAnimAccum0
    }

    /// The first light-animation offsets for editing; see `light_anim_accum0()`.
    pub fn light_anim_accum0_mut(&mut self) -> &mut cVec4 {
        &mut self.lightAnimAccum0
    }

    /// Four running offsets: every unpaused frame with a controlled player each lane advances by one over the matching lane of the current light data's `water_normal_anim()` and wraps within -1..1.
    pub fn light_anim_accum1(&self) -> &cVec4 {
        &self.lightAnimAccum1
    }

    /// The second light-animation offsets for editing; see `light_anim_accum1()`.
    pub fn light_anim_accum1_mut(&mut self) -> &mut cVec4 {
        &mut self.lightAnimAccum1
    }

    pub fn light_anim_accum2(&self) -> &cVec4 {
        &self.lightAnimAccum2
    }

    pub fn light_anim_accum2_mut(&mut self) -> &mut cVec4 {
        &mut self.lightAnimAccum2
    }

    /// Running water offsets: every unpaused frame with a controlled player, x and y advance by sin(`Tide1` lane × a running clock) / the `UvAnim` lane of the current light data's `water_params()` (1 / that lane while the tide lane is 0) and wrap within -1..1.
    pub fn water_uv_anim_accum(&self) -> &cVec4 {
        &self.waterUvAnimAccum
    }

    /// The running water offsets for editing; see `water_uv_anim_accum()`.
    pub fn water_uv_anim_accum_mut(&mut self) -> &mut cVec4 {
        &mut self.waterUvAnimAccum
    }

    /// Running water normal offsets: every unpaused frame with a controlled player, each lane advances by sin(`Tide2` lane × a running clock) / the `NormalAnim` lane of the current light data's `water_params()` (1 / that lane while the tide lane is 0) and wraps within -1..1.
    pub fn water_normal_anim_accum(&self) -> &cVec4 {
        &self.waterNormalAnimAccum
    }

    /// The running water normal offsets for editing; see `water_normal_anim_accum()`.
    pub fn water_normal_anim_accum_mut(&mut self) -> &mut cVec4 {
        &mut self.waterNormalAnimAccum
    }

    /// Four running values: every unpaused frame with a controlled player each lane grows by one over the `NormalTexSeed` lane of the current light data's `water_params()`, without wrapping.
    pub fn water_normal_tex_seed_accum(&self) -> &cVec4 {
        &self.waterNormalTexSeedAccum
    }

    /// The running values for editing; see `water_normal_tex_seed_accum()`.
    pub fn water_normal_tex_seed_accum_mut(&mut self) -> &mut cVec4 {
        &mut self.waterNormalTexSeedAccum
    }

    /// Sets all six running offsets to zero: the three light-animation ones and the three water ones.
    pub fn reset_water_accumulators(&mut self) {
        self.lightAnimAccum0 = cVec4::new(0.0, 0.0, 0.0, 0.0);
        self.lightAnimAccum1 = cVec4::new(0.0, 0.0, 0.0, 0.0);
        self.lightAnimAccum2 = cVec4::new(0.0, 0.0, 0.0, 0.0);
        self.waterUvAnimAccum = cVec4::new(0.0, 0.0, 0.0, 0.0);
        self.waterNormalAnimAccum = cVec4::new(0.0, 0.0, 0.0, 0.0);
        self.waterNormalTexSeedAccum = cVec4::new(0.0, 0.0, 0.0, 0.0);
    }
}
