# `nierbindings::gameext::light_manager`

_Generated from the comments in the source._

## `nierbindings::gameext::light_manager`

Lighting: the look of a room.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/light_manager/mod.rs)

| Item | What it does |
| --- | --- |
| `fn get_light_manager() -> &'static mut cLightManager` | The light manager: the light data the frame is drawn with, its blend toward the next look and the table of 1024 light slots. |
| `fn get_current_light_data() -> &'static mut cLightDataMinimum` | The light data the frame is drawn with; while a blend runs it is stepped toward the blend target every frame. |

### `light_apply_scale.rs`

How strongly a light falls on each layer of the scene.

Source: [light_apply_scale.rs](../../../../nams/nierbindings/src/gameext/light_manager/light_apply_scale.rs) (re-exported from `nierbindings::gameext::light_manager`)

| Item | What it does |
| --- | --- |
| `fn cLightApplyScale::new() -> Self` | An apply-scale record with only its vtable set; the six scales are left uninitialised, so set all of them before reading. |
| `fn cLightApplyScale::layer0(&self) -> f32` |  |
| `fn cLightApplyScale::set_layer0(&mut self, scale: f32)` |  |
| `fn cLightApplyScale::layer1(&self) -> f32` |  |
| `fn cLightApplyScale::set_layer1(&mut self, scale: f32)` |  |
| `fn cLightApplyScale::layer2(&self) -> f32` |  |
| `fn cLightApplyScale::set_layer2(&mut self, scale: f32)` |  |
| `fn cLightApplyScale::layer3(&self) -> f32` |  |
| `fn cLightApplyScale::set_layer3(&mut self, scale: f32)` |  |
| `fn cLightApplyScale::layer4(&self) -> f32` |  |
| `fn cLightApplyScale::set_layer4(&mut self, scale: f32)` |  |
| `fn cLightApplyScale::layer5(&self) -> f32` |  |
| `fn cLightApplyScale::set_layer5(&mut self, scale: f32)` |  |
| `fn cLightApplyScale::scales(&self) -> [f32; 6]` |  |
| `fn cLightApplyScale::set_scales(&mut self, scales: [f32; 6])` |  |
| `fn cLightApplyScale::scales_mut(&mut self) -> &mut [f32; 6]` |  |
| `fn cLightApplyScale::scale1(&self) -> f32` | Same value as `layer0()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::set_scale1(&mut self, scale: f32)` | Same as `set_layer0()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::scale2(&self) -> f32` | Same value as `layer1()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::set_scale2(&mut self, scale: f32)` | Same as `set_layer1()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::scale3(&self) -> f32` | Same value as `layer2()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::set_scale3(&mut self, scale: f32)` | Same as `set_layer2()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::scale4(&self) -> f32` | Same value as `layer3()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::set_scale4(&mut self, scale: f32)` | Same as `set_layer3()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::scale5(&self) -> f32` | Same value as `layer4()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::set_scale5(&mut self, scale: f32)` | Same as `set_layer4()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::scale6(&self) -> f32` | Same value as `layer5()`: the scales are counted from 1 here. |
| `fn cLightApplyScale::set_scale6(&mut self, scale: f32)` | Same as `set_layer5()`: the scales are counted from 1 here. |

### `light_data_minimum.rs`

One look, as a `.gad` file describes it and as the light manager blends it.

Source: [light_data_minimum.rs](../../../../nams/nierbindings/src/gameext/light_manager/light_data_minimum.rs) (re-exported from `nierbindings::gameext::light_manager`)

