# `nierbindings::gameext::enemy`

_Generated from the comments in the source._

## `nierbindings::gameext::enemy::em_base`

Enemies.

Source: [em_base.rs](../../../../nams/nierbindings/src/gameext/enemy/em_base.rs)

| Item | What it does |
| --- | --- |
| `fn RandomRange::rolled(max: f32, min: f32) -> Self` | A range from `min` to `max` whose `value` is already drawn, in hundredths from the C runtime `rand`. |
| `fn RandomRange::roll(&mut self, seed_offset: i32)` | Draws a new `value` between `min` and `max` in hundredths, from the C runtime `rand` plus `seed_offset`. |
| `fn EmBase::spawn_shooting_bullet(&mut self, dir: &mut cVec4, offset: &mut cVec4, speed_scale: f32, shooter: Option<&mut EmBase>, muzzle_parts_no: i32)` | Fires one shooting-section shot along `dir` from `offset`, both in the space of the muzzle: this enemy's transform, or bone `muzzle_parts_no` (-1: the transform) of `shooter`. |
| `fn EmBase::spawn_shooting_bullet_burst(&mut self, dir: &mut cVec4, offset: &mut cVec4, linked: bool, speed_scale: f32)` | Fires the 50-shot burst of the shooting sections along `dir` from `offset`; with `linked` the other 49 shots are registered on the first one. |
| `fn EmBase::deactivate(&mut self)` | Takes this enemy out of play through its class's `vDeactivate`. |
| `fn EmBase::set_level(&mut self, level: i32) -> bool` | Sets this enemy's level and recalculates its level-scaled stats. |
| `fn EmBase::reset_shooting_guns(&mut self)` | Empties the gun list of the shooting sections and, on an `em0030`, lists its gun parts that are set up as guns again. |
| `fn EmBase::apply_node_shooting_params_to_gun(&mut self, node: i32, gun: i32)` | Gives gun `gun` of the shooting sections the firing values that node `node` of the followed curve action sets for it. |
| `fn EmBase::update_shooting_guns(&mut self)` | Ticks the guns in the gun list of the shooting sections. |
| `fn EmBase::update_shooting_weave_and_fire(&mut self)` | Ticks the weave beside the path and the own gun of an enemy of the shooting sections. |
| `fn EmBase::update_shooting_laser_weave(&mut self)` | Ticks the weave beside the path of an enemy of the shooting sections that fires the laser. |
| `fn EmBase::update_shooting_laser(&mut self)` | Ticks the laser of an enemy of the shooting sections: its charge, beam and pause, with their sounds. |
| `fn EmBase::character_controller(&self) -> Option<&CharacterController>` | The input this enemy acts on while a player steers it: its own controller while it is a buddy or under 2B's control, else the controller of the player that caught it. `None` while no player steers it. |
| `fn EmBase::character_controller_mut(&mut self) -> Option<&mut CharacterController>` | Mutable `Self::character_controller`. |
| `fn EmBase::home_position(&self) -> cVec3` |  |
| `fn EmBase::set_home_position(&mut self, position: cVec3)` |  |
| `fn EmBase::territory_radius(&self) -> f32` |  |
| `fn EmBase::set_territory_radius(&mut self, radius: f32)` |  |
| `fn EmBase::keep_distance(&self) -> f32` |  |
| `fn EmBase::set_keep_distance(&mut self, distance: f32)` |  |
| `fn EmBase::approach_distance(&self) -> f32` |  |
| `fn EmBase::set_approach_distance(&mut self, distance: f32)` |  |
| `fn EmBase::target_distance(&self) -> f32` |  |
| `fn EmBase::has_target_in_sight(&self) -> bool` |  |
| `fn EmBase::is_hacked(&self) -> bool` |  |
| `fn EmBase::hate_target_handle(&self) -> EntityHandle` |  |
| `fn EmBase::calculate_damage(&mut self, base_damage: i32, level_difference: i32) -> i32` |  |
| `fn EmBase::is_player_origin_attack(&self, hit: &cDmgHitWk) -> bool` | Whether `hit` came from the player side: true for the hit's `attack_source_type` values the game lists as player attacks (0-7, 0x17-0x30 except 0x19, 0x33, 0x38-0x55, 0x57-0x5f, 0x62-0x6b), false for every other value. |
| `fn EmBase::get_level(&mut self) -> i32` | The enemy's level as stored on it; no enemy class overrides this read. |
| `fn EmBase::get_max_health(&mut self) -> i32` | The enemy's maximum health in hit points as stored on it; no enemy class overrides this read. |
| `fn EmBase::target_handle(&self) -> EntityHandle` |  |
| `fn EmBase::set_target(&mut self, mut target: EntityHandle)` |  |
| `fn EmBase::clear_hate_target(&mut self)` | Drops the enemy's hate target and rerolls the random value stored beside it, from the C runtime `rand`, not the main RNG. |
| `fn EmBase::lock_movement_for(&mut self, duration: f32)` | Stops the enemy's animations from moving it across the ground for `duration` seconds of its time, replacing a running lock; their vertical motion and turning still apply. |
| `fn EmBase::set_hacking_enabled(&mut self, enabled: bool)` |  |
| `fn EmBase::set_super_armor(&mut self, enabled: bool)` |  |
| `fn EmBase::set_hostile(&mut self, hostile: bool)` |  |
| `fn EmBase::wake(&mut self)` |  |
| `fn EmBase::hide_health_bar(&mut self)` | Hides the enemy's HP gauge at once and stops its update from requesting the gauge again. |
| `fn EmBase::on_accessory_hijacked(&mut self, player: &mut Entity)` |  |
| `fn EmBase::set_receives_hits(&mut self, enabled: bool)` | Lets the enemy's damage receivers take hits again, or makes the damage check skip all of them so no hit lands on the enemy. |
| `fn EmBase::control(&mut self)` |  |
| `fn EmBase::control_by_player(&mut self, player: Option<&'static mut Pl0000>)` |  |
| `fn EmBase::remote_control(&mut self, _scene: &mut Scene<'_>, player: &mut Pl0000, play_effect: bool, update_save: bool)` | Transfers control from `player` to this enemy, optionally playing the control effect and updating save data. |
| `fn EmBase::is_action_locked(&self) -> bool` | Whether this enemy's actions are currently locked. |
| `fn EmBase::destroy_child_entities(&mut self)` | Destroys child entities owned by this enemy. |
| `fn EmBase::goRomeoJuliet(&mut self)` |  |
| `fn EmBase::stopRomeoJuliet(&mut self)` |  |
| `fn EmBase::can_be_taunted(&mut self) -> bool` | Whether the enemy is currently in a state where it can be taunted (alive, not stunned, not in a taunt-immune state). |
| `fn EmBase::activate_taunt(&mut self, multiplier: f32)` | Triggers the taunt state on this enemy with the given multiplier (1.0 = base, higher = stronger taunt via TauntUp chip equivalents). |
| `fn EmBase::is_taunt_active(&self) -> bool` | True while the taunt timer still has meaningful headroom. Used to gate re-activation: a fresh call would reset timer/duration to 15.0 and re-emit particle + sound, so we only refresh near expiry. |
| `fn EmBase::on_hijacked(&mut self, player_handle: &mut EntityHandle, hack_type: i32)` | Marks this enemy as hijacked |
| `fn EmBase::kill_after_hack_over(&mut self)` | Schedules this enemy to die after the player releases hijack control. |
| `fn EmBase::squared_distance_to(&self, other: &cVec3) -> f32` | Squared world-space distance to another cVec3. |
| `fn EmBase::can_be_hacked(&mut self) -> bool` | Whether the enemy's class allows hacking it now: always true except for `Em1100` and `Em0030`, which decide from their own state. |
| `fn EmBase::has_hacking_charge_override(&mut self) -> bool` | True only for `Em1100`, false for every other enemy class. |
| `fn EmBase::hacking_charge(&mut self) -> f32` |  |
| `fn EmBase::viewer_view_distance(&mut self) -> f32` |  |
| `fn EmBase::setup_viewer_placement(&mut self)` |  |
| `fn EmBase::hacking_range_weight(&mut self) -> f32` | 30 for every enemy class but `Em1100`, which returns 99999 while one of its object values is 3 or 5. |
| `fn EmBase::hacking_flag_0x530(&mut self) -> i32` | 1 for every enemy class but `Em3000`, which returns 0 while one of its own values is 4. |
| `fn EmBase::vt_get_level(&mut self) -> i32` | The enemy's level through its class's level read, which for every enemy class returns the stored level. |
| `fn EmBase::vt_get_max_health(&mut self) -> i32` | The enemy's maximum health in hit points through its class's read, which for every enemy class returns the stored value. |
| `fn EmBase::on_hacking_success(&mut self, damage: i32)` |  |
| `fn EmBase::update_camera_alpha(&mut self)` |  |
| `fn EmBase::set_die_rtn(&mut self)` | Transitions this enemy into its death routine. |
| `fn EmBase::update_bounds(&mut self)` | Resets swept collision bounds on this enemy after a direct position change. |
| `fn EmBase::is_net_stunned(&self) -> bool` | Whether the pod's net effect is active on this enemy; it ends once 1 second of its time is left. |
| `fn EmBase::net_stun_remaining(&self) -> f32` | Time left on the net effect of this enemy, in seconds; 0 while none is running. |
| `fn EmBase::can_apply_net_stun(&mut self) -> bool` | Whether a net effect can be applied to this enemy now: false while the effect socket of its net effect is still active. |
| `fn EmBase::is_volt_shocked(&self) -> bool` | Whether the pod's volt effect is active on this enemy and has time left. |
| `fn EmBase::can_apply_volt_shock(&mut self) -> bool` | Whether a volt effect can be applied to this enemy now: false while the effect socket of its volt effect is still active. |
| `fn EmBase::volt_shock_remaining(&self) -> f32` | Time left on the volt effect of this enemy, in seconds; its damage ticks run while this is above 0. |
| `fn EmBase::volt_tick_damage(&self) -> i32` | Base damage of one damage tick of the volt effect, in damage points. |
| `fn EmBase::volt_damage_scale(&self) -> f32` | Damage multiplier of the volt effect; each tick applies a fifth of it as its damage scale. |
| `fn EmBase::end_volt_shock(&mut self)` | Ends the volt effect state and its visuals only: the timer and the damage ticks keep running until the timer is out. |
| `fn EmBase::is_flash_stunned(&self) -> bool` | Whether the pod's flash bomb effect is active on this enemy; it ends once 1 second of its time is left. |
| `fn EmBase::flash_stun_remaining(&self) -> f32` | Time left on the flash bomb effect of this enemy, in seconds; 0 while none is running. |
| `fn EmBase::can_apply_flash_stun(&mut self) -> bool` | Whether a flash bomb effect can be applied to this enemy now: false while the effect socket of its flash bomb effect is still active. |
| `fn EmBase::stun_gauge(&self) -> i32` | Stun gauge of this enemy in gauge points; hits drain it only while it can be stunned, its stun time is 0 and it is outside its stun state and `AnimationState::State_0x9c`, it regains 1 point every 10 frames after a 120-frame delay, and it refills to `Self::stun_gauge_max` when it empties and when the stun recovery ends. |
| `fn EmBase::set_stun_gauge(&mut self, points: i32)` | Sets the stun gauge of this enemy in gauge points, kept between 0 and `Self::stun_gauge_max`. |
| `fn EmBase::stun_gauge_max(&self) -> i32` | Full stun gauge of this enemy in gauge points, set from its level row; the gauge refills to it. |
| `fn EmBase::stun_gauge_regen_frames(&self) -> f32` | Frames until the stun gauge regains its next point: 120 after each hit that drains it, then 10 per point. |
| `fn EmBase::stun_frames_left(&self) -> f32` | Frames of stun time left on this enemy; while it is above 0 hits shorten it by damage / max health * 100 frames, `AnimationState::State_0x89` holds it at 10 frames, and some classes set it for their own stun states. |
| `fn EmBase::set_stun_frames_left(&mut self, frames: f32)` | Sets the frames of stun time left on this enemy, at least 0; it enters no stun state, see `Self::try_enter_stun`. |
| `fn EmBase::is_stunned(&self) -> bool` | Whether this enemy had stun time left and health above 0 at its last update; not refreshed in `AnimationState::State_0x89` or while its object flag bit 3 is set, and not proof that it is in its stun state. |
| `fn EmBase::can_be_stunned(&self) -> bool` | Whether this enemy can be stunned at all: false for a list of enemy types, while its object flag `Active` is set, and for a buddy or 2B-controlled enemy while one global flag is set. |
| `fn EmBase::try_enter_stun(&mut self) -> bool` | Puts this enemy into its stun state and returns true when it can be stunned and `Self::stun_frames_left` is already above 0; it sets no stun time. |
| `fn EmBase::apply_stun_effect(&mut self, seconds: f32)` | Stuns this enemy for `seconds` seconds, at least 0, with the Stun chip's visual and sound and doubled damage taken for that time; no effect unless it is alive and lock-on targetable, and its stun state is entered only when `Self::try_enter_stun` allows it. |
| `fn EmBase::stun_effect_remaining(&self) -> f32` | Seconds left of the Stun chip effect on this enemy; damage it takes is doubled while this is above 0. |
| `fn EmBase::apply_combust_effect(&mut self, seconds: f32)` | Sets this enemy on fire for `seconds` seconds, at least 0, with the Combust chip's visual and sound; no effect unless it is alive and lock-on targetable, and its fire area of radius 3 world units ignites other enemies after 1 second of exposure. |
| `fn EmBase::combust_remaining(&self) -> f32` | Seconds left of the burn on this enemy; it takes 1% of its max health, at least 1, every second while this is above 0. |
| `fn EmBase::combust_fire_exposure(&self) -> f32` | Seconds of fire exposure this enemy has gathered outside its own burn; above 1 it catches fire for 5 seconds, and it decays back to 0 outside fire. |
| `fn EmBase::hold_min_health(&mut self, min_health: i32, seconds: f32)` | Keeps the health of this enemy at or above `min_health` health points and above 0 for `seconds` seconds, at least 0, after which the floor is cleared; a floor at max health blocks all damage for that time. |
| `fn EmBase::is_grounded(&self) -> bool` | Whether this enemy is standing on the ground. |
| `fn EmBase::is_hovering(&self) -> bool` | Whether this enemy is in hovering flight mode. |
| `fn EmBase::is_in_water(&self) -> bool` | Whether this enemy is currently in water. |
| `fn EmBase::water_surface_pos(&self) -> cVec3` | World position of the detected water surface under this enemy. |
| `fn EmBase::muteki_timer(&self) -> f32` | Remaining invincibility timer in seconds. |
| `fn EmBase::set_muteki_timer(&mut self, seconds: f32)` | Sets the invincibility timer in seconds, clamped at zero. |
| `fn EmBase::super_armor_timer(&self) -> f32` | Remaining timed super-armor duration in seconds. |
| `fn EmBase::set_super_armor_timer(&mut self, seconds: f32)` | Sets the timed super-armor duration in seconds, clamped at zero. |
| `fn EmBase::has_super_armor(&self) -> bool` | Whether this enemy currently has super-armor active. |
| `fn EmBase::has_always_super_armor(&self) -> bool` | Whether permanent super-armor is enabled on this enemy. |
| `fn EmBase::has_damage_reduction_shield(&self) -> bool` | Whether this enemy carries an active damage-reduction shield. |
| `fn EmBase::is_intangible(&self) -> bool` | Whether this enemy is intangible to hits and collision. |
| `fn EmBase::set_intangible(&mut self, intangible: bool)` | Enables or disables intangibility on this enemy. |
| `fn EmBase::clamps_player_damage_to_one(&self) -> bool` | Whether player hits against this enemy are clamped to 1 damage. |
| `fn EmBase::set_clamp_player_damage_to_one(&mut self, clamp: bool)` | Enables or disables clamping player damage to 1 on this enemy. |
| `fn EmBase::suppresses_aggro_and_damage(&self) -> bool` | Whether aggro acquisition and incoming damage are suppressed. |
| `fn EmBase::set_suppress_aggro_and_damage(&mut self, suppress: bool)` | Enables or disables suppressing aggro and incoming damage. |
| `fn EmBase::is_damage_calc_disabled(&self) -> bool` | Whether normal damage calculation is disabled on this enemy. |
| `fn EmBase::set_damage_calc_disabled(&mut self, disabled: bool)` | Enables or disables normal damage calculation on this enemy. |
| `fn EmBase::is_hacking_enabled(&self) -> bool` | Whether hacking is enabled on this enemy. |
| `fn EmBase::aggro_state(&self) -> i32` | Current aggro awareness state identifier. |
| `fn EmBase::lost_target_timer(&self) -> f32` | Elapsed time in seconds since losing sight of the target. |
| `fn EmBase::attack_cooldown_timer(&self) -> f32` | Remaining primary attack cooldown timer in seconds. |
| `fn EmBase::secondary_attack_cooldown(&self) -> f32` | Remaining secondary attack cooldown timer in seconds. |
| `fn EmBase::attack_queue_rank(&self) -> i32` | Assigned rank in the group attack queue. |
| `fn EmBase::last_attacker_handle(&self) -> EntityHandle` | Handle of the last entity that struck this enemy. |
| `fn EmBase::hit_recoil_velocity(&self) -> cVec3` | Knockback recoil velocity applied from the last hit. |
| `fn EmBase::hitstop_frames(&self) -> i32` | Remaining hitstop freeze duration in frames. |
| `fn EmBase::target_distance_xz(&self) -> f32` | Horizontal XZ distance to the current target in world units. |
| `fn EmBase::target_height_diff(&self) -> f32` | Signed vertical height difference to the current target in world units. |
| `fn EmBase::yaw_to_target(&self) -> f32` | Signed yaw angle in radians from this enemy's facing toward its target. |
| `fn EmBase::damage_ext(&self) -> &ExDamage` | Embedded damage reception extension of this enemy. |
| `fn EmBase::damage_ext_mut(&mut self) -> &mut ExDamage` | Mutable embedded damage reception extension of this enemy. |
| `fn EmBase::reset_recovery_collision_positions(&mut self, pos: cVec3) -> bool` | Resets both embedded recovery collision volumes to `pos` and clears recovery offset state; false when `pos` is not finite. |
| `fn EmBase::start_slide(&mut self)` | Transitions this enemy into its active slide sub-state when currently in slide setup state. |
| `fn EmBase::end_cover_boar(&mut self)` | Releases any boar cover handle and clears the boar cover flag on this enemy. |
| `fn EmBase::clear_sand_appear_wait(&mut self)` | Clears the desert sand-appear wait flag and transitions this enemy into its emerge state. |
| `fn EmBase::is_2b_controlled(&self) -> bool` | Whether this enemy is currently under 2B/player direct control. |
| `fn EmBase::is_remote_hackable_hijack_target(&self) -> bool` | Whether this enemy is flagged as a remote-hackable hijack target. |
| `fn EmBase::remote_hacking_gauge(&self) -> f32` | Current remote hacking progress gauge value on this enemy. |
| `fn EmBase::remote_hacking_stage(&self) -> i32` | Current remote hacking buildup stage on this enemy. |
| `fn EmBase::guard_poise(&self) -> i32` | Current guard poise remaining before a guard break. |
| `fn EmBase::guard_poise_max(&self) -> i32` | Maximum guard poise capacity configured on this enemy. |
| `fn EmBase::is_group_leader(&self) -> bool` | Whether this enemy leads a coordinated enemy group formation. |
| `fn EmBase::group_leader_handle(&self) -> Option<EntityHandle>` | Handle of the leader of this enemy's group formation, or `None` when unset. |
| `fn EmBase::is_slope_slide_active(&self) -> bool` | Whether this enemy is currently sliding down a steep slope. |
| `fn EmBase::consecutive_damage_hit_count(&self) -> i32` | Number of consecutive damage hits received by this enemy. |
| `fn EmBase::knockdown_hit_count(&self) -> i32` | Number of knockdown-contributing hits accumulated on this enemy. |
| `fn EmBase::is_look_at_target_requested(&self) -> bool` | Whether a head look-at target was requested for this enemy this update. |
| `fn EmBase::allows_auto_fire_without_flag(&self) -> bool` | Whether automatic firing is permitted on this enemy without the standard firing flag. |
| `fn EmBase::search_nav(&self) -> &EnemySearchNav` | Embedded search-navigation waypoint state of this enemy. |
| `fn EmBase::talk_head_look_at(&self) -> &BoneLookAtController` | Embedded dialogue head look-at controller of this enemy. |
| `fn EmBase::combat_head_look_at(&self) -> &BoneLookAtController` | Embedded combat head look-at controller of this enemy. |
| `fn EmBase::shield_handle(&self) -> Option<EntityHandle>` | Handle of the shield entity held by this enemy, or `None` when unset. |
| `fn EmBase::emp_spine_handle(&self) -> Option<EntityHandle>` | Handle of the EMP spine attachment on this enemy, or `None` when unset. |
| `fn EmBase::em_parts_handle(&self) -> Option<EntityHandle>` | Handle of the secondary parts entity on this enemy, or `None` when unset. |
| `fn EmBase::attached_equipment(&self) -> Option<EntityHandle>` | Handle of equipment currently attached to this enemy, or `None` when unset. |
| `fn EmBase::has_shield_equipped(&self) -> bool` | Whether this enemy currently has a shield equipped. |
| `fn EmBase::is_unarmed(&self) -> bool` | Whether this enemy is currently unarmed. |
| `fn EmBase::suppresses_primary_weapon_display(&self) -> bool` | Whether primary weapon mesh display is suppressed on this enemy. |
| `fn EmBase::shield_hit_cooldown(&self) -> f32` | Remaining cooldown timer before another shield hit reaction triggers. |
| `fn EmBase::dodge_cooldown(&self) -> f32` | Remaining cooldown timer before this enemy may dodge again. |
| `fn EmBase::stun_reenter_cooldown(&self) -> f32` | Remaining cooldown timer before this enemy may re-enter a stun state. |
| `fn EmBase::gravity_suppression_timer(&self) -> f32` | Remaining timer during which gravity is suppressed on this enemy. |
| `fn EmBase::activate(&mut self)` | Activates this enemy and refreshes visibility on its model, weapons, and attached equipment. |
| `fn EmBase::apply_damage(&mut self, base_damage: i32, hit: Option<&mut cDmgHitWk>, damage_scale: f32) -> u32` | Applies scaled damage to this enemy through `vOnDamage` and returns the computed damage before intangibility clamping. |
| `fn EmBase::start_hit_stop(&mut self, frames: i32, scale: f32, delay: i32)` | Starts or schedules hitstop on this enemy for `frames` frames at time `scale` after `delay` frames. |
| `fn EmBase::try_attack(&mut self) -> bool` | Evaluates attack eligibility and starts an attack or controlled action when allowed. |
| `fn EmBase::emit_sound_at_pos(&mut self, name: &CStr, mut pos: cVec4, attached: Option<&mut BehaviorAppBase>, bone_id: Option<u32>, flags: SoundEventFlags) -> u32` | Emits sound event `name` at world position `pos` through `vEmitSoundAtPos`, returning the sound handle or 0. |
| `fn EmBase::fire_aimed_bullet_from_bone(&mut self, _scene: &mut Scene<'_>, bone_id: Option<u16>, mut local_offset: cVec4, speed_scale: f32, aim_at_target: bool, alt_weapon_type: bool, random_spread_rad: Option<f32>, out_muzzle_pos: Option<&mut cVec4>)` | Fires a bullet from `bone_id` (or the model transform when `None`), optionally aimed at the current target with random spread; advances the main RNG. |
| `fn EmBase::spawn_shockwave_ring(&mut self, _scene: &mut Scene<'_>, mut position: cVec4, speed: f32, lifetime_frames: f32, mut rotation: cVec4, radius: f32, alt_weapon_type: bool)` | Spawns an expanding shockwave ring bullet owned by this enemy at `position`. |
| `fn EmBase::fire_ring_spread_21_bullets(&mut self, _scene: &mut Scene<'_>, bone_id: Option<u16>, mut local_offset: cVec4, out_muzzle_pos: Option<&mut cVec4>)` | Fires a 21-bullet radial spread from `bone_id` (or the model transform when `None`), optionally writing the muzzle world position; advances the main RNG. |
| `fn EmBase::fire_hover_flight_bullet(&mut self, _scene: &mut Scene<'_>)` | Fires a hover-flight bullet from bone `0xf01` of this enemy's primary class weapon when it is an `Em0030`; advances the main RNG. |
| `fn EmBase::fire_controlled_weapon_shot(&mut self, _scene: &mut Scene<'_>)` | Fires a burst from this controlled enemy's primary class weapon, consuming ammo and emitting muzzle effects; advances the main RNG. |
| `fn EmBase::fire_controlled_head_bullet(&mut self, _scene: &mut Scene<'_>)` | Fires a head-mounted bullet from bone 1 of this controlled enemy; advances the main RNG. |
| `fn EmBase::fire_bone_130_bullet(&mut self, _scene: &mut Scene<'_>, mode: u32)` | Fires a bullet from bone `0x130` with weapon-type mode bit `mode & 1`; advances the main RNG. |
| `fn EmBase::update_attached_laser_beam(&mut self, _scene: &mut Scene<'_>)` | Updates the attached laser beam entity's transform and state on this enemy. |
| `fn EmBase::is_buddy_or_controlled_by_2b(&self) -> bool` | Whether this enemy is acting as a player buddy or is directly controlled by 2B. |
| `fn EmBase::exp_base_attack_for_level(&self) -> i32` | Base attack value computed from this enemy's level table row, object variant, and damage-reduction shield. |
| `fn EmBase::attack_damage_scale(&self) -> f32` | Outgoing attack damage multiplier from variant, corpse scale, buddy/control flags, and active taunt. |
| `fn EmBase::set_gravity_pull_effect(&mut self, center: cVec3) -> bool` | Starts the 2-second gravity pull effect toward `center`; returns `false` when `center` is not finite. |
| `fn EmBase::set_closest_avoid_entity(&mut self, _scene: &mut Scene<'_>, mut handle: EntityHandle)` | Updates the closest entity to avoid when `handle` is closer than the current one and resets the 0.2s avoid timer. |
| `fn EmBase::emit_viewer_particle(&mut self, _scene: &mut Scene<'_>, effect_id: i32, propagate_em0030_parts: bool)` | Emits viewer particle `effect_id` on this enemy's viewer socket, optionally propagating to active `Em0030Parts`. |
| `fn EmBase::spawn_footstep_particle(&mut self, footstep_type: i32, bone_id: Option<u16>, material_flags: u32)` | Spawns a footstep ground or water splash effect at `bone_id` (or model transform when `None`). |
| `fn EmBase::update_time_scale(&mut self)` | Recomputes this enemy's time scale from animation state, difficulty, slow-motion blend, and hitstop state. |
| `fn EmBase::update_controlled_ai_input(&mut self, _scene: &mut Scene<'_>)` | Refreshes the controlled player's `CharacterController` pointer and applies forced-move or talk-range stick input. |
| `fn EmBase::update_aggro_target(&mut self, _scene: &mut Scene<'_>)` | Updates aggro awareness state and acquires or clears the current target handle. |
| `fn EmBase::update_attack_hitboxes(&mut self, _scene: &mut Scene<'_>)` | Updates active melee/weapon attack hitboxes and attack alert flags for this enemy. |
| `fn EmBase::update_ground_and_wall_collision(&mut self, _scene: &mut Scene<'_>)` | Runs ground and wall collision ray/capsule sweeps and penetration resolution for this enemy. |
| `fn EmBase::update_gravity_and_trigger_push(&mut self, _scene: &mut Scene<'_>)` | Applies gravity acceleration and path-trigger push forces to this enemy. |
| `fn EmBase::update_gravity_zone_and_ground_collision(&mut self, _scene: &mut Scene<'_>)` | Updates gravity zone orientation, ground ray collision, slope slide, and bone attachment for this enemy. |
| `fn EmBase::update_slope_pitch_roll(&mut self, _scene: &mut Scene<'_>)` | Raycasts terrain under this enemy to align its slope pitch and roll angles. |
| `fn EmBase::update_target_look_at_angles(&mut self, _scene: &Scene<'_>)` | Computes yaw and pitch angles from this enemy toward its current target's lock-on point. |
| `fn EmBase::update_weapon_auto_fire(&mut self, _scene: &mut Scene<'_>)` | Ticks automatic weapon firing, ammo consumption, and bullet spawning for this enemy. |
| `fn EmBase::update_combust_effect(&mut self, _scene: &mut Scene<'_>)` | Ticks burn damage, fire spread exposure, and combust particle decay on this enemy. |
| `fn EmBase::update_group_formation_and_cooldowns(&mut self, _scene: &mut Scene<'_>)` | Updates coordinated enemy group membership, formation movement requests, and attack cooldowns. |
| `fn EmBase::update_hijack_boost_effect(&mut self, _scene: &mut Scene<'_>)` | Ticks the hijack-boost buff timer and draws aggro from nearby enemies. |
| `fn EmBase::update_hacked_and_subjugated_state(&mut self, _scene: &mut Scene<'_>)` | Updates remote-hacking progress, subjugated state transitions, and hijack interaction events. |
| `fn EmBase::update_hacking_propagation_beam(&mut self, _scene: &mut Scene<'_>)` | Updates the hacking propagation beam projectiles and hacking gauge HUD for this enemy. |
| `fn EmBase::update_player_controlled_enemy(&mut self, _scene: &mut Scene<'_>)` | Processes direct player control actions, self-destruct hold, and weapon firing on a controlled enemy. |
| `fn EmBase::update_ridden_input(&mut self, _scene: &mut Scene<'_>)` | Reads movement and jump inputs from a player riding this enemy and handles dismount triggers. |
| `fn EmBase::update_buddy_footprint_follow(&mut self, _scene: &mut Scene<'_>)` | Updates buddy path-following along the controlled player's recent footprint trail. |
| `fn EmBase::update_controlled_enemy_camera(&mut self, _scene: &mut Scene<'_>)` | Updates manual lock-on and auto-target camera tracking while this enemy is player-controlled. |
| `fn EmBase::update_electric_shield_attack(&mut self, _scene: &mut Scene<'_>)` | Ticks this enemy's electric shield hitbox and emits shield damage hits into the world. |
| `fn EmBase::update_flashlight_taunt(&mut self, _scene: &mut Scene<'_>)` | Evaluates flashlight beam exposure from the player's pod to build and trigger flashlight taunt. |
| `fn EmBase::update_footstep_sounds(&mut self, _scene: &mut Scene<'_>)` | Emits footstep sounds and particles based on animation sequence events and ground contact. |
| `fn EmBase::is_player_buddy(&self) -> bool` | Whether this enemy is acting as a player-allied buddy. |
| `fn EmBase::is_remotely_controlled(&self) -> bool` | Whether this enemy is currently under remote hijack control. |
| `fn EmBase::hijacker_handle(&self) -> Option<EntityHandle>` | Handle of the entity currently hijacking this enemy, or `None` when unset. |
| `fn EmBase::buddy_owner_handle(&self) -> Option<EntityHandle>` | Handle of the player owning this enemy as a buddy, or `None` when unset. |
| `fn EmBase::mounted_rider_handle(&self) -> Option<EntityHandle>` | Handle of the rider mounted on this enemy, or `None` when unset. |
| `fn EmBase::mount_entity_handle(&self) -> Option<EntityHandle>` | Handle of the mount entity this enemy is riding, or `None` when unset. |
| `fn EmBase::taunt_timer(&self) -> f32` | Remaining taunt duration on this enemy in seconds. |
| `fn EmBase::taunt_multiplier(&self) -> f32` | Damage multiplier currently active from taunt on this enemy. |
| `fn EmBase::death_immunity_timer(&self) -> f32` | Remaining death-immunity floor timer on this enemy in seconds. |
| `fn EmBase::zero_gravity_timer(&self) -> f32` | Remaining zero-gravity status timer on this enemy in seconds. |
| `fn EmBase::is_hp_bar_hidden(&self) -> bool` | Whether the HP bar display is suppressed on this enemy. |
| `fn EmBase::set_hp_bar_hidden(&mut self, hidden: bool)` | Enables or disables suppressing the HP bar display on this enemy. |
| `fn EmBase::is_disappear_die(&self) -> bool` | Whether this enemy vanishes on death without playing a corpse death state. |
| `fn EmBase::set_disappear_die(&mut self, disappear: bool)` | Enables or disables vanishing immediately on death for this enemy. |
| `fn EmBase::suppresses_eye_fx(&self) -> bool` | Whether eye glow visual effects are suppressed on this enemy. |
| `fn EmBase::set_suppress_eye_fx(&mut self, suppress: bool)` | Enables or disables suppressing eye glow visual effects on this enemy. |
| `fn EnemySearchNav::owner_handle(&self) -> Option<EntityHandle>` | Owner entity handle tracked by this search navigation state, or `None` when unset. |
| `fn EnemySearchNav::is_active(&self) -> bool` | Whether waypoint search navigation is currently active. |
| `fn EnemySearchNav::has_direct_los(&self) -> bool` | Whether direct line-of-sight exists toward the search target. |
| `fn EnemySearchNav::target_pos(&self) -> cVec3` | Final world-space target position of this search navigation query. |
| `fn EnemySearchNav::next_waypoint_pos(&self) -> cVec3` | Next intermediate world-space waypoint position along the search path. |
| `fn EnemySearchNav::current_node_index(&self) -> u8` | Current navigation graph node index. |
| `fn EnemySearchNav::target_node_index(&self) -> u8` | Destination navigation graph node index. |
| `fn em_base_manager() -> Option<&'static mut EmBaseManagerImplement>` | Returns the global enemy manager, or None if not yet initialized. |
| `fn EmBaseManagerImplement::is_hijacked(&mut self, enemy: &mut EmBase) -> bool` | Whether `enemy` is registered in the manager's list of hijacked enemies. |
| `fn EmBaseManagerImplement::has_tracked_enemy(&mut self) -> bool` | Whether the controlled-enemy handle the manager keeps resolves to a live enemy. |
| `fn EmBaseManagerImplement::rebuild_target_lists(&mut self)` |  |
| `fn EmBaseManagerImplement::purge_and_tick_timers(&mut self)` |  |
| `fn EmBaseManagerImplement::any_hijacked_flagged(&mut self) -> bool` |  |
| `fn EmBaseManagerImplement::active_enemies_mut(&mut self) -> &mut StaticArray<EntityHandle, 256>` | The manager's list of enemy handles, up to 256, for changes; resolve each handle before use. |
| `fn EmBaseManagerImplement::active_enemies(&self) -> &StaticArray<EntityHandle, 256>` | The manager's list of enemy handles, up to 256; resolve each handle before use. |
| `fn EmBaseManagerImplement::hostile_enemies(&self) -> &StaticArray<EntityHandle, 256>` | Currently tracked hostile enemy handles, up to 256; resolve each handle before use. |
| `fn EmBaseManagerImplement::boosted_enemies(&self) -> &StaticArray<EntityHandle, 256>` | Currently tracked attack-boosted enemy handles, up to 256; resolve each handle before use. |
| `fn EmBaseManagerImplement::any_enemy_aggressive(&self) -> bool` | Whether any managed enemy is currently flagged as aggressive. |
| `fn EmBaseManagerImplement::any_enemy_in_battle(&self) -> bool` | Whether any managed enemy is currently flagged as in battle. |
| `fn EmBaseManagerImplement::tauntable_enemies(&mut self, player_pos: &cVec3, squared_radius: f32) -> Vec<&'static mut EmBase>` | The listed enemies that resolve, are not hijacked, lie closer than the square root of `squared_radius` to `player_pos`, can be taunted and have at most 0.5 left on their taunt timer; empty while the manager's controlled-enemy handle resolves. |

