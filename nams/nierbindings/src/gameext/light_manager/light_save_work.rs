//! A room light as a look stores it, before it is copied into a slot of the light manager.

use crate::bindings::Hw::Texture::{
    LightColor, LightDirection, LightDistance, LightPosition, VleColorRate, cLightApplyScale,
    cLightSaveWork,
};
use crate::bindings::Math::cVec4;
use crate::bindings::funcgen::Funcs::cLightSaveWork_ctor;
use std::mem::MaybeUninit;

impl cLightSaveWork {
    /// A stored light with only its vtables set; every value is left uninitialised.
    pub fn new() -> Self {
        let mut instance = MaybeUninit::<Self>::uninit();
        unsafe {
            (*cLightSaveWork_ctor)(instance.as_mut_ptr());
            instance.assume_init()
        }
    }

    /// The position as its record: x, y, z in meters and the integer fourth word; see `position()`.
    pub fn position_raw(&self) -> &LightPosition {
        &self.m_pos
    }

    /// The position record for editing; see `position()`.
    pub fn position_raw_mut(&mut self) -> &mut LightPosition {
        &mut self.m_pos
    }

    /// xyz is the light's position in meters, in the world or, when it is attached, relative to the object or bone it hangs on; w is `layer_id()` converted to a float.
    pub fn position(&self) -> cVec4 {
        self.m_pos.to_vec4()
    }

    /// Sets the position from `pos.xyz`; `pos.w` is truncated to an integer for the fourth word.
    pub fn set_position(&mut self, pos: cVec4) {
        self.m_pos = LightPosition::from_vec4(&pos);
    }

    pub fn layer_id(&self) -> i32 {
        self.m_pos.layerId
    }

    pub fn set_layer_id(&mut self, layer_id: i32) {
        self.m_pos.layerId = layer_id;
    }

    /// The colour record (r, g, b, intensity); see `color()`.
    pub fn color_raw(&self) -> &LightColor {
        &self.m_color
    }

    /// The colour record for editing; see `color()`.
    pub fn color_raw_mut(&mut self) -> &mut LightColor {
        &mut self.m_color
    }

    /// The light's colour (rgb) and intensity (w); its slot gets rgb × intensity with w 1, and an intensity of 0 or less leaves the light dark.
    pub fn color(&self) -> cVec4 {
        self.m_color.to_vec4()
    }

    /// Sets the colour (rgb) and intensity (w); see `color()`.
    pub fn set_color(&mut self, color: cVec4) {
        self.m_color = LightColor::from_vec4(&color);
    }

    /// The light's intensity, multiplied into its colour when it is put into a slot; 0 or less leaves the light dark.
    pub fn intensity(&self) -> f32 {
        self.m_color.intensity
    }

    /// Sets the intensity; see `intensity()`.
    pub fn set_intensity(&mut self, intensity: f32) {
        self.m_color.intensity = intensity;
    }

    /// The light-shaft colour record (r, g, b, rate); see `vle_color_rate()`.
    pub fn vle_color_rate_raw(&self) -> &VleColorRate {
        &self.m_vleColorRate
    }

    /// The light-shaft colour record for editing; see `vle_color_rate()`.
    pub fn vle_color_rate_raw_mut(&mut self) -> &mut VleColorRate {
        &mut self.m_vleColorRate
    }

    /// The colour (rgb) and strength (w) of the light's volumetric shaft, copied into its slot: the shaft colour is the light's colour scaled by rgb × w × 0.001, and only the spot lights picked as shadow casters have a shaft.
    pub fn vle_color_rate(&self) -> cVec4 {
        self.m_vleColorRate.to_vec4()
    }

    /// Sets the light-shaft colour and strength; see `vle_color_rate()`.
    pub fn set_vle_color_rate(&mut self, rate: cVec4) {
        self.m_vleColorRate = VleColorRate::from_vec4(&rate);
    }

    /// The distance record; see `distance()`.
    pub fn distance_raw(&self) -> &LightDistance {
        &self.m_distance
    }

    /// The distance record for editing; see `distance()`.
    pub fn distance_raw_mut(&mut self) -> &mut LightDistance {
        &mut self.m_distance
    }

    /// The four distance values as x = `inner_radius()`, y = `outer_radius()`, z = `range()`, w = `falloff_exponent()`.
    pub fn distance(&self) -> cVec4 {
        self.m_distance.to_vec4()
    }