| Item | What it does |
| --- | --- |
| `fn DirLightAngles::new(horizontal: f32, vertical: f32) -> Self` | Directional light angles in degrees: `horizontal` tilts the light away from the vertical axis, `vertical` turns it around that axis. |
| `fn cLightDataMinimum::new() -> Self` | Light data with only its vtables set (its own, the eight apply scales' and the 64 stored lights'); every value is left uninitialised. |
| `fn cLightDataMinimum::gad_file_index(&self) -> i32` | The id of the room whose `.gad` file holds the look; the light manager's slots carry it to tell which look a light belongs to. |
| `fn cLightDataMinimum::filter_no(&self) -> i32` | The look's filter number; with `gad_file_index()` it identifies the look, and the light manager's slots carry both to tell which look a light belongs to. |
| `fn cLightDataMinimum::shadow_move(&self) -> i32` | Among its bits: 1 sweeps directional light 0's tilt by `dir_angles()[0].horizontal` degrees per frame at normal speed, 128 its heading by `.vertical`, 4 lets this look's ambient occlusion values apply, 16384 hands the shadow cascades to the nearest shadow-casting spot lights. |
| `fn cLightDataMinimum::set_shadow_move(&mut self, flags: i32)` | Sets the bits described at `shadow_move()`. |
| `fn cLightDataMinimum::sssss_param(&self) -> &SSSSS_Param` | The four subsurface-scattering blur values the frame sends to the blur pass, z scaled by 0.01 on the way. |
| `fn cLightDataMinimum::sssss_param_mut(&mut self) -> &mut SSSSS_Param` | The subsurface-scattering blur values for editing; see `sssss_param()`. |
| `fn cLightDataMinimum::wind_param(&self) -> &WindParam` |  |
| `fn cLightDataMinimum::wind_param_mut(&mut self) -> &mut WindParam` |  |
| `fn cLightDataMinimum::wind_vec(&self) -> &cVec4` |  |
| `fn cLightDataMinimum::set_wind_vec(&mut self, vec: cVec4)` |  |
| `fn cLightDataMinimum::vle_param(&self) -> &VleParams` | Light-shaft settings: x is the distance in meters the sun's shafts reach at least, y the scattering factor g the frame packs as (1-g)², 1+g² and 2g. |
| `fn cLightDataMinimum::vle_param_mut(&mut self) -> &mut VleParams` | The light-shaft settings for editing; see `vle_param()`. |
| `fn cLightDataMinimum::vle_color(&self) -> &VleColor` | The sun's light-shaft colour (rgb) and strength (intensity), multiplied together with each cascade's step size; a strength of 0 leaves the sun without shafts. |
| `fn cLightDataMinimum::vle_color_mut(&mut self) -> &mut VleColor` | The sun's light-shaft colour for editing; see `vle_color()`. |
| `fn cLightDataMinimum::vle_particle_colors(&self) -> &[cVec4; 4]` | The four colours the frame sends to the volumetric light's particle texture pass. |
| `fn cLightDataMinimum::vle_particle_colors_mut(&mut self) -> &mut [cVec4; 4]` | The four volumetric particle colours for editing; see `vle_particle_colors()`. |
| `fn cLightDataMinimum::vle_step_size(&self) -> &VleStepSize` | The step length in meters of the sun's light-shaft march in each of the four shadow cascades: a cascade's depth span divided by it gives its step count, and its shaft colour is scaled by it. |
| `fn cLightDataMinimum::vle_step_size_mut(&mut self) -> &mut VleStepSize` | The light-shaft step lengths for editing, without the 0.001 floor the setters apply; see `vle_step_size()`. |
| `fn cLightDataMinimum::set_vle_step_size(&mut self, cascade: usize, value: f32)` | Safely set VLE step size for a cascade, clamping to minimum to prevent division by zero. Safety: The game's VLE rendering divides by this value. Setting it to 0 causes a crash. |
| `fn cLightDataMinimum::set_vle_step_sizes(&mut self, cascade0: f32, cascade1: f32, cascade2: f32, cascade3: f32)` | Safely set all VLE step sizes at once, clamping to minimum to prevent division by zero. |
| `fn cLightDataMinimum::velocity_param(&self) -> &VelocityParam` | The four camera motion-blur values the frame sends to the camera-velocity filter; outside event mode the core look's values are sent instead of these. |
| `fn cLightDataMinimum::velocity_param_mut(&mut self) -> &mut VelocityParam` | The camera motion-blur values for editing; see `velocity_param()`. |
| `fn cLightDataMinimum::reference_luminance(&self) -> f32` | The exposure reference in stops: the eye-adaptation pass gets 0.5 × 2^value, exact for whole stops. |
| `fn cLightDataMinimum::set_reference_luminance(&mut self, luminance: f32)` | Sets the exposure reference; on the light manager's current data it is overwritten every frame from the blend target while one is set. |
| `fn cLightDataMinimum::eye_adaptation_speed(&self) -> f32` | How fast the eye adaptation follows the scene's brightness; for five frames after an adaptation reset the pass gets 100 instead. |
| `fn cLightDataMinimum::set_eye_adaptation_speed(&mut self, speed: f32)` | Sets the eye-adaptation speed; on the light manager's current data it is overwritten every frame from the blend target while one is set. |
| `fn cLightDataMinimum::sao_param1(&self) -> &SAO_Param1` | Ambient occlusion values: x and y go to the pass as they are, z and w set its depth range; they apply only while `shadow_move()` has 4 set or in event mode, otherwise the core look's values are used. |
| `fn cLightDataMinimum::sao_param1_mut(&mut self) -> &mut SAO_Param1` | The ambient occlusion values for editing; see `sao_param1()`. |
| `fn cLightDataMinimum::sao_param2(&self) -> &SAO_Param2` | More ambient occlusion values: x is the depth from the camera in meters where the effect is cut off, y goes to the pass with 0 or less replaced by 1; same look rule as `sao_param1()`. |
| `fn cLightDataMinimum::sao_param2_mut(&mut self) -> &mut SAO_Param2` | The second ambient occlusion values for editing; see `sao_param2()`. |
| `fn cLightDataMinimum::dry_ready(&self) -> f32` |  |
| `fn cLightDataMinimum::set_dry_ready(&mut self, value: f32)` |  |
| `fn cLightDataMinimum::dry_speed(&self) -> f32` |  |
| `fn cLightDataMinimum::set_dry_speed(&mut self, value: f32)` |  |
| `fn cLightDataMinimum::vignette_intensity(&self) -> f32` | Strength of the vignette that darkens the screen edges, blended between looks; 0 together with a gradation of 0 turns it off. |
| `fn cLightDataMinimum::set_vignette_intensity(&mut self, intensity: f32)` | Sets the vignette strength; see `vignette_intensity()`. |
| `fn cLightDataMinimum::vignette_gradation(&self) -> f32` |  |
| `fn cLightDataMinimum::set_vignette_gradation(&mut self, gradation: f32)` |  |
| `fn cLightDataMinimum::diffusion_param(&self) -> &DiffusionParam` |  |
| `fn cLightDataMinimum::diffusion_param_mut(&mut self) -> &mut DiffusionParam` |  |
| `fn cLightDataMinimum::water_uv_anim(&self) -> &cVec4` | Four frame counts: every unpaused frame each lane of the light manager's `light_anim_accum0()` advances by one over the matching lane, wrapping within -1..1; 0 holds a lane still. |
| `fn cLightDataMinimum::set_water_uv_anim(&mut self, anim: cVec4)` | Sets the four frame counts described at `water_uv_anim()`. |
| `fn cLightDataMinimum::water_normal_anim(&self) -> &cVec4` | Four frame counts: every unpaused frame each lane of the light manager's `light_anim_accum1()` advances by one over the matching lane, wrapping within -1..1; 0 holds a lane still. |
| `fn cLightDataMinimum::set_water_normal_anim(&mut self, anim: cVec4)` | Sets the four frame counts described at `water_normal_anim()`. |
| `fn cLightDataMinimum::water_normal_tex_seed(&self) -> &cVec4` |  |
| `fn cLightDataMinimum::set_water_normal_tex_seed(&mut self, seed: cVec4)` |  |
| `fn cLightDataMinimum::water_params(&self) -> &Wtr02Param` | The water surface's values: wave rows for its vertex shader, tiling, colours, translucency, refraction and fog for its pixel shader, and the rates of the light manager's water offsets. |
| `fn cLightDataMinimum::water_params_mut(&mut self) -> &mut Wtr02Param` | The water surface's values for editing; see `water_params()`. |
| `fn cLightDataMinimum::dir_angles(&self) -> &[DirLightAngles; 8]` | The eight directional lights' angles in degrees: `horizontal` tilts a light away from the vertical axis, `vertical` turns it around that axis. |
| `fn cLightDataMinimum::dir_angles_mut(&mut self) -> &mut [DirLightAngles; 8]` | The eight directional lights' angles for editing; see `dir_angles()`. |
| `fn cLightDataMinimum::get_dir_angle(&self, index: usize) -> Option<&DirLightAngles>` | Directional light `index`'s angles in degrees, `None` for 8 or more. |
| `fn cLightDataMinimum::set_dir_angle_horizontal(&mut self, index: usize, angle_degrees: f32)` | Sets how far directional light `index` is tilted away from the vertical axis, in degrees; 8 or more does nothing. |
| `fn cLightDataMinimum::set_dir_angle_vertical(&mut self, index: usize, angle_degrees: f32)` | Sets how far directional light `index` is turned around the vertical axis, in degrees; 8 or more does nothing. |
| `fn cLightDataMinimum::dir_colors(&self) -> &[cVec4; 8]` | The eight directional lights' colours (rgb) and intensities (w); the frame lights with rgb × w. |
| `fn cLightDataMinimum::dir_colors_mut(&mut self) -> &mut [cVec4; 8]` | The eight directional lights' colours for editing; see `dir_colors()`. |
| `fn cLightDataMinimum::get_dir_color(&self, index: usize) -> Option<&cVec4>` | Directional light `index`'s colour (rgb) and intensity (w), `None` for 8 or more. |
| `fn cLightDataMinimum::set_dir_color(&mut self, index: usize, color: cVec4)` | Sets directional light `index`'s colour (rgb) and intensity (w); 8 or more does nothing. |
| `fn cLightDataMinimum::dir_apply_flags(&self) -> &[i32; 8]` |  |
| `fn cLightDataMinimum::dir_apply_flags_mut(&mut self) -> &mut [i32; 8]` |  |
| `fn cLightDataMinimum::dir_apply_groups(&self) -> &[u8; 8]` |  |
| `fn cLightDataMinimum::dir_apply_groups_mut(&mut self) -> &mut [u8; 8]` |  |
| `fn cLightDataMinimum::dir_apply_scales(&self) -> &[cLightApplyScale; 8]` |  |
| `fn cLightDataMinimum::dir_apply_scales_mut(&mut self) -> &mut [cLightApplyScale; 8]` |  |
| `fn cLightDataMinimum::cam_frustum_param(&self) -> &CamFrustumParam` | The main camera's near (x) and far (y) clip distances in meters, applied to it when a look is put in force in event mode. |
| `fn cLightDataMinimum::cam_frustum_param_mut(&mut self) -> &mut CamFrustumParam` | The camera clip distances for editing; see `cam_frustum_param()`. |
| `fn cLightDataMinimum::alpha_shadow_lv(&self) -> f32` |  |
| `fn cLightDataMinimum::set_alpha_shadow_lv(&mut self, level: f32)` |  |
| `fn cLightDataMinimum::dof_type(&self) -> i32` |  |
| `fn cLightDataMinimum::set_dof_type(&mut self, dof_type: i32)` |  |
| `fn cLightDataMinimum::shadow_dir_idx(&self) -> u8` | Which of the eight directional lights (0..7) casts the sun shadows and is the main light in the material constants and the bounced light. |
| `fn cLightDataMinimum::set_shadow_dir_idx(&mut self, idx: u8)` | Picks which directional light casts the sun shadows; see `shadow_dir_idx()`. |
| `fn cLightDataMinimum::enlighten_light_idx(&self) -> u8` |  |
| `fn cLightDataMinimum::set_enlighten_light_idx(&mut self, idx: u8)` |  |
| `fn cLightDataMinimum::back_light_rate(&self) -> f32` |  |
| `fn cLightDataMinimum::set_back_light_rate(&mut self, rate: f32)` |  |
| `fn cLightDataMinimum::lightmap_shadow_pow(&self) -> &[f32; 3]` |  |
| `fn cLightDataMinimum::lightmap_shadow_pow_mut(&mut self) -> &mut [f32; 3]` |  |
| `fn cLightDataMinimum::lightmap_shadow_pow2(&self) -> &[f32; 3]` |  |
| `fn cLightDataMinimum::lightmap_shadow_pow2_mut(&mut self) -> &mut [f32; 3]` |  |
| `fn cLightDataMinimum::enl_dummy_cube_color(&self) -> &cVec4` | The albedo colour (rgb, 0..1) the bounced-light system paints over the lighting systems that belong to no model, read when a room's lighting systems load. |
| `fn cLightDataMinimum::set_enl_dummy_cube_color(&mut self, color: cVec4)` | Sets the albedo colour described at `enl_dummy_cube_color()`. |
| `fn cLightDataMinimum::room_light_work(&self) -> &[cLightSaveWork; 64]` | The look's 64 stored lights; those with 1 set in their `flag()` are put into the light manager's slots when the look is read. |
| `fn cLightDataMinimum::room_light_work_mut(&mut self) -> &mut [cLightSaveWork; 64]` | The look's 64 stored lights for editing; see `room_light_work()`. |
| `fn cLightDataMinimum::get_room_light(&self, index: usize) -> Option<&cLightSaveWork>` | Stored light `index` of the look, `None` for 64 or more. |
| `fn cLightDataMinimum::get_room_light_mut(&mut self, index: usize) -> Option<&mut cLightSaveWork>` | Stored light `index` for editing, `None` for 64 or more. |
| `fn cLightDataMinimum::point_lights(&self) -> &[cLightSaveWork; 64]` | Same array as `room_light_work()`: all 64 stored lights, spot lights included. |
| `fn cLightDataMinimum::point_lights_mut(&mut self) -> &mut [cLightSaveWork; 64]` | Same array as `room_light_work_mut()`: all 64 stored lights, spot lights included. |
| `fn cLightDataMinimum::get_point_light(&self, index: usize) -> Option<&cLightSaveWork>` | Same as `get_room_light()`: stored light `index` of any type, `None` for 64 or more. |
| `fn cLightDataMinimum::get_point_light_mut(&mut self, index: usize) -> Option<&mut cLightSaveWork>` | Same as `get_room_light_mut()`: stored light `index` of any type, `None` for 64 or more. |

