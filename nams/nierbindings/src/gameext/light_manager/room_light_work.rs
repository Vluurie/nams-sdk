//! One slot of the light manager's table: a light as it is lit this frame.

use crate::bindings::Effect::Enlighten::Geo_GeoGuid;
use crate::bindings::Hw::Texture::{
    LightColor, LightDirection, LightDistance, LightGuid, LightPosition, RoomLightWork,
    VleColorRate, cLightApplyScale,
};
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::funcgen::Funcs::RoomLightWork_ctor;
use std::mem::MaybeUninit;

impl LightPosition {
    /// A position with `layer_id` stored as an integer in the fourth word, not as float bits.
    pub fn new(x: f32, y: f32, z: f32, layer_id: i32) -> Self {
        let mut pos = unsafe { std::mem::zeroed::<Self>() };
        pos.x = x;
        pos.y = y;
        pos.z = z;
        pos.layerId = layer_id;
        pos
    }

    /// x, y, z as they are and the fourth word converted from an integer to a float in w.
    pub fn to_vec4(&self) -> cVec4 {
        cVec4::new(self.x, self.y, self.z, self.layerId as f32)
    }

    /// x, y, z as they are and w truncated to an integer for the fourth word.
    pub fn from_vec4(v: &cVec4) -> Self {
        Self::new(v.x, v.y, v.z, v.w as i32)
    }
}

impl LightColor {
    /// A colour record; a look stores rgb and intensity apart, a slot holds rgb already multiplied by the intensity and 1 in the fourth lane.
    pub fn new(r: f32, g: f32, b: f32, intensity: f32) -> Self {
        let mut color = unsafe { std::mem::zeroed::<Self>() };
        color.r = r;
        color.g = g;
        color.b = b;
        color.intensity = intensity;
        color
    }

    /// r, g, b and the fourth lane as x, y, z, w.
    pub fn to_vec4(&self) -> cVec4 {
        cVec4::new(self.r, self.g, self.b, self.intensity)
    }

    /// x, y, z, w as r, g, b and the fourth lane.
    pub fn from_vec4(v: &cVec4) -> Self {
        Self::new(v.x, v.y, v.z, v.w)
    }
}

impl VleColorRate {
    /// A light-shaft colour record: rgb and the strength `rate`; see `RoomLightWork::vle_color_rate()`.
    pub fn new(r: f32, g: f32, b: f32, rate: f32) -> Self {
        let mut vle = unsafe { std::mem::zeroed::<Self>() };
        vle.r = r;
        vle.g = g;
        vle.b = b;
        vle.rate = rate;
        vle
    }

    /// r, g, b and the strength as x, y, z, w.
    pub fn to_vec4(&self) -> cVec4 {
        cVec4::new(self.r, self.g, self.b, self.rate)
    }

    /// x, y, z, w as r, g, b and the strength.
    pub fn from_vec4(v: &cVec4) -> Self {
        Self::new(v.x, v.y, v.z, v.w)
    }
}

impl LightDistance {
    /// A distance record; see `RoomLightWork::inner_radius()` and `RoomLightWork::range()` for what the values do.
    pub fn new(inner_radius: f32, outer_radius: f32, range: f32, falloff: f32) -> Self {
        let mut dist = unsafe { std::mem::zeroed::<Self>() };
        dist.innerRadius = inner_radius;
        dist.outerRadius = outer_radius;
        dist.range = range;
        dist.falloff = falloff;
        dist
    }

    /// The four values as x = inner radius, y = outer radius, z = range, w = falloff.
    pub fn to_vec4(&self) -> cVec4 {
        cVec4::new(self.innerRadius, self.outerRadius, self.range, self.falloff)
    }

    /// x, y, z, w as inner radius, outer radius, range and falloff.
    pub fn from_vec4(v: &cVec4) -> Self {
        Self::new(v.x, v.y, v.z, v.w)
    }
}

impl LightDirection {
    /// The three direction values; a stored light and a slot keep different values in them, see their angle getters.
    pub fn new(horizontal: f32, vertical: f32, roll: f32) -> Self {
        let mut dir = unsafe { std::mem::zeroed::<Self>() };
        dir.horizontal = horizontal;
        dir.vertical = vertical;
        dir.roll = roll;
        dir
    }

    /// The three direction values as [horizontal, vertical, roll].
    pub fn to_array(&self) -> [f32; 3] {
        [self.horizontal, self.vertical, self.roll]
    }

    /// The record from [horizontal, vertical, roll].
    pub fn from_array(arr: [f32; 3]) -> Self {
        Self::new(arr[0], arr[1], arr[2])
    }
}