## `nierbindings::gameext::enemy::em_variants`

Safe accessors for specialized enemy and encounter actor subtypes.

Source: [em_variants.rs](../../../../nams/nierbindings/src/gameext/enemy/em_variants.rs)

| Item | What it does |
| --- | --- |
| `enum Em0030SubUnitFilter` | Filter mode for counting active sub-units attached to an `Em0030`. |
| `fn Em0030::part_handles(&self) -> impl Iterator<Item = EntityHandle> + '_` | Non-zero handles of attached sub-unit parts on this flyer. |
| `fn Em0030::active_sub_unit_count(&mut self, filter: Em0030SubUnitFilter) -> i32` | Number of alive sub-unit parts matching `filter`. |
| `fn Em0030::flight_mode(&self) -> i32` | Current flight behavior mode index. |
| `fn Em0030::is_attached_to_transport(&self) -> bool` | Whether this flyer is currently attached to a transport unit. |
| `fn Em0030Parts::is_alive(&self) -> bool` | Whether this sub-unit part is active and still has positive hit points. |
| `fn Em0030Parts::part_hp(&self) -> i32` | Remaining hit points of this sub-unit part. |
| `fn Em0030Parts::set_part_hp(&mut self, hp: i32)` | Sets the remaining hit points of this sub-unit part, clamped at zero. |
| `fn Em0030Parts::owner_handle(&self) -> Option<EntityHandle>` | Handle of the owning flyer entity, or `None` when unset. |
| `fn Em0030Parts::suicide_timer_remaining(&self) -> f32` | Remaining countdown before suicide detonation in seconds. |
| `fn Em0030Parts::trigger_suicide_explosion(&mut self, _scene: &mut Scene<'_>)` | Triggers this sub-unit part's suicide explosion, hiding its mesh and playing its blast effect and sound. |
| `fn Em0030Parts::fire_gun_bullet(&mut self, _scene: &mut Scene<'_>)` | Fires a gun bullet from this sub-unit part using its owner's weapon configuration. |
| `fn Em0040::shield_hp_max(&self) -> i32` | Maximum hit points configured for each destructible shield part. |
| `fn Em0040::shield_part_hp(&self) -> [i32; 3]` | Remaining hit points of the three destructible shield parts. |
| `fn Em0040::is_moving_upper_body(&self) -> bool` | Whether upper-body yaw tracking is currently moving. |
| `fn Em0040::upper_body_yaw_rad(&self) -> f32` | Current upper-body yaw offset in radians. |
| `fn Em0040::head_retract_state(&self) -> i32` | Current head retraction state index. |
| `fn Em0040::is_head_extend_requested(&self) -> bool` | Whether head extension has been requested. |
| `fn Em0040::sub_handles(&self) -> impl Iterator<Item = EntityHandle> + '_` | Non-zero entity handles of sub-entities tracked by this enemy. |
| `fn Em0040::set_shield_part_hp(&mut self, slot: usize, hp: i32) -> bool` | Sets remaining hit points for shield part `slot` (`0..3`), returning `false` when out of range. |
| `fn Em0040::request_head_extend(&mut self, requested: bool)` | Sets whether head extension is requested on this enemy. |
| `fn Em0040::paired_partner_handle(&self) -> Option<EntityHandle>` | Handle of the paired `Em0090` partner entity, or `None` when unset. |
| `fn Em0060::rider_handle(&self) -> Option<EntityHandle>` | Handle of the rider entity mounted on this quadruped, or `None` when unset. |
| `fn Em0061::mount_handle(&self) -> Option<EntityHandle>` | Handle of the quadruped mount entity ridden by this unit, or `None` when unset. |
| `fn Em0090::partner_handle(&self) -> Option<EntityHandle>` | Handle of the paired partner entity, or `None` when unset. |
| `fn Em0090::shield_part_hp(&self) -> [i32; 2]` | Remaining hit points of the two destructible shield parts. |
| `fn Em0090::set_shield_part_hp(&mut self, slot: usize, hp: i32) -> bool` | Sets remaining hit points for shield part `slot` (`0..2`), returning `false` when out of range. |
| `fn Em0090::try_partner_action(&mut self, _scene: &mut Scene<'_>) -> bool` | Attempts to start a paired partner action when a partner is linked and off cooldown; advances the main RNG. |
| `fn Em0090::apply_shield_damage(&mut self, hit: &mut cDmgHitWk, damage: i32, slot: usize) -> bool` | Applies `damage` from `hit` to shield part `slot` (`0` or `1`), returning `false` when `slot` is out of range. |
| `fn Em1080::release_corpse_body(&mut self, _scene: &mut Scene<'_>)` | Dismisses this registered corpse body, clearing active body registration and transitioning to its release state. |
| `fn Em1080::set_corpse_visual_mode(&mut self, prev_mode: i32, mode: i32)` | Switches the corpse visual decay presentation from `prev_mode` to `mode`. |
| `fn Em0120::part_hp(&self) -> &[i32; 30]` | Remaining hit points of the thirty destructible armor and weapon parts. |
| `fn Em0120::is_part_broken(&self, index: usize) -> Option<bool>` | Whether destructible part `index` (`0..30`) is broken, or `None` when out of range. |
| `fn Em0120::broken_part_count(&self) -> usize` | Number of destructible parts currently broken. |
| `fn Em0120::spawn_hatch_state(&self) -> i32` | Current spawn hatch state index. |
| `fn Em0120::is_turret_hatch_opened(&self) -> bool` | Whether the turret hatch is open. |
| `fn Em0120::is_part_damage_alert_active(&self) -> bool` | Whether the part damage alert state is active. |
| `fn Em0120::is_gun_attack_aim_active(&self) -> bool` | Whether gun attack aiming is active. |
| `fn Em0120::is_laser_outer_aim_active(&self) -> bool` | Whether outer laser aiming is active. |
| `fn Em0120::is_laser_inner_aim_active(&self) -> bool` | Whether inner laser aiming is active. |
| `fn Em0120::turret_shot_cooldown(&self) -> f32` | Remaining cooldown timer before the next turret shot. |
| `fn Em0120::laser_attack_cooldown(&self) -> f32` | Remaining cooldown timer before the next laser attack. |
| `fn Em0120::turret_shot_counter(&self) -> i32` | Number of turret shots fired in the current cycle. |
| `fn Em1000::track_point_a(&self) -> cVec3` | First track endpoint world position. |
| `fn Em1000::track_point_b(&self) -> cVec3` | Second track endpoint world position. |
| `fn Em1000::track_side(&self) -> i32` | Active track side index. |
| `fn Em1000::coop_combat_state(&self) -> i32` | Active cooperative combat state index. |
| `fn Em1000::saw_spin_timer(&self) -> f32` | Elapsed saw spin attack timer. |
| `fn Em1000::saw_spin_duration(&self) -> f32` | Configured duration of the saw spin attack. |
| `fn Em1000::is_partner_phase_triggered(&self) -> bool` | Whether the partner encounter phase has been triggered. |
| `fn Em1000::is_self_destruct_triggered(&self) -> bool` | Whether the self-destruct sequence has been triggered. |
| `fn Em1000::self_destruct_timer(&self) -> f32` | Elapsed timer of the self-destruct sequence. |
| `fn Em1000::self_destruct_duration(&self) -> f32` | Configured duration of the self-destruct sequence. |
| `fn Em1010::sub_handle(&self) -> Option<EntityHandle>` | Linked sub-entity handle, or `None` when unset. |
| `fn Em1010::hit_stagger_accumulator(&self) -> i32` | Accumulated hit stagger counter. |
| `fn Em1010::finisher_attack_timer(&self) -> f32` | Remaining timer on the finisher attack phase. |
| `fn Em1010::is_aura_fx_active(&self) -> bool` | Whether the aura visual effect is currently active. |
| `fn Em1010::is_battle_bgm_started(&self) -> bool` | Whether battle music has started for this encounter. |
| `fn Em1010::is_battle_bgm_ended(&self) -> bool` | Whether battle music has ended for this encounter. |
| `fn EndRollEnemy::formation_target_pos(&self) -> cVec3` | Target formation world position tracked by this actor. |
| `fn EndRollEnemy::anchor_home_pos(&self) -> cVec3` | Home anchor world position of this actor. |
| `fn EndRollEnemy::difficulty_tier(&self) -> i32` | Difficulty tier index assigned to this actor. |
| `fn EndRollEnemy::is_battle_started(&self) -> bool` | Whether battle behavior has started on this actor. |
| `fn EndRollEnemy::state_timer(&self) -> f32` | Remaining timer in the current behavior state. |
| `fn EndRollEnemy::burst_shot_count(&self) -> i32` | Number of shots fired in the current burst. |
| `fn EndRollEnemy::fire_active_timer(&self) -> f32` | Remaining active firing timer. |
| `fn EndRollEnemy::fire_pause_timer(&self) -> f32` | Remaining pause timer between firing bursts. |
| `fn Em0010::companion_handle(&self) -> Option<EntityHandle>` | Linked companion entity handle, or `None` when unset. |
| `fn Em0010::weapon_handle(&self) -> Option<EntityHandle>` | Linked squad companion entity handle, or `None` when unset. |
| `fn Em0010::update_timer_duration(&self) -> f32` | Configured duration of the scripted update timer. |
| `fn Em0010::update_timer_remaining(&self) -> f32` | Remaining time on the scripted update timer. |
| `fn Em0010::restart_player_pos(&self) -> cVec3` | World position used when restarting the player for this encounter. |
| `fn Em0010::restart_player_angle_deg(&self) -> f32` | Player yaw angle in degrees used when restarting this encounter. |
| `fn Em0010::buddy_availability_flags(&self) -> u32` | Bitmask of buddy availability flags tracked by this encounter. |
| `fn Em1050::active_weapon_bitmask(&self) -> u32` | Bitmask of currently active weapon slots. |
| `fn Em1050::active_weapon_slot_index(&self) -> i32` | Active primary weapon slot index. |
| `fn Em1050::sub_weapon_slot_index(&self) -> i32` | Active secondary weapon slot index. |
| `fn Em1050::pod_handle(&self) -> Option<EntityHandle>` | Attached pod entity handle, or `None` when unset. |
| `fn Em1050::mount_target_handle(&self) -> Option<EntityHandle>` | Mount target entity handle, or `None` when unset. |
| `fn Em1050::head_hair_part_handle(&self) -> Option<EntityHandle>` | Attached head hair part entity handle, or `None` when unset. |
| `fn Em1050::weapon_handles(&self) -> impl Iterator<Item = EntityHandle> + '_` | Non-zero entity handles of the four equipped weapons. |
| `fn Em1050::pod_fire_state(&self) -> i32` | Current pod fire state index. |
| `fn Em1050::try_attack_timer(&self) -> f32` | Remaining timer before the next attack attempt. |
| `fn Em1050::is_keep_super_armor_active(&self) -> bool` | Whether continuous super-armor is active on this android enemy. |
| `fn Em1050::is_death_immune(&self) -> bool` | Whether lethal death immunity is active on this android enemy. |
| `fn Em1090::partner_handle(&self) -> Option<EntityHandle>` | Linked `Em1050` partner handle, or `None` when unset. |
| `fn Em1090::is_direct_attack_enabled(&self) -> bool` | Whether direct attack behavior is enabled. |
| `fn Em1090::is_event_suppressed(&self) -> bool` | Whether combat actions are suppressed by an active event. |
| `fn Em1090::wander_target_pos(&self) -> cVec3` | Target world position for wandering movement. |
| `fn Em1090::wander_retarget_timer(&self) -> f32` | Remaining timer before picking a new wander target. |
| `fn Em1090::bullet_handles(&self) -> impl Iterator<Item = EntityHandle> + '_` | Non-zero handles of active bullets tracked by this unit. |
| `fn Em7000::warp_cooldown_timer(&self) -> f32` | Remaining cooldown timer before another warp maneuver. |
| `fn Em7000::strafe_target_handle(&self) -> Option<EntityHandle>` | Strafe target entity handle, or `None` when unset. |
| `fn Em7000::is_warp_fx_active(&self) -> bool` | Whether warp visual effects are currently active. |
| `fn Em7000::is_warp_mode_b(&self) -> bool` | Whether secondary warp mode B is active. |

