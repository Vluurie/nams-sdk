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

## `nierbindings::gameext::player::flight_unit_manager`

The flight unit manager and the flight-unit state a character holds.

Source: [flight_unit_manager.rs](../../../../nams/nierbindings/src/gameext/player/flight_unit_manager.rs)

| Item | What it does |
| --- | --- |
| `struct FlightUnitManagerRef` | Read view of the flight unit manager, valid while the scene token is borrowed. |
| `fn FlightUnitManagerRef::of(_scene: &'t Scene<'_>) -> Option<Self>` | Borrows the flight unit manager on the scene thread; `None` before the scene allocates its managers, after scene cleanup, or when its allocation failed. |
| `fn FlightUnitManagerRef::flight_units(self) -> impl Iterator<Item = &'t BehaviorFlightUnit>` | Flight units registered in the scene; a dead unit stays registered until the next per-frame prune and is skipped here. |
| `fn FlightUnitManagerRef::nearest_flight_unit(self, mut origin: cVec3, exclude: Option<&BehaviorFlightUnit>) -> Option<&'t BehaviorFlightUnit>` | Closest registered unit to the world position `origin`, skipping `exclude` and units without object flag bit 1, 2 or 3; `None` when none lies within about 9999 world units. |
| `fn Pl0000::in_flight_unit_mode(&self) -> bool` | Whether the character is in flight-unit mode, set only when a flight unit is spawned onto it and cleared when that mode ends or on continue; holding a flight unit does not imply it. |
| `fn Pl0000::get_on_flight_unit(&self) -> Option<&BehaviorFlightUnit>` | Flight unit the character is about to board: the one in reach of the played character, or the unit assigned to a buddy to board. |
| `fn Pl0000::get_on_flight_unit_remaining(&self) -> f32` | Seconds the get-on flight unit stays in reach: refreshed to 0.2 while an active unit is within 4 world units of the played character, counted down by the time scale, and dropped at zero. |
| `fn Pl0000::try_get_on_flight_unit(&mut self) -> bool` | Starts boarding the get-on flight unit and clears the input buffers, true on success; among other checks it needs player control, a running reach timer, the character within 2 world units of the boarding point and a buffered interact, and the flight unit tick runs the same checks for the played character. |
| `fn Pl0000::flight_unit_from_phase_event(&self) -> bool` | Whether a script phase event started flight-unit mode; it stays set after the mode ends another way, until the phase event ends it or the character continues. |
| `fn Pl0000::flight_unit_damage_effect_active(&self) -> bool` | Whether the scripted flight-unit damage effect plays its spark and error sound loops; cleared only once the front shooting section is over or the character continues. |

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
| `fn Pl0000::start_overclock_effect(&mut self)` | Starts only the Overclock look, sound, music, flag and countdown on this character; the slow motion is started separately with `SloMoMut::start`. |
| `fn Pl0000::end_overclock_effect(&mut self)` | Fades out the Overclock look, plays its end sound and music and clears the flag; no-op while the flag is clear, and it does not stop the slow motion, whose tick calls it when the slow motion ends. |
| `fn Pl0000::is_overclock_active(&self) -> bool` | Whether the Overclock look runs on this character; a reset for continue clears it without running the end effect. |
| `fn Pl0000::recovered_chips(&self) -> [PassiveSkill; 3]` | The three chips copied from a recovered body, counted only while `is_recovered_chips_active`; chip effects read their level both raw and minus one, and the constructor and a reset for continue clear the id to 0, not `Empty`. |
| `fn Pl0000::auto_heal_delay_elapsed(&self) -> f32` | Seconds of scaled time since the Auto-Heal delay last reset (damage, no Auto-Heal chip, full health or one unknown state); healing starts once it reaches the chip's delay, and it stops growing then. |
| `fn PlayerInventoryWithCounters::apply_chip_set(&mut self, set: ChipSet)` | Clears the 100 chip slots of the controlled character and its partner and fills them with the chips equipped in `set` of this inventory's player data; it always targets the controlled character, returns at once, partner included, when none is resolved, and is a no-op without player data. |
| `fn PlayerInventoryWithCounters::apply_chip_set_to(&mut self, pl: &mut Pl0000, set: ChipSet)` | Clears the 100 chip slots of `pl` and fills them with the chips equipped in `set` of this inventory's player data; no-op without player data. |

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
| `fn Pl0000::last_attack_weapon_index(&self) -> i32` | Weapon slot 0..=4 of the last attack start, the slot the chain carries over from; attacks started through the weapon set 2 path do not update it. |
| `fn Pl0000::air_light_attack_locked(&self) -> bool` | Whether light attacks are refused in the air; cleared every update on the ground, and heavy attacks and the weapon set 2 attack path ignore it. |
| `fn Pl0000::set_air_light_attack_locked(&mut self, locked: bool)` | Allows or forbids further light air attacks; every update on the ground clears the lock, and heavy attacks and the weapon set 2 attack path ignore it. |
| `fn Pl0000::air_weapon_switch_count(&self) -> i32` | Weapon set switches since an air attack first started, -1 when none started since the character last touched the ground; the second switch locks light air attacks. |