impl LightGuid {
    /// The id as one number, the fourth word highest and the first lowest.
    pub fn to_u128(&self) -> u128 {
        ((self.dword3 as u32 as u128) << 96)
            | ((self.dword2 as u32 as u128) << 64)
            | ((self.dword1 as u32 as u128) << 32)
            | (self.dword0 as u32 as u128)
    }

    /// True unless all four words are 0; the light manager gives every slot without an id a random one when it starts.
    pub fn is_valid(&self) -> bool {
        self.dword0 != 0 || self.dword1 != 0 || self.dword2 != 0 || self.dword3 != 0
    }

    /// Not a room id: the first word of the slot's random id.
    pub fn gad_file_index(&self) -> u32 {
        self.dword0 as u32
    }

    /// Not a filter number: the second word of the slot's random id.
    pub fn filter_no(&self) -> u32 {
        self.dword1 as u32
    }

    /// Not a light index: the third word of the slot's random id.
    pub fn light_index(&self) -> u32 {
        self.dword2 as u32
    }

    /// The Enlighten key form: `lo = dword0:dword1`, `hi = dword2:dword3` (high word first),
    /// the same packing `GuidWords::to_guid` uses.
    pub fn to_geo_guid(&self) -> Geo_GeoGuid {
        let mut guid: Geo_GeoGuid = unsafe { std::mem::zeroed() };
        guid.lo = (u64::from(self.dword0 as u32) << 32) | u64::from(self.dword1 as u32);
        guid.hi = (u64::from(self.dword2 as u32) << 32) | u64::from(self.dword3 as u32);
        guid
    }
}

impl PartialEq for LightGuid {
    fn eq(&self, other: &Self) -> bool {
        self.dword0 == other.dword0
            && self.dword1 == other.dword1
            && self.dword2 == other.dword2
            && self.dword3 == other.dword3
    }
}

impl RoomLightWork {
    /// A slot record with only its apply-scale vtable set; every other field is left uninitialised.
    pub fn new() -> Self {
        let mut instance = MaybeUninit::<Self>::uninit();
        unsafe {
            (*RoomLightWork_ctor)(instance.as_mut_ptr());
            instance.assume_init()
        }
    }

    /// The slot's random id, under which the bounced-light (Enlighten) system knows the light; created for every slot without one when the light manager starts.
    pub fn guid(&self) -> &LightGuid {
        &self.guid
    }

    /// In this frame's lit-light list, the light's position in that list; not kept in the slot table.
    pub fn light_index(&self) -> u8 {
        self.lightIndex
    }

    /// The position record; see `position()`.
    pub fn position_raw(&self) -> &LightPosition {
        &self.m_pos
    }

    /// The position record for editing; see `position()`.
    pub fn position_raw_mut(&mut self) -> &mut LightPosition {
        &mut self.m_pos
    }

    /// xyz is the light's world position in meters; w is the fourth word converted from an integer, so the 1.0 a blank slot keeps there reads as 1065353216.
    pub fn position(&self) -> cVec4 {
        self.m_pos.to_vec4()
    }

    /// Moves the light to `pos.xyz` in world meters; `pos.w` is truncated to an integer for the fourth word.
    pub fn set_position(&mut self, pos: cVec4) {
        self.m_pos = LightPosition::from_vec4(&pos);
    }

    /// In this frame's lit-light list, the light's position in camera view space; the slot table copy is not kept up to date.
    pub fn transformed_position(&self) -> cVec4 {
        self.m_transformedPos.to_vec4()
    }

    /// Overwrites the view-space position; a slot's value is replaced by the light manager's own when the slot is copied into the lit-light list.
    pub fn set_transformed_position(&mut self, pos: cVec4) {
        self.m_transformedPos = LightPosition::from_vec4(&pos);
    }

    pub fn layer_id(&self) -> i32 {
        self.m_pos.layerId
    }

    pub fn set_layer_id(&mut self, layer_id: i32) {
        self.m_pos.layerId = layer_id;
    }

    /// The colour record; see `color()`.
    pub fn color_raw(&self) -> &LightColor {
        &self.m_color
    }

    /// The colour record for editing; see `color()`.
    pub fn color_raw_mut(&mut self) -> &mut LightColor {
        &mut self.m_color
    }

    /// The colour the light is lit with: rgb, for lights from a look already multiplied by the look's intensity, and w, which is 1 for them and scales the pulse.
    pub fn color(&self) -> cVec4 {
        self.m_color.to_vec4()
    }