## `nierbindings::gameext::enemy::em4000`

Em4000 boss and core read/write views.

Source: [em4000.rs](../../../../nams/nierbindings/src/gameext/enemy/em4000.rs)

| Item | What it does |
| --- | --- |
| `struct Em4000Ref` | Read view of a live `Em4000` boss, valid while the `Scene` token is borrowed. |
| `fn Em4000Ref::from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self>` | Resolves `handle` to a read view when it points to a live `Em4000`. |
| `fn Em4000Ref::entity_handle(self) -> Option<EntityHandle>` | Live entity handle of this boss, if bound to an entity record. |
| `fn Em4000Ref::health(self) -> i32` | Current health of this boss. |
| `fn Em4000Ref::core_handles(self) -> impl Iterator<Item = EntityHandle> + 't` | Non-zero entity handles of attached cores. |
| `fn Em4000Ref::cores(self) -> impl Iterator<Item = Em4000CoreRef<'t>>` | Read views of live cores attached to this boss. |
| `fn Em4000Ref::is_artillery_aimed_at_mouth(self) -> bool` | Whether the intercept artillery is currently aligned with the mouth weak point. |
| `fn Em4000Ref::laser_handle(self) -> Option<EntityHandle>` | Entity handle of the active scripted shooting laser, if bound. |
| `struct Em4000Mut` | Write view of a live `Em4000` boss, valid while the `Scene` token is borrowed exclusively. |
| `fn Em4000Mut::from_handle(scene: &'t mut Scene<'_>, handle: EntityHandle) -> Option<Self>` | Resolves `handle` to a write view when it points to a live `Em4000`. |
| `fn Em4000Mut::as_ref(&self) -> Em4000Ref<'_>` | A read view that cannot outlive this write view. |
| `fn Em4000Mut::signal(&mut self, name: &str)` | Sends a named state signal to this boss behavior. |
| `struct Em4000SubcoreRef` | Read view of a single subcore entry on an `Em4000Core`, valid while the `Scene` token is borrowed. |
| `fn Em4000SubcoreRef::index(self) -> i32` | Subcore slot index. |
| `fn Em4000SubcoreRef::bone_no(self) -> i32` | Attachment bone number for this subcore. |
| `fn Em4000SubcoreRef::hp(self) -> i32` | Remaining hit points on this subcore. |
| `fn Em4000SubcoreRef::broken_state(self) -> i32` | Raw broken state counter on this subcore. |
| `fn Em4000SubcoreRef::is_broken(self) -> bool` | Whether this subcore has been broken. |
| `struct Em4000CoreRef` | Read view of a live `Em4000Core`, valid while the `Scene` token is borrowed. |
| `fn Em4000CoreRef::from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self>` | Resolves `handle` to a read view when it points to a live `Em4000Core`. |
| `fn Em4000CoreRef::entity_handle(self) -> Option<EntityHandle>` | Live entity handle of this core, if bound to an entity record. |
| `fn Em4000CoreRef::parent_handle(self) -> Option<EntityHandle>` | Entity handle of the owning `Em4000` boss, if bound. |
| `fn Em4000CoreRef::parent(self) -> Option<Em4000Ref<'t>>` | Read view of the owning `Em4000` boss, if live. |
| `fn Em4000CoreRef::attach_bone_no(self) -> i32` | Attachment bone number on the parent boss. |
| `fn Em4000CoreRef::main_core_hp(self) -> i32` | Remaining hit points on the central core. |
| `fn Em4000CoreRef::total_hp(self) -> i32` | Combined positive hit points of the main core and all subcores. |
| `fn Em4000CoreRef::subcores_broken(self) -> bool` | Whether all subcores protecting the central core have been broken. |
| `fn Em4000CoreRef::active_subcore_count(self) -> i32` | Number of active subcores currently guarding the central core. |
| `fn Em4000CoreRef::subcore(self, index: usize) -> Option<Em4000SubcoreRef<'t>>` | Read view of subcore `index` (`0..4`). |
| `fn Em4000CoreRef::subcores(self) -> impl Iterator<Item = Em4000SubcoreRef<'t>>` | Read views of all four subcore slots on this core. |
| `fn Em4000CoreRef::defender_handles(self) -> impl Iterator<Item = EntityHandle> + 't` | Non-zero entity handles of defender units spawned by this core. |
| `fn Em4000CoreRef::pattern_index(self) -> i32` | Current attack pattern index on this core. |
| `fn Em4000CoreRef::death_timer(self) -> f32` | Remaining teardown countdown frames after core destruction begins. |
| `fn Em4000CoreRef::is_battle_active(self) -> bool` | Whether battle mode is active on this core. |
| `fn Em4000CoreRef::is_destroyed(self) -> bool` | Whether destruction teardown has completed on this core. |
| `fn Em4000CoreRef::is_engaged_by_player(self) -> bool` | Whether the controlled player is actively engaged with this core. |
| `fn Em4000CoreRef::is_defeatable(self) -> bool` | Whether this core is active, undestroyed, and currently engaged by the controlled player. |
| `fn Em4000CoreRef::is_emp_barrier_active(self) -> bool` | Whether this core's EMP barrier is currently active. |
| `fn Em4000CoreRef::emp_barrier_fade_timer(self) -> f32` | Remaining fade timer on this core's EMP barrier. |
| `fn Em4000CoreRef::is_aim_tracking_active(self) -> bool` | Whether aim tracking toward the player is currently active on this core. |
| `fn Em4000CoreRef::is_hp_gauge_shown(self) -> bool` | Whether the boss health gauge is currently shown for this core. |
| `fn Em4000CoreRef::parent_level(self) -> i32` | Level copied from the owning `Em4000` boss. |
| `fn Em4000CoreRef::volley_shots_remaining(self) -> i32` | Remaining shots queued in the current volley on this core. |
| `fn Em4000CoreRef::active_subcore_quadrant(self) -> i32` | Active subcore quadrant index on this core. |
| `fn Em4000CoreRef::is_target_in_firing_cone(self) -> bool` | Whether the target is currently inside this core's weapon firing cone. |
| `fn Em4000CoreRef::firing_range_radius(self) -> f32` | Firing range radius configured on this core weapon. |
| `fn Em4000CoreRef::is_force_fire_active(self) -> bool` | Whether forced firing is active on this core weapon. |
| `fn Em4000CoreRef::attack_cooldown_timer(self) -> f32` | Remaining attack cooldown timer on this core weapon. |
| `struct Em4000GunRef` | Read view of a live `Em4000Gun`, valid while the `Scene` token is borrowed. |
| `fn Em4000GunRef::from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self>` | Resolves `handle` to a read view when it points to a live `Em4000Gun`. |
| `fn Em4000GunRef::entity_handle(self) -> Option<EntityHandle>` | Live entity handle of this gun, if bound to an entity record. |
| `fn Em4000GunRef::parent_handle(self) -> Option<EntityHandle>` | Entity handle of the owning `Em4000` boss, if bound. |
| `fn Em4000GunRef::parent(self) -> Option<Em4000Ref<'t>>` | Read view of the owning `Em4000` boss, if live. |
| `fn Em4000GunRef::attach_bone_no(self) -> i32` | Attachment bone number on the parent boss. |
| `fn Em4000GunRef::gun_variant(self) -> i32` | Turret variant identifier configured on this gun. |
| `fn Em4000GunRef::hp(self) -> i32` | Remaining hit points on this gun turret. |
| `fn Em4000GunRef::shots_fired_count(self) -> i32` | Number of shots fired in the current volley on this gun. |
| `fn Em4000GunRef::is_aim_tracking_active(self) -> bool` | Whether aim tracking toward the player is active on this gun. |
| `fn Em4000GunRef::is_target_in_firing_cone(self) -> bool` | Whether the target is currently inside this gun's firing cone. |
| `fn Em4000GunRef::firing_range_radius(self) -> f32` | Firing range radius configured on this gun. |
| `fn Em4000GunRef::is_force_fire_active(self) -> bool` | Whether forced firing is active on this gun. |
| `fn Em4000GunRef::attack_cooldown_timer(self) -> f32` | Remaining attack cooldown timer on this gun. |
| `fn Em4000GunRef::sub_handles(self) -> impl Iterator<Item = EntityHandle> + 't` | Non-zero entity handles of sub-entities bound to this gun. |
| `struct Em4000CoreMut` | Write view of a live `Em4000Core`, valid while the `Scene` token is borrowed exclusively. |
| `fn Em4000CoreMut::from_handle(scene: &'t mut Scene<'_>, handle: EntityHandle) -> Option<Self>` | Resolves `handle` to a write view when it points to a live `Em4000Core`. |
| `fn Em4000CoreMut::as_ref(&self) -> Em4000CoreRef<'_>` | A read view that cannot outlive this write view. |
| `fn Em4000CoreMut::defeat_if_engaged(&mut self) -> bool` | Breaks this core through its normal teardown path when engaged by the controlled player. |