### `light_manager.rs`

The light manager itself: the look it is showing, the blend toward the next one, and the slot table of the lights lit this frame.

Source: [light_manager.rs](../../../../nams/nierbindings/src/gameext/light_manager/light_manager.rs) (re-exported from `nierbindings::gameext::light_manager`)

| Item | What it does |
| --- | --- |
| `fn cLightManager::volumetric_light_active() -> bool` | Whether a light with volumetric scattering is lit. |
| `fn cLightManager::current_light_data_mut(&mut self) -> &mut cLightDataMinimum` | The light data the frame is drawn with, for editing; a running blend keeps adding its steps to it and copies the target in whole when it ends. |
| `fn cLightManager::current_light_data(&self) -> &cLightDataMinimum` | The light data the frame is drawn with; while a blend runs it is stepped toward the blend target every frame. |
| `fn cLightManager::blend_deltas(&self) -> &cLightDataMinimum` | The running blend's per-frame steps, (target − current) / frames left, added to the current light data every frame. |
| `fn cLightManager::blend_deltas_mut(&mut self) -> &mut cLightDataMinimum` | The running blend's per-frame steps for editing; see `blend_deltas()`. |
| `fn cLightManager::blend_source(&self) -> Option<&cLightDataMinimum>` | The look the running blend started from, `None` when unset; once a blend ends it is the look reached. |
| `fn cLightManager::blend_source_mut(&mut self) -> Option<&mut cLightDataMinimum>` | The look the running blend started from, for editing; see `blend_source()`. |
| `fn cLightManager::blend_target(&self) -> Option<&cLightDataMinimum>` | The look the current light data is blending toward, `None` when unset. |
| `fn cLightManager::blend_target_mut(&mut self) -> Option<&mut cLightDataMinimum>` | The look the current light data is blending toward, for editing; `None` when unset. |
| `fn cLightManager::blend_progress(&self) -> f32` | A manual blend position: while it is above 0 and a target is set, the current data is derived from the target every frame instead of being stepped toward it. |
| `fn cLightManager::blend_frames_remaining(&self) -> f32` | Frames left in the running blend: every frame the steps are added and it drops by one, and at 0 or below the target is copied in whole. |
| `fn cLightManager::set_blend_frames_remaining(&mut self, frames: f32)` | Sets how many more frames the steps are added before the target is copied in whole; the steps are not recomputed. |
| `fn cLightManager::stop_blend(&mut self)` | Ends the running blend on the next frame while `blend_progress()` is 0: one last step is added, then the target, when set, is copied in whole. |
| `fn cLightManager::is_blending(&self) -> bool` | True while more than 0.001 frames of the running blend are left. |
| `fn cLightManager::get_light(&self, index: usize) -> Option<&RoomLightWork>` | Slot `index` of the 1024-slot light table, taken or free; `None` for 1024 or more. |
| `fn cLightManager::get_light_mut(&mut self, index: usize) -> Option<&mut RoomLightWork>` | Slot `index` for editing, `None` for 1024 or more; changes show once the lit-light list is rebuilt from the slots the next frame. |
| `fn cLightManager::get_activeLight(&self, index: usize) -> Option<&RoomLightWork>` | Entry `index` of this frame's lit-light list (copies of the slots that passed culling, with their view-space positions); entries past the frame's count hold stale data. |
| `fn cLightManager::get_spotlight_mut(&mut self, index: usize) -> Option<&mut RoomLightWork>` | Entry `index` of this frame's lit-light list for editing, of any light type, not only spot lights; the list is rebuilt from the slots every frame. |
| `fn cLightManager::lights(&self) -> &[RoomLightWork; 1024]` | The whole table of 1024 light slots, taken or free. |
| `fn cLightManager::activeLights(&self) -> &[RoomLightWork; 1024]` | This frame's lit-light list, rebuilt every frame from the slots that pass the distance and view culling; only the entries up to the frame's count are current. |
| `fn cLightManager::directional_light_dir(&self, index: usize) -> [f32; 3]` | World-space direction of directional light `index` as computed this frame from its angles; panics for 8 or more. |
| `fn cLightManager::directional_light_color(&self, index: usize) -> cVec4` | Colour of directional light `index` as computed this frame, the look's rgb times its w with w kept; panics for 8 or more. |
| `fn cLightManager::spot_shadow_no(&self) -> [u32; 4]` | Up to four shadow-casting spot lights picked this frame, nearest to the camera first, each as its number among the frame's spot lights; `u32::MAX` marks an empty entry. |
| `fn cLightManager::light_accumulators(&self) -> (&cVec4, &cVec4, &cVec4)` | The three light-animation offsets `light_anim_accum0()`, `light_anim_accum1()` and `light_anim_accum2()`, in that order. |
| `fn cLightManager::set_light_accumulators(&mut self, accum0: cVec4, accum1: cVec4, accum2: cVec4)` | Overwrites the three light-animation offsets `light_anim_accum0()`, `light_anim_accum1()` and `light_anim_accum2()`. |
| `fn cLightManager::light_anim_accum0(&self) -> &cVec4` | Four running offsets: every unpaused frame with a controlled player each lane advances by one over the matching lane of the current light data's `water_uv_anim()` and wraps within -1..1. |
| `fn cLightManager::light_anim_accum0_mut(&mut self) -> &mut cVec4` | The first light-animation offsets for editing; see `light_anim_accum0()`. |
| `fn cLightManager::light_anim_accum1(&self) -> &cVec4` | Four running offsets: every unpaused frame with a controlled player each lane advances by one over the matching lane of the current light data's `water_normal_anim()` and wraps within -1..1. |
| `fn cLightManager::light_anim_accum1_mut(&mut self) -> &mut cVec4` | The second light-animation offsets for editing; see `light_anim_accum1()`. |
| `fn cLightManager::light_anim_accum2(&self) -> &cVec4` |  |
| `fn cLightManager::light_anim_accum2_mut(&mut self) -> &mut cVec4` |  |
| `fn cLightManager::water_uv_anim_accum(&self) -> &cVec4` | Running water offsets: every unpaused frame with a controlled player, x and y advance by sin(`Tide1` lane × a running clock) / the `UvAnim` lane of the current light data's `water_params()` (1 / that lane while the tide lane is 0) and wrap within -1..1. |
| `fn cLightManager::water_uv_anim_accum_mut(&mut self) -> &mut cVec4` | The running water offsets for editing; see `water_uv_anim_accum()`. |
| `fn cLightManager::water_normal_anim_accum(&self) -> &cVec4` | Running water normal offsets: every unpaused frame with a controlled player, each lane advances by sin(`Tide2` lane × a running clock) / the `NormalAnim` lane of the current light data's `water_params()` (1 / that lane while the tide lane is 0) and wraps within -1..1. |
| `fn cLightManager::water_normal_anim_accum_mut(&mut self) -> &mut cVec4` | The running water normal offsets for editing; see `water_normal_anim_accum()`. |
| `fn cLightManager::water_normal_tex_seed_accum(&self) -> &cVec4` | Four running values: every unpaused frame with a controlled player each lane grows by one over the `NormalTexSeed` lane of the current light data's `water_params()`, without wrapping. |
| `fn cLightManager::water_normal_tex_seed_accum_mut(&mut self) -> &mut cVec4` | The running values for editing; see `water_normal_tex_seed_accum()`. |
| `fn cLightManager::reset_water_accumulators(&mut self)` | Sets all six running offsets to zero: the three light-animation ones and the three water ones. |