    /// Sets the colour the light is lit with; rgb is used as given, not multiplied by w.
    pub fn set_color(&mut self, color: cVec4) {
        self.m_color = LightColor::from_vec4(&color);
    }

    /// The light-shaft colour record; see `vle_color_rate()`.
    pub fn vle_color_rate_raw(&self) -> &VleColorRate {
        &self.m_vleColorRate
    }

    /// The light-shaft colour record for editing; see `vle_color_rate()`.
    pub fn vle_color_rate_raw_mut(&mut self) -> &mut VleColorRate {
        &mut self.m_vleColorRate
    }

    /// The colour (rgb) and strength (w) of the light's volumetric shaft: the shaft colour is the light's colour scaled by rgb × w × 0.001, and only the spot lights picked as shadow casters have a shaft.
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

    /// The four distance values as x = `inner_radius()`, y = `outer_radius()`, z = `range()`, w = `falloff()`.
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

    pub fn falloff(&self) -> f32 {
        self.m_distance.falloff
    }

    pub fn set_falloff(&mut self, falloff: f32) {
        self.m_distance.falloff = falloff;
    }

    /// The three values `horizontal_angle()`, `vertical_angle()` and `roll_angle()` as a record.
    pub fn dir_angles_raw(&self) -> &LightDirection {
        &self.m_DirAng
    }

    /// The three direction values as a record, for editing; see `dir_angles()`.
    pub fn dir_angles_raw_mut(&mut self) -> &mut LightDirection {
        &mut self.m_DirAng
    }

    /// The three values `horizontal_angle()`, `vertical_angle()` and `roll_angle()`, in that order.
    pub fn dir_angles(&self) -> [f32; 3] {
        self.m_DirAng.to_array()
    }

    /// Sets the three values in the order of `dir_angles()`.
    pub fn set_dir_angles(&mut self, angles: [f32; 3]) {
        self.m_DirAng = LightDirection::from_array(angles);
    }

    /// How far the light's volumetric shaft reaches, in meters; only the spot lights picked as shadow casters have a shaft.
    pub fn vle_distance(&self) -> f32 {
        self.m_vleDistance
    }

    /// Sets how far the light's volumetric shaft reaches, in meters; see `vle_distance()`.
    pub fn set_vle_distance(&mut self, distance: f32) {
        self.m_vleDistance = distance;
    }

    /// The spot light's tilt away from straight down in degrees, or the x of its direction vector when `flags()` has 4 set.
    pub fn horizontal_angle(&self) -> f32 {
        self.m_DirAng.horizontal
    }

    /// Sets the spot light's tilt away from straight down in degrees; see `horizontal_angle()`.
    pub fn set_horizontal_angle(&mut self, angle: f32) {
        self.m_DirAng.horizontal = angle;
    }

    /// The spot light's heading around the vertical axis in degrees, or the y of its direction vector when `flags()` has 4 set.
    pub fn vertical_angle(&self) -> f32 {
        self.m_DirAng.vertical
    }

    /// Sets the spot light's heading around the vertical axis in degrees; see `vertical_angle()`.
    pub fn set_vertical_angle(&mut self, angle: f32) {
        self.m_DirAng.vertical = angle;
    }

    /// Not a roll: the z of the spot light's direction vector, read when `flags()` has 4 set.
    pub fn roll_angle(&self) -> f32 {
        self.m_DirAng.roll
    }

    /// Sets the z of the spot light's direction vector, read when `flags()` has 4 set.
    pub fn set_roll_angle(&mut self, roll: f32) {
        self.m_DirAng.roll = roll;
    }

    /// The camera distance in meters beyond which the light goes unlit, fading out over the last fifth; below 1 it is never culled by distance.
    pub fn effective_distance(&self) -> f32 {
        self.m_effectiveDist
    }

    /// Sets the camera distance at which the light goes unlit; see `effective_distance()`.
    pub fn set_effective_distance(&mut self, dist: f32) {
        self.m_effectiveDist = dist;
    }

    /// A number sent to the GPU with the light while event mode is on, 0 being sent otherwise; lights from a look take it from the stored light's `group()`.
    pub fn group(&self) -> u8 {
        self.m_group
    }

    /// Sets the number described at `group()`.
    pub fn set_group(&mut self, group: u8) {
        self.m_group = group;
    }

    /// The number described at `group()`.
    #[deprecated(note = "this is the light's group, not its flags: use group()")]
    pub fn flag(&self) -> u8 {
        self.group()
    }

    /// Sets the number described at `group()`.
    #[deprecated(note = "this is the light's group, not its flags: use set_group(group)")]
    pub fn set_flag(&mut self, flag: u8) {
        self.set_group(flag);
    }

