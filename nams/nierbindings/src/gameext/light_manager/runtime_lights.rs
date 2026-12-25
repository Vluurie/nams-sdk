//! A light of NAMS's own in the light manager.
//!
//! The light manager keeps a table of light slots. A room's lights come from its GAD file and are
//! copied into free slots when the room's light data is read, and an effect that glows takes a slot
//! for one frame at a time, giving it back as soon as it stops. A slot NAMS takes this way follows
//! neither rule: it is set up like a room light, made to stay until it is given back, and then
//! placed and coloured from code frame by frame. The spotlight that hangs over a model right after
//! a hot reload is one.

use crate::bindings::Hw::Texture::RoomLightWork;
use crate::bindings::Math::cVec4;
use crate::bindings::funcgen::Funcs::RoomLightWork_Init;
use crate::gameext::light_manager::{get_current_light_data, get_light_manager};

impl RoomLightWork {
    /// Resets this light slot to a cleared default state while retaining its room id.
    #[allow(deprecated)]
    pub fn init(&mut self) {
        // SAFETY: `self` is a valid exclusively borrowed light slot.
        unsafe { (*RoomLightWork_Init)(self) };
    }
}

/// Blanks slot `slot` to a black point light with every slot bit cleared, so the light manager counts it as free; its room id is kept, a light already sent to the bounced-light system is not taken out of it, and 1024 or more does nothing.
pub fn reset_light_slot(slot: usize) {
    let manager = get_light_manager();
    if let Some(light) = manager.get_light_mut(slot) {
        light.init();
    }
}

/// Takes slot `slot` for a black light of the look in force with a countdown of about 2.1 billion updates, a spot light when `is_spotlight` and a point light otherwise; it overwrites a taken slot too, and 1024 or more does nothing.
pub fn init_light_slot(slot: usize, is_spotlight: bool) {
    let manager = get_light_manager();
    let Some(light) = manager.get_light_mut(slot) else {
        return;
    };

    light.init();

    let current_data = get_current_light_data();
    light.gadFileIndex = current_data.gad_file_index() as u32;
    light.filterNo = current_data.filter_no() as u32;
    light.set_flags(0x09);
    light.set_group(0);
    light.set_state(1);
    light.set_apply_flag(if is_spotlight { 31 } else { 0 });
    light.set_light_type(if is_spotlight { 1 } else { 0 });
    light.set_priority(0.0);
    light.set_roll_angle(0.0);
    light.m_framesRemaining = f32::MAX.to_bits() as i32;
}

/// True when slot `slot` is not lit for the look in force and carries room id 0, so a released slot from another room counts as taken; false for 1024 or more.
pub fn is_slot_free(slot: usize) -> bool {
    let manager = get_light_manager();
    if let Some(light) = manager.get_light(slot) {
        !light.is_active() && light.gad_file_index() == 0
    } else {
        false
    }
}

/// Moves the light in slot `slot` to world position x, y, z in meters; 1024 or more does nothing.
pub fn set_light_position(slot: usize, x: f32, y: f32, z: f32) {
    let manager = get_light_manager();
    if let Some(light) = manager.get_light_mut(slot) {
        light.set_position(cVec4::new(x, y, z, 0.0));
        light.set_transformed_position(cVec4::new(x, y, z, 0.0));
    }
}

/// Colours the light in slot `slot` with r, g, b multiplied by `intensity` and 1 in the fourth lane, the way lights from a look are kept; 1024 or more does nothing.
pub fn set_light_color(slot: usize, r: f32, g: f32, b: f32, intensity: f32) {
    let manager = get_light_manager();
    if let Some(light) = manager.get_light_mut(slot) {
        light.set_color(cVec4::new(r * intensity, g * intensity, b * intensity, 1.0));
    }
}

/// Sets the four distance values of slot `slot` (see `RoomLightWork::inner_radius()` and `RoomLightWork::range()`) and also writes `range` into the direction-vector z; 1024 or more does nothing.
pub fn set_light_distance(slot: usize, inner: f32, outer: f32, range: f32, falloff: f32) {
    let manager = get_light_manager();
    if let Some(light) = manager.get_light_mut(slot) {
        light.set_distance(cVec4::new(inner, outer, range, falloff));
        light.set_roll_angle(range);
    }
}

/// Aims the spot light in slot `slot`: `horizontal` is its tilt away from straight down and `vertical` its heading around the vertical axis, both in degrees; 1024 or more does nothing.
pub fn set_light_direction(slot: usize, horizontal: f32, vertical: f32) {
    let manager = get_light_manager();
    if let Some(light) = manager.get_light_mut(slot) {
        light.set_horizontal_angle(horizontal);
        light.set_vertical_angle(vertical);
    }
}

/// Sets the colour (r, g, b) and strength (a) of the volumetric shaft of the light in slot `slot`; only the spot lights picked as shadow casters have a shaft, and 1024 or more does nothing.
pub fn set_light_vle_color_rate(slot: usize, r: f32, g: f32, b: f32, a: f32) {
    let manager = get_light_manager();
    if let Some(light) = manager.get_light_mut(slot) {
        light.set_vle_color_rate(cVec4::new(r, g, b, a));
    }
}

pub const TOTAL_LIGHT_SLOTS: usize = 1024;