## `nierbindings::gameext::enemy::enemy_ai`

Enemy awareness and hate.

Source: [enemy_ai.rs](../../../../nams/nierbindings/src/gameext/enemy/enemy_ai.rs)

| Item | What it does |
| --- | --- |
| `fn EmBase::search_on(&mut self) -> bool` | Targets the played character and makes this enemy aggressive at once; returns false and changes nothing for a hacked enemy, a player buddy or a controlled enemy. |
| `fn EmBase::try_notice(&mut self)` | Puts an idle enemy on alert towards its current target if that target is near its home; it picks no target. |
| `fn EmBase::set_hate_target(&mut self, source: &mut cObj)` | Makes `source` the hate target and rerolls the hate timer; ignored when `source` has no entity. |
| `fn EmBase::hate_duration(&self) -> (f32, f32)` | Range in seconds, as (min, max), that the hate timer is rolled from. |
| `fn EmBase::set_hate_duration(&mut self, min: f32, max: f32)` | Sets the range in seconds the hate timer is rolled from; both at least 0, max at least min. |
| `fn EmBase::hate_time_left(&self) -> f32` | Seconds until the hate target is dropped and the timer rolled again. |
| `fn EmBase::set_hate_time_left(&mut self, seconds: f32)` | Sets the seconds until the hate target is dropped, at least 0. |
| `fn EmBase::return_home_block_frames(&self) -> f32` | Frames at 60 fps during which the enemy does not turn back home; a hit on the way home sets 180. |
| `fn EmBase::set_return_home_block_frames(&mut self, frames: f32)` | Sets the frames at 60 fps during which the enemy does not turn back home, at least 0. |
| `fn EmBase::never_in_battle(&self) -> bool` | Whether this enemy never counts as in battle; decided once at spawn. |
| `fn EmBase::set_never_in_battle(&mut self, never: bool)` | Sets whether this enemy is left out of the in-battle state and the battle music check. |
| `fn EmBase::is_returning_home(&self) -> bool` | Whether the enemy is on its way back to its home position. |
| `fn EmBase::is_aggressive(&mut self) -> bool` | Whether the enemy is in its aggressive state and neither a buddy, player-controlled nor hacked. |
| `fn EmBase::is_in_battle(&mut self) -> bool` | Whether the enemy counts as in battle: aggressive and not marked as never in battle. |
| `fn notice_enemies_in_radius(_scene: &mut Scene<'_>, mut pos: cVec3, radius: f32)` | Makes every enemy within `radius` meters of `pos` try to notice its current target. |
| `fn StateMachineContextEnemy::anim_play_state(&self) -> i32` | Current AI animation playback state code. |
| `fn StateMachineContextEnemy::anim_step_index(&self) -> i32` | Current AI animation sequence step index. |
| `fn StateMachineContextEnemy::anim_type(&self) -> i32` | Active AI animation category type code. |
| `fn StateMachineContextEnemy::is_anim_playing(&self) -> bool` | Whether an AI state-machine animation is currently playing. |
| `fn StateMachineContextEnemy::is_anim_just_started(&self) -> bool` | Whether the current AI animation started on this update. |
| `fn StateMachineContextEnemy::hover_fuel_max(&self) -> f32` | Maximum hover fuel capacity for flying enemies. |
| `fn StateMachineContextEnemy::hover_fuel(&self) -> f32` | Remaining hover fuel for flying enemies. |
| `fn StateMachineContextEnemy::anim_elapsed_time(&self) -> f32` | Elapsed time of the current AI state-machine animation. |