### `light_save_work.rs`

A room light as a look stores it, before it is copied into a slot of the light manager.

Source: [light_save_work.rs](../../../../nams/nierbindings/src/gameext/light_manager/light_save_work.rs) (re-exported from `nierbindings::gameext::light_manager`)

| Item | What it does |
| --- | --- |
| `fn cLightSaveWork::new() -> Self` | A stored light with only its vtables set; every value is left uninitialised. |
| `fn cLightSaveWork::position_raw(&self) -> &LightPosition` | The position as its record: x, y, z in meters and the integer fourth word; see `position()`. |
| `fn cLightSaveWork::position_raw_mut(&mut self) -> &mut LightPosition` | The position record for editing; see `position()`. |
| `fn cLightSaveWork::position(&self) -> cVec4` | xyz is the light's position in meters, in the world or, when it is attached, relative to the object or bone it hangs on; w is `layer_id()` converted to a float. |
| `fn cLightSaveWork::set_position(&mut self, pos: cVec4)` | Sets the position from `pos.xyz`; `pos.w` is truncated to an integer for the fourth word. |
| `fn cLightSaveWork::layer_id(&self) -> i32` |  |
| `fn cLightSaveWork::set_layer_id(&mut self, layer_id: i32)` |  |
| `fn cLightSaveWork::color_raw(&self) -> &LightColor` | The colour record (r, g, b, intensity); see `color()`. |
| `fn cLightSaveWork::color_raw_mut(&mut self) -> &mut LightColor` | The colour record for editing; see `color()`. |
| `fn cLightSaveWork::color(&self) -> cVec4` | The light's colour (rgb) and intensity (w); its slot gets rgb × intensity with w 1, and an intensity of 0 or less leaves the light dark. |
| `fn cLightSaveWork::set_color(&mut self, color: cVec4)` | Sets the colour (rgb) and intensity (w); see `color()`. |
| `fn cLightSaveWork::intensity(&self) -> f32` | The light's intensity, multiplied into its colour when it is put into a slot; 0 or less leaves the light dark. |
| `fn cLightSaveWork::set_intensity(&mut self, intensity: f32)` | Sets the intensity; see `intensity()`. |
| `fn cLightSaveWork::vle_color_rate_raw(&self) -> &VleColorRate` | The light-shaft colour record (r, g, b, rate); see `vle_color_rate()`. |
| `fn cLightSaveWork::vle_color_rate_raw_mut(&mut self) -> &mut VleColorRate` | The light-shaft colour record for editing; see `vle_color_rate()`. |
| `fn cLightSaveWork::vle_color_rate(&self) -> cVec4` | The colour (rgb) and strength (w) of the light's volumetric shaft, copied into its slot: the shaft colour is the light's colour scaled by rgb × w × 0.001, and only the spot lights picked as shadow casters have a shaft. |
| `fn cLightSaveWork::set_vle_color_rate(&mut self, rate: cVec4)` | Sets the light-shaft colour and strength; see `vle_color_rate()`. |
| `fn cLightSaveWork::distance_raw(&self) -> &LightDistance` | The distance record; see `distance()`. |
| `fn cLightSaveWork::distance_raw_mut(&mut self) -> &mut LightDistance` | The distance record for editing; see `distance()`. |
| `fn cLightSaveWork::distance(&self) -> cVec4` | The four distance values as x = `inner_radius()`, y = `outer_radius()`, z = `range()`, w = `falloff_exponent()`. |
| `fn cLightSaveWork::set_distance(&mut self, distance: cVec4)` | Sets the four distance values from x = inner radius, y = outer radius, z = range, w = falloff. |
| `fn cLightSaveWork::inner_radius(&self) -> f32` | For a point light the radius in meters it reaches, the sphere it is culled with; for a spot light the cone angle, where 1.0 is 45 degrees. |
| `fn cLightSaveWork::set_inner_radius(&mut self, radius: f32)` | Sets the point light's reach or the spot light's cone angle; see `inner_radius()`. |
| `fn cLightSaveWork::outer_radius(&self) -> f32` |  |
| `fn cLightSaveWork::set_outer_radius(&mut self, radius: f32)` |  |
| `fn cLightSaveWork::range(&self) -> f32` | For a spot light the length of its cone in meters; spot-light shadows use it as their far distance. |
| `fn cLightSaveWork::set_range(&mut self, range: f32)` | Sets the spot light's cone length in meters; see `range()`. |
| `fn cLightSaveWork::falloff_exponent(&self) -> f32` |  |
| `fn cLightSaveWork::set_falloff_exponent(&mut self, falloff: f32)` |  |
| `fn cLightSaveWork::dir_angles_raw(&self) -> &LightDirection` | The three direction values as a record; see `dir_angles()`. |
| `fn cLightSaveWork::dir_angles_raw_mut(&mut self) -> &mut LightDirection` | The three direction values as a record, for editing; see `dir_angles()`. |
| `fn cLightSaveWork::dir_angles(&self) -> [f32; 3]` | The three direction values `horizontal_angle()`, `vertical_angle()` and `roll_angle()`, in that order. |
| `fn cLightSaveWork::set_dir_angles(&mut self, angles: [f32; 3])` | Sets the three direction values in the order of `dir_angles()`. |
| `fn cLightSaveWork::horizontal_angle(&self) -> f32` | The spot light's tilt away from straight down in degrees, or the x of its direction vector when `flag()` has 4 set. |
| `fn cLightSaveWork::set_horizontal_angle(&mut self, angle: f32)` | Sets the spot light's tilt away from straight down in degrees; see `horizontal_angle()`. |
| `fn cLightSaveWork::vertical_angle(&self) -> f32` | The spot light's heading around the vertical axis in degrees, or the y of its direction vector when `flag()` has 4 set. |
| `fn cLightSaveWork::set_vertical_angle(&mut self, angle: f32)` | Sets the spot light's heading around the vertical axis in degrees; see `vertical_angle()`. |
| `fn cLightSaveWork::roll_angle(&self) -> f32` | Not a roll: the z of the spot light's direction vector, read when `flag()` has 4 set. |
| `fn cLightSaveWork::set_roll_angle(&mut self, roll: f32)` | Sets the z of the spot light's direction vector; see `roll_angle()`. |
| `fn cLightSaveWork::vle_distance(&self) -> f32` | How far the light's volumetric shaft reaches, in meters; only the spot lights picked as shadow casters have a shaft. |
| `fn cLightSaveWork::set_vle_distance(&mut self, dist: f32)` | Sets how far the light's volumetric shaft reaches, in meters; see `vle_distance()`. |
| `fn cLightSaveWork::flag(&self) -> i32` | The light's slot bits: only lights with 1 set are put into the light manager's slots when the look is read, and the slot's `flags()` gets these bits plus 8, where 4 means the direction is a vector. |
| `fn cLightSaveWork::set_flag(&mut self, flag: i32)` | Sets the light's slot bits; see `flag()`. |
| `fn cLightSaveWork::priority(&self) -> f32` |  |
| `fn cLightSaveWork::set_priority(&mut self, priority: f32)` |  |
| `fn cLightSaveWork::apply_flag(&self) -> u8` |  |
| `fn cLightSaveWork::set_apply_flag(&mut self, flag: u8)` |  |
| `fn cLightSaveWork::group(&self) -> u8` | Copied into the slot's `group()`: a number sent to the GPU with the light while event mode is on. |
| `fn cLightSaveWork::set_group(&mut self, group: u8)` | Sets the number described at `group()`. |
| `fn cLightSaveWork::light_type(&self) -> u8` | The light's shape, 0 point light or 1 spot light. |
| `fn cLightSaveWork::set_light_type(&mut self, light_type: u8)` | Sets the light's shape, 0 point light or 1 spot light. |
| `fn cLightSaveWork::light_option_flag(&self) -> i32` | Option bits, copied into its slot: 8 makes a spot light a shadow-caster candidate, 16 keeps the light out of the point and spot light lists sent to the GPU. |
| `fn cLightSaveWork::set_light_option_flag(&mut self, flag: i32)` | Sets the option bits; see `light_option_flag()`. |
| `fn cLightSaveWork::effective_dist(&self) -> f32` | The camera distance in meters beyond which the light goes unlit, fading out over the last fifth, below 1 never culled by distance. |
| `fn cLightSaveWork::set_effective_dist(&mut self, dist: f32)` | Sets the camera distance at which the light goes unlit; see `effective_dist()`. |
| `fn cLightSaveWork::anim_cycle(&self) -> f32` | The light's pulse: it brightens over this many frames at normal speed, dims over as many, then rests twice as long; 0 or less, or an `anim_range()` of 0, turns the pulse off. |
| `fn cLightSaveWork::set_anim_cycle(&mut self, cycle: f32)` | Sets the pulse length in frames; see `anim_cycle()`. |
| `fn cLightSaveWork::anim_range(&self) -> f32` | How much the pulse brightens the light at its peak, as a share of its colour (1.0 doubles it); 0 turns the pulse off. |
| `fn cLightSaveWork::set_anim_range(&mut self, range: f32)` | Sets how much the pulse brightens the light at its peak; see `anim_range()`. |
| `fn cLightSaveWork::apply_scale(&self) -> &cLightApplyScale` |  |
| `fn cLightSaveWork::apply_scale_mut(&mut self) -> &mut cLightApplyScale` |  |
| `fn cLightSaveWork::attach_group_type(&self) -> i32` | With `attach_group_subtype()`, picks an object of the playing event scene: when the look is read the light's position is taken relative to it once; 0 or -1 places the light in the world. |
| `fn cLightSaveWork::set_attach_group_type(&mut self, group_type: i32)` | Sets the first half of the event-scene object the light is placed relative to; see `attach_group_type()`. |
| `fn cLightSaveWork::attach_group_subtype(&self) -> i32` | The second half of the event-scene object the light is placed relative to; see `attach_group_type()`. |
| `fn cLightSaveWork::set_attach_group_subtype(&mut self, subtype: i32)` | Sets the second half of the event-scene object the light is placed relative to; see `attach_group_type()`. |
| `fn cLightSaveWork::attach_bone_id(&self) -> i32` | The bone of the attached object the light's position is relative to; -1 uses the object's own transform, and a bone the model lacks leaves the position as stored. |
| `fn cLightSaveWork::set_attach_bone_id(&mut self, bone_id: i32)` | Sets the bone the light's position is relative to; see `attach_bone_id()`. |