    pub fn apply_flag(&self) -> u8 {
        self.m_applyFlag
    }

    pub fn set_apply_flag(&mut self, apply_flag: u8) {
        self.m_applyFlag = apply_flag;
    }

    /// The light's shape: 0 point light, 1 spot light; other values are lit as neither.
    pub fn light_type(&self) -> u8 {
        self.m_lightType
    }

    /// Sets the light's shape: 0 point light, 1 spot light.
    pub fn set_light_type(&mut self, light_type: u8) {
        self.m_lightType = light_type;
    }

    /// The light's option bits: 8 marks a spot light as a shadow-caster candidate and 16 keeps the light out of the point and spot light lists sent to the GPU.
    pub fn light_option_flag(&self) -> i32 {
        self.m_lightOptionFlag
    }

    /// Overwrites the option bits described at `light_option_flag()`.
    pub fn set_light_option_flag(&mut self, flag: i32) {
        self.m_lightOptionFlag = flag;
    }

    /// The light's pulse: it brightens over this many frames at normal speed, dims over as many, then rests twice as long; 0 or less, or an `anim_range()` of 0, turns the pulse off.
    pub fn anim_cycle(&self) -> f32 {
        self.m_anmParam_cycle
    }

    /// Sets the pulse length described at `anim_cycle()`.
    pub fn set_anim_cycle(&mut self, cycle: f32) {
        self.m_anmParam_cycle = cycle;
    }

    /// How much the pulse brightens the light at its peak, as a share of its colour (1.0 doubles it); 0 turns the pulse off.
    pub fn anim_range(&self) -> f32 {
        self.m_anmParam_range
    }

    /// Sets the pulse strength described at `anim_range()`.
    pub fn set_anim_range(&mut self, range: f32) {
        self.m_anmParam_range = range;
    }

    /// The id of the room the light's look comes from; with `filter_no()` it decides whether the light belongs to the look in force.
    pub fn gad_file_index(&self) -> u32 {
        self.gadFileIndex
    }

    /// The filter number of the look the light comes from; see `gad_file_index()`.
    pub fn filter_no(&self) -> u32 {
        self.filterNo
    }

    /// Slot bits: 1 the slot is taken, 4 the direction is a vector and the slot is freed when the look changes, 32 the light belongs to a look other than the one in force and stays unlit.
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// Overwrites the slot bits described at `flags()`; clearing 1 frees the slot.
    pub fn set_flags(&mut self, flags: u32) {
        self.flags = flags;
    }

    /// True when the slot is taken and its light belongs to the look in force; such a light is lit when it passes the distance and view culling.
    pub fn is_active(&self) -> bool {
        (self.flags & 0x21) == 0x01
    }

    pub fn priority(&self) -> f32 {
        self.m_priority
    }

    pub fn set_priority(&mut self, priority: f32) {
        self.m_priority = priority;
    }

    pub fn apply_scale(&self) -> &cLightApplyScale {
        &self.m_applyScale
    }

    pub fn apply_scale_mut(&mut self) -> &mut cLightApplyScale {
        &mut self.m_applyScale
    }

    /// The pulse's running position: every frame it moves by the scene's time scale between minus and plus the pulse length, and the light is brightened while it is above 0.
    pub fn anim_accumulator(&self) -> f32 {
        self.animAccumulator
    }

    /// 1 while the pulse's running position rises, -1 while it falls.
    pub fn anim_direction(&self) -> f32 {
        self.animDirection
    }

    /// Countdown after which the slot frees itself: it drops by one at each bounced-light (Enlighten) update while the light is lit and frees the slot at 0; 0 or less never expires.
    pub fn frames_remaining(&self) -> i32 {
        self.m_framesRemaining
    }

    /// Where the light stands with the bounced-light (Enlighten) system: 0 not in it, 1 waiting to be sent, 2 sent, 4 to be taken out.
    pub fn state(&self) -> u8 {
        self.state
    }

    /// Sets the standing described at `state()`; 1 has the light sent to the bounced-light system again, 4 has it taken out.
    pub fn set_state(&mut self, state: u8) {
        self.state = state;
    }

    /// Minimum corner of the spotlight culling bounding box.
    pub fn spot_aabb_min(&self) -> cVec3 {
        self.spot_aabb_min
    }

    /// Maximum corner of the spotlight culling bounding box.
    pub fn spot_aabb_max(&self) -> cVec3 {
        self.spot_aabb_max
    }
}

impl Default for RoomLightWork {
    fn default() -> Self {
        Self::new()
    }
}