## `nierbindings::gameext::player::player_damage`

Damage a playable character takes.

Source: [player_damage.rs](../../../../nams/nierbindings/src/gameext/player/player_damage.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::damage_taken(&mut self, _scene: &Scene<'_>, damage: i32, damage_scale: f32, melee: bool) -> i32` | Health points this character would lose to a hit of `damage`, after its level's defence, `damage_scale`, the melee or ranged defence chip and buff picked by `melee`, the difficulty and berserk; 0 while it cannot be damaged, and a `damage` below 1 comes back unchanged. |

## `nierbindings::gameext::player::player_death`

The player's death and the death sequence after it.

Source: [player_death.rs](../../../../nams/nierbindings/src/gameext/player/player_death.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::is_dying(&self) -> bool` | Whether this character is in one of its death states, on foot or in a flight unit. |
| `fn Pl0000::start_death(&mut self) -> bool` | Kills this character as an instant-death hit does: health 0 and the death animation, after which the controlled character starts the death sequence unless a scene flag holds it back; false and nothing changes while it is already dying. |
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

## `nierbindings::gameext::player::player_lock_on`

A playable character's lock-on target.

Source: [player_lock_on.rs](../../../../nams/nierbindings/src/gameext/player/player_lock_on.rs)

| Item | What it does |
| --- | --- |
| `fn Pl0000::lock_on_target(&self) -> Option<EntityHandle>` | The entity this character holds a lock-on on, `None` without a lock or once that entity is gone. |
| `fn Pl0000::lock_on_to(&mut self, mut target: EntityHandle) -> bool` | Locks onto `target` as a toggled lock-on that the next short lock-on press releases; false without a change when `target` is this character, gone, hacked or not targetable, and the lock-on update drops it on hard difficulty and above, in some modes such as fishing, or once the target dies, leaves lock range (50 m for most targets) or stays out of sight for 2 seconds. |
| `fn Pl0000::release_lock_on(&mut self)` | Drops the lock-on target at once; a lock-on press seen by this character's next lock-on update starts a new target search. |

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

## `nierbindings::gameext::player::playerext`

`Pl0000`: a playable character.

Source: [playerext.rs](../../../../nams/nierbindings/src/gameext/player/playerext.rs)

| Item | What it does |
| --- | --- |
| `fn controlled_character_type() -> crate::bindings::Hw::SaveData::PlayerCharacterType` | Returns the [PlayerCharacterType] of the currently controlled player. |
| `fn eObj::is_a2(self) -> bool` | True for BOTH A2 variants (pl0100, pl0101) |
| `const fn eObj::is_9s(self) -> bool` | True for BOTH 9s variants (pl0200, pl0203) |
| `const fn eObj::is_2b(self) -> bool` | True only for `pl0000`, not for the other `pl000x` ids. |
| `fn eObj::spawn_as(self, ctor_name: &str) -> Option<&'static mut crate::bindings::cModel::Behavior::Entity>` | Spawns an entity with this eObj as the model index and the given constructor name. |
| `fn ParticleTargetInfo::new() -> Self` | Creates a zeroed and ctor-initialized ParticleTargetInfo. |
| `fn ParticleTargetInfo::from_player(pl: &mut Pl0000) -> Self` | Populates this info from a player (body, weapons, wig, accessory). |
| `fn ParticleTargetInfo::for_socket(entity: &mut Entity, socket: &mut ParticleSocket) -> Self` | A fresh target info whose only target is `entity` and whose particle socket is `socket`. |
| `fn ParticleTargetInfo::with_active(mut self, active: bool) -> Self` |  |
| `fn ParticleTargetInfo::set_socket(&mut self, socket: &mut ParticleSocket)` | Sets the particle socket. |
| `fn ParticleTargetInfo::set_target_pos(&mut self, pos: &mut cVec4)` | Sets the target position. |
| `fn ParticleTargetInfo::set_active(&mut self, enabled: bool)` | Sets whether this particle info is active. |
| `fn ParticleTargetInfo::assign_target(&mut self, entity: *mut crate::bindings::cModel::Behavior::Entity, slot: u8)` | Assigns an entity as a target on this PTI. |
| `fn ParticleTargetInfo::emit(&mut self, model: eObj, particle_id: i32)` | Emits via ModelIndex::EmitParticle (used by dodge, combat effects). |
| `fn ParticleTargetInfo::emit_targeted(&mut self, particle_id: i32)` | Emits via the EffectContainerId path (used by mirage, specials, etc.). This is distinct from `emit()` which uses ModelIndex::EmitParticle. |
| `fn ParticleTargetInfo::emit_for(&mut self, mut target: EffectContainerId, particle_id: i32)` | Emits `particle_id` from the resource registered for `target`. |
| `fn ParticleTargetInfo::emit_for_at(&mut self, mut target: EffectContainerId, particle_id: i32, offset: cVec3)` | `Self::emit_for` with the emitter moved by `offset` in the space it is attached to. |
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
| `fn Pl0000::wp_parent(&mut self, slot: usize) -> Option<&mut BehaviorWpParent>` | The player's `BehaviorWpParent` for `slot` — `wp_parent_handle_arr_5` is the weapon-parent analogue of `Self::weapon`'s `weapon_handle_arr_5` (same 5-slot layout). RTTI-checked and null-/stale-handle-safe. |
| `fn Pl0000::cur_weapon(&mut self) -> Option<&mut BehaviorWeapon>` | `Self::weapon` for the current weapon slot; `None` also while the current slot index is negative. |
| `fn Pl0000::equipped_weapon_ids(&mut self) -> [Option<i32>; 5]` | The weapon id of the weapon in each of the five slots, `None` where `Self::weapon` finds none. |
| `fn Pl0000::has_weapon_equipped(&mut self, weapon_id: i32) -> bool` | Whether one of the five weapon slots holds a weapon with the weapon id `weapon_id`. |
| `fn Pl0000::has_equipped_weapon(&mut self, weapon: EWeapon) -> bool` | Whether one of the five weapon slots holds `weapon`. |
| `fn Pl0000::side_snap_enabled(&self) -> bool` | Whether side snap is on for the input device the controller reads: the keyboard's flag while the keyboard is enabled, else the gamepad's while the gamepad is enabled. While it is on, movement turns the facing to the camera yaw plus or minus 90 degrees. A path camera that does not adjust the camera switches it on, and every physics and input update clears it. |
| `fn Pl0000::bab_mut(&mut self) -> &mut BehaviorAppBase` | Shorthand for `&mut self.BehaviorAppBase`. |
| `fn Pl0000::sub_state(&self) -> u32` | Current sub_state of the behavior state machine. |
| `fn Pl0000::advance_sub_state(&mut self)` | Advances sub_state by 1. |
| `fn Pl0000::state_variant(&self) -> u32` | Current lockon state. |
| `fn Pl0000::set_state_variant(&mut self, variant: u32)` |  |
| `fn Pl0000::has_lockon(&mut self) -> bool` | Returns whether this player has an active lock-on target. |
| `fn Pl0000::resolve_lockon_ptr(&mut self) -> *mut ExLockOn` | The lock-on extension of the manual lock-on target, null when the handle points to no entity or the entity carries none. A pointer, so the caller holds no borrow on `self`. |
| `fn Pl0000::teleport(&mut self, new_location: &cVec3, new_rotation: &cVec3)` | Teleports cleanly without voids etc. Uses Pl0000::ResetPlayerAtPosRot. Resets the camera to the player and applies no freeze frames. |
| `fn Pl0000::teleport_with(&mut self, new_location: &cVec3, new_rotation: &cVec3, reset_camera: bool, freeze_duration: f32)` | Full-control variant of `teleport`. `reset_camera = true` re-targets the camera at the player; `freeze_duration` (seconds) holds input/ animation briefly to mask the position jump. |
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
| `fn Pl0000::reroll_random_parameter(&mut self)` | Re-rolls `randomized_0x12a78` from `random_min` / `random_max` |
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
| `fn Pl0000::apply_damage_player(&mut self, damage: i32, param_3: i32, damage_scale: f32, param_5: i32)` | Applies one hit of `damage`, scaled by `damage_scale`, honouring invincibility, chips and death. |
| `unsafe fn Pl0000::play_hit_effect_and_sound(&mut self, socket: *mut ParticleSocket, dmg: *mut cDmgHitWk, hit_pos: *mut cVec4, hit_dir: *mut cVec4, mute_sound: i32, flags: u32)` | Plays the hit particle on `socket` and the hit sound for `dmg`. Safety: `socket`, `dmg`, `hit_pos`, and `hit_dir` must be valid pointers for the duration of the call (or null where permitted). |
| `fn Pl0000::play_sound_related(&mut self, name: *const u8, flags: u32) -> u32` | Emits the sound `name` on this player and returns its handle. |
| `fn Pl0000::vfunc_0x4d8(&mut self) -> u32` | Bit 9 of the object flags. |
| `fn Pl0000::shooting_anchor_matrix(&mut self) -> Option<crate::bindings::Math::Matrix4x4f>` | The world matrix of the entity that carries a shooting section outside an air path, `None` outside such a section or while that entity is gone. |
| `fn played_character() -> Option<&'static mut Pl0000>` | The character the player controls right now, `None` when there is none. |

## `nierbindings::gameext::player::plfacemask_ext`

Source: [plfacemask_ext.rs](../../../../nams/nierbindings/src/gameext/player/plfacemask_ext.rs)

| Item | What it does |
| --- | --- |
| `fn PlFaceMask::sync_player_handle(&mut self, player: &mut Pl0000)` | Syncs the playerHandle field from the player's entity info. Required so that CopyBonesFromPlayer can find the correct player. |
| `fn PlFaceMask::update_visibility_and_effects(&mut self)` | Runs the vanilla UpdateVisibilityAndEffects which syncs transparency, copies bones from the player, and handles hacking particle effects. |
| `fn PlFaceMask::show_mesh_by_name(&mut self, name: &str)` | Shows a single mesh by name on this accessory entity. |
| `fn PlFaceMask::hide_all_meshes(&mut self)` | Hides all meshes on this accessory entity. |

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
