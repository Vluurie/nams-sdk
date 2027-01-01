# `nierbindings::gameext::player`

_Generated from the comments in the source._

## `nierbindings::gameext::player::buddy`

The partner at the played character's side.

Source: [buddy.rs](../../../../nams/nierbindings/src/gameext/player/buddy.rs)

| Item | What it does |
| --- | --- |
| `enum PartnerRequest` | A partner the played character can ask for. |
| `fn request_partner(_scene: &mut Scene<'_>, partner: Option<PartnerRequest>) -> bool` | Asks for `partner` beside the played character, or for none: each scene update without a partner spawns the requested one at (1, 0, -1) m in the played character's frame, turned its way, a present partner of any character stays while a request stands, and with none the present one is dropped and marked for removal; false when the request's scene state is not defined. |
| `fn requested_partner(_scene: &Scene<'_>) -> Option<PartnerRequest>` | The partner request that stands now, 9S before 2B before A2 before `Auto` when several do, the order the spawn reads them in; `None` while none does. |
| `fn Pl0000::buddy(&self) -> Option<&Pl0000>` | The partner this character holds, `None` when it holds none, the partner is gone or the handle points back at this character. |
| `fn Pl0000::buddy_mut(&mut self) -> Option<&mut Pl0000>` | The partner this character holds, for changes; `None` in the same cases as `buddy`. |
| `fn Pl0000::buddy_handle(&self) -> EntityHandle` | Handle of the partner this character holds, empty when none; keep it across frames instead of a reference. |
| `fn Pl0000::buddy_ai_mode(&self) -> i32` | Active AI combat mode index when this character operates as a partner. |
| `fn Pl0000::buddy_ai_sub_state(&self) -> i32` | Active AI sub-state index when this character operates as a partner. |
| `fn Pl0000::set_partner_combat_disabled(&mut self, disabled: bool)` | Enables or disables AI partner combat on this character and propagates to its buddy when player-controlled. |
| `fn Pl0000::pause_partner_combat_ai(&mut self)` | Pauses partner combat AI for 4 seconds, forwarding to the buddy when called on a player-controlled character. |

## `nierbindings::gameext::player::corpse`

Read and write views for player corpse and android body recovery state.

Source: [corpse.rs](../../../../nams/nierbindings/src/gameext/player/corpse.rs)

| Item | What it does |
| --- | --- |
| `struct BodyDataSnapshot` | Owned snapshot of a recorded android body entry. |
| `struct BodyManagerRef` | Read view of the android body and corpse manager, valid while the scene token is borrowed. |
| `fn BodyManagerRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the body manager for reading on the scene thread. |
| `fn BodyManagerRef::is_initialized(self) -> bool` | Whether the body manager has completed startup initialization. |
| `fn BodyManagerRef::has_own_body_recorded(self) -> bool` | Whether the player's own body has been recorded during this session. |
| `fn BodyManagerRef::is_own_body_valid(self) -> bool` | Whether a valid unrecovered player body is currently stored. |
| `fn BodyManagerRef::own_body_id(self) -> i32` | Identifier assigned to the player's own recorded body. |
| `fn BodyManagerRef::own_body_entity(self) -> Option<EntityHandle>` | Live entity handle of the player's own spawned body, or `None` when none is valid. |
| `fn BodyManagerRef::own_body_data(self) -> Option<BodyDataSnapshot>` | Owned snapshot of the player's own recorded body data, or `None` when none is valid. |
| `fn BodyManagerRef::own_body_position(self) -> Option<cVec3>` | World position of the player's own unrecovered body, resolving its live entity first. |
| `fn BodyManagerRef::active_body_entity(self) -> Option<EntityHandle>` | Handle of the currently active android body companion or target, or `None` when unset. |
| `fn BodyManagerRef::current_region(self) -> i32` | Region index currently tracked by the body manager. |
| `fn BodyManagerRef::previous_region(self) -> i32` | Previous region index tracked before the last region change. |
| `fn BodyManagerRef::ground_position(self) -> Option<cVec3>` | Last valid ground sample position cached for corpse placement, or `None` when invalid. |
| `fn BodyManagerRef::ground_normal(self) -> Option<cVec3>` | Last valid ground surface normal cached for corpse placement, or `None` when invalid. |
| `struct BodyManagerMut` | Write view of the android body and corpse manager, valid while the scene token is borrowed exclusively. |
| `fn BodyManagerMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the body manager for changes on the scene thread. |
| `fn BodyManagerMut::as_ref(&self) -> BodyManagerRef<'_>` | A read view that cannot outlive this write view. |
| `fn BodyManagerMut::is_recording_blocked(&mut self) -> bool` | Whether current phase or state flags block recording the player's own body on death. |
| `fn BodyManagerMut::can_record_own_body(&mut self) -> bool` | Whether the body manager is initialized and allowed to record the player's own body. |
| `fn BodyManagerMut::clear_saved_own_body(&mut self)` | Clears the saved player corpse record and releases any chips marked lost in it. |
| `fn BodyManagerMut::clear_active_body(&mut self)` | Clears the currently tracked active body handle. |
| `fn BodyManagerMut::set_active_body(&mut self, mut handle: EntityHandle)` | Sets the tracked active body handle when `handle` resolves to a live entity. |
| `fn Em1080::is_player_own_corpse(&self) -> bool` | Whether this android corpse belongs to the local player's own previous death. |
| `fn Em1080::is_repaired_as_ally(&self) -> bool` | Whether this android corpse was repaired and is acting as an ally. |
| `fn Em1080::is_retrieval_interact_ready(&self) -> bool` | Whether this android corpse is currently ready for retrieval or repair interaction. |
| `fn Em1080::decay_stage(&self) -> i32` | Visual decay progression stage of this android corpse. |
| `fn Em1080::stored_player_exp(&self) -> i32` | Stored experience points held on the player's own unrecovered corpse. |
| `fn Em1080::ally_lifetime_timer(&self) -> f32` | Remaining lifetime timer in seconds when repaired as an ally android. |
| `fn Em1080::online_body_uid(&self) -> u64` | Online user identifier associated with this android corpse. |
| `fn Em1080::corpse_player_name(&self) -> String` | Decoded UTF-16 player name displayed for this android corpse. |
| `fn Em1080::corpse_comment(&self) -> &str` | UTF-8 comment string attached to this android corpse, or empty when invalid UTF-8. |
| `fn Em1080::body_data_snapshot(&self) -> Option<BodyDataSnapshot>` | Snapshot of the attached `BodyData` record when linked, or `None` when absent. |
| `fn CorpseRewardData::reward_type(&self) -> i32` | Reward classification kind for this corpse recovery. |
| `fn CorpseRewardData::has_chips(&self) -> bool` | Whether this corpse reward grants plug-in chips. |
| `fn CorpseRewardData::hp_amount(&self) -> i32` | Health amount restored by this corpse reward. |
| `fn CorpseRewardData::money_amount(&self) -> i32` | Currency amount granted by this corpse reward. |
| `fn CorpseRewardData::exp_amount(&self) -> i32` | Experience points granted by this corpse reward. |
| `fn CorpseRewardData::chip_ids(&self) -> [ChipId; 3]` | Plug-in chip identifiers granted by this corpse reward. |
| `fn CorpseRewardData::chip_levels(&self) -> [i32; 3]` | Plug-in chip upgrade levels corresponding to `chip_ids`. |

## `nierbindings::gameext::player::flight_unit`

Flight units and the flight form of the character riding one.

Source: [flight_unit.rs](../../../../nams/nierbindings/src/gameext/player/flight_unit.rs)

| Item | What it does |
| --- | --- |
| `enum FlightForm` | Form of a flight unit. |
| `struct BankAxis` | One banking axis of a flight unit, moved a tenth of the way to its target each tick. |
| `enum FlightWeapon` | Weapon a flight unit fires with the equipped pod. |
| `enum BodyColor` | Colour scheme of a flight unit's body. |
| `fn Pl0000::flight_form(&self) -> FlightForm` | Form of the ridden flight unit; a character without a flight unit also reads as `Robot`. |
| `fn Pl0000::pending_flight_form(&self) -> Option<FlightForm>` | Form a queued animated change goes to, honoured only toward the form the unit is not in; a request stays set until the transformation state is left. |
| `fn Pl0000::cancel_flight_form_request(&mut self)` | Drops both queued flight form requests, so a change that has not started does not start. |
| `fn Pl0000::request_flight_form(&mut self, form: FlightForm) -> bool` | Queues an animated change to `form`, honoured only while the unit is in the other form; false without a flight unit. |
| `fn Pl0000::set_flight_form_now(&mut self, form: FlightForm) -> bool` | Switches the flight unit to `form` at once, skipping the transformation, and enters `AnimationState::TowerShootingState`; false without a flight unit. |
| `fn Pl0000::is_flight_suit_anim_done(&mut self) -> bool` | Whether the flight unit's primary animation has finished; without a flight unit it reports the character's own primary animation. |
| `fn Pl0000::flight_weapon(&self) -> Option<FlightWeapon>` | Weapon the flight unit fires with the equipped pod, `None` for an index outside the three pods; a second fire path fires guns for every pod but the laser and missile pods. |
| `fn Pl0000::flight_gun_cooldown_secs(&self, gun: usize) -> Option<f32>` | Seconds until flight-unit gun `gun` (0 or 1) may fire again, counted down by the time scale; gun 0 alone reloads to a sixtieth of a second in animation state 0x75. |
| `fn Pl0000::flight_shot_interval_frames(&self) -> f32` | Frames at 60 fps between two shots of a flight-unit gun. |
| `fn Pl0000::set_flight_shot_interval_frames(&mut self, frames: f32)` | Sets the frames at 60 fps between two shots of a flight-unit gun, clamped at zero; a gun already reloading keeps its current wait. |
| `fn Pl0000::flight_shot_lifetime_secs(&self) -> f32` | Seconds a newly fired flight-unit gun bullet lives, counted down by the time scale. |
| `fn Pl0000::set_flight_shot_lifetime_secs(&mut self, secs: f32)` | Sets the seconds a newly fired flight-unit gun bullet lives, clamped at zero; bullets already flying keep theirs. |
| `fn Pl0000::spawn_flight_unit_bullet(&mut self, mut aim_dir: cVec3, mut spawn_pos: cVec3, mut muzzle_dir: cVec3)` | Fires one flight-unit gun bullet from `spawn_pos` along `aim_dir`, or along `muzzle_dir` or a direction of its own where the current flight state overrides it; the shooting-camera and tower paths fire through a sibling spawn. |
| `fn Pl0000::spawn_flight_unit_missile(&mut self, index: i32)` | Launches one flight-unit missile, its launcher and spread picked by `index`, homing on lock target `index` modulo the lock count when `index` is 0 to 9; does nothing without a flight unit. |
| `fn Pl0000::spawn_flight_unit_burst_missile(&mut self, pattern: i32, index: i32)` | Fires missile `index` (0 to 31) of a flight-unit missile burst laid out by `pattern` 0 to 3; does nothing for another pattern or without a flight unit. |
| `fn Pl0000::off_flight_unit_missile_pod(&mut self)` | Switches off the flight unit's missile pod and sets a character flag of unknown use that the next flight unit spawned on the character clears; does nothing without a flight unit. |
| `fn Pl0000::apply_flight_knockback_from(&mut self, origin: cVec3, force: f32) -> bool` | Pushes the active flight unit away from `origin` with strength `force`; returns false when an input is not finite and does nothing without a flight unit. |
| `fn BehaviorFlightUnit::roll_bank(&self) -> Option<BankAxis>` | Roll banking on the z euler angle, applied only while the unit has a rider; `None` while the axis is off. |
| `fn BehaviorFlightUnit::set_roll_bank(&mut self, radians: f32)` | Sets the roll in radians the unit leans toward while the axis is on and it has a rider; exactly 0 skips the axis, so the last applied angle stays. |
| `fn BehaviorFlightUnit::pitch_bank(&self) -> Option<BankAxis>` | Pitch banking on the x euler angle, applied only while the unit has a rider; `None` while the axis is off. |
| `fn BehaviorFlightUnit::set_pitch_bank(&mut self, radians: f32)` | Sets the pitch in radians the nose tilts toward while the axis is on and the unit has a rider; exactly 0 skips the axis, so the last applied angle stays. |
| `fn BehaviorFlightUnit::yaw_bank(&self) -> Option<BankAxis>` | Yaw banking, applied only while the unit has a rider and `None` while the axis is off; without a bone it turns the whole transform matrix about the y axis. |
| `fn BehaviorFlightUnit::set_yaw_bank(&mut self, radians: f32)` | Sets the yaw in radians the body turns toward while the axis is on and the unit has a rider; exactly 0 skips the axis, so the last applied angle stays. |
| `fn BehaviorFlightUnit::reset_roll_bank(&mut self)` | Switches roll banking off and zeroes its angles; on the bone it zeroes the x euler angle, not the z angle the roll is applied to, so pair it with `reset_pitch_bank`. |
| `fn BehaviorFlightUnit::reset_pitch_bank(&mut self)` | Switches pitch banking off and zeroes its angles; on the bone it zeroes the z euler angle, not the x angle the pitch is applied to, so pair it with `reset_roll_bank`. |
| `fn BehaviorFlightUnit::dash_effect_secs(&self) -> f32` | Seconds left of the dash variant of the form effect, counted down by the time scale at 60 ticks per second; a dash sets it to 1. |
| `fn BehaviorFlightUnit::show_dash_effect(&mut self, secs: f32)` | Shows the dash variant of the form effect for `secs` seconds, clamped at zero; a dash also starts a second one-second timer that this leaves alone. |
| `fn BehaviorFlightUnit::laser(&self, index: usize) -> Option<&BehaviorPodLaser>` | One of the unit's two laser beams, `index` 0 or 1; `None` for another index or while that laser is not spawned. |
| `fn BehaviorFlightUnit::clear_attack_ignored_objects(&mut self)` | Empties the list of objects the unit's melee hits skip, so the current swing can hit them again. |
| `fn BehaviorFlightUnit::body_color(&self) -> BodyColor` | Colour scheme the unit's body shows. |
| `fn BehaviorFlightUnit::set_body_color(&mut self, color: BodyColor)` | Repaints the unit's body and weapon meshes in `color` at once, with no transition effect. |
| `fn BehaviorFlightUnit::change_body_color_black_to_white(&mut self)` | Repaints the unit white with the black-to-white transition effect, whatever colour it shows now. |
| `fn BehaviorFlightUnit::missile_pod_on(&self) -> bool` | False once the missile pod was switched off, which keeps its mesh hidden; true does not show the mesh by itself, and only a newly spawned unit starts with it on. |
| `fn BehaviorFlightUnit::off_missile_pod(&mut self)` | Switches the missile pod off and hides its mesh for the rest of the unit's life. |
| `fn BehaviorFlightUnit::pod_shown(&self) -> bool` | Whether the support pod is shown on the unit. |
| `fn BehaviorFlightUnit::set_pod_shown(&mut self, show: bool)` | Shows or hides the support pod on the unit; a body repaint keeps the choice. |
| `fn BehaviorFlightUnit::rider(&self) -> Option<&BehaviorAppBase>` | The character riding and owning the unit, a player or an NPC; `None` without a rider. |
| `fn BehaviorFlightUnit::set_rider(&mut self, rider: &BehaviorAppBase, bone: Option<u16>)` | Makes `rider`, a player or an NPC, ride and own the unit and respawns both lasers for it; `bone` is the rider bone the unit follows, `None` for the root transform as every built-in assignment uses. |
| `fn BehaviorFlightUnit::rider_bone_id(&self) -> Option<u16>` | Bone of the rider the unit follows, `None` for the rider's root transform, which every built-in rider assignment uses. |
| `fn BehaviorFlightUnit::follows_rider(&self) -> bool` | Whether the unit copies its transform from the rider each tick, rather than the rider being placed on the unit. |
| `fn BehaviorFlightUnit::rider_snapped(&self) -> bool` | Whether the rider is placed on the unit's attach bone each tick; false while the unit follows the rider or the snap is switched off. |
| `fn BehaviorFlightUnit::is_9s_variant(&self) -> bool` | Whether this flight unit uses the 9S configuration variant. |
| `fn BehaviorFlightUnit::weapons_disabled(&self) -> bool` | Whether the flight unit's weapons are disabled. |
| `fn BehaviorFlightUnit::set_weapons_disabled(&mut self, disabled: bool)` | Enables or disables the flight unit's weapons. |
| `fn BehaviorFlightUnit::is_parked_on_ground(&self) -> bool` | Whether the flight unit is parked on the ground without active flight. |
| `fn BehaviorFlightUnit::has_active_rider(&self) -> bool` | Whether a rider is actively piloting the flight unit. |
| `fn BehaviorFlightUnit::is_grounded(&self) -> bool` | Whether the flight unit is currently grounded. |
| `fn BehaviorFlightUnit::was_in_fighter_mode(&self) -> bool` | Whether the flight unit was in fighter form on the previous update. |
| `fn BehaviorFlightUnit::collision_hit(&self) -> Option<(cVec3, cVec3)>` | World position and surface normal of the latest collision hit, or `None` when none occurred. |
| `fn FlightMissile::target_handle(&self) -> Option<EntityHandle>` | Locked target entity handle for this flight missile slot, or `None` when unset. |
| `fn FlightMissile::lock_slot(&self) -> u32` | Lock-on slot index paired with this flight missile target. |
| `fn Pl0000::flight_missile_locks_primary(&self) -> &[FlightMissile]` | Active primary flight-unit lock-on missile slots. |
| `fn Pl0000::flight_missile_locks_secondary(&self) -> &[FlightMissile]` | Active secondary flight-unit lock-on missile slots. |

## `nierbindings::gameext::player::flight_unit_manager`

The flight unit manager and the flight-unit state a character holds.

Source: [flight_unit_manager.rs](../../../../nams/nierbindings/src/gameext/player/flight_unit_manager.rs)

| Item | What it does |
| --- | --- |
| `struct FlightUnitManagerRef` | Read view of the flight unit manager, valid while the scene token is borrowed. |
| `fn FlightUnitManagerRef::of(_scene: &'t Scene<'_>) -> Option<Self>` | Borrows the flight unit manager on the scene thread; `None` before the scene allocates its managers, after scene cleanup, or when its allocation failed. |
| `fn FlightUnitManagerRef::flight_units(self) -> impl Iterator<Item = &'t BehaviorFlightUnit>` | Flight units registered in the scene; a dead unit stays registered until the next per-frame prune and is skipped here. |
| `fn FlightUnitManagerRef::nearest_flight_unit(self, mut origin: cVec3, exclude: Option<&BehaviorFlightUnit>) -> Option<&'t BehaviorFlightUnit>` | Closest registered unit to the world position `origin`, skipping `exclude` and units without object flag bit 1, 2 or 3; `None` when none lies within about 9999 world units. |
| `fn FlightUnitManagerRef::count_in_range(self, mut origin: cVec3, radius: f32) -> u32` | Number of live registered flight units within `radius` world units of `origin`; 0 when an input is non-finite or negative. |
| `fn Pl0000::in_flight_unit_mode(&self) -> bool` | Whether the character is in flight-unit mode, set only when a flight unit is spawned onto it and cleared when that mode ends or on continue; holding a flight unit does not imply it. |
| `fn Pl0000::get_on_flight_unit(&self) -> Option<&BehaviorFlightUnit>` | Flight unit the character is about to board: the one in reach of the played character, or the unit assigned to a buddy to board. |
| `fn Pl0000::get_on_flight_unit_remaining(&self) -> f32` | Seconds the get-on flight unit stays in reach: refreshed to 0.2 while an active unit is within 4 world units of the played character, counted down by the time scale, and dropped at zero. |
| `fn Pl0000::try_get_on_flight_unit(&mut self) -> bool` | Starts boarding the get-on flight unit and clears the input buffers, true on success; among other checks it needs player control, a running reach timer, the character within 2 world units of the boarding point and a buffered interact, and the flight unit tick runs the same checks for the played character. |
| `fn Pl0000::flight_unit_from_phase_event(&self) -> bool` | Whether a script phase event started flight-unit mode; it stays set after the mode ends another way, until the phase event ends it or the character continues. |
| `fn Pl0000::flight_unit_damage_effect_active(&self) -> bool` | Whether the scripted flight-unit damage effect plays its spark and error sound loops; cleared only once the front shooting section is over or the character continues. |

