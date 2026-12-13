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
| `fn em_base_manager() -> Option<&'static mut EmBaseManagerImplement>` | Returns the global enemy manager, or None if not yet initialized. |
| `fn EmBaseManagerImplement::is_hijacked(&mut self, enemy: &mut EmBase) -> bool` | Whether `enemy` is registered in the manager's list of hijacked enemies. |
| `fn EmBaseManagerImplement::has_tracked_enemy(&mut self) -> bool` | Whether the controlled-enemy handle the manager keeps resolves to a live enemy. |
| `fn EmBaseManagerImplement::rebuild_target_lists(&mut self)` |  |
| `fn EmBaseManagerImplement::purge_and_tick_timers(&mut self)` |  |
| `fn EmBaseManagerImplement::any_hijacked_flagged(&mut self) -> bool` |  |
| `fn EmBaseManagerImplement::active_enemies_mut(&mut self) -> &mut StaticArray<EntityHandle, 256>` | The manager's list of enemy handles, up to 256, for changes; resolve each handle before use. |
| `fn EmBaseManagerImplement::active_enemies(&self) -> &StaticArray<EntityHandle, 256>` | The manager's list of enemy handles, up to 256; resolve each handle before use. |
| `fn EmBaseManagerImplement::tauntable_enemies(&mut self, player_pos: &cVec3, squared_radius: f32) -> Vec<&'static mut EmBase>` | The listed enemies that resolve, are not hijacked, lie closer than the square root of `squared_radius` to `player_pos`, can be taunted and have at most 0.5 left on their taunt timer; empty while the manager's controlled-enemy handle resolves. |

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