    /// Sets the four distance values from x = inner radius, y = outer radius, z = range, w = falloff.
    pub fn set_distance(&mut self, distance: cVec4) {
        self.m_distance = LightDistance::from_vec4(&distance);
    }

    /// For a point light the radius in meters it reaches, the sphere it is culled with; for a spot light the cone angle, where 1.0 is 45 degrees.
    pub fn inner_radius(&self) -> f32 {
        self.m_distance.innerRadius
    }

    /// Sets the point light's reach or the spot light's cone angle; see `inner_radius()`.
    pub fn set_inner_radius(&mut self, radius: f32) {
        self.m_distance.innerRadius = radius;
    }

    pub fn outer_radius(&self) -> f32 {
        self.m_distance.outerRadius
    }

    pub fn set_outer_radius(&mut self, radius: f32) {
        self.m_distance.outerRadius = radius;
    }

    /// For a spot light the length of its cone in meters; spot-light shadows use it as their far distance.
    pub fn range(&self) -> f32 {
        self.m_distance.range
    }

    /// Sets the spot light's cone length in meters; see `range()`.
    pub fn set_range(&mut self, range: f32) {
        self.m_distance.range = range;
    }

    pub fn falloff_exponent(&self) -> f32 {
        self.m_distance.falloff
    }

    pub fn set_falloff_exponent(&mut self, falloff: f32) {
        self.m_distance.falloff = falloff;
    }

    /// The three direction values as a record; see `dir_angles()`.
    pub fn dir_angles_raw(&self) -> &LightDirection {
        &self.m_DirAng
    }

    /// The three direction values as a record, for editing; see `dir_angles()`.
    pub fn dir_angles_raw_mut(&mut self) -> &mut LightDirection {
        &mut self.m_DirAng
    }

    /// The three direction values `horizontal_angle()`, `vertical_angle()` and `roll_angle()`, in that order.
    pub fn dir_angles(&self) -> [f32; 3] {
        self.m_DirAng.to_array()
    }

    /// Sets the three direction values in the order of `dir_angles()`.
    pub fn set_dir_angles(&mut self, angles: [f32; 3]) {
        self.m_DirAng = LightDirection::from_array(angles);
    }

    /// The spot light's tilt away from straight down in degrees, or the x of its direction vector when `flag()` has 4 set.
    pub fn horizontal_angle(&self) -> f32 {
        self.m_DirAng.horizontal
    }

    /// Sets the spot light's tilt away from straight down in degrees; see `horizontal_angle()`.
    pub fn set_horizontal_angle(&mut self, angle: f32) {
        self.m_DirAng.horizontal = angle;
    }

    /// The spot light's heading around the vertical axis in degrees, or the y of its direction vector when `flag()` has 4 set.
    pub fn vertical_angle(&self) -> f32 {
        self.m_DirAng.vertical
    }

    /// Sets the spot light's heading around the vertical axis in degrees; see `vertical_angle()`.
    pub fn set_vertical_angle(&mut self, angle: f32) {
        self.m_DirAng.vertical = angle;
    }

    /// Not a roll: the z of the spot light's direction vector, read when `flag()` has 4 set.
    pub fn roll_angle(&self) -> f32 {
        self.m_DirAng.roll
    }

    /// Sets the z of the spot light's direction vector; see `roll_angle()`.
    pub fn set_roll_angle(&mut self, roll: f32) {
        self.m_DirAng.roll = roll;
    }

    /// How far the light's volumetric shaft reaches, in meters; only the spot lights picked as shadow casters have a shaft.
    pub fn vle_distance(&self) -> f32 {
        self.m_vleDistance
    }

    /// Sets how far the light's volumetric shaft reaches, in meters; see `vle_distance()`.
    pub fn set_vle_distance(&mut self, dist: f32) {
        self.m_vleDistance = dist;
    }

    /// The light's slot bits: only lights with 1 set are put into the light manager's slots when the look is read, and the slot's `flags()` gets these bits plus 8, where 4 means the direction is a vector.
    pub fn flag(&self) -> i32 {
        self.m_flag
    }

    /// Sets the light's slot bits; see `flag()`.
    pub fn set_flag(&mut self, flag: i32) {
        self.m_flag = flag;
    }