### `light_xml.rs`

A look as the text of a `.gad.xml`, read and written.

Source: [light_xml.rs](../../../../nams/nierbindings/src/gameext/light_manager/light_xml.rs) (re-exported from `nierbindings::gameext::light_manager`)

| Item | What it does |
| --- | --- |
| `enum LightXmlError` |  |
| `fn cLightApplyScale::from_xml_node(node: &BxmNode) -> Self` | The six scales from the node's `m_scale` prop; a value that does not parse becomes 1, a missing one stays uninitialised. |
| `fn cLightApplyScale::write_xml(&self, writer: &mut XmlWriter, name: &str) -> Result<(), LightXmlError>` | Writes the six scales as a `prop` named `name` holding an `m_scale` prop of six values. |
| `fn cLightSaveWork::from_xml_node(node: &BxmNode) -> Self` | A stored light from the `prop` children of a `.gad.xml` light node, by field name; the attach fields and every field without a prop stay uninitialised, and a scalar that does not parse becomes 0. |
| `fn cLightSaveWork::write_xml(&self, writer: &mut XmlWriter) -> Result<(), LightXmlError>` | Writes the stored light as a `<value>` of `prop` elements in the `.gad.xml` shape; the attach fields are not written. |
| `fn cLightDataMinimum::from_xml(xml: &str) -> Result<Self, LightXmlError>` | Light data from the text of a `.gad.xml`, failing only when the XML itself does not parse; see `from_xml_node()`. |
| `fn cLightDataMinimum::from_xml_node(node: &BxmNode) -> Self` | Light data from the `prop` children of a `.gad.xml` light node, by field name; the room id, the filter number, the sky light and every field without a prop stay uninitialised, and a scalar that does not parse becomes 0. |
| `fn cLightDataMinimum::to_xml(&self) -> Result<String, LightXmlError>` | The light data as a tab-indented `.gad.xml` `<light>` document; the room id and filter number are not written, and the sky light is written but not read back by `from_xml_node()`. |
| `fn RoomLightWork::from_xml_node(node: &BxmNode) -> Self` | A slot from the `prop` children of a `.gad.xml` light node, by field name; every field without a prop stays uninitialised, and a scalar that does not parse becomes 0. |
| `fn RoomLightWork::write_xml(&self, writer: &mut XmlWriter) -> Result<(), LightXmlError>` | Writes the slot as a `<value>` of `prop` elements in the `.gad.xml` shape; the view-space position, random id, countdown and standing with the bounced-light system are not written. |

### `room_light_work.rs`

One slot of the light manager's table: a light as it is lit this frame.

Source: [room_light_work.rs](../../../../nams/nierbindings/src/gameext/light_manager/room_light_work.rs) (re-exported from `nierbindings::gameext::light_manager`)

