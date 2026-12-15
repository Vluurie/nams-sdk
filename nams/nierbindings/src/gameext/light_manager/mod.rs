//! Lighting: the look of a room.
//!
//! Every room carries its looks as `.gad` files, next to the areas that pick them. A look is one
//! light data record, everything from the sun to the fog the room is rendered with. When a room's
//! files load, its looks are read in one by one and each look's lights are copied into the light
//! manager's slot table. Each frame the GAD manager finds the graphic adjust area the player stands
//! in and has the light manager blend the current light data toward that area's look over the
//! area's transition frames. The blended record is what the shaders read.
//!
//! ```text
//!   st1\r110.dat ── 00.gad · 0e.gad · 0f.gad · …   one file per look
//!                └─ GAArea.bxm                      which box picks which look
//!                          │ the player stands in a box
//!                          ▼
//!   light manager: current light data ──blend──► that look ──► frame constant buffers
//!                  slot table: room lights · effect lights ──► the lights lit this frame
//! ```
//!
//! NAMS adds areas and looks of its own with `[[graphic_adjust]]` and a `.gad.xml` next to it.

pub mod dof;
mod light_apply_scale;
mod light_data_minimum;
#[allow(clippy::module_inception)]
mod light_manager;
mod light_save_work;
mod light_xml;
mod room_light_work;
pub mod runtime_lights;
pub mod shadows;
pub mod view;

pub use light_xml::*;

use crate::bindings::Hw::Texture::cLightDataMinimum;
use crate::bindings::Hw::cLightManager;
use crate::game_globals;

/// The light manager: the light data the frame is drawn with, its blend toward the next look and the table of 1024 light slots.
pub fn get_light_manager() -> &'static mut cLightManager {
    &mut game_globals().g_LIGHT_MANAGER
}

/// The light data the frame is drawn with; while a blend runs it is stepped toward the blend target every frame.
pub fn get_current_light_data() -> &'static mut cLightDataMinimum {
    &mut game_globals().g_LIGHT_MANAGER.currentLightData
}