    pub fn priority(&self) -> f32 {
        self.m_priority
    }

    pub fn set_priority(&mut self, priority: f32) {
        self.m_priority = priority;
    }

    pub fn apply_flag(&self) -> u8 {
        self.m_applyFlag
    }

    pub fn set_apply_flag(&mut self, flag: u8) {
        self.m_applyFlag = flag;
    }

    /// Copied into the slot's `group()`: a number sent to the GPU with the light while event mode is on.
    pub fn group(&self) -> u8 {
        self.m_group
    }

    /// Sets the number described at `group()`.
    pub fn set_group(&mut self, group: u8) {
        self.m_group = group;
    }

    /// The light's shape, 0 point light or 1 spot light.
    pub fn light_type(&self) -> u8 {
        self.m_lightType
    }

    /// Sets the light's shape, 0 point light or 1 spot light.
    pub fn set_light_type(&mut self, light_type: u8) {
        self.m_lightType = light_type;
    }

    /// Option bits, copied into its slot: 8 makes a spot light a shadow-caster candidate, 16 keeps the light out of the point and spot light lists sent to the GPU.
    pub fn light_option_flag(&self) -> i32 {
        self.m_lightOptionFlag
    }

    /// Sets the option bits; see `light_option_flag()`.
    pub fn set_light_option_flag(&mut self, flag: i32) {
        self.m_lightOptionFlag = flag;
    }

    /// The camera distance in meters beyond which the light goes unlit, fading out over the last fifth, below 1 never culled by distance.
    pub fn effective_dist(&self) -> f32 {
        self.m_effectiveDist
    }

    /// Sets the camera distance at which the light goes unlit; see `effective_dist()`.
    pub fn set_effective_dist(&mut self, dist: f32) {
        self.m_effectiveDist = dist;
    }

    /// The light's pulse: it brightens over this many frames at normal speed, dims over as many, then rests twice as long; 0 or less, or an `anim_range()` of 0, turns the pulse off.
    pub fn anim_cycle(&self) -> f32 {
        self.m_anmParam_cycle
    }

    /// Sets the pulse length in frames; see `anim_cycle()`.
    pub fn set_anim_cycle(&mut self, cycle: f32) {
        self.m_anmParam_cycle = cycle;
    }

    /// How much the pulse brightens the light at its peak, as a share of its colour (1.0 doubles it); 0 turns the pulse off.
    pub fn anim_range(&self) -> f32 {
        self.m_anmParam_range
    }

    /// Sets how much the pulse brightens the light at its peak; see `anim_range()`.
    pub fn set_anim_range(&mut self, range: f32) {
        self.m_anmParam_range = range;
    }

    pub fn apply_scale(&self) -> &cLightApplyScale {
        &self.m_applyScale
    }

    pub fn apply_scale_mut(&mut self) -> &mut cLightApplyScale {
        &mut self.m_applyScale
    }

    /// With `attach_group_subtype()`, picks an object of the playing event scene: when the look is read the light's position is taken relative to it once; 0 or -1 places the light in the world.
    pub fn attach_group_type(&self) -> i32 {
        self.r_m_attachGroupType
    }

    /// Sets the first half of the event-scene object the light is placed relative to; see `attach_group_type()`.
    pub fn set_attach_group_type(&mut self, group_type: i32) {
        self.r_m_attachGroupType = group_type;
    }

    /// The second half of the event-scene object the light is placed relative to; see `attach_group_type()`.
    pub fn attach_group_subtype(&self) -> i32 {
        self.r_m_attachGroupSubtype
    }

    /// Sets the second half of the event-scene object the light is placed relative to; see `attach_group_type()`.
    pub fn set_attach_group_subtype(&mut self, subtype: i32) {
        self.r_m_attachGroupSubtype = subtype;
    }

    /// The bone of the attached object the light's position is relative to; -1 uses the object's own transform, and a bone the model lacks leaves the position as stored.
    pub fn attach_bone_id(&self) -> i32 {
        self.r_m_attachBoneId
    }

    /// Sets the bone the light's position is relative to; see `attach_bone_id()`.
    pub fn set_attach_bone_id(&mut self, bone_id: i32) {
        self.r_m_attachBoneId = bone_id;
    }
}

impl Default for cLightSaveWork {
    fn default() -> Self {
        Self::new()
    }
}