| Item | What it does |
| --- | --- |
| `fn LightPosition::new(x: f32, y: f32, z: f32, layer_id: i32) -> Self` | A position with `layer_id` stored as an integer in the fourth word, not as float bits. |
| `fn LightPosition::to_vec4(&self) -> cVec4` | x, y, z as they are and the fourth word converted from an integer to a float in w. |
| `fn LightPosition::from_vec4(v: &cVec4) -> Self` | x, y, z as they are and w truncated to an integer for the fourth word. |
| `fn LightColor::new(r: f32, g: f32, b: f32, intensity: f32) -> Self` | A colour record; a look stores rgb and intensity apart, a slot holds rgb already multiplied by the intensity and 1 in the fourth lane. |
| `fn LightColor::to_vec4(&self) -> cVec4` | r, g, b and the fourth lane as x, y, z, w. |
| `fn LightColor::from_vec4(v: &cVec4) -> Self` | x, y, z, w as r, g, b and the fourth lane. |
| `fn VleColorRate::new(r: f32, g: f32, b: f32, rate: f32) -> Self` | A light-shaft colour record: rgb and the strength `rate`; see `RoomLightWork::vle_color_rate()`. |
| `fn VleColorRate::to_vec4(&self) -> cVec4` | r, g, b and the strength as x, y, z, w. |
| `fn VleColorRate::from_vec4(v: &cVec4) -> Self` | x, y, z, w as r, g, b and the strength. |
| `fn LightDistance::new(inner_radius: f32, outer_radius: f32, range: f32, falloff: f32) -> Self` | A distance record; see `RoomLightWork::inner_radius()` and `RoomLightWork::range()` for what the values do. |
| `fn LightDistance::to_vec4(&self) -> cVec4` | The four values as x = inner radius, y = outer radius, z = range, w = falloff. |
| `fn LightDistance::from_vec4(v: &cVec4) -> Self` | x, y, z, w as inner radius, outer radius, range and falloff. |
| `fn LightDirection::new(horizontal: f32, vertical: f32, roll: f32) -> Self` | The three direction values; a stored light and a slot keep different values in them, see their angle getters. |
| `fn LightDirection::to_array(&self) -> [f32; 3]` | The three direction values as [horizontal, vertical, roll]. |
| `fn LightDirection::from_array(arr: [f32; 3]) -> Self` | The record from [horizontal, vertical, roll]. |
| `fn LightGuid::to_u128(&self) -> u128` | The id as one number, the fourth word highest and the first lowest. |
| `fn LightGuid::is_valid(&self) -> bool` | True unless all four words are 0; the light manager gives every slot without an id a random one when it starts. |
| `fn LightGuid::gad_file_index(&self) -> u32` | Not a room id: the first word of the slot's random id. |
| `fn LightGuid::filter_no(&self) -> u32` | Not a filter number: the second word of the slot's random id. |
| `fn LightGuid::light_index(&self) -> u32` | Not a light index: the third word of the slot's random id. |
| `fn LightGuid::to_geo_guid(&self) -> Geo_GeoGuid` | The Enlighten key form: `lo = dword0:dword1`, `hi = dword2:dword3` (high word first), the same packing `GuidWords::to_guid` uses. |
| `fn RoomLightWork::new() -> Self` | A slot record with only its apply-scale vtable set; every other field is left uninitialised. |
| `fn RoomLightWork::guid(&self) -> &LightGuid` | The slot's random id, under which the bounced-light (Enlighten) system knows the light; created for every slot without one when the light manager starts. |
| `fn RoomLightWork::light_index(&self) -> u8` | In this frame's lit-light list, the light's position in that list; not kept in the slot table. |
| `fn RoomLightWork::position_raw(&self) -> &LightPosition` | The position record; see `position()`. |
| `fn RoomLightWork::position_raw_mut(&mut self) -> &mut LightPosition` | The position record for editing; see `position()`. |
| `fn RoomLightWork::position(&self) -> cVec4` | xyz is the light's world position in meters; w is the fourth word converted from an integer, so the 1.0 a blank slot keeps there reads as 1065353216. |
| `fn RoomLightWork::set_position(&mut self, pos: cVec4)` | Moves the light to `pos.xyz` in world meters; `pos.w` is truncated to an integer for the fourth word. |
| `fn RoomLightWork::transformed_position(&self) -> cVec4` | In this frame's lit-light list, the light's position in camera view space; the slot table copy is not kept up to date. |
| `fn RoomLightWork::set_transformed_position(&mut self, pos: cVec4)` | Overwrites the view-space position; a slot's value is replaced by the light manager's own when the slot is copied into the lit-light list. |
| `fn RoomLightWork::layer_id(&self) -> i32` |  |
| `fn RoomLightWork::set_layer_id(&mut self, layer_id: i32)` |  |
| `fn RoomLightWork::color_raw(&self) -> &LightColor` | The colour record; see `color()`. |
| `fn RoomLightWork::color_raw_mut(&mut self) -> &mut LightColor` | The colour record for editing; see `color()`. |
| `fn RoomLightWork::color(&self) -> cVec4` | The colour the light is lit with: rgb, for lights from a look already multiplied by the look's intensity, and w, which is 1 for them and scales the pulse. |
| `fn RoomLightWork::set_color(&mut self, color: cVec4)` | Sets the colour the light is lit with; rgb is used as given, not multiplied by w. |
| `fn RoomLightWork::vle_color_rate_raw(&self) -> &VleColorRate` | The light-shaft colour record; see `vle_color_rate()`. |
| `fn RoomLightWork::vle_color_rate_raw_mut(&mut self) -> &mut VleColorRate` | The light-shaft colour record for editing; see `vle_color_rate()`. |
| `fn RoomLightWork::vle_color_rate(&self) -> cVec4` | The colour (rgb) and strength (w) of the light's volumetric shaft: the shaft colour is the light's colour scaled by rgb × w × 0.001, and only the spot lights picked as shadow casters have a shaft. |
| `fn RoomLightWork::set_vle_color_rate(&mut self, rate: cVec4)` | Sets the light-shaft colour and strength; see `vle_color_rate()`. |
| `fn RoomLightWork::distance_raw(&self) -> &LightDistance` | The distance record; see `distance()`. |
| `fn RoomLightWork::distance_raw_mut(&mut self) -> &mut LightDistance` | The distance record for editing; see `distance()`. |
| `fn RoomLightWork::distance(&self) -> cVec4` | The four distance values as x = `inner_radius()`, y = `outer_radius()`, z = `range()`, w = `falloff()`. |
| `fn RoomLightWork::set_distance(&mut self, distance: cVec4)` | Sets the four distance values from x = inner radius, y = outer radius, z = range, w = falloff. |
| `fn RoomLightWork::inner_radius(&self) -> f32` | For a point light the radius in meters it reaches, the sphere it is culled with; for a spot light the cone angle, where 1.0 is 45 degrees. |
| `fn RoomLightWork::set_inner_radius(&mut self, radius: f32)` | Sets the point light's reach or the spot light's cone angle; see `inner_radius()`. |
| `fn RoomLightWork::outer_radius(&self) -> f32` |  |
| `fn RoomLightWork::set_outer_radius(&mut self, radius: f32)` |  |
| `fn RoomLightWork::range(&self) -> f32` | For a spot light the length of its cone in meters; spot-light shadows use it as their far distance. |
| `fn RoomLightWork::set_range(&mut self, range: f32)` | Sets the spot light's cone length in meters; see `range()`. |
| `fn RoomLightWork::falloff(&self) -> f32` |  |
| `fn RoomLightWork::set_falloff(&mut self, falloff: f32)` |  |
| `fn RoomLightWork::dir_angles_raw(&self) -> &LightDirection` | The three values `horizontal_angle()`, `vertical_angle()` and `roll_angle()` as a record. |
| `fn RoomLightWork::dir_angles_raw_mut(&mut self) -> &mut LightDirection` | The three direction values as a record, for editing; see `dir_angles()`. |
| `fn RoomLightWork::dir_angles(&self) -> [f32; 3]` | The three values `horizontal_angle()`, `vertical_angle()` and `roll_angle()`, in that order. |
| `fn RoomLightWork::set_dir_angles(&mut self, angles: [f32; 3])` | Sets the three values in the order of `dir_angles()`. |
| `fn RoomLightWork::vle_distance(&self) -> f32` | How far the light's volumetric shaft reaches, in meters; only the spot lights picked as shadow casters have a shaft. |
| `fn RoomLightWork::set_vle_distance(&mut self, distance: f32)` | Sets how far the light's volumetric shaft reaches, in meters; see `vle_distance()`. |
| `fn RoomLightWork::horizontal_angle(&self) -> f32` | The spot light's tilt away from straight down in degrees, or the x of its direction vector when `flags()` has 4 set. |
| `fn RoomLightWork::set_horizontal_angle(&mut self, angle: f32)` | Sets the spot light's tilt away from straight down in degrees; see `horizontal_angle()`. |
| `fn RoomLightWork::vertical_angle(&self) -> f32` | The spot light's heading around the vertical axis in degrees, or the y of its direction vector when `flags()` has 4 set. |
| `fn RoomLightWork::set_vertical_angle(&mut self, angle: f32)` | Sets the spot light's heading around the vertical axis in degrees; see `vertical_angle()`. |
| `fn RoomLightWork::roll_angle(&self) -> f32` | Not a roll: the z of the spot light's direction vector, read when `flags()` has 4 set. |
| `fn RoomLightWork::set_roll_angle(&mut self, roll: f32)` | Sets the z of the spot light's direction vector, read when `flags()` has 4 set. |
| `fn RoomLightWork::effective_distance(&self) -> f32` | The camera distance in meters beyond which the light goes unlit, fading out over the last fifth; below 1 it is never culled by distance. |
| `fn RoomLightWork::set_effective_distance(&mut self, dist: f32)` | Sets the camera distance at which the light goes unlit; see `effective_distance()`. |
| `fn RoomLightWork::group(&self) -> u8` | A number sent to the GPU with the light while event mode is on, 0 being sent otherwise; lights from a look take it from the stored light's `group()`. |
| `fn RoomLightWork::set_group(&mut self, group: u8)` | Sets the number described at `group()`. |
| `fn RoomLightWork::apply_flag(&self) -> u8` |  |
| `fn RoomLightWork::set_apply_flag(&mut self, apply_flag: u8)` |  |
| `fn RoomLightWork::light_type(&self) -> u8` | The light's shape: 0 point light, 1 spot light; other values are lit as neither. |
| `fn RoomLightWork::set_light_type(&mut self, light_type: u8)` | Sets the light's shape: 0 point light, 1 spot light. |
| `fn RoomLightWork::light_option_flag(&self) -> i32` | The light's option bits: 8 marks a spot light as a shadow-caster candidate and 16 keeps the light out of the point and spot light lists sent to the GPU. |
| `fn RoomLightWork::set_light_option_flag(&mut self, flag: i32)` | Overwrites the option bits described at `light_option_flag()`. |
| `fn RoomLightWork::anim_cycle(&self) -> f32` | The light's pulse: it brightens over this many frames at normal speed, dims over as many, then rests twice as long; 0 or less, or an `anim_range()` of 0, turns the pulse off. |
| `fn RoomLightWork::set_anim_cycle(&mut self, cycle: f32)` | Sets the pulse length described at `anim_cycle()`. |
| `fn RoomLightWork::anim_range(&self) -> f32` | How much the pulse brightens the light at its peak, as a share of its colour (1.0 doubles it); 0 turns the pulse off. |
| `fn RoomLightWork::set_anim_range(&mut self, range: f32)` | Sets the pulse strength described at `anim_range()`. |
| `fn RoomLightWork::gad_file_index(&self) -> u32` | The id of the room the light's look comes from; with `filter_no()` it decides whether the light belongs to the look in force. |
| `fn RoomLightWork::filter_no(&self) -> u32` | The filter number of the look the light comes from; see `gad_file_index()`. |
| `fn RoomLightWork::flags(&self) -> u32` | Slot bits: 1 the slot is taken, 4 the direction is a vector and the slot is freed when the look changes, 32 the light belongs to a look other than the one in force and stays unlit. |
| `fn RoomLightWork::set_flags(&mut self, flags: u32)` | Overwrites the slot bits described at `flags()`; clearing 1 frees the slot. |
| `fn RoomLightWork::is_active(&self) -> bool` | True when the slot is taken and its light belongs to the look in force; such a light is lit when it passes the distance and view culling. |
| `fn RoomLightWork::priority(&self) -> f32` |  |
| `fn RoomLightWork::set_priority(&mut self, priority: f32)` |  |
| `fn RoomLightWork::apply_scale(&self) -> &cLightApplyScale` |  |
| `fn RoomLightWork::apply_scale_mut(&mut self) -> &mut cLightApplyScale` |  |
| `fn RoomLightWork::anim_accumulator(&self) -> f32` | The pulse's running position: every frame it moves by the scene's time scale between minus and plus the pulse length, and the light is brightened while it is above 0. |
| `fn RoomLightWork::anim_direction(&self) -> f32` | 1 while the pulse's running position rises, -1 while it falls. |
| `fn RoomLightWork::frames_remaining(&self) -> i32` | Countdown after which the slot frees itself: it drops by one at each bounced-light (Enlighten) update while the light is lit and frees the slot at 0; 0 or less never expires. |
| `fn RoomLightWork::state(&self) -> u8` | Where the light stands with the bounced-light (Enlighten) system: 0 not in it, 1 waiting to be sent, 2 sent, 4 to be taken out. |
| `fn RoomLightWork::set_state(&mut self, state: u8)` | Sets the standing described at `state()`; 1 has the light sent to the bounced-light system again, 4 has it taken out. |
| `fn RoomLightWork::spot_aabb_min(&self) -> cVec3` | Minimum corner of the spotlight culling bounding box. |
| `fn RoomLightWork::spot_aabb_max(&self) -> cVec3` | Maximum corner of the spotlight culling bounding box. |