## `nierbindings::gameext::enemy::enemy_riding`

Riding machines.

Source: [enemy_riding.rs](../../../../nams/nierbindings/src/gameext/enemy/enemy_riding.rs)

| Item | What it does |
| --- | --- |
| `fn EmBase::can_be_ridden(&self) -> bool` | Whether this enemy is a machine a player can ride: the `em0060` kind, which `um4020` also spawns. |
| `fn EmBase::is_ridden(&self) -> bool` | Whether a player rides this enemy. |
| `fn EmBase::rider(&self) -> Option<&Pl0000>` | The player riding this enemy; `None` when nobody rides it or the rider is gone. |
| `fn EmBase::ride_cooldown_left(&self) -> f32` | Seconds of game time left before this machine offers a ride again after its rider got off; 0 once over. |
| `fn Pl0000::ride_enemy(&mut self, enemy: EntityHandle) -> bool` | Puts this player on the enemy `enemy` names as landing on a machine that offers a ride does: an `em0060` hijacked by a player (alive, cooldown over, nothing linked to it, within 4.5 m of its target) or stunned (alive, within 4.5 m of this player); this player the controlled one, not riding, free to interact, within 2.5 m of the machine and 1 m of its root bone, act events running; an enemy linked to the machine is killed; false and nothing happens otherwise; can step the main RNG. |