## `nierbindings::gameext::player::pl_parts`

Playable character armor and accessory part visibility controls.

Source: [pl_parts.rs](../../../../nams/nierbindings/src/gameext/player/pl_parts.rs)

| Item | What it does |
| --- | --- |
| `fn PlParts::owner_handle(&self) -> EntityHandle` | Handle of the character owning this equipment or hair part. |
| `fn PlParts::is_attached(&self) -> bool` | Whether this part is currently attached to its owner. |
| `fn PlParts::is_head_swapped(&self) -> bool` | Whether this part is currently using its swapped-head configuration. |
| `fn PlParts::hide_armor_head(&mut self)` | Hides the armor head mesh and updates the owner character's armor visibility flag. |
| `fn PlParts::show_armor_head(&mut self)` | Shows the armor head mesh and updates the owner character's armor visibility flag. |
| `fn PlParts::hide_and_sync_owner(&mut self)` | Hides this part, fades out its active particle socket, and clears the owner's visibility flag when resolved. |
| `fn PlParts::copy_bones_from_owner(&mut self)` | Copies matching bones and root position from the owner entity referenced by `owner_handle`. |

## `nierbindings::gameext::player::player_chips`

Chips equipped on a playable character.

Source: [player_chips.rs](../../../../nams/nierbindings/src/gameext/player/player_chips.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::chip_bonus_at_level(&mut self, chip: ChipId, level: u32, second_value: bool) -> f32` | Effect value of `chip` at 0-based `level`, clamped to 0..=8: the table value / 100 for most chips, / 10 for Overclock, Combust and chip id 32, / 10000 for AutoHeal, raw for Stun, HijackBoost, ItemScan, AlienCells and AlienHeart, the table value plus 0.1 for AutoChainDamage; `second_value` reads the second table value only for LastStand, DamageAbsorb, Vengance, Reset and TauntUp (/ 100), AutoHeal and Stun (/ 10) and AutoUseItem (raw); DeathRattle to HUDFishingSpots give 1.0, AutoAttack to AutoWeaponSwitch, id 0 and Empty give 0.0, and the character itself is never read. |
| `fn Pl0000::chip_top_copy_value(&mut self, chip: ChipId, second_value: bool) -> f32` | Value of the highest-level equipped copy of `chip`, recovered chips included, 0.0 when none is equipped; it is the `chip_bonus_at_level` value of that copy's level, so `second_value` reads the second table value only for the chips listed there. |
| `fn Pl0000::chip_slot(&mut self, index: u32) -> PassiveSkill` | Copy of equipped chip slot `index` (0..=99) with its stored level, the 0-based level plus 1; an index above 99 gives id 0 and level 0. |
| `fn Pl0000::set_chip_slot(&mut self, index: u32, chip: ChipId, level: u32)` | Puts `chip` at 0-based `level`, clamped to 8, into equipped chip slot `index` (0..=99) and stores the level plus 1; no-op above 99, and a clear with id 0 and level 0 leaves id 0 with stored level 1, not an empty slot. |
| `fn Pl0000::refresh_chip_effects(&mut self)` | Recomputes the MaxHPUp health addition and clamps health to the new maximum, for use after a chip change; no chip timer advances. |
| `fn Pl0000::update_chip_effects(&mut self, tick: bool)` | Recomputes equipped plug-in chip bonuses and optionally ticks timed chip effects. |
| `fn Pl0000::start_overclock_effect(&mut self)` | Starts only the Overclock look, sound, music, flag and countdown on this character; the slow motion is started separately with `SloMoMut::start`. |
| `fn Pl0000::end_overclock_effect(&mut self)` | Fades out the Overclock look, plays its end sound and music and clears the flag; no-op while the flag is clear, and it does not stop the slow motion, whose tick calls it when the slow motion ends. |
| `fn Pl0000::is_overclock_active(&self) -> bool` | Whether the Overclock look runs on this character; a reset for continue clears it without running the end effect. |
| `fn Pl0000::recovered_chips(&self) -> [PassiveSkill; 3]` | The three chips copied from a recovered body, counted only while `is_recovered_chips_active`; chip effects read their level both raw and minus one, and the constructor and a reset for continue clear the id to 0, not `Empty`. |
| `fn Pl0000::auto_heal_delay_elapsed(&self) -> f32` | Seconds of scaled time since the Auto-Heal delay last reset (damage, no Auto-Heal chip, full health or one unknown state); healing starts once it reaches the chip's delay, and it stops growing then. |
| `fn PlayerInventoryWithCounters::apply_chip_set(&mut self, set: ChipSet)` | Clears the 100 chip slots of the controlled character and its partner and fills them with the chips equipped in `set` of this inventory's player data; it always targets the controlled character, returns at once, partner included, when none is resolved, and is a no-op without player data. |
| `fn PlayerInventoryWithCounters::apply_chip_set_to(&mut self, pl: &mut Pl0000, set: ChipSet)` | Clears the 100 chip slots of `pl` and fills them with the chips equipped in `set` of this inventory's player data; no-op without player data. |
| `fn PlayerInventoryWithCounters::has_multiple_chips_equipped_in_set(&self, chip: ChipId, set: ChipSet) -> bool` | Whether two or more copies of `chip` are equipped in chip set `set`; false without player data or for an invalid set. |
| `fn PlayerInventoryWithCounters::is_fast_travel_available(&self) -> bool` | Whether fast travel is currently available (not in `Route/A` scene state and at least one access point is unlocked); false without player data. |
| `fn PlayerInventoryWithCounters::has_weapon_at_level(&self, level: u32) -> bool` | Whether any owned weapon in this inventory is upgraded to exactly `level`; false without player data. |
| `fn PlayerInventoryWithCounters::unlocked_hacking_stage_id(&self, stage_index: u32) -> Option<i32>` | Stage identifier for unlocked hacking stage slot `stage_index` (0..48), or `None` when locked, out of bounds, or without player data. |
| `fn PlayerInventoryWithCounters::is_hacking_stage_status_one(&self, stage_index: u32) -> bool` | Whether hacking stage slot `stage_index` (0..48) currently has status byte 1; false when out of bounds or without player data. |
| `fn PlayerInventoryWithCounters::is_archive_slot_category_header(&self, slot_index: u32) -> bool` | Whether archive slot `slot_index` (0..96) holds a category header identifier; false when out of bounds or without player data. |
| `fn SkillParams::value_at_level(&self, skill_id: i32, level_index: i32) -> i32` | Parameter value for `skill_id` at `level_index` (clamped to 0..=3), or zero when absent. |
| `fn SkillParams::value_by_skill(&self, skill_id: i32) -> i32` | Primary passive skill parameter value for `skill_id`, or zero when absent. |
| `fn SkillParams::second_value_by_skill(&self, skill_id: i32) -> i32` | Secondary passive skill parameter value for `skill_id`, or zero when absent. |
| `fn SkillParams::type_flag_by_id(&self, skill_id: i32) -> i32` | Type flag stored for `skill_id`, or zero when absent. |

## `nierbindings::gameext::player::player_combat`

Attack combo chains and the air attack limits of playable characters.

Source: [player_combat.rs](../../../../nams/nierbindings/src/gameext/player/player_combat.rs)

| Item | What it does |
| --- | --- |
| `enum ComboInput` | Input that starts or continues an attack chain. |
| `fn ExAtkCombo::combo_key(&self) -> u32` | Key the moveset table is searched with: a marker bit and a 2-bit input per step in the low 24 bits, context bits in the top byte, of which only bit 31 (air chain) and bit 28 (two-weapon chain) are read. |
| `fn ExAtkCombo::is_aerial(&self) -> bool` | Whether the running chain is an air chain, which locks light air attacks when it ends or reaches its limit off the ground. |
| `fn ExAtkCombo::combo_length(&self) -> i32` | Number of attacks in the running chain; the chain restarts once it reaches the weapon's light or heavy combo limit. |
| `fn ExAtkCombo::combo_step(&self) -> i32` | Index from 0 of the attack playing in the chain; after `set_state` it equals the seeded length until the next `advance`, and copying a chain to the other weapon of a set leaves it out. |
| `fn ExAtkCombo::attack_input(&self) -> Option<ComboInput>` | Input the last successful `advance` matched with, which can be the plain form of an alternate input; kept across `reset`, `None` for an unknown value. |
| `fn ExAtkCombo::part_index(&self) -> i32` | Index of the playing part of the step's attack, 0..=15 after a successful step; a failed step can leave 16 or a negative value. |
| `fn ExAtkCombo::is_first_part(&self) -> bool` | Whether the playing attack is in its first part, so a fresh press and not a follow-up part. |
| `fn ExAtkCombo::frames_until_reset(&self) -> f32` | Frames left before the chain resets, counted down by 1 per owner update and not time-scaled; light attack states set it to 20 just before that tick, and the first tick that finds it at 0 or below resets the chain. |
| `fn ExAtkCombo::set_frames_until_reset(&mut self, frames: f32)` | Sets the frames left before the chain resets, at least 0; while the owner attacks, its attack states overwrite the value every update. |
| `fn ExAtkCombo::reset(&mut self)` | Ends the running chain so the next press starts a fresh one; the input of the last step is kept. |
| `fn ExAtkCombo::set_state(&mut self, combo_key: u32, combo_length: i32, context_flags: u32)` | Seeds the chain as `combo_length` attacks, at least 0, with `combo_key` and `context_flags` at its first part; the reset timer goes to 0, so the chain ends at the owner's next update unless an attack keeps it alive. |
| `fn ExAtkCombo::advance(&mut self, input: ComboInput, context_flags: u32) -> bool` | Feeds `input` with the top-byte `context_flags` into the chain and loads the next attack from the moveset table; false leaves the chain reset, with length, key and timer at 0. |
| `fn ExAtkCombo::next_part(&mut self) -> bool` | Moves the playing attack to its next part and loads it; false when there is none, which can leave `part_index` at 16 or negative. |
| `fn ExAtkCombo::is_looping(&self) -> bool` | Whether the current move has its looping flag set. |
| `fn ExAtkCombo::preview_advance(&mut self, input: ComboInput, context_flags: u32) -> bool` | Loads the candidate move for `input` and `context_flags` into `current_move` without mutating chain length or key. |
| `fn ExAtkCombo::set_trig_flag(&mut self, value: u32)` | Sets the trigger flag on the current combo move entry. |
| `fn ExAtkCombo::tick_reset_timer(&mut self) -> bool` | Decrements the reset timer by one frame and resets the chain when it reaches zero, returning whether the chain reset. |
| `fn ExAtkCombo::tick_time_limit(&mut self, dt: f32) -> bool` | Advances the current move's time limit and rapid hold timers by `dt`, returning whether the time limit expired. |
| `fn ExAtkCombo::update_rapid_input(&mut self, pressed: bool)` | Updates rapid-input speed, gap counter, and latch state for this frame's button press state. |
| `fn ExAtkCombo::branch_any_input(&mut self) -> bool` | Branches to the current move's any-input follow-up part and loads it. |
| `fn ExAtkCombo::branch_batting(&mut self) -> bool` | Branches to the current move's batting follow-up part when enabled on `flags_2`. |
| `fn ExAtkCombo::branch_hit(&mut self) -> bool` | Branches to the current move's hit follow-up part and loads it. |
| `fn ExAtkCombo::branch_scr_hit(&mut self) -> bool` | Branches to the current move's terrain-hit follow-up part and loads it. |
| `fn ExAtkCombo::branch_land(&mut self) -> bool` | Branches to the current move's landing follow-up part and loads it. |
| `fn ExAtkCombo::branch_near(&mut self) -> bool` | Branches to the current move's near-target follow-up part and loads it. |
| `fn ExAtkCombo::branch_off(&mut self) -> bool` | Branches to the current move's release (`off`) follow-up part and loads it. |
| `fn ExAtkCombo::branch_on(&mut self) -> bool` | Branches to the current move's press (`on`) follow-up part and loads it. |
| `fn ExAtkCombo::branch_rapid(&mut self) -> bool` | Branches to the current move's rapid follow-up part when `RAPID_M` is active and `rapid_timer <= 0`. |
| `fn ExAtkCombo::branch_rapid_once(&mut self) -> bool` | Branches to the current move's one-shot rapid follow-up part when `RAPID_ONCE_M` and its latch are active. |
| `fn ExAtkCombo::branch_trig(&mut self) -> bool` | Branches to the current move's trigger follow-up part when `TRIG_M` is active and `trig_flag` is non-zero. |
| `fn ExAtkCombo::current_move(&self) -> ComboMoveRef<'_>` | Read view of the currently loaded move entry. |
| `struct ComboMoveRef` | Read view of the active move entry inside an attack combo. |
| `fn ComboMoveRef::anim_name(self) -> Option<&'t str>` | Primary animation clip name of this move, or `None` when not valid UTF-8. |
| `fn ComboMoveRef::sub_anim_name(self) -> Option<&'t str>` | Secondary animation clip name of this move, or `None` when not valid UTF-8. |
| `fn ComboMoveRef::cmd_anim_name(self) -> Option<&'t str>` | Command animation clip name of this move, or `None` when not valid UTF-8. |
| `fn ComboMoveRef::seq_no(self) -> i32` | Sequence identifier associated with this move. |
| `fn ComboMoveRef::combo_no(self) -> i32` | Combo table entry number of this move. |
| `fn ComboMoveRef::atk_power(self) -> [i32; 3]` | Attack power values for the move's three hit slots. |
| `fn ComboMoveRef::stun_power(self) -> [i32; 3]` | Stun power values for the move's three hit slots. |
| `fn ComboMoveRef::damage_types(self) -> [DmgWkDamageType; 3]` | Damage reaction categories for the move's three hit slots. |
| `fn ComboMoveRef::hitstop_frames(self) -> [i32; 3]` | Hitstop durations in frames for the move's three hit slots. |
| `fn ComboMoveRef::flags_0(self) -> ExAtkComboFlags0` | First combo move behavior flag set. |
| `fn ComboMoveRef::flags_1(self) -> ExAtkComboFlags1` | Second combo move behavior flag set. |
| `fn ComboMoveRef::flags_2(self) -> ExAtkComboFlags2` | Third combo move behavior flag set. |
| `fn ComboMoveRef::blend_secs(self) -> f32` | Animation blend duration in seconds. |
| `fn ComboMoveRef::time_limit(self) -> f32` | Maximum active duration of the move before auto-ending. |
| `fn ComboMoveRef::move_speed(self) -> f32` | Horizontal movement speed parameter of the move. |
| `fn ComboMoveRef::float_up(self) -> f32` | Upward float impulse parameter of the move. |
| `fn ComboMoveRef::fall_speed(self) -> f32` | Downward fall speed parameter of the move. |
| `fn ComboMoveRef::chase_frames(self) -> f32` | Target chase duration in frames. |
| `fn ComboMoveRef::start_frame(self) -> i32` | Starting animation frame of the move. |
| `fn ComboMoveRef::rapid_count(self) -> i32` | Required tap count for rapid-input follow-ups. |
| `fn Pl0000::last_attack_weapon_index(&self) -> i32` | Weapon slot 0..=4 of the last attack start, the slot the chain carries over from; attacks started through the weapon set 2 path do not update it. |
| `fn Pl0000::air_light_attack_locked(&self) -> bool` | Whether light attacks are refused in the air; cleared every update on the ground, and heavy attacks and the weapon set 2 attack path ignore it. |
| `fn Pl0000::set_air_light_attack_locked(&mut self, locked: bool)` | Allows or forbids further light air attacks; every update on the ground clears the lock, and heavy attacks and the weapon set 2 attack path ignore it. |
| `fn Pl0000::air_weapon_switch_count(&self) -> i32` | Weapon set switches since an air attack first started, -1 when none started since the character last touched the ground; the second switch locks light air attacks. |
| `fn Pl0000::current_weapon_set(&self) -> i32` | Active weapon set index (0 for set 1, 1 for set 2). |
| `fn Pl0000::last_weapon_set(&self) -> i32` | Previously equipped weapon set index. |
| `fn Pl0000::current_weapon_slot(&self) -> i32` | Active weapon slot index inside the five-slot weapon array. |
| `fn Pl0000::is_weapon_shown(&self) -> bool` | Whether weapons are currently flagged to render on the character. |
| `fn Pl0000::is_weapon_held_in_combat(&self) -> bool` | Whether a weapon is held drawn in combat stance. |
| `fn Pl0000::is_combat_active(&self) -> bool` | Whether combat mode is currently active on the character. |
| `fn Pl0000::counter_parry_stick_timer(&self) -> f32` | Remaining stick-flick window in seconds for a counter parry. |
| `fn Pl0000::counter_parry_grace_timer(&self) -> f32` | Remaining grace window in seconds for a counter parry. |
| `fn Pl0000::is_attack_hit_override_active(&self) -> bool` | Whether an attack hit parameter override is active this frame. |
| `fn Pl0000::attack_hit_override_power(&self) -> i32` | Attack power configured for the active hit parameter override. |
| `fn Pl0000::attack_hit_override_scale(&self) -> f32` | Damage scale configured for the active hit parameter override. |
| `fn Pl0000::anim_speed_override(&self) -> f32` | Current animation playback speed override multiplier. |
| `fn Pl0000::anim_speed_override_timer(&self) -> f32` | Remaining seconds for the animation speed override. |
| `fn Pl0000::set_anim_speed_override(&mut self, speed: f32, seconds: f32)` | Applies an animation playback speed multiplier for `seconds`, clamped at zero. |
| `fn Pl0000::move_scale_override(&self) -> f32` | Current root-motion movement scale override multiplier. |
| `fn Pl0000::last_hit_target(&self) -> EntityHandle` | Handle of the last entity struck by this character. |
| `fn Pl0000::attack_lockon_target(&self) -> EntityHandle` | Handle of the current melee attack lock-on target. |
| `fn Pl0000::auto_lockon_target(&self) -> EntityHandle` | Handle of the current automatic lock-on target. |
| `fn Pl0000::execution_finisher_target(&self) -> EntityHandle` | Handle of the target selected for a ground execution finisher. |
| `fn Pl0000::pod_aim_world_pos(&self) -> cVec3` | World position the pod is currently aiming at. |
| `fn Pl0000::pod_aim_target(&self) -> EntityHandle` | Handle of the entity currently targeted by pod aim. |
| `fn Pl0000::pod_missile_lock_targets(&self) -> &[EntityHandle]` | Locked-on target handles queued for pod missile fire. |
| `fn Pl0000::mirage_slash_targets(&self) -> &[EntityHandle; 10]` | Target handle array recorded for the Mirage pod program. |
| `fn Pl0000::is_wire_active(&self) -> bool` | Whether the Wire pod program tether is active. |
| `fn Pl0000::wire_target(&self) -> EntityHandle` | Handle of the entity tethered by the Wire pod program. |
| `fn Pl0000::behavior_mode(&self) -> BehaviorMode` | High-level behavior mode of the character. |
| `fn Pl0000::limited_action(&self) -> LimitAction` | Active action restriction bitmask on the character. |
| `fn Pl0000::is_in_flight_unit_mode(&self) -> bool` | Whether the character is in flight-unit combat mode. |
| `fn Pl0000::is_controlling_hacked_enemy(&self) -> bool` | Whether the character is remotely controlling a hacked enemy. |
| `fn Pl0000::is_electrocuted(&self) -> bool` | Whether the character is currently electrocuted. |
| `fn Pl0000::virus_level(&self) -> i32` | Current virus corruption severity level. |
| `fn Pl0000::virus_mode(&self) -> i32` | Current virus mode identifier. |
| `fn Pl0000::is_weak_mode(&self) -> bool` | Whether weakened movement mode is active. |
| `fn Pl0000::is_partner_combat_disabled(&self) -> bool` | Whether AI partner combat is disabled. |
| `fn Pl0000::hacking_gauge_progress(&self) -> f32` | Progress of the active hacking charge gauge. |
| `fn Pl0000::active_hacking_target(&self) -> EntityHandle` | Handle of the entity currently being hacked. |
| `fn Pl0000::hacking_ship_hp(&self) -> i32` | Current health of the player's hacking ship. |
| `fn Pl0000::hacking_ship_max_hp(&self) -> u32` | Maximum health of the player's hacking ship. |
| `fn Pl0000::is_eyemask_rendered(&self) -> bool` | Whether the character's visor or eyemask mesh is rendered. |
| `fn Pl0000::set_eyemask_rendered(&mut self, rendered: bool)` | Shows or hides the character's visor or eyemask mesh. |
| `fn Pl0000::outfit_id(&self) -> u32` | Equipped outfit identifier. |
| `fn Pl0000::accessory_id(&self) -> u32` | Equipped accessory identifier. |
| `fn Pl0000::is_playable_character(&self) -> bool` | Whether this actor is currently flagged as the playable character. |
| `fn Pl0000::is_remote_body_disabled(&self) -> bool` | Whether the character's own body is disabled while remotely controlling another entity. |
| `fn Pl0000::remote_controlled_entity(&self) -> EntityHandle` | Handle of the entity currently under remote control. |
| `fn Pl0000::is_force_hidden(&self) -> bool` | Whether the player body and equipment are force-hidden from rendering. |
| `fn Pl0000::pod_fire_spread_scale(&self) -> f32` | Active spread scale multiplier applied to pod fire. |
| `fn Pl0000::pod_aim_active_timer(&self) -> f32` | Remaining seconds for active pod aim state. |
| `fn Pl0000::is_pod_firing_at_target(&self) -> bool` | Whether the pod is actively firing at a tracked target. |
| `fn Pl0000::is_pod_search_mode_active(&self) -> bool` | Whether pod search-mode aiming is active. |
| `fn Pl0000::is_pod_fire_ray_active(&self) -> bool` | Whether the pod aim raycast is currently active. |
| `fn Pl0000::pod_muzzle_pos(&self) -> cVec3` | World-space muzzle origin used by pod fire. |
| `fn Pl0000::pod_muzzle_aim_dir(&self) -> cVec3` | World-space aim direction vector used by pod fire. |
| `fn Pl0000::is_flight_orbit_boss_active(&self) -> bool` | Whether flight-unit boss orbit lock mode is active. |
| `fn Pl0000::flight_orbit_boss(&self) -> EntityHandle` | Handle of the boss entity targeted by flight-unit orbit mode. |
| `fn Pl0000::flight_orbit_radius_range(&self) -> (f32, f32)` | Minimum and maximum flight-unit orbit radii around the boss. |
| `fn Pl0000::is_stagger_weak(&self) -> bool` | Whether the character is in the stagger-weak reaction state. |
| `fn Pl0000::is_top_down_camera_active(&self) -> bool` | Whether top-down camera movement framing is active on the character. |
| `fn Pl0000::defence_target_pos(&self) -> cVec3` | World position of the active defence target tracked by the character. |
| `fn Pl0000::hacking_secondary_cooldown(&self) -> f32` | Remaining secondary cooldown timer for 9S hacking attempts. |
| `fn Pl0000::suppress_act_events_timer(&self) -> f32` | Remaining timer during which act events are suppressed on this character. |
| `fn Pl0000::pod_fire_camera_align_timer(&self) -> f32` | Remaining timer aligning the camera after pod fire. |
| `fn Pl0000::weapons_forced_out_by_status(&self) -> bool` | Whether status effects currently force the character's weapons drawn. |
| `fn Pl0000::pod_kick_target_pos(&self) -> cVec3` | World position targeted by the pod kick follow-up attack. |
| `fn Pl0000::pod_kick_target_timer(&self) -> f32` | Remaining seconds during which the pod kick target position remains valid. |
| `fn Pl0000::ciws_artillery_handle(&self) -> Option<EntityHandle>` | Entity handle of the linked CIWS artillery unit, or `None` when unset. |
| `fn Pl0000::hacking_knockback_speed(&self) -> f32` | Knockback speed applied after a failed or interrupted hacking attempt. |
| `fn Pl0000::pod_program_dummy_handle(&self) -> Option<EntityHandle>` | Entity handle of the active pod program dummy projectile, or `None` when unset. |
| `fn Pl0000::partner_ai_pause_timer(&self) -> f32` | Remaining seconds during which partner AI updates are paused. |
| `fn Pl0000::pod_aim_max_dist(&self) -> f32` | Maximum aim raycast distance configured for pod fire. |
| `fn Pl0000::pod_shoot_cooldown_timer(&self) -> f32` | Remaining shot cooldown timer in frames for pod fire. |
| `fn Pl0000::bg_override_lockon_target(&self) -> Option<EntityHandle>` | Background override lock-on target handle, or `None` when unset. |
| `fn Pl0000::clear_control_hacked(&mut self, _scene: &mut Scene<'_>)` | Destroys any remote-controlled hacked enemy and clears remote-hack tracking state. |
| `fn Pl0000::end_control_hack_no_bomb(&mut self, _scene: &mut Scene<'_>)` | Ends active remote-control hacking without triggering self-destruct detonation. |
| `fn Pl0000::end_a2_berserk(&mut self)` | Ends A2 berserk mode, fades out its aura effect, and restores weapon visibility. |
| `fn Pl0000::is_robo_oil_full(&self) -> bool` | Whether the currently remote-controlled machine unit has a full oil bucket. |
| `fn Pl0000::stop_camera_shake_effect(&mut self)` | Fades out the tagged camera-shake screen effect on this character when active. |
| `fn Pl0000::clear_input_buffers_with_cooldown(&mut self, duration: f32) -> bool` | Clears buffered character controller inputs and raises the interaction cooldown to at least `duration`; false when `duration` is not finite. |
| `fn Pl0000::fishing_area_cast_direction(&self) -> cVec3` | Cast direction vector of the fishing area currently bound to this character, or zero when unset. |
| `fn Pl0000::pod_fire_ray(&self) -> Option<(i32, cVec3, cVec3)>` | Active pod fire ray `(fire_mode, origin, direction)`, or `None` when no pod fire ray is active. |
| `fn Pl0000::has_done_tutorial_action(&self, action_bits: u32) -> bool` | Whether every tutorial action bit in `action_bits` has been recorded on this character. |
| `fn Pl0000::is_in_hit_or_knockdown_state_range(&self) -> bool` | Whether this character is currently in a hit-reaction or knockdown animation state. |
| `fn Pl0000::is_pod_shoot_locked_until_release(&self) -> bool` | Whether pod shooting is locked until the fire button is released. |
| `fn Pl0000::should_show_gun_cursor(&self) -> bool` | Whether the ranged gun aiming cursor should be displayed for this character. |
| `fn Pl0000::calc_attack_multiplier(&mut self, _scene: &Scene<'_>, include_combo_bonus: bool) -> f32` | Combined melee attack multiplier from Weapon Attack Up chips, Last Stand, optional charge-combo bonus, aerial weapon traits, active buffs, and berserk; returns `1.0` when not player-controlled. |
| `fn Pl0000::calc_ranged_attack_multiplier(&mut self, _scene: &Scene<'_>) -> f32` | Combined ranged attack multiplier from Ranged Attack Up chips, Last Stand, ranged attack buffs, and berserk; returns `1.0` when not player-controlled. |
| `fn Pl0000::has_active_attack_hit(&mut self) -> bool` | Whether either the character's own attack box or its active weapon currently has a connected hit. |
| `fn Pl0000::set_combat_active(&mut self, active: bool)` | Sets the combat stance flag and switches normal versus serious facial and eyelash meshes on supported player models. |
| `fn Pl0000::trigger_armor_break(&mut self, _scene: &mut Scene<'_>)` | Forces break-free, enters the broken-outfit state, hides the feather mesh, and updates 2B's skirt/broken meshes according to dress module state. |
| `fn Pl0000::set_dress_module_state(&mut self, _scene: &mut Scene<'_>, state: u32, reassemble_meshes: bool)` | Sets the dress module state (and corresponding save-data slot unless locked at state `2`) and optionally reassembles character meshes. |
| `fn Pl0000::respawn_weapons(&mut self, _scene: &mut Scene<'_>)` | Destroys existing equipped weapon and weapon-parent entities and spawns fresh ones matching current equipment and character type. |
| `fn Pl0000::destroy_equipped_weapons(&mut self, _scene: &mut Scene<'_>)` | Destroys all currently equipped weapon and weapon-parent entities owned by this character. |
| `fn Pl0000::respawn_pods(&mut self, _scene: &mut Scene<'_>)` | Destroys existing pod entities and respawns pods at their previous positions according to current save data. |
| `fn Pl0000::spawn_flight_unit(&mut self, _scene: &mut Scene<'_>)` | Spawns (or reuses a pending) flight unit on this character, binds rider/weapons/hitboxes, and sends the unit-get-on signal. |
| `fn Pl0000::reassemble_meshes(&mut self)` | Recomputes mesh visibility across body, outfit, skirt, wig, and accessory parts from current outfit and break state. |
| `fn Pl0000::sync_accessory_spawn(&mut self, _scene: &mut Scene<'_>)` | Destroys any current face-mask accessory entity and spawns the accessory matching `accessory_id`. |
| `fn Pl0000::sync_eyemask_visibility(&mut self)` | Synchronizes `Eyemask` and `Eyelash` mesh visibility on 2B and 9S from `m_bRenderEyemask` and equipped accessory state. |
| `fn Pl0000::is_equipped_combat_bracer(&self) -> bool` | Whether the currently selected weapon slot holds a combat bracer. |
| `fn Pl0000::is_equipped_small_sword(&self) -> bool` | Whether the currently selected weapon slot holds a small sword. |
| `fn Pl0000::is_equipped_spear(&self) -> bool` | Whether the currently selected weapon slot holds a spear. |
| `fn Pl0000::has_limit_action(&self, mask: LimitAction) -> bool` | Whether any action restriction bit in `mask` is currently active on this character. |
| `fn BehaviorFishingArea::cast_direction(&self) -> cVec3` | World-space direction vector used when casting into this fishing area. |

## `nierbindings::gameext::player::player_damage`

Damage a playable character takes.

Source: [player_damage.rs](../../../../nams/nierbindings/src/gameext/player/player_damage.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::damage_taken(&mut self, _scene: &Scene<'_>, damage: i32, damage_scale: f32, melee: bool) -> i32` | Health points this character would lose to a hit of `damage`, after its level's defence, `damage_scale`, the melee or ranged defence chip and buff picked by `melee`, the difficulty and berserk; 0 while it cannot be damaged, and a `damage` below 1 comes back unchanged. |
| `fn Pl0000::heal_with_feedback(&mut self, _scene: &mut Scene<'_>, heal_amount: i32)` | Restores `heal_amount` health clamped to max health, shows the recovery popup, and plays the full-heal effect on reaching max health; no-op while dead. |
| `fn Pl0000::apply_direct_damage(&mut self, _scene: &mut Scene<'_>, damage: u32, non_lethal: bool)` | Subtracts `damage` directly from health bypassing defence and chips, clamping to 1 when `non_lethal` is true (or in training/nonlethal virus mode), and updates damage HUD popups. |
| `fn Pl0000::trigger_virus_damage(&mut self, _scene: &mut Scene<'_>)` | Forces dismount if riding, switches into the logic-virus damage stumble state, and plays its spark effect and sound. |
| `fn Pl0000::heal_hp_with_popup(&mut self, _scene: &mut Scene<'_>, heal_amount: i32)` | Restores `heal_amount` health clamped to max health and shows the recovery number popup without heal VFX; no-op while dead. |
| `fn Pl0000::restore_hp(&mut self, _scene: &mut Scene<'_>, amount: i32)` | Restores positive `amount` health clamped to max health and emits the heal particle effect without a recovery popup; no-op while dead. |

## `nierbindings::gameext::player::player_death`

The player's death and the death sequence after it.

Source: [player_death.rs](../../../../nams/nierbindings/src/gameext/player/player_death.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::is_dying(&self) -> bool` | Whether this character is in one of its death states, on foot or in a flight unit. |
| `fn Pl0000::start_death(&mut self) -> bool` | Kills this character as an instant-death hit does: health 0 and the death animation, after which the controlled character starts the death sequence unless a scene flag holds it back; false and nothing changes while it is already dying. |
| `fn Pl0000::corpse_repair_triggered(&self) -> bool` | Whether a corpse repair interaction has been triggered on this character. |
| `struct PlayerDeathRef` | Read view of the death sequence, valid while the scene token is borrowed. |
| `fn PlayerDeathRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the death sequence for reading on the scene thread. |
| `fn PlayerDeathRef::step(self) -> PlayerDeathStep` | Step the death sequence is at, `PlayerDeathStep::None` while none runs. |
| `fn PlayerDeathRef::is_running(self) -> bool` | Whether a death sequence runs, from its start until its last step has finished. |
| `fn PlayerDeathRef::is_death_screen_up(self) -> bool` | Whether the death screen with the death messages is up; it shows only on the continue route after a death that recorded a body. |
| `fn PlayerDeathRef::is_game_over_screen_up(self) -> bool` | Whether the game-over screen runs, the route some scenes take instead of the continue. |
| `struct PlayerDeathMut` | Write view of the death sequence, valid while the scene token is borrowed exclusively. |
| `fn PlayerDeathMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the death sequence for changes on the scene thread. |
| `fn PlayerDeathMut::as_ref(&self) -> PlayerDeathRef<'_>` | A read view that cannot outlive this write view. |
| `fn PlayerDeathMut::start(&mut self) -> bool` | Starts the death sequence without killing anyone: the world stops, then by scene the last continue point reloads and a death is counted, the game-over screen opens, a bad ending plays or the title returns; false and nothing changes while one runs. |
| `fn start_death_sequence(_scene: &mut Scene<'_>)` | Starts the death sequence unconditionally on the scene thread. |

## `nierbindings::gameext::player::player_lock_on`

A playable character's lock-on target.

Source: [player_lock_on.rs](../../../../nams/nierbindings/src/gameext/player/player_lock_on.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::lock_on_target(&self) -> Option<EntityHandle>` | The entity this character holds a lock-on on, `None` without a lock or once that entity is gone. |
| `fn Pl0000::has_active_lock_on_target(&self) -> bool` | Whether this character has an active lock-on, missile-lock hold, or hijacked-enemy lock-on target. |
| `fn Pl0000::lock_on_to(&mut self, mut target: EntityHandle) -> bool` | Locks onto `target` as a toggled lock-on that the next short lock-on press releases; false without a change when `target` is this character, gone, hacked or not targetable, and the lock-on update drops it on hard difficulty and above, in some modes such as fishing, or once the target dies, leaves lock range (50 m for most targets) or stays out of sight for 2 seconds. |
| `fn Pl0000::release_lock_on(&mut self)` | Drops the lock-on target at once; a lock-on press seen by this character's next lock-on update starts a new target search. |
| `fn Pl0000::find_lockon_fallback(&mut self, _scene: &Scene<'_>, cone_angle: f32, max_distance: f32, excluded: &[EntityHandle], use_facing_dir: bool, check_line_of_sight: bool) -> Option<EntityHandle>` | Searches the auto-lockon list for the best target within `cone_angle` radians and `max_distance` metres, optionally excluding `excluded` entities and using character facing instead of camera forward. |
| `fn Pl0000::select_auto_lockon_target(&mut self, _scene: &Scene<'_>, lockon_mode: i32) -> Option<EntityHandle>` | Selects the auto-lockon target for `lockon_mode`, prioritizing active flight-orbit boss and manual lock-on handles before searching nearby targets. |
| `fn Pl0000::lock_on_to_entity(&mut self, _scene: &mut Scene<'_>, mut target: EntityHandle)` | Locks onto `target` unconditionally without checking targetability or hacking state. |
| `fn Pl0000::set_custom_lockon_override_pos(&mut self, mut pos: cVec3)` | Sets a temporary 2-frame custom lock-on override position on this character's lock-on extension. |

## `nierbindings::gameext::player::player_movement`

Velocity, gravity and ground contact of a playable character.

Source: [player_movement.rs](../../../../nams/nierbindings/src/gameext/player/player_movement.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::velocity(&self) -> cVec3` | Velocity in world units per 60 fps frame at time scale 1, gravity-aligned with y up; the physics step moves the player by it each update. |
| `fn Pl0000::set_velocity(&mut self, velocity: cVec3)` | Sets the velocity in world units per 60 fps frame at time scale 1, gravity-aligned with y up; movement states also write it, so the running one can overwrite it before the physics step. |
| `fn Pl0000::time_scale(&self) -> f32` | Time scale of this update as a multiplier, 1.0 for one 60 fps frame, refreshed from the entity's time scale twice per update, before and after the attack speed is applied. |
| `fn Pl0000::pre_physics_velocity_y(&self) -> f32` | Vertical velocity in world units per frame the movement state left this update, before gravity; on a landing frame it is the impact speed the landing state reads one frame later, -0.5 or below plays the hard landing. |
| `fn Pl0000::block_velocity_this_frame(&mut self)` | Zeroes the velocity in this update's physics step, drops the ground snap distance to 0 unless a later override raises it and skips the fall clamp on steep ground; cleared at the start of every update, so call it each frame from inside a movement state. |
| `fn Pl0000::gravity(&self) -> f32` | Gravity of this update in world units per frame per frame, 0.01 unless the running movement state changed it. |
| `fn Pl0000::set_gravity_this_frame(&mut self, gravity: f32)` | Sets the gravity of this update's physics step in world units per frame per frame; reset to 0.01 at the start of every update before the movement states run, so set it each frame from inside a movement state. |
| `fn Pl0000::is_ground_collision_ready(&self) -> bool` | Whether gravity and ground contact run for the player this update: the high-resolution grid at its position is ready, it is attached to another entity, it is in the bunker or one unnamed scene flag is set; while false the velocity is not applied and the ground step is skipped. |
| `fn Pl0000::ground_lock_frames(&self) -> f32` | 60 fps frames left in which the player is kept on the ground after a warp, counted down by the time scale. |
| `fn Pl0000::lock_to_ground_for(&mut self, frames: f32)` | Keeps the player on the ground for `frames` 60 fps frames, clamped at zero and counted down by the time scale: the velocity is zeroed, the ground snap reaches 1 world unit, the jump count resets and falling is not detected. |
| `fn Pl0000::ground_entity(&self) -> Option<EntityHandle>` | The entity the player stands on, `None` in the air or when none was recorded; stepping from it onto ground without an entity keeps it, so it can name an entity the player has left. |
| `fn Pl0000::conveyor_velocity(&self) -> cVec3` | Belt conveyor motion in world units per second added to the position with the time scale; nonzero only while the entity stood on is a belt conveyor, and still applied in the air until a second jump or a light attack clears that entity. |
| `fn Pl0000::prev_position(&self) -> cVec3` | World position at the start of this update, copied in every pre-update; the physics and collision steps sweep from it to the current position. |
| `fn Pl0000::frame_displacement(&self) -> cVec3` | World motion in world units between the previous pre-update and this one, root motion and platforms included. |
| `fn Pl0000::steer_air_velocity(&mut self, speed: f32, along_facing: bool, fast_blend: bool)` | Steers the x and z velocity toward `speed` world units per frame along the input direction, keeping 0.9 of the old x and z per call or 0.5 with `fast_blend`; `along_facing` follows the model facing and sets x and z directly, and without it blocked or weak input decays x and z by 0.93 per call, not time-scaled. |
| `fn Pl0000::air_dash_used(&self) -> bool` | Whether the single air dash has already been spent since leaving the ground. |
| `fn Pl0000::set_air_dash_used(&mut self, used: bool)` | Sets whether the air dash has already been spent. |
| `fn Pl0000::dash_direction(&self) -> i32` | Direction index of the active dash. |
| `fn Pl0000::is_pod_glide_blocked(&self) -> bool` | Whether pod gliding is currently blocked. |
| `fn Pl0000::set_pod_glide_blocked(&mut self, blocked: bool)` | Allows or blocks pod gliding. |
| `fn Pl0000::is_on_steep_slope(&self) -> bool` | Whether the character is standing on a steep slope. |
| `fn Pl0000::has_horizontal_wall_hit(&self) -> bool` | Whether a horizontal wall collision occurred this update. |
| `fn Pl0000::wall_hit_normal(&self) -> cVec3` | Surface normal of the last horizontal wall collision. |
| `fn Pl0000::wall_hit_pos(&self) -> cVec3` | World position of the last horizontal wall collision contact. |
| `fn Pl0000::head_look_at_target(&self) -> cVec3` | World-space target position tracked by the character's head look-at controller. |
| `fn Pl0000::flight_boost_vel_offset(&self) -> cVec3` | Velocity offset applied during a flight-unit boost impulse. |
| `fn Pl0000::behind_free_shooting_anchor_pos(&self) -> cVec3` | World anchor position tracked while in behind-the-back free shooting mode. |
| `fn Pl0000::shmup_bezier_progress(&self) -> f32` | Normalized progress along the active shooting-section bezier path. |
| `fn Pl0000::shmup_aim_yaw(&self) -> f32` | Aim yaw angle in radians during shooting sections. |
| `fn Pl0000::shmup_knockback_vel(&self) -> cVec3` | Knockback velocity vector applied during shooting sections. |
| `fn Pl0000::shmup_boss_handle(&self) -> Option<EntityHandle>` | Handle of the active shooting-section boss entity, or `None` when unset. |
| `fn Pl0000::ground_contact_normal(&self) -> cVec3` | Surface normal of the current ground contact. |
| `fn Pl0000::latest_ground_pos(&self) -> cVec3` | World position of the character's most recent grounded contact. |
| `fn Pl0000::void_fall_respawn_timer(&self) -> f32` | Accumulated timer in seconds spent falling out of bounds toward void respawn. |
| `fn Pl0000::sprint_speed(&self) -> f32` | Current sprint speed parameter. |
| `fn Pl0000::set_sprint_speed(&mut self, speed: f32)` | Sets the sprint speed parameter, clamped at zero. |
| `fn Pl0000::is_footprint_suppressed(&self) -> bool` | Whether the character's current state suppresses recording trail footprints. |
| `fn Pl0000::recover_and_reset_position(&mut self, pos: cVec3) -> bool` | Recovers the character to ground near `pos`, relocating weapons and pod, applying non-lethal fall damage, and granting brief invulnerability; false when `pos` is not finite. |
| `fn Pl0000::partner_nav_anchor_pos(&self) -> Option<cVec3>` | World position of this character's partner navigation anchor when active, or `None` when inactive. |
| `fn Pl0000::set_leader_player_handle(&mut self, mut handle: EntityHandle)` | Sets the leader player handle followed by this character. |
| `fn Pl0000::set_artillery_handle(&mut self, mut handle: EntityHandle)` | Assigns the nearby artillery handle and refreshes its reach timer to 0.2 seconds. |
| `fn Pl0000::touches_ground(&self) -> bool` | Whether the character is touching the ground. |
| `fn Pl0000::jump_count(&self) -> i32` | Number of jumps performed since leaving the ground. |
| `fn Pl0000::set_jump_count(&mut self, count: i32)` | Sets the number of jumps performed since leaving the ground. |
| `fn Pl0000::jump_timer(&self) -> f32` | Elapsed jump timer in seconds. |
| `fn Pl0000::is_sprinting(&self) -> bool` | Whether the character is currently sprinting. |
| `fn Pl0000::is_dashing(&self) -> bool` | Whether the character is currently dashing. |
| `fn Pl0000::level(&self) -> i32` | Character level cached on this player. |
| `fn Pl0000::is_noclip(&self) -> bool` | Whether noclip collision bypass including ground is active. |
| `fn Pl0000::set_noclip(&mut self, enabled: bool, duration: f32)` | Enables or disables noclip collision bypass with a timer duration in seconds. |
| `fn Pl0000::air_move_velocity(&self) -> cVec3` | Airborne movement velocity vector. |
| `fn Pl0000::check_is_falling(&mut self) -> bool` | Transitions to the fall animation state when airborne without ground lock, returning whether falling began. |
| `fn Pl0000::set_elevator_ride_target(&mut self, elevator: Option<&mut Entity>, bone_id: i32, mut offset: cVec3)` | Sets the elevator ride target entity, bone index, and local offset on this character and active companions. |
| `fn Pl0000::start_enter_transporter(&mut self, transporter: &mut Entity)` | Enters the transporter arrival animation state bound to `transporter`. |
| `fn Pl0000::start_leave_transporter(&mut self, anim_name: &str, step_count: i32, blend_time: f32) -> bool` | Starts the transporter exit animation state; false when `anim_name` exceeds 4 bytes, contains NUL, or `blend_time` is not finite. |

## `nierbindings::gameext::player::player_pickup`

The player picking up items.

Source: [player_pickup.rs](../../../../nams/nierbindings/src/gameext/player/player_pickup.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::start_pickup(&mut self, item: &mut Entity)` | Starts picking up `item`: links it and enters the pick-up state, a separate one for an `it0020`; while riding, an effect plays on the player and a set or drop item enters its picked-up state at once instead; nothing happens for a dead player or an entity without an item behavior; can step the main RNG. |

## `nierbindings::gameext::player::player_pod_programs`

Pod program presses, casts and cooldowns of playable characters.

Source: [player_pod_programs.rs](../../../../nams/nierbindings/src/gameext/player/player_pod_programs.rs)

| Item | What it does |
| --- | --- |
| `struct PodProgramCooldown` | Program cooldown of one pod; the pod is ready while the length is 0 or the time left is 0. |
| `fn Pl0000::pod_cooldown(&self, pod: EPod) -> Option<PodProgramCooldown>` | Program cooldown of `pod`, `None` for a pod outside the three; the time left counts down in seconds scaled by the character's time scale, twice as fast while the cooldown reduction runs, and only while the character is under player control, and the flight unit missile attack starts it as well as pod programs. |
| `fn Pl0000::set_pod_cooldown_remaining(&mut self, pod: EPod, seconds: f32)` | Sets the seconds left, at least 0, on the program cooldown of `pod`; no-op for a pod outside the three, and a pod whose cooldown length is 0 stays ready whatever is left. |
| `fn Pl0000::clear_pod_cooldowns(&mut self)` | Ends the program cooldown of all three pods, setting its length and the time left to 0. |
| `fn Pl0000::shorten_pod_cooldowns(&mut self)` | Takes 0.25 seconds, down to 0, off the time left on every pod's program cooldown and on an unused fourth one; does nothing while the character's resource lock is not initialized. |
| `fn Pl0000::start_pod_program_cooldown(&mut self, program: EPodProgram, charge_level: i32)` | Starts the cooldown of `program` at `charge_level`, clamped to 0..=2, on the active pod, from level 1 also on the next pod and at level 2 on all three; it lasts the program's skill effect duration, half again as long at level 1 and twice as long at level 2, less the capped Fast Cooldown chip share, and the call also requests movement tutorial 12 and, unless `program` is the Scanner, counts one pod program use. |
| `fn Pl0000::pod_program_used_in_air(&self) -> bool` | Whether a pod program was cast since the character last touched the ground, which makes pod programs unavailable; the cast states of all programs except Wave and the Scanner set it when the cast starts, also on the ground, and every update on the ground clears it, so it only lasts across updates in the air. |
| `fn Pl0000::set_pod_program_used_in_air(&mut self, used: bool)` | Sets or clears the one pod program per airtime lock; every update on the ground clears it again. |
| `fn Pl0000::pod_program_requested(&self) -> bool` | Whether a pod program press is latched; it stays set while the button is held, survives one update after the release and is then cleared, unless a cast, a cancel or a reset clears it first, and entering the generic cast state clears it. |
| `fn Pl0000::is_charging_pod_program(&self) -> bool` | Whether the latched pod program is charging and may be cast; a copy of the latched press taken each charge update, still set on the update the button is released, which is when the cast happens, covering the hold-to-scan phase for the Scanner, not refreshed on updates where the charge update exits early, and false while a released program still runs on the pod. |
| `fn Pl0000::requested_pod_program(&self) -> Option<EPodProgram>` | Program of the last pod program press, `None` before a press or once it is cleared; it is kept when the equipped program changes and after the cast, until the next press, a cancel, the hop to an empty pod after a cast, a release of the button before the cast, or a reset. |
| `fn Pl0000::cast_pod_program(&self) -> EPodProgram` | Program the generic pod program cast state casts, copied from the requested program when that state is entered. |
| `fn Pl0000::pod_program_locked_until_release(&self) -> bool` | Whether the pod program button is ignored until it is released, set when shooting starts while a program is held or when it is held while unavailable; cleared once the button is no longer held, for the Scanner also while it is held without shooting, and whenever pod program input is blocked by the pause, pod or player mode flags. |
| `fn Pl0000::pod_program_charge_effect_active(&self) -> bool` | Whether the pod program charge effect is playing. |
| `fn Pl0000::is_pod_program_unavailable(&mut self) -> bool` | Whether pod programs cannot be cast now because one was cast in the air or the active pod's cooldown runs; it does not check whether a program is equipped, whether the pod is disabled, or the release lock. |
| `fn Pl0000::try_cast_pod_program(&mut self) -> bool` | Casts the charging pod program and returns true, or returns false with no change while the program is not charging, the button is held, the release lock is set, pod programs are unavailable, the program is no longer the one equipped on the active pod, or the character's state forbids it. |
| `fn Pl0000::release_pod_program(&mut self, pod: &mut BehaviorFunnel, release_state: Option<AnimationState>)` | Fires the program `pod` charges: clears the press, starts the cooldown at `pod`'s charge level, ends the program on `pod` and on the other pods running one, and enters `release_state`, which `None` leaves unchanged; does nothing, leaving the press set and starting no cooldown, when the active pod slot holds no pod. |
| `fn Pl0000::cancel_pod_program_until_release(&mut self)` | Cancels the pod program press and ignores the button until it is released: stops the charge effect and clears the press when one is latched, then ends the running program, unless it is already ending, and resets the charge on all three pods. |
| `fn Pl0000::cancel_pod_program(&mut self)` | Cancels the pod program press without blocking the button: stops the charge effect and clears the press when one is latched, then ends the running program, unless it is already ending, and resets the charge on all three pods. |
| `fn Pl0000::stop_pod_program_charge_effect(&mut self)` | Fades out the pod program charge effect and plays its end effect; no effect when the charge effect is no longer playing, and then its emitted mark stays set and blocks the next charge effect until a reset. |

## `nierbindings::gameext::player::player_status`

Status abnormalities of a playable character.

Source: [player_status.rs](../../../../nams/nierbindings/src/gameext/player/player_status.rs)

| Item | What it does |
| --- | --- |
| `struct StateAbnormality` | One status abnormality the player has. |
| `fn Pl0000::state_abnormalities(&self) -> impl Iterator<Item = StateAbnormality> + '_` | Abnormalities the player has, read from its 34 slots; free slots are skipped. |
| `fn Pl0000::has_state_abnormality(&mut self, id: i32) -> bool` | Whether the player has abnormality `id`; with `id` 0 it reports whether a slot is free. |
| `fn Pl0000::add_state_abnormality(&mut self, id: i32, duration_secs: f32)` | Gives the player abnormality `id` for `duration_secs` seconds, at least 0, with its start effect; no-op while `id` is present, so its time is not refreshed, a visual, music or sound id first clears its whole group and sets the zone cooldown to 120 frames, control ids 13 to 19 get no group clear and no start effect, and ids 9 and 30 get their 8-bit music from the per-frame tick. |
| `fn Pl0000::inflict_random_state_abnormality(&mut self)` | Gives the player one random abnormality for 30 seconds and sends the abnormality hap signal, even when the picked id is already present; no-op at health 0 or below or without player control, and it draws twice from the shared random generator, never the per-character one. |
| `fn Pl0000::add_random_drug_sfx_distortion(&mut self)` | Gives the player one of three drug sound distortions at random for 30 seconds; no-op when the picked one is present, otherwise it first clears the sound group, so only one runs at a time, and it draws once from the shared random generator, never the per-character one. |
| `fn Pl0000::is_bgm_8bit_active(&self) -> bool` | Whether the 8-bit music filter is on; the per-frame tick switches it off while a pod appearance flag is set, so it can be off with abnormality 9 present. |
| `fn Pl0000::abnormality_zone_cooldown_frames(&self) -> f32` | Frames at 60 fps before an abnormality area can apply abnormalities again, counted down by the time scale; every cure, the expiry of a visual, music or sound abnormality and the group clear on add set it to 120, the expiry of control ids 13 to 19 does not. |
| `fn Pl0000::set_abnormality_zone_cooldown_frames(&mut self, frames: f32)` | Sets the frames at 60 fps, at least 0, before an abnormality area can apply abnormalities again; the next abnormality clear sets it to 120. |
| `fn Pl0000::is_in_abnormality_zone(&self) -> bool` | Whether the player stood inside an abnormality area at the last zone check, which runs only at health above 0, under player control and with the zone cooldown run out; otherwise it keeps its last value, even after the player has left the area. |
| `fn Pl0000::clear_all_abnormalities(&mut self)` | Clears all active visual, control, music, and sound abnormalities and resets the zone cooldown. |
| `fn Pl0000::add_player_gauge(&mut self, delta: f32)` | Adds `delta` to the player gauge clamped between zero and maximum, resetting regen delay on negative deltas. |

## `nierbindings::gameext::player::playerext`

`Pl0000`: a playable character.

Source: [playerext.rs](../../../../nams/nierbindings/src/gameext/player/playerext.rs)

| Item | What it does |
| --- | --- |
| `fn controlled_character_type() -> crate::bindings::Hw::SaveData::PlayerCharacterType` | Returns the `PlayerCharacterType` of the currently controlled player. |
| `fn eObj::is_a2(self) -> bool` | True for BOTH A2 variants (pl0100, pl0101) |
| `const fn eObj::is_9s(self) -> bool` | True for BOTH 9s variants (pl0200, pl0203) |
| `const fn eObj::is_2b(self) -> bool` | True only for `pl0000`, not for the other `pl000x` ids. |
| `fn eObj::is_playable_character(self) -> bool` | Whether this object id is one of the playable character models (2B, A2, or 9S). |
| `fn eObj::spawn_as(self, ctor_name: &str) -> Option<&'static mut crate::bindings::cModel::Behavior::Entity>` | Spawns an entity with this eObj as the model index and the given constructor name. |
| `fn ParticleTargetInfo::new() -> Self` | Creates a zeroed and ctor-initialized ParticleTargetInfo. |
| `fn ParticleTargetInfo::from_player(pl: &mut Pl0000) -> Self` | Populates this info from a player (body, weapons, wig, accessory). |
| `fn ParticleTargetInfo::for_socket(entity: &mut Entity, socket: &mut ParticleSocket) -> Self` | A fresh target info whose only target is `entity` and whose particle socket is `socket`. |
| `fn ParticleTargetInfo::with_active(mut self, active: bool) -> Self` |  |
| `fn ParticleTargetInfo::set_socket(&mut self, socket: &mut ParticleSocket)` | Sets the particle socket. |
| `fn ParticleTargetInfo::set_tag(&mut self, tag: i32)` | Sets the tag integer assigned to effects emitted from this target info. |
| `fn ParticleTargetInfo::with_tag(mut self, tag: i32) -> Self` | Returns this target info with `tag` assigned for subsequent emits. |
| `fn ParticleTargetInfo::set_target_pos(&mut self, pos: &mut cVec4)` | Sets the position the emitted effects are moved by. They keep reading it from `pos` while they live, so `pos` has to outlive them: pass a field of the owner, not a local copy. |
| `fn ParticleTargetInfo::set_active(&mut self, enabled: bool)` | Sets whether this particle info is active. |
| `fn ParticleTargetInfo::assign_target(&mut self, entity: *mut crate::bindings::cModel::Behavior::Entity, slot: u8)` | Assigns an entity as a target on this PTI. |
| `fn ParticleTargetInfo::assign_target_obj(&mut self, obj: &mut cObj, slot: u8)` | Assigns the entity owned by `obj` as a target on this particle target info. |
| `fn ParticleTargetInfo::emit(&mut self, model: eObj, particle_id: i32)` | Emits via ModelIndex::EmitParticle (used by dodge, combat effects). |
| `fn ParticleTargetInfo::emit_targeted(&mut self, particle_id: i32)` | Emits via the EffectContainerId path (used by mirage, specials, etc.). This is distinct from `emit()` which uses ModelIndex::EmitParticle. |
| `fn ParticleTargetInfo::emit_for(&mut self, mut target: EffectContainerId, particle_id: i32)` | Emits `particle_id` from the resource registered for `target`. |
| `fn ParticleTargetInfo::emit_to_targets(&mut self, container: &mut EffectContainerId, effect_no: i32, emit_matrix: &mut Matrix4x4f) -> i32` | Emits `effect_no` from `container` at `emit_matrix` onto all targets registered in `self`. |
| `fn ParticleTargetInfo::emit_for_at(&mut self, mut target: EffectContainerId, particle_id: i32, offset: cVec3)` | `Self::emit_for` with the emitter moved by `offset` in the space it is attached to. |
| `fn ParticleTargetInfo::clear_targets(&mut self)` | Clears all target entities registered on this particle target info. |
| `fn ParticleTargetInfo::set_local_space_parts_no(&mut self, parts_no: i16)` | Sets the local-space bone or part index used when emitting effects. |
| `fn ParticleTargetInfo::set_esp_manager_type(&mut self, manager_type: EspManagerType)` | Selects which effect manager owns effects emitted from this target info. |
| `fn ParticleTargetInfo::with_esp_manager_type(mut self, manager_type: EspManagerType) -> Self` | Returns this target info with `manager_type` selected for subsequent emits. |
| `fn ParticleTargetInfo::set_scale(&mut self, scale: f32)` | Sets the uniform scale multiplier applied to emitted effects. |
| `fn ParticleTargetInfo::set_emit_flags(&mut self, mut flags: EspEmitFlags)` | Sets the emission flags applied to effects emitted from this target info. |
| `fn ParticleTargetInfo::emit_with_matrix(&mut self, mut container: EffectContainerId, effect_id: i32, transform: &Matrix4x4f)` | Emits `effect_id` from `container` placed by `transform` using this target info. |
| `fn count_tutorial_frame(id: i32)` | Counts this frame towards the tutorials with the id `id` while tutorials run: the time their action has been done grows by one frame. The id 0x18 runs its own update instead. |
| `fn Pl0000::set_tutorial_actions_done(&mut self, actions: u32)` | Adds the bits of `actions` to the tutorial actions this character has done. |
| `fn Pl0000::weapon_attack_combo(&mut self, slot: usize) -> Option<&ExAtkCombo>` | The combo data of the weapon in slot `slot` (0..5), or the character's own combo data for that slot when the slot holds no weapon or the weapon carries none; `None` for slot 5 or more. |
| `fn Pl0000::weapon_attack_combo_mut(&mut self, slot: usize) -> Option<&mut ExAtkCombo>` | The combo data of the weapon in slot `slot` (0..5) for changes, or the character's own combo data for that slot when the slot holds no weapon or the weapon carries none; `None` for slot 5 or more. |
| `fn Pl0000::current_weapon_attack_combo(&mut self) -> Option<&mut ExAtkCombo>` | `Self::weapon_attack_combo_mut` for the current weapon slot; `None` while the current slot index is negative or 5 or more. |
| `fn Pl0000::lock_on_animation_speed(&mut self) -> f32` | Factor from 0.1 to 1 that grows with the distance to the lock-on point of the character's attack target; 1 without an attack target or when the target carries no lock-on data. |
| `fn Pl0000::base_attack(&mut self) -> i32` | The attack stat of the character's level table row for its current level, the level clamped to the rows the table holds. |
| `fn Pl0000::is_weakened(&mut self) -> bool` | True while an A2 break state or the weak break flag is set, the weak phase has time left, or the character is exhausted. |
| `fn Pl0000::set_melee_attack_multiplier(&mut self, multiplier: f32, duration: f32)` | Multiplies the character's melee attack by `multiplier` for `duration` seconds of its time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control. |
| `fn Pl0000::set_ranged_attack_multiplier(&mut self, multiplier: f32, duration: f32)` | Multiplies the character's ranged attack by `multiplier` for `duration` seconds of its time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control. |
| `fn Pl0000::set_melee_defense_multiplier(&mut self, multiplier: f32, duration: f32)` | Removes the fraction `multiplier` of the damage of melee hits taken (0.5 halves it) for `duration` seconds of the character's time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control. |
| `fn Pl0000::set_ranged_defense_multiplier(&mut self, multiplier: f32, duration: f32)` | Removes the fraction `multiplier` of the damage of ranged hits taken (0.5 halves it) for `duration` seconds of the character's time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control. |
| `fn Pl0000::set_movement_speed_multiplier(&mut self, multiplier: f32, duration: f32)` | Makes `multiplier` the character's movement speed factor in place of its usual one for `duration` seconds of its time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control. |
| `fn Pl0000::set_gold_multiplier(&mut self, multiplier: f32, duration: f32)` | Multiplies the money from item drops and rewards by `multiplier`, rounded, for `duration` seconds of the character's time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control. |
| `fn Pl0000::set_cooldown_reduction(&mut self, reduction: f32, duration: f32)` |  |
| `fn Pl0000::set_stagger_immunity(&mut self, duration: f32)` | Runs the timed stagger immunity for `duration` seconds of the character's time, replacing a running one, and plays its buff effect unless a buff or cure effect played in the last 10 frames; the time runs down only while the character is under player control. |
| `fn Pl0000::is_melee_attack_buff_active(&mut self) -> bool` | Whether the timed melee attack multiplier still has time left. |
| `fn Pl0000::is_ranged_attack_buff_active(&mut self) -> bool` | Whether the timed ranged attack multiplier still has time left. |
| `fn Pl0000::is_melee_defense_buff_active(&mut self) -> bool` | Whether the timed melee defense multiplier still has time left. |
| `fn Pl0000::is_ranged_defense_buff_active(&mut self) -> bool` | Whether the timed ranged defense multiplier still has time left. |
| `fn Pl0000::is_cooldown_reduction_active(&mut self) -> bool` | Whether the timed cooldown reduction still has time left. |
| `fn Pl0000::is_stagger_immune(&mut self) -> bool` | Whether the timed stagger immunity still has time left. |
| `fn Pl0000::is_movement_speed_buff_active(&mut self) -> bool` | Whether the timed movement speed multiplier still has time left. |
| `fn Pl0000::is_gold_buff_active(&mut self) -> bool` | Whether the timed gold multiplier still has time left. |
| `fn Pl0000::melee_attack_buff_multiplier(&mut self) -> f32` | Melee attack factor the timed multiplier applies right now, 1.0 while it has no time left. |
| `fn Pl0000::ranged_attack_buff_multiplier(&mut self) -> f32` | Ranged attack factor the timed multiplier applies right now, 1.0 while it has no time left. |
| `fn Pl0000::is_auto_chips_buff_active(&mut self) -> bool` | Whether the auto-chips buff has time left; it makes every auto chip act as equipped. |
| `fn Pl0000::set_auto_chips_buff(&mut self, seconds: f32)` | Runs the auto-chips buff for `seconds`, clamped at zero; zero ends it. |
| `fn Pl0000::auto_chips_buff_duration(&self) -> f32` | Length in seconds the auto-chips buff was last set to. |
| `fn Pl0000::auto_chips_buff_remaining(&self) -> f32` | Remaining seconds of the auto-chips buff. |
| `fn Pl0000::clear_item_buffs(&mut self)` | Destroys all active item buff effects and clears all twelve item buff durations and timers. |
| `fn Pl0000::melee_attack_buff_duration(&self) -> f32` | Length in seconds the melee attack buff was last set to. |
| `fn Pl0000::melee_attack_buff_remaining(&self) -> f32` | Remaining seconds of the melee attack buff. |
| `fn Pl0000::ranged_attack_buff_duration(&self) -> f32` | Length in seconds the ranged attack buff was last set to. |
| `fn Pl0000::ranged_attack_buff_remaining(&self) -> f32` | Remaining seconds of the ranged attack buff. |
| `fn Pl0000::melee_defense_buff_duration(&self) -> f32` | Length in seconds the melee defense buff was last set to. |
| `fn Pl0000::melee_defense_buff_remaining(&self) -> f32` | Remaining seconds of the melee defense buff. |
| `fn Pl0000::ranged_defense_buff_duration(&self) -> f32` | Length in seconds the ranged defense buff was last set to. |
| `fn Pl0000::ranged_defense_buff_remaining(&self) -> f32` | Remaining seconds of the ranged defense buff. |
| `fn Pl0000::cooldown_reduction_duration(&self) -> f32` | Length in seconds the pod cooldown reduction buff was last set to. |
| `fn Pl0000::cooldown_reduction_remaining(&self) -> f32` | Remaining seconds of the pod cooldown reduction buff. |
| `fn Pl0000::stagger_immunity_duration(&self) -> f32` | Length in seconds the stagger immunity buff was last set to. |
| `fn Pl0000::stagger_immunity_remaining(&self) -> f32` | Remaining seconds of the stagger immunity buff. |
| `fn Pl0000::movement_speed_buff_duration(&self) -> f32` | Length in seconds the movement speed buff was last set to. |
| `fn Pl0000::movement_speed_buff_remaining(&self) -> f32` | Remaining seconds of the movement speed buff. |
| `fn Pl0000::gold_buff_duration(&self) -> f32` | Length in seconds the gold multiplier buff was last set to. |
| `fn Pl0000::gold_buff_remaining(&self) -> f32` | Remaining seconds of the gold multiplier buff. |
| `fn Pl0000::e_drug_duration(&self) -> f32` | Length in seconds the E-Drug buff was last set to. |
| `fn Pl0000::e_drug_remaining(&self) -> f32` | Remaining seconds of the E-Drug buff. |
| `fn Pl0000::apply_e_drug(&mut self, duration: f32)` | Applies the E-Drug buff for `duration` seconds and emits its particle effect when its VFX cooldown allows. |
| `fn Pl0000::electric_immunity_duration(&self) -> f32` | Length in seconds the electricity immunity buff was last set to. |
| `fn Pl0000::electric_immunity_remaining(&self) -> f32` | Remaining seconds of the electricity immunity buff. |
| `fn Pl0000::cure_all_statuses(&mut self)` | Ends the visual (ids 1 to 5 and 20 to 26), control (13 to 19) and sound (10 to 12 and 31 to 33) status abnormalities and the music distortions, and plays the cure effect unless a buff or cure effect played in the last 10 frames. |
| `fn Pl0000::cure_mosaic_blindness(&mut self)` | Ends the visual status abnormalities (ids 1 to 5 and 20 to 26), resetting the screen filter and their particle effects, and plays the cure effect unless a buff or cure effect played in the last 10 frames. |
| `fn Pl0000::cure_control(&mut self)` | Ends the control status abnormalities (ids 13 to 19) and plays the cure effect unless a buff or cure effect played in the last 10 frames. |
| `fn Pl0000::cure_audio_abnormalities(&mut self)` | Ends the music distortions and the sound status abnormalities (ids 10 to 12 and 31 to 33), and plays the cure effect unless a buff or cure effect played in the last 10 frames. |
| `fn Pl0000::has_running_state_abnormality(&self) -> bool` | Whether one of this character's status abnormalities still has time left. |
| `fn Pl0000::chip_level(&mut self, chip: ChipId) -> Option<u32>` | Level of the highest equipped `chip`, 0 for +0 up to 8 for +8, counting the chips copied from a recovered body while they run; `None` without one, and 8 for `HijackBoost` and `AlienCells` while one global flag is set. |
| `fn Pl0000::has_chip(&mut self, chip: ChipId) -> bool` | Whether `Self::chip_level` finds a level for `chip`: it is equipped, among the running chips copied from a recovered body, or forced by the global flag. |
| `fn Pl0000::chip_bonus(&mut self, chip: ChipId) -> f32` | Effect value of every equipped `chip` and the matching chips copied from a recovered body while they run, summed from the chip skill table and limited to the value of one +8 chip; for `Resilience` the larger of the sum and that value. |
| `fn Pl0000::is_recovered_chips_active(&mut self) -> bool` | Whether the three chips copied from a recovered body count as equipped right now. |
| `fn Pl0000::recovered_chips_duration(&self) -> f32` | Length in seconds the chips copied from a recovered body were last granted for. |
| `fn Pl0000::recovered_chips_remaining(&self) -> f32` | Remaining seconds the chips copied from a recovered body stay equipped. |
| `fn Pl0000::attack_multiplier(&mut self) -> f32` |  |
| `fn Pl0000::has_max_level_type40_blade(&mut self) -> bool` | Whether one of the two weapons of the current weapon set is `wp0075` at weapon level 4; always false while the weapon set index is 2. |
| `fn Pl0000::is_electricity_immune(&mut self) -> bool` | Whether the timed electricity immunity still has time left; false when none was set. |
| `fn Pl0000::set_interaction_timeout(&mut self, duration: f32)` | Raises the uninteractable timer to `duration` 60 fps frames when it is lower, and clears it when `duration` is 0 or less; the player is uninteractable while the timer is above 0. |
| `fn Pl0000::flashlight_enabled(&self) -> bool` | Whether the character's pod flashlight is on, as the character records it. |
| `fn Pl0000::enable_flashlight(&mut self)` | Turns the flashlight of the character's current pod on; nothing happens while it is on already or the character has no pod. |
| `fn Pl0000::disable_flashlight(&mut self)` | Turns the flashlight of the character's current pod off; nothing happens while it is off or the character has no pod. |
| `fn Pl0000::flight_unit(&self) -> Option<&BehaviorFlightUnit>` | The flight unit the character holds by handle, `None` when it holds none or the unit is gone. |
| `fn Pl0000::flight_unit_mut(&mut self) -> Option<&mut BehaviorFlightUnit>` | The flight unit the character holds by handle, for changes; `None` in the same cases as `Self::flight_unit`. |
| `fn Pl0000::reset_flight_unit_attachments(&mut self) -> Option<&mut BehaviorFlightUnit>` |  |
| `fn Pl0000::is_uninteractable(&mut self) -> bool` | Whether events and grabs must leave the player alone right now. |
| `fn Pl0000::extend_uninteractable(&mut self, value: f32)` | Raises the uninteractable timer to `value` when it is lower; the player is uninteractable while the timer is above 0. |
| `fn Pl0000::uninteractable_timer(&self) -> f32` | Remaining uninteractable timer in 60 fps frames. |
| `fn Pl0000::set_uninteractable_timer(&mut self, frames: f32)` | Sets the uninteractable timer in 60 fps frames, clamped at zero. |
| `fn Pl0000::is_dodging(&self) -> bool` | Whether the character is in the dash animation state. |
| `fn Pl0000::is_perfect_evading(&self) -> bool` | Whether the character is in the perfect evade animation state. |
| `fn Pl0000::dash_cooldown(&self) -> f32` | Remaining dash cooldown in 60 fps frames before another dash can start. |
| `fn Pl0000::set_dash_cooldown(&mut self, frames: f32)` | Sets the dash cooldown in 60 fps frames, clamped at zero. |
| `fn Pl0000::dash_elapsed_secs(&self) -> f32` | Elapsed time in seconds spent in the current dash state. |
| `fn Pl0000::is_perfect_evade_ready(&self) -> bool` | Whether an incoming attack currently qualifies for a perfect evade this frame. |
| `fn Pl0000::suppress_perfect_evade_this_frame(&mut self)` | Prevents a perfect evade from triggering on this frame. |
| `fn Pl0000::suppress_dodge_this_frame(&mut self)` | Clears dash held, pressed, and buffered input for this frame. |
| `fn Pl0000::post_hit_invincible_frames(&self) -> f32` | 60 fps frames left in which every hit after a taken one is ignored; only the AutoChainDamage chip sets it. |
| `fn Pl0000::set_post_hit_invincible_frames(&mut self, frames: f32)` | Sets the 60 fps frames in which every hit is ignored, clamped at zero; only the AutoChainDamage chip sets it otherwise. |
| `fn Pl0000::shot_barrier_frames(&self) -> f32` | 60 fps frames left of the shot barrier, which blocks only hit types 0, 0x3c..0x42 and 0x5a. |
| `fn Pl0000::set_shot_barrier_frames(&mut self, frames: f32)` | Sets the shot barrier in 60 fps frames, clamped at zero; it blocks only hit types 0, 0x3c..0x42 and 0x5a. |
| `fn Pl0000::hit_barrier_frames(&self) -> f32` | 60 fps frames left of the hit barrier, which blocks every hit type but 0, 0x3c..0x42, 0x43, 0x59, 0x5a and 0x5d. |
| `fn Pl0000::set_hit_barrier_frames(&mut self, frames: f32)` | Sets the hit barrier in 60 fps frames, clamped at zero; hit types 0, 0x3c..0x42, 0x43, 0x59, 0x5a and 0x5d pass it. |
| `fn Pl0000::hit_reaction_yaw(&self) -> f32` | Yaw in radians the current hit reaction turns the character to, towards where the hit came from. |
| `fn Pl0000::last_hit_dealer(&self) -> EntityHandle` | The entity that dealt the last hit taken, a character, a weapon or a bullet; empty when it no longer existed. |
| `fn Pl0000::last_hit(&self) -> Option<&cDmgHitWk>` | The record of the last hit taken, `None` until one is stored after the last continue. |
| `fn Pl0000::perfect_evade_dealer(&self) -> Option<EntityHandle>` | The entity whose attack last made a perfect evade available; it stays after the evade window closes. |
| `fn Pl0000::evade_sensor_hit(&mut self) -> Option<&cDmgHitWk>` | The first hit the evade volume caught, which decides perfect evades and auto dashes; no damage is applied from it. |
| `fn Pl0000::start_hit_stop(&mut self, frames: i32, scale: f32, delay: i32)` | Hit stop on the character and its weapons for `frames` at time scale `scale` after `delay` updates, both clamped at zero; delay 0 also cancels a queued one. |
| `fn Pl0000::pending_hit_stop(&self) -> Option<(i32, f32, i32)>` | The queued hit stop as (frames, time scale, updates left), `None` for an immediate one or none; the wait runs only while the character has an entity. |
| `fn Pl0000::cancel_pending_hit_stop(&mut self)` | Drops the queued hit stop before it starts; the wait runs only while the character has an entity. |
| `fn Pl0000::start_m_shield(&mut self, level: i32, seconds: f32)` | Raises the M shield without the pod program at charge level `level` (clamped to 0..=2) for `seconds` (clamped at zero). |
| `fn Pl0000::start_p_shield(&mut self, level: i32, seconds: f32)` | Raises the P shield without the pod program at charge level `level` (clamped to 0..=2) for `seconds` (clamped at zero). |
| `fn Pl0000::m_shield_level(&self) -> Option<i32>` | Pod charge level 0..=2 of the M shield, `None` while it is down. |
| `fn Pl0000::m_shield_remaining_secs(&self) -> f32` | Seconds left of the M shield. |
| `fn Pl0000::p_shield_level(&self) -> Option<i32>` | Pod charge level 0..=2 of the P shield, `None` while it is down. |
| `fn Pl0000::p_shield_remaining_secs(&self) -> f32` | Seconds left of the P shield. |
| `fn Pl0000::is_berserk_active(&self) -> bool` | Whether berserk mode is on, which only A2 enters; the flag alone does not stop the berserk loop sound. |
| `fn Pl0000::berserk_drain_timer(&self) -> f32` | 60 fps frames until the next berserk health drain; a berserk start keeps the value left before, 60 after a continue. |
| `fn Pl0000::set_berserk_drain_timer(&mut self, frames: f32)` | Sets the 60 fps frames until the next berserk health drain, clamped at zero; a berserk start does not reset it. |
| `fn Pl0000::self_destruct_progress(&self) -> f32` | Self-destruct charge as a fraction 0..=1, shared by the own self-destruct, the A2 berserk start and a hijacked machine's. |
| `fn Pl0000::self_destruct_cooldown(&self) -> f32` | 60 fps frames left of the self-destruct lock after a hijacked machine's; it counts down only while the input is released. |
| `fn Pl0000::set_self_destruct_cooldown(&mut self, frames: f32)` | Sets the self-destruct lock in 60 fps frames, clamped at zero; it counts down only while the input is released. |
| `fn Pl0000::is_charging_hijack_self_destruct(&self) -> bool` | Whether the self-destruct charge running now is a hijacked machine's. |
| `fn Pl0000::air_self_destruct_count(&self) -> i32` | Self-destruct starts since the last ground contact; from 2 on, air attacks are blocked, and one A2 berserk start counts 2. |
| `fn Pl0000::is_exhausted(&self) -> bool` | Whether the character is exhausted after a self-destruct explosion or a berserk burn-out. |
| `fn Pl0000::exhausted_remaining_secs(&self) -> f32` | Seconds left of the exhaustion; it counts down only in the stagger-walk states. |
| `fn Pl0000::exhaust(&mut self, exhausted_secs: f32, weak_secs: f32)` | Exhausts the character for `exhausted_secs`, then weakens it for `weak_secs`, both clamped at zero and counted only in the stagger-walk states; the weak length is not cleared after use. |
| `fn Pl0000::weak_remaining_secs(&self) -> f32` | Seconds left of the weak phase shared by failed hacking, virus or weak mode and exhaustion; it counts down only in the stagger-walk states. |
| `fn Pl0000::set_weak_secs(&mut self, seconds: f32)` | Sets the weak phase shared by failed hacking, virus or weak mode and exhaustion in seconds, clamped at zero; it counts down only in the stagger-walk states. |
| `fn Pl0000::clear_self_destruct_weakness(&mut self)` | Clears the self-destruct charge, the exhaustion and the weak phase, also one from hacking or a virus, but not the A2 break states. |
| `fn Pl0000::is_taunting(&self) -> bool` | Whether the taunt state ran this frame; the taunt state sets it each frame and every update clears it. |
| `fn Pl0000::light_attack_hold_secs(&self) -> f32` | Seconds the light attack input has been held, the trigger of the A2 taunt; it follows the swapped attack buttons setting. |
| `fn Pl0000::is_pod_firing(&self) -> bool` | Whether pod fire input is active and not blocked by the shoot block timer. |
| `fn Pl0000::shoot_block_timer(&self) -> f32` | Remaining shoot block timer in 60 fps frames. |
| `fn Pl0000::set_shoot_block_timer(&mut self, frames: f32)` | Sets the shoot block timer in 60 fps frames, clamped at zero. |
| `fn Pl0000::suppress_pod_fire_this_frame(&mut self)` | Clears pod fire held, pressed, and buffered input for this frame without affecting pod programs. |
| `fn Pl0000::hold_scripted_state(&mut self)` | Writes what the vanilla scripted player states write every frame they run: the hit flags are kept, only act events below 9 run, and shooting stays blocked. The player's update clears the first two every frame. |
| `fn Pl0000::grab_hit_frame(&self) -> bool` | Whether the playing clip marks this frame as the hit the vanilla grab states apply their damage on. |
| `fn Pl0000::commit_health(&mut self)` | Makes the health the last damage left the current one, as the vanilla grab states do right after applying a hit. |
| `fn Pl0000::mesh_info(&mut self) -> &mut crate::bindings::cModel::cModelWork::cMesh2Info` | The mesh info of the character's model, which holds its meshes. |
| `fn Pl0000::obj_id(&self) -> eObj` | The object id the character was created as, such as `pl0000`, `pl0100` or `pl0200`. |
| `fn Pl0000::weapon_type(&mut self) -> usize` | Current weapon type index. |
| `fn Pl0000::weapon(&mut self, slot: usize) -> Option<&mut BehaviorWeapon>` | The weapon in slot `slot` (0..5), `None` for slot 5 or more, an empty slot, or a weapon that is gone or not a weapon. |
| `fn Pl0000::weapon_ref(&self, slot: usize) -> Option<&BehaviorWeapon>` | Read-only weapon in slot `slot` (0..5), or `None` when out of range or absent. |
| `fn Pl0000::wp_parent(&mut self, slot: usize) -> Option<&mut BehaviorWpParent>` | The player's `BehaviorWpParent` for `slot` — `wp_parent_handle_arr_5` is the weapon-parent analogue of `Self::weapon`'s `weapon_handle_arr_5` (same 5-slot layout). RTTI-checked and null-/stale-handle-safe. |
| `fn Pl0000::cur_weapon(&mut self) -> Option<&mut BehaviorWeapon>` | `Self::weapon` for the current weapon slot; `None` also while the current slot index is negative. |
| `fn Pl0000::equipped_weapon_ids(&mut self) -> [Option<i32>; 5]` | The weapon id of the weapon in each of the five slots, `None` where `Self::weapon` finds none. |
| `fn Pl0000::has_weapon_equipped(&mut self, weapon_id: i32) -> bool` | Whether one of the five weapon slots holds a weapon with the weapon id `weapon_id`. |
| `fn Pl0000::has_equipped_weapon(&mut self, weapon: EWeapon) -> bool` | Whether one of the five weapon slots holds `weapon`. |
| `fn Pl0000::side_snap_enabled(&self) -> bool` | Whether side snap is on for the input device the controller reads: the keyboard's flag while the keyboard is enabled, else the gamepad's while the gamepad is enabled. While it is on, movement turns the facing to the camera yaw plus or minus 90 degrees. A path camera that does not adjust the camera switches it on, and every physics and input update clears it. |
| `fn Pl0000::bab_mut(&mut self) -> &mut BehaviorAppBase` | Shorthand for `&mut self.BehaviorAppBase`. |
| `fn Pl0000::sub_state(&self) -> u32` | Current sub-state step of the movement state machine. |
| `fn Pl0000::set_sub_state(&mut self, sub_state: u32)` | Sets the sub-state step of the movement state machine. |
| `fn Pl0000::advance_sub_state(&mut self)` | Advances sub_state by 1. |
| `fn Pl0000::sub_sub_state(&self) -> i32` | Secondary sub-state parameter of the movement state machine. |
| `fn Pl0000::set_sub_sub_state(&mut self, value: i32)` | Sets the secondary sub-state parameter of the movement state machine. |
| `fn Pl0000::seq_flags_0(&self) -> u32` | Active primary sequence flag bitmask combined across playing clips. |
| `fn Pl0000::seq_flags_1(&self) -> u32` | Active secondary sequence flag bitmask combined across playing clips. |
| `fn Pl0000::set_keep_weapon_stance_on_neutral(&mut self, keep: bool)` | Controls whether returning to neutral preserves the active weapon stance. |
| `fn Pl0000::state_variant(&self) -> u32` | Current state variant parameter. |
| `fn Pl0000::set_state_variant(&mut self, variant: u32)` |  |
| `fn Pl0000::has_lockon(&mut self) -> bool` | Returns whether this player has an active lock-on target. |
| `fn Pl0000::resolve_lockon_ptr(&mut self) -> *mut ExLockOn` | The lock-on extension of the manual lock-on target, null when the handle points to no entity or the entity carries none. A pointer, so the caller holds no borrow on `self`. |
| `fn Pl0000::teleport(&mut self, new_location: &cVec3, new_rotation: &cVec3)` | Teleports cleanly without voids etc. Uses Pl0000::ResetPlayerAtPosRot. Resets the camera to the player and applies no freeze frames. |
| `fn Pl0000::teleport_with(&mut self, new_location: &cVec3, new_rotation: &cVec3, reset_camera: bool, freeze_duration: f32)` | Full-control variant of `teleport`. `reset_camera = true` re-targets the camera at the player; `freeze_duration` (seconds) holds input/ animation briefly to mask the position jump. |
| `fn Pl0000::reset_at_pos_rot(&mut self, mut pos: cVec3, mut rot: cVec3, reset_camera: bool, freeze_duration: f32)` | Repositions the player to `pos` and `rot` without dismounting first. |
| `fn Pl0000::kill(&mut self)` | Makes the player drop dead |
| `const fn Pl0000::get_health_player(&self) -> i32` | The character's own health record in hit points, the one damage lowers and `Self::commit_health` copies to the behavior's health. |
| `const fn Pl0000::set_health_player(&mut self, new_health: i32)` | Sets the character's own health record in hit points, the one damage lowers and `Self::commit_health` copies to the behavior's health; nothing is clamped. |
| `fn Pl0000::set_state_mosaic(&mut self)` | Covers screen slightly and shows warning ui |
| `fn Pl0000::drink_liquor(&mut self)` | Makes the player get a popola booze effect |
| `fn Pl0000::clear_music_distortion(&mut self)` | Ends the music distortions (the booze LFO and the 8-bit filter); the screen effects stay. |
| `fn Pl0000::set_walk_target(&mut self, location: &cVec3)` | Covers screen slightly and shows warning ui |
| `fn Pl0000::clear_walk_target(&mut self)` | Ends a walk or run toward a target point, which otherwise drives the character's movement until it is within 1 world unit of the point on the ground plane. |
| `fn Pl0000::set_turn_target(&mut self, location: &cVec3)` | Stores `location` as the turn target and puts the character into `AnimationState::TurnToTargetState`. |
| `fn Pl0000::set_force_emp_noise(&mut self)` | Keeps the EMP noise screen filter on while the character is under player control, whatever its status abnormalities; it stays until `Self::clear_force_emp_noise` or a continue. |
| `fn Pl0000::clear_force_emp_noise(&mut self)` | Ends `Self::set_force_emp_noise`, so the EMP noise screen filter again follows the character's status abnormalities. |
| `fn Pl0000::set_ui_pollution_gauge(&mut self, level: PollutionGaugeLevel)` | Sets the HUD pollution gauge to `level` for this character, `INACTIVE` turning it off; nothing happens while the character has no entity or for a value outside the listed levels. |
| `fn Pl0000::add_red_girl(&mut self)` |  |
| `fn Pl0000::lost_red_girl(&mut self)` |  |
| `fn Pl0000::start_pod_move_mode(&mut self)` | Sets the pod-move-mode flag and puts the character into `AnimationState::PodMoveMode`. |
| `fn Pl0000::end_pod_move_mode(&mut self)` | Clears the pod-move-mode flag and puts the character into `AnimationState::Neutral`. |
| `fn Pl0000::set_virus_mode(&mut self)` |  |
| `fn Pl0000::end_virus_mode(&mut self)` |  |
| `fn Pl0000::start_virus_lvl_1(&mut self)` | Starts level-1 virus: while the character has health, the next update and then each wait put it into its virus reaction state with a spark effect and the spark sound, the first wait 1800 frames at 60 fps and each next one 60 frames shorter, down to 600. |
| `fn Pl0000::start_virus_lvl_2(&mut self)` | Starts level-2 virus: while the character has health, the next update and then every 1800 frames at 60 fps put it into its virus reaction state with a spark effect and the spark sound and weaken it, for 5 seconds the first time and 5 more each time up to 20. |
| `fn Pl0000::start_laser_kill(&mut self)` | Puts the character into `AnimationState::LaserKillState` unless it is in that state already. |
| `fn Pl0000::start_weak_mode(&mut self)` | Turns weak mode on: while the character has health, the next update and then every 600 to 900 frames at 60 fps weaken it for a random 5 to 10 seconds with a spark effect and the spark sound, each roll stepping the main RNG outside an active session rule. |
| `fn Pl0000::end_weak_mode(&mut self)` | Turns weak mode off; a weak phase already running keeps its time. |
| `fn Pl0000::start_training(&mut self)` | Turns training mode on: damage from hits leaves the character at 1 health at least. |
| `fn Pl0000::end_training(&mut self)` | Turns training mode off, so damage from hits can bring the character's health to 0 again. |
| `fn Pl0000::on_tower_mode(&mut self)` |  |
| `fn Pl0000::off_tower_mode(&mut self)` |  |
| `fn Pl0000::set_black_out(&mut self)` |  |
| `fn Pl0000::apply_damage(&mut self, dmg: u32)` | Deals damage to a player and kills them if they are dead |
| `fn Pl0000::show_weapons(&mut self, show_particles: bool)` | Makes the players weapons appear, taking `show_particles` into account |
| `fn Pl0000::hide_weapons(&mut self, show_particles: bool)` | Makes the players weapons disappear, taking `show_particles` into account |
| `fn Pl0000::control(&mut self)` | Makes the player the controlled player |
| `fn Pl0000::set_animation_state_auto(&mut self)` | Resolves the player's "neutral" animation state from current context (hijack active, podmove, flight unit, weakened, falling, etc.) |
| `fn Pl0000::sync_to_hack_target(&mut self)` | While a hijack is active and the player is in partner-auto-play mode, snaps this player's transform (position, rotation, world matrix, identity matrix) onto the currently hijacked machine. No-op outside of hijack or when the hacking minigame is running. |
| `fn Pl0000::reroll_random_parameter(&mut self)` | Re-rolls `remote_control_noise_interval` from `random_min` / `random_max` |
| `fn Pl0000::snap_transform_to_hijacked(&mut self) -> bool` | Snaps this player's full transform (position, rotation, world matrix, identity matrix) onto whatever entity `handleEmHackLoop` currently points at. Returns `false` if the handle is empty / stale. |
| `fn Pl0000::snap_transform_to_handle(&mut self, handle: EntityHandle) -> bool` | Like `snap_transform_to_hijacked` but reads the target from an explicit handle snapshot instead of the live `handleEmHackLoop`. |
| `fn Pl0000::end_control_hack(&mut self, play_end_effect: bool)` | Releases hijack-control of the currently controlled enemy and returns the player to their original `hack_position`. The hacked machine is killed via `EmBase::KillAfterHackOver` regardless of `play_end_effect`. Pass `true` to also emit the end-particle. |
| `fn Pl0000::equip_accessory(&mut self, accessory_id: u32)` | Sets the accessory id the character wears to `accessory_id` and stores it for 2B, 9S or A2 by object id, or sets none when that id is worn already; ids 4 and 11 become none without their DLC, and 20 or more does nothing. |
| `const fn Pl0000::set_pod_enabled(&mut self, enabled: bool)` | Enables or disables the character's pod; a disabled pod starts no pod program, and the character's awake sets the flag again, disabled for A2 unless one scene state is set. |
| `const fn Pl0000::set_pod(&mut self, pod: EPod)` | Sets which of the character's four pod slots is the current pod, the one `Self::get_pod` returns; only the index changes. |
| `const fn Pl0000::is_manually_locked_on(&self) -> bool` |  |
| `const fn Pl0000::set_attack_lockon_old_follow(&mut self, handle: EntityHandle)` |  |
| `const fn Pl0000::set_anim_propulsion_scale(&mut self, value: f32)` |  |
| `fn Pl0000::set_ai_routine(&mut self, new_routine: &str)` | sets a string flag on this Entity. Possible values include "player", "PLAYER", "", "buddy_A2" etc. |
| `fn Pl0000::destroy_buddy(&mut self)` | removes the body permanently or self destrics if self is the buddy |
| `fn Pl0000::has_buddy(&mut self) -> bool` | checks if the player has a buddy |
| `fn Pl0000::get_pod_mut<'a>(&self) -> Option<&'a mut BehaviorFunnel>` | Gets a mutable reference to the pod the player owns |
| `fn Pl0000::get_pod<'a>(&self) -> Option<&'a BehaviorFunnel>` | Gets a reference to the pod the player owns |
| `fn Pl0000::pod(&self, slot: usize) -> Option<&BehaviorFunnel>` | Pod in slot `slot` (0..4), or `None` when out of range or absent. |
| `fn Pl0000::pod_mut(&mut self, slot: usize) -> Option<&mut BehaviorFunnel>` | Mutable pod in slot `slot` (0..4), or `None` when out of range or absent. |
| `fn Pl0000::flashlight_lights(&self, pos: cVec3, angle_deg: f32, range: f32, near_radius: f32) -> bool` | Whether the pod's flashlight is on and `pos` lies in its cone: at most `range` ahead (0 = unlimited), no further sideways than `angle_deg` opens plus `near_radius`. |
| `fn Pl0000::get_pods_mut(&self) -> [Option<&mut BehaviorFunnel>; 4]` | Gets a mutable reference to the pod the player owns |
| `fn Pl0000::show_hp_gauge_boss(&mut self)` | Shows the boss HP gauge for this player. It hides once no request came for a while, so call it every frame it should stay. |
| `fn Pl0000::show_hp_gauge_normal(&mut self)` | Shows the normal HP gauge above this player. It hides once no request came for a while, so call it every frame it should stay. |
| `fn Pl0000::start_flight_unit(&mut self, with_weapons: bool)` | Sets player in a flight unit |
| `fn Pl0000::start_behind_flight_unit(&mut self)` | Sets player in a flight unit |
| `fn Pl0000::end_flight_unit(&mut self)` | Sets player out of a flight unit |
| `fn Pl0000::end_behind_flight_unit(&mut self)` | Sets player out of a flight unit |
| `fn Pl0000::set_flight_unit_white(&mut self)` | Sets flight unit to white |
| `fn Pl0000::set_flight_unit_black(&mut self)` | Sets flight unit to black |
| `fn Pl0000::toggle_flash_light(&mut self)` | Toggles the flashlight on the player pod |
| `fn Pl0000::change_to_player(&mut self, player: &mut Pl0000)` | Changes the player to the next player |
| `fn Pl0000::change_to_player_final(&mut self, player: &mut Pl0000)` | Changes the player to the next player |
| `fn Pl0000::deactivate(&mut self)` | Clears `IS_ACTIVE` on the player, the five weapons and the wig and hides their meshes. |
| `fn Pl0000::update_transparency(&mut self)` | Sets `IS_ACTIVE` and the mesh visibility of the player and the weapons from the transparency state. |
| `fn Pl0000::get_max_health(&mut self) -> i32` | The level- and equipment-derived maximum health. |
| `fn Pl0000::get_level(&mut self) -> i32` | The player's level. |
| `fn Pl0000::apply_damage_player(&mut self, damage: i32, param_3: i32, damage_scale: f32, param_5: i32)` | Applies one hit of `damage`, scaled by `damage_scale`, honouring invincibility, chips and death. `level_diff` is passed as 0. |
| `fn Pl0000::apply_damage_full(&mut self, damage: i32, non_lethal: BOOL, damage_scale: f32, is_melee: BOOL, level_diff: i32)` | Applies one hit of `damage` with every argument the game's own callers pass: whether the hit leaves at least 1 HP, its scale, whether it is a melee hit (picks the melee or ranged defence chip and damage reduction) and the attacker's level minus this player's. |
| `unsafe fn Pl0000::play_hit_effect_and_sound(&mut self, socket: *mut ParticleSocket, dmg: *mut cDmgHitWk, hit_pos: *mut cVec4, hit_dir: *mut cVec4, mute_sound: i32, flags: u32)` | Plays the hit particle on `socket` and the hit sound for `dmg`. Safety: `socket`, `dmg`, `hit_pos`, and `hit_dir` must be valid pointers for the duration of the call (or null where permitted). |
| `fn Pl0000::play_sound_related(&mut self, name: *const u8, flags: u32) -> u32` | Emits the sound `name` on this player and returns its handle. |
| `fn Pl0000::vfunc_0x4d8(&mut self) -> u32` | Bit 9 of the object flags. |
| `fn Pl0000::shooting_anchor_matrix(&mut self) -> Option<crate::bindings::Math::Matrix4x4f>` | The world matrix of the entity that carries a shooting section outside an air path, `None` outside such a section or while that entity is gone. |
| `fn Pl0000::block_limited_actions_briefly(&mut self)` | Blocks all limited player actions for 0.2 seconds. |
| `fn Pl0000::is_in_state_and_substate(&self, state: AnimationState, substate: u32) -> bool` | Whether this player's current animation state and sub-state equal `state` and `substate`. |
| `fn Pl0000::is_in_neutral_or_grounded_move_state(&self) -> bool` | Whether this player is grounded and in a neutral or standard locomotion state suitable for interactions. |
| `fn Pl0000::sync_riding_transform_to_mount(&mut self, _scene: &mut Scene<'_>)` | Synchronizes this riding player's transform, skeleton, and camera target to its active mount, dismounting if gone. |
| `fn Pl0000::try_register_nearby_enemy(&mut self, enemy: &mut EmBase)` | Registers `enemy`'s handle in this player's nearby-enemy handle list when space remains and `enemy` is alive. |
| `fn Pl0000::has_max_level_engine_blade(&self) -> bool` | Whether this player has a level-4 Engine Blade (`wp0076`) equipped in any of the 4 weapon slots. |
| `fn Pl0000::can_interact_with_entity(&self, target: &Entity, check_facing_angle: bool, check_target_front: bool, extra_range: f32) -> bool` | Whether this character is in range and orientation to interact with `target`. |
| `fn controlled_player_entity(_scene: &Scene<'_>) -> Option<&'static mut Entity>` | Entity of the currently controlled player, or `None` when none is controlled. |
| `fn buddy_if_2b(_scene: &Scene<'_>) -> Option<&'static mut Pl0000>` | The active AI buddy of the controlled player when that buddy is 2B (`pl0000`), or `None`. |
| `fn partner_player<'t>(_scene: &'t mut Scene<'_>) -> Option<&'t mut Pl0000>` | The active AI partner of the controlled player, or `None`. |
| `fn buddy_if_9s<'t>(_scene: &'t mut Scene<'_>) -> Option<&'t mut Pl0000>` | The active AI buddy of the controlled player when that buddy is 9S, or `None`. |
| `fn buddy_if_a2<'t>(_scene: &'t mut Scene<'_>) -> Option<&'t mut Pl0000>` | The active AI buddy of the controlled player when that buddy is A2, or `None`. |
| `fn buddy_pascal<'t>(_scene: &'t mut Scene<'_>) -> Option<&'t mut Behavior>` | The active AI Pascal buddy when present, or `None`. |
| `fn controlled_player_pos(_token: &impl CanPlay) -> cVec3` | World position of the currently controlled player (or zero when none is controlled). |
| `fn played_character() -> Option<&'static mut Pl0000>` | The character the player controls right now, `None` when there is none. |
| `fn Pl0000::set_talk_range(&mut self, origin: &cVec3, talk_range: f32)` | Updates the active talk interaction range relative to `origin`. |

## `nierbindings::gameext::player::plfacemask_ext`

Source: [plfacemask_ext.rs](../../../../nams/nierbindings/src/gameext/player/plfacemask_ext.rs)

| Item | What it does |
| --- | --- |
| `fn PlFaceMask::sync_player_handle(&mut self, player: &mut Pl0000)` | Syncs the playerHandle field from the player's entity info. Required so that CopyBonesFromPlayer can find the correct player. |
| `fn PlFaceMask::update_visibility_and_effects(&mut self)` | Runs the vanilla UpdateVisibilityAndEffects which syncs transparency, copies bones from the player, and handles hacking particle effects. |
| `fn PlFaceMask::show_mesh_by_name(&mut self, name: &str)` | Shows a single mesh by name on this accessory entity. |
| `fn PlFaceMask::hide_all_meshes(&mut self)` | Hides all meshes on this accessory entity. |
| `fn PodMask::copy_bones_from_owner(&mut self)` | Copies matching bones and root position from the owner pod referenced by its owner handle. |

## `nierbindings::gameext::player::pod`

Source: [pod.rs](../../../../nams/nierbindings/src/gameext/player/pod.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorFunnel::owner_handle(&self) -> EntityHandle` | Handle of the character the pod belongs to. |
| `fn BehaviorFunnel::program(&self) -> EPodProgram` | The pod program this pod runs, set when a program starts; after a reset it holds the raw value -1, which is no listed program. |
| `fn BehaviorFunnel::flashlight_enabled(&self) -> bool` | Whether this pod's flashlight is on; the owner character switches it together with its own record. |
| `fn BehaviorFunnel::bullet_launch_position(&mut self) -> cVec3` | World position the pod's shots start from: the bone its current weapon info entry names, the origin of its model matrix when the entry names no bone, or the pod's position when there is no entry or the bone is missing. |
| `fn BehaviorFunnel::move_to(&mut self, pos: cVec3)` | Moves the pod to `pos` and refreshes its skeleton and collision; call from `on_after_behavior_post_update` so pod follow in `vPostUpdate` does not overwrite it, while keeping aiming and firing active (unlike `stop_at`). |
| `fn BehaviorFunnel::set_look_at_point(&mut self, mut point: cVec3)` |  |
| `fn BehaviorFunnel::look_at_target(&self) -> cVec3` | World-space target position tracked by the pod's look-at controller. |
| `fn BehaviorFunnel::reset_fishing(&mut self)` | Ends the pod's fishing: clears its fishing flag and fishing state and fades out one of its particle effects. |
| `fn BehaviorFunnel::charge_lv1_timer(&self) -> f32` | Accumulated level-1 charge time in seconds. |
| `fn BehaviorFunnel::charge_lv2_timer(&self) -> f32` | Accumulated level-2 charge time in seconds. |
| `fn BehaviorFunnel::clear_charge(&mut self)` | Resets both pod fire charge timers and stops active charge loop sounds. |
| `fn BehaviorFunnel::program_slot(&self) -> i32` | Index of this pod in the running program: 0 for the charging pod, 1 or 2 for extra pods. |
| `fn BehaviorFunnel::program_ending(&self) -> bool` | Whether the running program has entered its end sequence. |
| `fn BehaviorFunnel::program_end_delay(&self) -> f32` | Time in seconds until the running program enters its end sequence, 0 when none is pending. |
| `fn BehaviorFunnel::program_charge_level(&self) -> i32` | Program charge level reached so far, from 0 to 2. |
| `fn BehaviorFunnel::program_charge_max_level(&self) -> i32` | Program charge level at which the charge progress reads 1. |
| `fn BehaviorFunnel::program_charge_timer(&self) -> f32` | Time in seconds charged toward the next program charge level. |
| `fn BehaviorFunnel::program_charge_step_time(&self) -> f32` | Charge time in seconds needed per program charge level. |
| `fn BehaviorFunnel::program_charge_progress(&mut self) -> f32` | Charge progress toward the next program charge level as a fraction, 1 at the maximum level. |
| `fn BehaviorFunnel::reset_program_charge(&mut self)` | Resets the program charge: level and timer return to 0 and the step time to 2 seconds. |
| `fn BehaviorFunnel::start_program(&mut self, program: EPodProgram, slot: i32)` | Ends any running program, then starts `program` at pod index `slot`, clamped to 0..=2. |
| `fn BehaviorFunnel::reset_program(&mut self)` | Ends the running program at once and removes the effects and entities it spawned. |
| `fn BehaviorFunnel::schedule_program_end(&mut self)` | Requests the end of the running program: at once, or after a delay of up to 0.67 seconds. |
| `fn BehaviorFunnel::pod_index(&self) -> i32` | Pod index (0 for Pod A, 1 for Pod B, 2 for Pod C). |
| `fn BehaviorFunnel::level_index(&self) -> i32` | Upgrade level index of this pod. |
| `fn BehaviorFunnel::lockon_target(&self) -> EntityHandle` | Handle of the entity this pod is locked onto. |
| `fn BehaviorFunnel::has_look_at_point(&self) -> bool` | Whether a manual look-at point override is active. |
| `fn BehaviorFunnel::look_at_point(&self) -> cVec3` | Current world-space look-at point of the pod. |
| `fn BehaviorFunnel::fire_charge_level(&self) -> i32` | Current primary-fire charge level of the pod. |
| `fn BehaviorFunnel::burst_shots_remaining(&self) -> i32` | Shots remaining in the current fire burst. |
| `fn BehaviorFunnel::burst_shot_max(&self) -> i32` | Maximum shots in one fire burst. |
| `fn BehaviorFunnel::program_damage(&self) -> i32` | Base damage of the currently executing pod program. |
| `fn BehaviorFunnel::program_damage_scale(&self) -> f32` | Damage scale multiplier of the currently executing pod program. |
| `fn BehaviorFunnel::program_cooldown_timer(&self) -> f32` | Remaining cooldown timer in seconds before the pod program can be reused. |
| `fn BehaviorFunnel::set_program_cooldown_timer(&mut self, seconds: f32)` | Sets the remaining pod program cooldown timer in seconds, clamped at zero. |
| `fn BehaviorFunnel::program_duration_timer(&self) -> f32` | Remaining active duration timer in seconds of the running pod program. |
| `fn BehaviorFunnel::program_target(&self) -> EntityHandle` | Target entity handle bound to the running pod program. |
| `fn BehaviorFunnel::pod_laser_handle(&self) -> EntityHandle` | Handle of the active pod laser beam entity. |
| `fn BehaviorFunnel::laser_beam_length(&self) -> f32` | Current length of the active pod laser beam in world units. |
| `fn BehaviorFunnel::light_handle(&self) -> EntityHandle` | Handle of the pod's attached light entity. |
| `fn BehaviorFunnel::is_pod_throw_busy(&self) -> bool` | Whether the pod is busy performing a pod throw. |
| `fn BehaviorFunnel::is_fishing(&self) -> bool` | Whether this pod is currently fishing. |
| `fn BehaviorFunnel::fishing_state(&self) -> FishingState` | Current fishing state machine phase. |
| `fn BehaviorFunnel::fishing_timer(&self) -> f32` | Elapsed fishing phase timer in seconds. |
| `fn BehaviorFunnel::fishing_area_id(&self) -> i32` | Identifier of the active fishing area. |
| `fn BehaviorFunnel::fishing_catch_index(&self) -> i32` | Rolled catch entry index for the current fishing cast. |
| `fn BehaviorFunnel::is_fishing_catch_ready(&self) -> bool` | Whether a fish or item is currently ready to reel in. |
| `fn BehaviorFunnel::fishing_catch_entity(&self) -> EntityHandle` | Handle of the spawned fishing catch entity. |
| `fn BehaviorFunnel::fishing_cast_target_pos(&self) -> cVec3` | Target water position where the fishing line was cast. |
| `fn BehaviorFunnel::fishing_bite_triggered(&self) -> bool` | Whether a fishing bite event has been triggered for the current cast. |
| `fn BehaviorFunnel::fishing_bite_wait_timer(&self) -> f32` | Remaining wait timer in seconds until the next fishing bite check. |
| `fn BehaviorFunnel::fishing_float_base_pos(&self) -> cVec3` | Base world position of the fishing float before bobbing displacement. |
| `fn BehaviorFunnel::fishing_catch_state(&self) -> i32` | Current fishing catch sub-state code. |
| `fn BehaviorFunnel::fishing_bezier_t(&self) -> f32` | Normalized bezier interpolation parameter along the fishing cast arc. |
| `fn BehaviorFunnel::scanner_has_target(&self) -> bool` | Whether the Scanner program has detected a nearby hidden target. |
| `fn BehaviorFunnel::scanner_nearest_target_pos(&self) -> Option<cVec3>` | World position of the nearest Scanner target, or `None` when none is detected. |
| `fn BehaviorFunnel::weapon_info_main(&self) -> &ExWeaponInfo` | Main weapon configuration extension of this pod. |
| `fn BehaviorFunnel::set_lock_on_target(&mut self, target: Option<&mut Entity>)` | Sets or clears the pod's lock-on target; locks onto `target` for 30 seconds when neither laser nor hurricane timer is active and clears look-at overrides. |
| `fn BehaviorFunnel::fire_pod_laser(&mut self, _scene: &mut Scene<'_>)` | Enters laser fire state, initializes the beam and level-2 muzzle effects on the first tick, or advances `laser_fire_elapsed` while already fired. |
| `fn BehaviorFunnel::stop_laser_charge(&mut self, _scene: &mut Scene<'_>)` | Stops the pod laser charge loop effect and sound when active. |
| `fn BehaviorFunnel::reset_fire_cooldown_on_press(&mut self)` | Clears pod fire cooldown when a fire press occurs within the current weapon wait threshold. |
| `fn BehaviorFunnel::is_in_glide_or_air_action(&self) -> bool` | Whether the pod is in a glide or mid-air pod action motion state. |
| `fn BehaviorFunnel::emit_appear_effect(&mut self, _scene: &mut Scene<'_>)` | Emits the pod appear effect, snaps the pod to its owner's follow offset, and updates skeleton and collision. |
| `fn BehaviorFunnel::emit_disappear_effect(&mut self, _scene: &mut Scene<'_>)` | Emits the pod disappear effect and arms the short disappear timer. |
| `fn BehaviorFunnel::set_active(&mut self, active: bool)` | Sets whether this pod is currently active. |
| `fn BehaviorFunnel::set_program_cooldown(&mut self, _scene: &Scene<'_>, cooldown_reduction: f32, base_cooldown: f32)` | Sets the pod program cooldown from `base_cooldown` reduced by fraction `cooldown_reduction`, honouring instant-cooldown scene flags. |
| `fn BehaviorFunnel::request_motion_state(&mut self, state: i32)` | Requests pod motion state `state` with a 0.2-second hold timer when its priority meets or exceeds the current request. |
| `fn BehaviorFunnel::stop_all_program_loop_sounds(&mut self, _scene: &mut Scene<'_>)` | Stops all active pod program loop sounds on this pod and its owner and clears their tracking flags. |
| `fn SubLaser::is_active(&self) -> bool` | Whether this sub-laser beam is currently active. |
| `fn SubLaser::duration(&self) -> f32` | Configured active duration of this sub-laser beam. |
| `fn SubLaser::emitter_local_offset(&self) -> cVec3` | Local offset from the emitter origin to the beam start point. |
| `fn SubLaser::beam_bullet_handle(&self) -> Option<EntityHandle>` | Entity handle of the primary beam bullet, or `None` when unset. |
| `fn SubLaser::laser_bullet_handle(&self) -> Option<EntityHandle>` | Entity handle of the secondary laser bullet, or `None` when unset. |
| `fn SubLaser::target_handle(&self) -> Option<EntityHandle>` | Entity handle of the target tracked by this sub-laser, or `None` when unset. |
| `fn SubLaser::damage(&self) -> i32` | Damage dealt per hit by this sub-laser. |
| `fn SubLaser::beam_length(&self) -> f32` | Current beam length in world units. |
| `fn SubLaser::beam_dir(&self) -> cVec3` | World-space direction vector of the active beam. |
| `fn SubLaser::beam_origin(&self) -> cVec3` | World-space origin of the active beam. |
| `fn SubLaser::spawns_muzzle_flash_bullet(&self) -> bool` | Whether a muzzle flash bullet is spawned on activation. |
| `fn SubLaser::is_laser_bullet_active(&self) -> bool` | Whether the secondary laser bullet is active. |
| `fn SubLaser::cur_chain_count(&self) -> i32` | Current chain bounce count reached by this sub-laser. |
| `fn SubLaser::max_chain_count(&self) -> i32` | Maximum chain bounce count allowed for this sub-laser. |
| `fn BehaviorPodLaser::owner_handle(&self) -> Option<EntityHandle>` | Owner entity handle that fired this pod laser, or `None` when unset. |
| `fn BehaviorPodLaser::damage_type(&self) -> DmgWkDamageType` | Damage classification applied by hits from this pod laser. |
| `fn BehaviorPodLaser::hit_types(&self) -> i32` | Hit type bitmask configured on this pod laser. |
| `fn BehaviorPodLaser::hit_other2_flags(&self) -> u32` | Secondary hit flag bitmask applied to this laser's hit volume. |
| `fn BehaviorPodLaser::damage_param(&self) -> i32` | Base damage parameter configured on this pod laser. |
| `fn BehaviorPodLaser::hit_scale(&self) -> f32` | Hit volume scale multiplier of this pod laser. |
| `fn BehaviorPodLaser::beam_radius(&self) -> f32` | Radius of the active laser beam capsule in world units. |
| `fn BehaviorPodLaser::phase_timer(&self) -> f32` | Remaining timer for the current beam phase. |
| `fn BehaviorPodLaser::is_hitbox_active(&self) -> bool` | Whether this pod laser's damage hitbox is currently active. |
| `fn BehaviorPodLaser::origin_entity(&self) -> Option<EntityHandle>` | Entity handle anchoring the beam origin, or `None` when detached. |
| `fn BehaviorPodLaser::origin_bone_id(&self) -> i32` | Bone index anchoring the beam origin on `origin_entity`. |
| `fn BehaviorPodLaser::origin_local_offset(&self) -> cVec3` | Local offset from the beam origin anchor bone. |
| `fn BehaviorPodLaser::target_entity(&self) -> Option<EntityHandle>` | Entity handle anchoring the beam target endpoint, or `None` when aiming at a world point. |
| `fn BehaviorPodLaser::target_bone_id(&self) -> i32` | Bone index anchoring the beam target endpoint on `target_entity`. |
| `fn BehaviorPodLaser::target_pos_or_offset(&self) -> cVec3` | World target position or target bone local offset of the beam endpoint. |
| `fn BehaviorPodLaser::smoothed_target_pos(&self) -> cVec3` | Smoothed world-space target endpoint currently tracked by the beam. |
| `fn BehaviorPodLaser::set_damage_param(&mut self, damage_param: u32)` | Sets the laser beam damage parameter. |
| `fn BehaviorPodLaser::set_origin_entity_bone(&mut self, entity: &mut Entity, bone_id: i32, mut offset: cVec3)` | Anchors the laser beam origin to `bone_id` on `entity` with local `offset`, ignoring non-finite offsets. |
| `fn BehaviorPodLaser::set_target_entity_bone(&mut self, entity: &mut Entity, bone_id: i32, mut offset: cVec3)` | Anchors the laser beam target endpoint to `bone_id` on `entity` with local `offset`, ignoring non-finite offsets. |
| `fn BehaviorPodLaser::set_target_world_pos(&mut self, mut world_pos: cVec3)` | Detaches any target entity and aims the laser endpoint at `world_pos`, ignoring non-finite positions. |

## `nierbindings::gameext::player::pod_fire`

Pod fire state and parking.

Source: [pod_fire.rs](../../../../nams/nierbindings/src/gameext/player/pod_fire.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorFunnel::fire_cooldown(&self) -> f32` | Frames at 60 fps until the pod may fire again, counted down by time scale times cooldown rate. |
| `fn BehaviorFunnel::set_fire_cooldown(&mut self, frames: f32)` | Sets the frames at 60 fps until the pod may fire again, at least 0. |
| `fn BehaviorFunnel::fire_block_timer(&self) -> f32` | Frames at 60 fps left of a second fire lock, which only a plugin sets. |
| `fn BehaviorFunnel::block_fire_for(&mut self, frames: f32)` | Blocks firing for `frames` frames at 60 fps, at least 0; it counts down like the fire cooldown. |
| `fn BehaviorFunnel::ammo_refill_timer(&self) -> f32` | Frames at 60 fps until ammo refills; after that one shot returns every 10 frames. |
| `fn BehaviorFunnel::set_ammo_refill_timer(&mut self, frames: f32)` | Sets the frames at 60 fps until ammo refills, at least 0. |
| `fn BehaviorFunnel::fire_held(&self) -> bool` | Whether fire input reached the pod in this update; the pod clears it at the end of its update. |
| `fn BehaviorFunnel::ammo(&self) -> i32` | Shots left; a weapon without an ammo maximum never counts them down. |
| `fn BehaviorFunnel::set_ammo(&mut self, shots: i32)` | Sets the shots left, at least 0; the refill clamps it to the weapon's maximum. |
| `fn BehaviorFunnel::fire_cooldown_rate(&self) -> f32` | Factor on the countdown of the fire cooldown and the fire lock, 1.0 at spawn. |
| `fn BehaviorFunnel::set_fire_cooldown_rate(&mut self, rate: f32)` | Sets the countdown factor of the fire cooldown and the fire lock, at least 0. |
| `fn BehaviorFunnel::stop_pos(&self) -> Option<cVec3>` | World position the pod is parked at, `None` while it follows its owner. |
| `fn BehaviorFunnel::can_fire(&mut self) -> bool` | Whether fire cooldown, fire lock and ammo allow a shot; parking and the owner's gates are not tested. |
| `fn BehaviorFunnel::consume_shot(&mut self)` | Spends one shot: takes one ammo, delays the refill by 60 frames and starts the fire cooldown. |
| `fn BehaviorFunnel::shot_bullet_count(&mut self) -> i32` | Bullets one shot spawns according to the pod's weapon data. |
| `fn BehaviorFunnel::stop_at(&mut self, mut pos: cVec3)` | Parks the pod at a world position, where it stays and does not fire until released. |
| `fn BehaviorFunnel::clear_stop(&mut self)` | Releases a parked pod so it follows its owner again. |
| `fn Pl0000::pod_stopped_at_pos(&self) -> bool` | Whether this player's active pod was parked through the player. |
| `fn Pl0000::stop_pod_at(&mut self, mut pos: cVec3)` | Parks the active pod at a world position; does nothing when there is no active pod. |
| `fn Pl0000::clear_pod_stop(&mut self)` | Releases the active pod from its parked position. |

## `nierbindings::gameext::player::weapon`

Weapons.

Source: [weapon.rs](../../../../nams/nierbindings/src/gameext/player/weapon.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorWeapon::is_flying_to_point(&self) -> bool` | Whether the weapon is flying toward a world point on its own. |
| `fn BehaviorWeapon::start_fly_to_point(&mut self, mut target: cVec3)` | Sends the weapon flying toward the world position `target`, a tenth of the remaining distance per update, until `Self::end_fly_to_point`. |
| `fn BehaviorWeapon::end_fly_to_point(&mut self)` | Stops a flight to a point and puts the weapon away with the disappear effect. |
| `fn BehaviorWeapon::flight_anchor_pos(&self) -> cVec3` | World position the weapon flies toward while flying to a point, and the point it started from while launched. |
| `fn BehaviorWeapon::is_launched(&self) -> bool` | Whether the weapon was launched in a straight line and has not landed yet. |
| `fn BehaviorWeapon::launch(&mut self, mut dir: cVec3)` | Launches the weapon in a straight line along `dir`, normalized and, with a `Pl0000` owner, transformed by that owner's matrix. |
| `fn BehaviorWeapon::end_launch(&mut self)` | Ends a launch and plays the disappear effect. |
| `fn BehaviorWeapon::launch_dir(&self) -> Option<cVec3>` | Direction a launched weapon moves along from its start point, in world units per time-scaled frame; `None` while it is not launched. |
| `fn BehaviorWeapon::is_thrown(&self) -> bool` | Whether the weapon is in a throw. |
| `fn BehaviorWeapon::start_throw(&mut self)` | Starts a throw, with the weapon moving to its hold position beside its owner; does nothing when the owner is not a `Pl0000`. |
| `fn BehaviorWeapon::release_throw(&mut self, target: Option<&mut Entity>, variant: u32)` | Releases a throw at `target` or with no target, `variant` 0 and any other value choosing two different release stages; acts only in the throw's hold stage. |
| `fn BehaviorWeapon::end_throw(&mut self)` | Ends a throw, plays the disappear effect and stops the throw loop sound. |
| `fn BehaviorWeapon::throw_frames_left(&self) -> Option<f32>` | Time-scaled frames left in the current throw stage before the throw ends, reloaded with a new value at the start of each stage; `None` while the weapon is not thrown. |
| `fn BehaviorWeapon::throw_target(&self) -> EntityHandle` | Handle of the entity a released throw homes on; reset while the throw has no target. |
| `fn BehaviorWeapon::emit_disappear_effect(&mut self)` | Plays the effect and sound of the weapon vanishing where it is and removes its clip's effects; from object id `wp0800` up it only removes the clip's effects. |
| `fn BehaviorWeapon::disappear_frames_left(&self) -> f32` | Weapon updates left while a weapon that was just put away vanishes, with its normal update paused; counts update calls, not seconds and not time-scaled frames. |
| `fn BehaviorWeapon::root_motion_xz_scale(&self) -> f32` | Factor on the sideways and forward movement of the weapon's own clip, 1.0 = unscaled. |
| `fn BehaviorWeapon::root_motion_xz_scale_secs(&self) -> f32` | Seconds the root motion scale holds before it goes back to 1.0, counted down by the weapon's scaled frame time. |
| `fn BehaviorWeapon::set_root_motion_xz_scale(&mut self, scale: f32, hold_secs: f32)` | Scales the sideways and forward movement of the weapon's own clip by `scale` for `hold_secs` seconds, clamped at zero, after which it goes back to 1.0. |
| `fn BehaviorWeapon::owner_handle(&self) -> EntityHandle` | Handle of the character owning this weapon. |
| `fn BehaviorWeapon::parent_handle(&self) -> EntityHandle` | Handle of the weapon parent entity this weapon follows while drawn. |
| `fn BehaviorWeapon::weapon_slot_index(&self) -> i32` | Weapon slot index assigned by the owning character. |
| `fn BehaviorWeapon::weapon_id(&self) -> i32` | Weapon table identifier of this weapon. |
| `fn BehaviorWeapon::is_attached_to_owner_hands(&self) -> bool` | Whether the weapon is currently attached to its owner's hands. |
| `fn BehaviorWeapon::is_playing_idle_motion(&self) -> bool` | Whether the weapon is playing its idle motion. |
| `fn BehaviorWeapon::suppress_follow(&self) -> bool` | Whether following the parent entity transform is suppressed. |
| `fn BehaviorWeapon::set_suppress_follow(&mut self, suppress: bool)` | Enables or suppresses following the parent entity transform. |
| `fn BehaviorWeapon::charge_level(&self) -> i32` | Current charge level of the weapon. |
| `fn BehaviorWeapon::skill_charge_timer(&self) -> f32` | Elapsed skill charge timer in seconds. |
| `fn BehaviorWeapon::flat_damage_bonus(&self) -> i32` | Flat attack power bonus added to hits from this weapon. |
| `fn BehaviorWeapon::set_flat_damage_bonus(&mut self, bonus: i32)` | Sets the flat attack power bonus added to hits from this weapon. |
| `fn BehaviorWeapon::damage_multiplier(&self) -> f32` | Damage multiplier applied to hits from this weapon. |
| `fn BehaviorWeapon::set_damage_multiplier(&mut self, multiplier: f32)` | Sets the damage multiplier applied to hits from this weapon. |
| `fn BehaviorWeapon::fire_rate_scale(&self) -> f32` | Fire rate multiplier of this weapon. |
| `fn BehaviorWeapon::set_fire_rate_scale(&mut self, scale: f32)` | Sets the fire rate multiplier of this weapon, clamped at zero. |
| `fn BehaviorWeapon::clip_ammo_remaining(&self) -> i32` | Shots remaining in the current clip. |
| `fn BehaviorWeapon::set_clip_ammo_remaining(&mut self, ammo: i32)` | Sets the shots remaining in the current clip, clamped at zero. |
| `fn BehaviorWeapon::clip_ammo_capacity(&self) -> i32` | Maximum shots held by one clip. |
| `fn BehaviorWeapon::total_ammo_remaining(&self) -> i32` | Total reserve ammunition remaining. |
| `fn BehaviorWeapon::set_total_ammo_remaining(&mut self, ammo: i32)` | Sets the total reserve ammunition remaining, clamped at zero. |
| `fn BehaviorWeapon::shot_cooldown_timer(&self) -> f32` | Remaining shot cooldown timer in frames. |
| `fn BehaviorWeapon::floating_pos(&self) -> cVec3` | World position of the floating sheathed weapon. |
| `fn BehaviorWeapon::floating_euler(&self) -> cVec3` | Euler angles of the floating sheathed weapon. |
| `fn BehaviorWeapon::thrown_hover_timer(&self) -> f32` | Remaining hover timer during a thrown weapon's airborne hold phase. |
| `fn BehaviorWeapon::thrown_flight_target_pos(&self) -> cVec3` | Target world position toward which a thrown weapon flies. |
| `fn BehaviorWeapon::thrown_flight_vel(&self) -> cVec3` | Current world-space flight velocity vector of a thrown weapon. |
| `fn BehaviorWeapon::thrown_spin_angle(&self) -> f32` | Accumulated spin angle in radians for a thrown weapon. |
| `fn BehaviorWeapon::is_floating_lerp_boost_active(&self) -> bool` | Whether the sheathed floating weapon currently has its rotation interpolation boost active. |
| `fn BehaviorWeapon::is_display_enabled(&self) -> bool` | Whether the weapon mesh display is enabled. |
| `fn BehaviorWeapon::set_display_enabled(&mut self, enabled: bool)` | Enables or hides the weapon mesh display. |
| `fn BehaviorWeapon::is_status_fx_active(&self) -> bool` | Whether the status visual effect attached to this weapon is active. |
| `fn BehaviorWeapon::weapon_info(&self) -> &ExWeaponInfo` | Embedded weapon metadata extension. |
| `fn BehaviorWeapon::weapon_info_mut(&mut self) -> &mut ExWeaponInfo` | Mutable embedded weapon metadata extension. |
| `fn BehaviorWeapon::attack_combo(&self) -> &ExAtkCombo` | Embedded attack combo state of this weapon. |
| `fn BehaviorWeapon::attack_combo_mut(&mut self) -> &mut ExAtkCombo` | Mutable embedded attack combo state of this weapon. |
| `fn BehaviorWeapon::show_with_particle(&mut self, _scene: &mut Scene<'_>)` | Clears particle-hide state and emits the appear particle matching this weapon's category when owned by a `Pl0000`. |
| `fn BehaviorWeapon::hide_with_particle(&mut self, _scene: &mut Scene<'_>)` | Marks the weapon hidden with particles, emits the vanish effect for its category, and fades out any floating aura. |
| `fn BehaviorWeapon::is_held_or_transitioning(&self) -> bool` | Whether the weapon is attached to its owner's hands or still transitioning out of a hand hold. |
| `fn BehaviorWeapon::detach_from_owner_hands(&mut self, force: bool)` | Detaches this weapon from its owner's hands, resetting bone flags and idle animation when attached or when `force` is true. |
| `fn BehaviorWeapon::play_idle_motion(&mut self)` | Plays this weapon's idle motion according to its model category and owner state. |
| `fn BehaviorWeapon::is_max_charged(&self) -> bool` | Whether this weapon has reached its maximum charge level. |
| `fn WeaponParamTable::level_params(&self, obj_id: eObj, weapon_level: i32) -> Option<WeaponParamLevel>` | Weapon stat parameters for `obj_id` at 1-based `weapon_level` (clamped to 1..=4), or `None` when not found. |
| `fn WeaponParamTable::has_weapon_trait(&self, _scene: &Scene<'_>, weapon_id: i32, trait_id: i32, require_max_level: bool) -> bool` | Whether weapon `weapon_id` has trait `trait_id`, optionally requiring the weapon to be upgraded to max level. |
| `fn BehaviorWpParent::owner_handle(&self) -> EntityHandle` | Handle of the character owning this weapon parent. |
| `fn BehaviorWpParent::lockon_source_handle(&self) -> EntityHandle` | Handle of the entity whose lock-on direction this weapon parent faces. |
| `fn BehaviorWpParent::set_lockon_source_handle(&mut self, handle: EntityHandle)` | Sets the entity handle whose lock-on direction this weapon parent faces. |
| `fn BehaviorWpParent::is_following_owner(&self) -> bool` | Whether this weapon parent follows its owner's transform. |
| `fn BehaviorWpParent::set_follow_owner(&mut self, follow: bool)` | Enables or disables following the owner's transform. |
| `fn BehaviorWpParent::faces_lockon(&self) -> bool` | Whether this weapon parent rotates to face the active lock-on target. |
| `fn BehaviorWpParent::set_face_lockon(&mut self, face: bool)` | Enables or disables rotating toward the active lock-on target. |
| `fn weapon_obj_id(_scene: &Scene<'_>, weapon: EWeapon) -> Option<eObj>` | Resolves the model object id for weapon `weapon` from the weapon info table, or `None` when not found. |
| `fn roll_weapon_damage(_scene: &mut Scene<'_>, weapon_id: i32) -> i32` | Rolls one damage value for `weapon_id` from its unlocked level and kill-count traits, advancing the shared RNG; returns `0` when inventory or weapon entry is absent. |
| `fn ExWeaponInfo::weapon_type(&self) -> i32` | Weapon type category code from the weapon configuration. |
| `fn ExWeaponInfo::reaction_type(&self) -> DmgWkDamageType` | Default hit reaction type from the weapon configuration. |
| `fn ExWeaponInfo::lifetime_frames(&self) -> i32` | Projectile lifetime in frames. |
| `fn ExWeaponInfo::power(&self) -> i32` | Base attack power for level 1. |
| `fn ExWeaponInfo::stun(&self) -> i32` | Base stun power per hit. |
| `fn ExWeaponInfo::speed(&self) -> f32` | Projectile speed in world units per frame. |
| `fn ExWeaponInfo::radius(&self) -> f32` | Projectile collision radius in world units. |
| `fn ExWeaponInfo::bomb_radius(&self) -> f32` | Explosive blast radius in world units. |
| `fn ExWeaponInfo::wait_frames(&self) -> i32` | Delay in frames between consecutive shots. |
| `fn ExWeaponInfo::reload_num(&self) -> i32` | Shots restored per reload cycle. |
| `fn ExWeaponInfo::reload_wait(&self) -> i32` | Reload delay in frames. |
| `fn ExWeaponInfo::total_num(&self) -> i32` | Maximum total ammo capacity. |
| `fn ExWeaponInfo::level_powers(&self) -> [i32; 4]` | Attack power values for weapon upgrade levels 1 through 4. |
| `fn ExWeaponInfo::charge_powers(&self) -> [i32; 2]` | Charged attack power values for levels 3 and 4. |
| `fn ExWeaponInfo::is_trigger_fire(&self) -> bool` | Whether shots require individual trigger presses rather than continuous fire. |
| `fn ExWeaponInfo::has_sight_over(&self) -> bool` | Whether sight-over targeting is enabled for this weapon. |
| `fn ExWeaponInfo::sight_over_secs(&self) -> f32` | Duration in seconds for sight-over targeting. |
| `fn ExWeaponInfo::fire_se_name(&self) -> Option<&str>` | Sound event name played on firing, or `None` when not valid UTF-8. |
| `fn ExWeaponInfo::num(&self) -> u32` | Number of projectiles fired per trigger or burst. |
| `fn ExWeaponInfo::active_muzzle_index(&self) -> usize` | Index of the currently selected muzzle slot. |
| `fn ExWeaponInfo::muzzles(&self) -> &[ExWeaponMuzzleSlot; 10]` | All ten configured muzzle slots on this weapon extension. |
| `fn ExWeaponInfo::current_muzzle(&self) -> Option<ExWeaponMuzzleSlot>` | Copy of the active muzzle slot when in range and enabled, or `None` otherwise. |
| `fn ExWeaponInfo::advance_muzzle(&mut self)` | Advances `active_muzzle_index` to the next enabled muzzle slot, wrapping around the 10-slot array. |
| `fn ExWeaponInfo::emit_muzzle_effect(&mut self, use_core_fallback: bool)` | Plays the configured fire sound and emits the active muzzle's particle effect on the owner. |
| `fn ExWeaponInfo::max_spawned_entities(&self) -> usize` | Capacity of the tracked spawned-entity ring buffer. |
| `fn ExWeaponInfo::alloc_spawned_entity_slots(&mut self, capacity: i32) -> bool` | Allocates `capacity` tracked spawned-entity handle slots on the scene work heap. |
| `fn ExWeaponInfo::register_spawned_entity(&mut self, entity: &mut Entity)` | Records `entity` into the next ring-buffer slot, destroying any entity previously stored in that slot. |
| `fn ExWeaponInfo::destroy_spawned_entities(&mut self)` | Destroys every live entity currently tracked in this weapon's spawned-entity ring buffer. |
| `fn ExWeaponInfo::transform_spawned_entities(&mut self, transform: &Matrix4x4f)` | Applies rotation transform `transform` and resets the model on every live tracked spawned entity. |
| `fn ExWeaponInfo::transform_spawned_entities_by_matrix(&mut self, matrix: &Matrix4x4f)` | Applies position transform `matrix` to every live tracked spawned entity. |
| `fn ExWeaponInfo::schedule_spawned_bullets_despawn(&mut self, base_delay: f32)` | Clamps the remaining lifetime of every tracked `BehaviorBullet` around `base_delay` frames. |
| `fn ExWeaponInfo::detach_bullets(&mut self)` | Detaches every live tracked `BehaviorBullet`, zeroing its attachment offsets and extending its lifetime. |