## `nierbindings::gameext::light_manager::dof`

Depth-of-field parameter views.

Source: [dof.rs](../../../../nams/nierbindings/src/gameext/light_manager/dof.rs)

| Item | What it does |
| --- | --- |
| `struct DofSnapshot` | Owned copy of depth-of-field stage parameters. |
| `struct DofRef` | Read view of depth-of-field state. |
| `fn DofRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows depth-of-field state for reading on the scene thread. |
| `fn DofRef::of_frame(_frame: &'t Frame<'_>) -> Self` | Borrows depth-of-field state for reading after update and draw finish. |
| `fn DofRef::has_active_entry(self) -> bool` | Whether a room or cutscene depth-of-field entry is currently active. |
| `fn DofRef::current(self) -> DofSnapshot` | Owned snapshot of all three stages of the active depth-of-field record. |
| `fn DofRef::front_near_z(self) -> f32` | Primary foreground near focus distance in world units. |
| `fn DofRef::front_far_z(self) -> f32` | Primary foreground far focus distance in world units. |
| `fn DofRef::back_near_z(self) -> f32` | Primary background near focus distance in world units. |
| `fn DofRef::back_far_z(self) -> f32` | Primary background far focus distance in world units. |
| `fn DofRef::bokeh_strength(self) -> f32` | Primary bokeh blur strength. |
| `fn DofRef::alpha_strength(self) -> f32` | Primary depth-of-field alpha blend strength. |
| `struct DofMut` | Write view of depth-of-field parameters uploaded on the next frame tick. |
| `fn DofMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows depth-of-field parameters for changes on the scene thread. |
| `fn DofMut::as_ref(&self) -> DofRef<'_>` | A read view that cannot outlive this write view. |
| `fn DofMut::set_front_range(&mut self, near_z: f32, far_z: f32)` | Sets the primary foreground near and far focus distances. |
| `fn DofMut::set_back_range(&mut self, near_z: f32, far_z: f32)` | Sets the primary background near and far focus distances. |
| `fn DofMut::set_bokeh_strength(&mut self, strength: f32)` | Sets the primary bokeh blur strength, clamped at zero. |
| `fn DofMut::set_alpha_strength(&mut self, strength: f32)` | Sets the primary depth-of-field alpha strength, clamped at zero. |
| `fn DofMut::apply(&mut self, snapshot: DofSnapshot)` | Writes all stage parameters from `snapshot` into the active depth-of-field record. |

## `nierbindings::gameext::light_manager::runtime_lights`

A light of NAMS's own in the light manager.

Source: [runtime_lights.rs](../../../../nams/nierbindings/src/gameext/light_manager/runtime_lights.rs)

| Item | What it does |
| --- | --- |
| `fn RoomLightWork::init(&mut self)` | Resets this light slot to a cleared default state while retaining its room id. |
| `fn reset_light_slot(slot: usize)` | Blanks slot `slot` to a black point light with every slot bit cleared, so the light manager counts it as free; its room id is kept, a light already sent to the bounced-light system is not taken out of it, and 1024 or more does nothing. |
| `fn init_light_slot(slot: usize, is_spotlight: bool)` | Takes slot `slot` for a black light of the look in force with a countdown of about 2.1 billion updates, a spot light when `is_spotlight` and a point light otherwise; it overwrites a taken slot too, and 1024 or more does nothing. |
| `fn is_slot_free(slot: usize) -> bool` | True when slot `slot` is not lit for the look in force and carries room id 0, so a released slot from another room counts as taken; false for 1024 or more. |
| `fn set_light_position(slot: usize, x: f32, y: f32, z: f32)` | Moves the light in slot `slot` to world position x, y, z in meters; 1024 or more does nothing. |
| `fn set_light_color(slot: usize, r: f32, g: f32, b: f32, intensity: f32)` | Colours the light in slot `slot` with r, g, b multiplied by `intensity` and 1 in the fourth lane, the way lights from a look are kept; 1024 or more does nothing. |
| `fn set_light_distance(slot: usize, inner: f32, outer: f32, range: f32, falloff: f32)` | Sets the four distance values of slot `slot` (see `RoomLightWork::inner_radius()` and `RoomLightWork::range()`) and also writes `range` into the direction-vector z; 1024 or more does nothing. |
| `fn set_light_direction(slot: usize, horizontal: f32, vertical: f32)` | Aims the spot light in slot `slot`: `horizontal` is its tilt away from straight down and `vertical` its heading around the vertical axis, both in degrees; 1024 or more does nothing. |
| `fn set_light_vle_color_rate(slot: usize, r: f32, g: f32, b: f32, a: f32)` | Sets the colour (r, g, b) and strength (a) of the volumetric shaft of the light in slot `slot`; only the spot lights picked as shadow casters have a shaft, and 1024 or more does nothing. |
| `const TOTAL_LIGHT_SLOTS` |  |

## `nierbindings::gameext::light_manager::shadows`

Cascade shadow parameter views.

Source: [shadows.rs](../../../../nams/nierbindings/src/gameext/light_manager/shadows.rs)

| Item | What it does |
| --- | --- |
| `struct ShadowParamSnapshot` | Owned copy of one cascade shadow parameter set. |
| `struct ShadowsRef` | Read view of cascade shadow state safe to inspect while rendering runs. |
| `fn ShadowsRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows cascade shadow state for reading on the scene thread. |
| `fn ShadowsRef::of_frame(_frame: &'t Frame<'_>) -> Self` | Borrows cascade shadow state for reading after update and draw finish. |
| `fn ShadowsRef::is_enabled(self) -> bool` | Whether cascade shadows are currently enabled. |
| `fn ShadowsRef::current(self) -> ShadowParamSnapshot` | Snapshot of the active shadow parameters before per-frame cascade scaling. |
| `fn ShadowsRef::render_output(self) -> ShadowParamSnapshot` | Snapshot of the shadow parameters consumed by the renderer. |
| `fn ShadowsRef::near_clip(self) -> f32` | Near clip distance of the shadow projection. |
| `fn ShadowsRef::far_clip(self) -> f32` | Far clip distance of the shadow projection. |
| `fn ShadowsRef::origin(self) -> cVec3` | World origin of the shadow frustum. |
| `fn ShadowsRef::light_dir(self) -> cVec3` | World-space light direction vector used for shadow casting. |
| `fn ShadowsRef::blend_frames_remaining(self) -> i32` | Remaining frames in the active shadow parameter blend. |
| `fn ShadowsRef::volume_aabb(self) -> (cVec3, cVec3)` | World-space minimum and maximum corners of the shadow volume bounds. |
| `struct ShadowsMut` | Write view of cascade shadow parameters applied on the next frame tick. |
| `fn ShadowsMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows cascade shadow parameters for changes on the scene thread. |
| `fn ShadowsMut::as_ref(&self) -> ShadowsRef<'_>` | A read view that cannot outlive this write view. |
| `fn ShadowsMut::set_shadow_cam_offset(&mut self, offset: f32)` | Sets the camera forward offset applied to the shadow frustum. |
| `fn ShadowsMut::set_split_points(&mut self, splits: [f32; 4])` | Sets the four cascade split depths in world units. |
| `fn ShadowsMut::set_margin_offsets(&mut self, margins: [f32; 4])` | Sets the four cascade margin offsets. |
| `fn ShadowsMut::set_blur_strengths(&mut self, strengths: [f32; 4])` | Sets the four cascade blur strengths. |
| `fn ShadowsMut::set_nki_shadow_base(&mut self, base: f32)` | Sets the base shadow attenuation value. |
| `fn ShadowsMut::stop_blend(&mut self)` | Clears the remaining shadow parameter blend countdown so current parameters hold. |

## `nierbindings::gameext::light_manager::view`

Token-scoped read view of the light manager.

Source: [view.rs](../../../../nams/nierbindings/src/gameext/light_manager/view.rs)

| Item | What it does |
| --- | --- |
| `struct LightManagerRef` | Read view of the light manager, valid while the token is borrowed. |
| `fn LightManagerRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the light manager for reading on the scene thread. |
| `fn LightManagerRef::of_frame(_frame: &'t Frame<'_>) -> Self` | Borrows the light manager for reading after update and draw finish. |
| `fn LightManagerRef::current_light_data(self) -> &'t cLightDataMinimum` | Current blended lighting profile used to shade the frame. |
| `fn LightManagerRef::active_light_count(self) -> usize` | Number of culled active lights populated for the current frame. |
| `fn LightManagerRef::active_lights(self) -> &'t [RoomLightWork]` | Active culled lights populated for the current frame. |
| `fn LightManagerRef::active_light(self, index: usize) -> Option<&'t RoomLightWork>` | Active light entry `index`, or `None` when outside the active count. |
| `fn LightManagerRef::light_slot(self, index: usize) -> Option<&'t RoomLightWork>` | Room light table slot `index` (0..1024), or `None` when out of range. |
| `fn LightManagerRef::directional_light_dir(self, index: usize) -> Option<cVec3>` | World-space direction vector of directional light `index` (0..8), or `None` when out of range. |
| `fn LightManagerRef::directional_light_color(self, index: usize) -> Option<cVec4>` | RGBA color of directional light `index` (0..8), or `None` when out of range. |
| `fn LightManagerRef::is_blending(self) -> bool` | Whether a lighting profile transition blend is currently running. |
| `fn LightManagerRef::blend_frames_remaining(self) -> f32` | Remaining frames in the active lighting transition blend. |
| `fn LightManagerRef::blend_progress(self) -> f32` | Manual lighting blend progress value. |
| `fn LightManagerRef::uses_spotlight_shadows(self) -> bool` | Whether spotlight shadows are currently enabled. |
