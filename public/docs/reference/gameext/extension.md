# `nierbindings::gameext::extension`

_Generated from the comments in the source._

## `nierbindings::gameext::extension`

Extensions: what a behavior can take part in.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/extension/mod.rs)

| Item | What it does |
| --- | --- |
| `trait ExtensionClass` | An extension class: the type id its instances answer to, the key the extension map stores them under. |
| `fn BehaviorExtension::attach(&mut self, owner: &mut Behavior) -> bool` | Binds this extension to `owner`: a previous owner is unbound first, then the extension is entered into `owner`'s extension map under the type ids it reports and its own attach hook runs. `false` when that hook declines; the entry is removed again in that case. |
| `fn BehaviorExtension::detach(&mut self)` | Unbinds this extension from its owner by running its detach hook, removing it from the owner's extension map, and clearing its owner reference. |
| `fn BehaviorExtension::is_attached(&self) -> bool` | Whether this extension is attached to a behavior's extension table (non-null owner slot pointer). |
| `fn BehaviorExtension::owner(&self) -> Option<&Behavior>` | The behavior this extension is attached to, `None` before it is attached or when the extension map it points to names no owner. |
| `fn BehaviorExtension::owner_mut(&mut self) -> Option<&mut Behavior>` | Mutable access to the behavior this extension is attached to, `None` before it is attached or when the extension map it points to names no owner. |
| `fn BehaviorExtension::downcast_mut<E: ExtensionClass>(&mut self) -> Option<&mut E>` | This extension as `E` when its own type check answers `E`'s type id, `None` otherwise. |
| `fn BehaviorExtensionInfo::get_mut<E: ExtensionClass>(&mut self) -> Option<&mut E>` | The extension of class `E` attached to this behavior, `None` when it carries none. |
| `fn BehaviorExtensionInfo::get_ex_action_state_mut(&mut self) -> Option<&mut ExActionState>` | The extension that holds a placed entity's HAP state (`CREATED`, `DISABLE`, …), the one a `ConditionBlock` entity-state condition reads; `None` for an entity no layout placed. |
| `fn BehaviorExtensionInfo::get_ex_send_command_mut(&mut self) -> Option<&mut ExSendCommand>` | The extension that takes the command labels a `SendCommand` addresses to this entity; `None` for a behavior without one, which answers every such command with no. |
| `fn ExActionState::state(&self) -> &HapState` | Current HAP action state carried by this extension. |
| `fn ExActionState::state_mut(&mut self) -> &mut HapState` | Mutable access to the HAP action state carried by this extension. |
| `fn ExActionState::set_state_and_signal(&mut self, state_crc: u32, value: i32)` | Updates the stored action state to `state_crc` with `value`, signaling the owning behavior when the CRC changes. |
| `fn ExLayoutParent::has_layout_parent(&self) -> bool` | Whether this entity currently follows a parent layout transform. |
| `fn ExLayoutParent::layout_position(&self) -> cVec3` | Cached position read from the entity's layout record. |
| `fn ExLayoutParent::layout_rotation(&self) -> cVec3` | Cached euler rotation read from the entity's layout record. |
| `fn ExLayoutParent::layout_matrix(&self) -> &Matrix4x4f` | Cached transform matrix built from the entity's layout record. |
| `fn ExLayoutParent::world_position(&self) -> cVec4` | Computed world position after applying parent layout and relative offset. |
| `fn ExLayoutParent::relative_position(&self) -> cVec4` | Local offset relative to the parent layout transform. |
| `fn ExLayoutParent::orientation_matrix(&self) -> &Matrix4x4f` | Additional orientation matrix composed onto the parent layout rotation. |
| `fn ExLayoutParent::update_transform(&mut self)` | Recomputes and applies the owning behavior's world rotation and position from its layout parent. |
| `fn ExLayoutParent::update_pos_from_world_pos(&mut self, mut target_world_pos: cVec4)` | Updates `relative_pos` so the layout-parented transform lands at `target_world_pos`. |
| `fn ExLayoutParent::update_orientation_matrix(&mut self, mut target_direction: cVec4)` | Updates `orientation_matrix` to rotate the layout parent's forward axis toward `target_direction`. |
| `fn ExIK::init(&mut self, part_count: u32, entity: &mut Entity) -> bool` | Allocates `part_count` two-bone IK limb solvers on the scene work heap and binds `entity` as the owner. |
| `fn ExIK::set_part_params(&mut self, part_index: u32, mut pole_axis: cVec4, upper_bone_id: u32, middle_bone_id: u32, end_bone_id: u32, min_offset_y: f32, raycast_half_length: f32, align_foot_to_normal: bool, use_ref_bone: bool)` | Configures limb solver `part_index` with pole axis, three bone IDs, vertical clamp, raycast half-length, and alignment flags. |
| `fn ExIK::set_pelvis_bone(&mut self, bone_id: Option<u16>)` | Sets the bone receiving pelvis vertical offset (`None` for the model root transform) and clears the applied flag. |
| `fn ExIK::disable_pelvis_offset(&mut self)` | Disables pelvis vertical offset by setting the pelvis bone id to `-2`. |
| `fn ExIK::pelvis_bone_id(&self) -> Option<u16>` | Configured pelvis bone id, or `None` when targeting the model root or disabled. |
| `fn ExIK::is_pelvis_offset_enabled(&self) -> bool` | Whether pelvis offset adjustment is enabled (bone id greater than `-2`). |
| `fn ExIK::pelvis_offset_y(&self) -> f32` | Current smoothed vertical offset applied to the pelvis bone. |
| `fn ExIK::is_pelvis_offset_applied(&self) -> bool` | Whether the pelvis vertical offset is currently applied to the skeleton. |
| `fn ExIK::update_foot_ik(&mut self, raycast_enabled: bool)` | Runs two-bone foot IK on all configured limbs; pass `true` to raycast ground or `false` to decay toward zero. |
| `fn ExIK::apply_pelvis_offset_y(&mut self)` | Saves the pelvis bone's local Y translation and adds `pelvis_offset_y` to it. |
| `fn ExIK::restore_pelvis_offset_y(&mut self)` | Restores the pelvis bone's local Y translation saved by `Self::apply_pelvis_offset_y`. |
| `fn ExIK::reset_state(&mut self)` | Clears pelvis and per-limb offsets and resets every limb's smoothed ground normal to up. |
| `fn ExIK::parts(&self) -> &[cPartsIK]` | Configured two-bone IK limb entries. |
| `fn ExIK::parts_mut(&mut self) -> &mut [cPartsIK]` | Mutable access to configured two-bone IK limb entries. |
| `fn ExEmInfo::info_count(&self) -> usize` | Number of enemy attack info entries loaded into this extension. |
| `fn ExEmInfo::active_info_index(&self) -> usize` | Index of the currently active attack info entry. |
| `fn ExEmInfo::part_index(&self) -> i32` | Current part index within the active enemy attack move. |
| `fn ExEmInfo::is_first_part(&self) -> bool` | Whether the active enemy attack move is on its first part. |
| `fn ExEmInfo::cooldown_timer(&self) -> f32` | Remaining cooldown timer in 60 Hz frames. |
| `fn ExEmInfo::cooldown_info_index(&self) -> Option<usize>` | Index of the attack info currently on cooldown, or `None` when none is on cooldown. |
| `fn ExEmInfo::current_em_info(&self) -> Option<&Em_Info>` | Currently active `Em_Info` entry, or `None` when `active_info_index` is out of range. |
| `fn ExEmInfo::current_move(&self) -> ComboMoveRef<'_>` | Read view of the currently loaded enemy attack move entry. |
| `fn ExEmInfo::has_current_move_flag21(&self) -> bool` | Whether the active move has bit 21 (`flags_0 >> 21`) set. |
| `fn ExEmInfo::is_active_info_turn_scale_enabled(&self) -> bool` | Whether the active attack info enables target-angle turn scaling. |
| `fn ExEmInfo::calc_attack_turn_scale(&self, target: &mut Entity) -> f32` | Computes the turn-speed multiplier toward `target` for the active attack, returning `1.0` when disabled or unowned. |
| `fn ExEmInfo::select_direct_attack(&mut self, direct_attack_no: i32) -> bool` | Searches the table for a direct attack matching `direct_attack_no` and parses its first part into `current_move`. |
| `fn ExEmInfo::play_current_move_anim(&mut self, anim_mgr: &mut AnimationManager, weapon: Option<&mut BehaviorWeapon>)` | Plays the active move's animation and sequence on `anim_mgr`, optional `weapon`, and any mounted partner. |
| `fn ExEmInfo::tick_cooldown_timer(&mut self)` | Decrements `cooldown_timer` using the owner's scaled frametime and clears `cooldown_info_index` at zero. |
| `fn ExEmInfo::tick_current_move_timer(&mut self, dt: f32) -> bool` | Subtracts `dt` from the current move's `time_limit` when timed, returning whether it expired. |
| `fn ExEmInfo::next_part(&mut self) -> bool` | Advances the active enemy attack to its next part and parses it into `current_move`. |
| `fn ExEmInfo::branch_hit(&mut self) -> bool` | Branches the active enemy attack to its hit follow-up part. |
| `fn ExEmInfo::branch_scr_hit(&mut self) -> bool` | Branches the active enemy attack to its terrain-hit follow-up part. |
| `fn ExEmInfo::branch_land(&mut self) -> bool` | Branches the active enemy attack to its landing follow-up part. |
| `fn ExEmInfo::branch_near(&mut self, target: &mut Entity, max_dist: f32) -> bool` | Branches to the near-target follow-up part when `target`'s lock-on point is within horizontal distance `max_dist`. |
| `fn ExBezierPath::clear(&mut self)` | Clears the loaded bezier path and releases its parsed XML data. |
| `fn ExBezierPath::load_enemy_way(&mut self, way_index: u32, snap_to_nearest: bool)` | Loads `rXXX_EnemyWayYY.bxm` for the current room and `way_index`, optionally snapping to the owner's nearest curve point. |
| `fn ExBezierPath::advance_path(&mut self, dt: f32) -> bool` | Advances along the bezier path by `dt`, returning `true` when the path is finished or inactive. |
| `fn ExBezierPath::advance_path_guided(&mut self, speed: f32, turn_rate: f32) -> bool` | Advances along the bezier path with `speed` and `turn_rate`, returning `true` when finished or inactive. |
| `fn ExBezierPath::advance_path_with_rotation(&mut self, speed: f32, turn_rate: f32) -> bool` | Advances along the bezier path in reverse-guided mode with `speed` and `turn_rate`, returning `true` when finished or inactive. |
| `fn ExWaypoint::is_enabled(&self) -> bool` | Whether waypoint navigation is currently enabled on this extension. |
| `fn ExWaypoint::set_enabled(&mut self, enabled: bool)` | Enables or disables waypoint navigation on this extension. |
| `fn ExWaypoint::graph_index(&self) -> i32` | Navigation graph index bound to this extension (negative selects the default graph). |
| `fn ExWaypoint::target_handle(&self) -> EntityHandle` | Handle of the entity currently tracked as the waypoint destination. |
| `fn ExWaypoint::set_target_handle(&mut self, handle: EntityHandle)` | Sets the target entity handle tracked as the waypoint destination. |
| `fn ExWaypoint::is_path_bound(&self) -> bool` | Whether a navigation path is currently bound and active. |
| `fn ExWaypoint::has_advanced_node(&self) -> bool` | Whether the cursor advanced to a new waypoint node during the last update. |
| `fn ExWaypoint::has_reached_goal(&self) -> bool` | Whether the owner reached the goal node during the last update. |
| `fn ExWaypoint::current_node_pos(&self) -> cVec4` | World position of the active intermediate waypoint node (or target when direct). |
| `fn ExWaypoint::goal_node_pos(&self) -> cVec4` | World position of the path's goal node (or target when direct). |
| `fn ExWaypoint::step_index(&self) -> i32` | Current step index along the bound navigation path. |
| `fn ExWaypoint::step_count(&self) -> u32` | Total number of nodes along the bound navigation path. |
| `fn ExWaypoint::blocked_time(&self) -> f32` | Accumulated seconds spent without an active waypoint node. |
| `fn ExWaypoint::blocked_max(&self) -> f32` | Seconds allowed without an active node before requesting a fresh path. |
| `fn ExWaypoint::set_blocked_max(&mut self, secs: f32)` | Sets the maximum blocked duration in seconds before triggering path re-binding. |
| `fn ExWaypoint::create_route(&mut self, graph_index: i32)` | Allocates and attaches a route cursor on navigation graph `graph_index` (negative selects the default graph). |
| `fn ExWaypoint::reset_path_state(&mut self)` | Clears the target handle, active nodes, edges, and blocked timer on this extension. |
| `fn ExWaypoint::pre_update(&mut self)` | Runs one waypoint pathfinding and node-advance step toward the bound target entity. |
| `fn ExAnimationTable::has_anim_type(&self, anim_type: i32) -> bool` | Whether this animation table contains at least one entry for `anim_type`. |
| `fn ExAnimationTable::select_anim(&mut self, anim_type: i32, part_index: i32, variant_index: Option<i32>) -> Option<String>` | Selects an animation for `anim_type`, `part_index`, and optional `variant_index` (`None` chooses randomly on part 0), returning its clip name. |
| `fn ExAnimationTable::reset_active_anim(&mut self)` | Clears the currently selected animation entry back to `"0000"`. |
| `fn ExPartsRegionTable::apply_damage_to_part(&mut self, hit: &mut cDmgHitWk) -> bool` | Applies `hit` damage to the matching intact breakable part region, returning `true` when a part breaks. |
| `fn ExBaseInfo::size_class(&self) -> i32` | Enemy size class identifier parsed from base info. |
| `fn ExBaseInfo::base_hp(&self) -> i32` | Base hit points before level scaling. |
| `fn ExBaseInfo::stun_limit(&self) -> i32` | Stun gauge threshold required to trigger stun. |
| `fn ExBaseInfo::stun_timer(&self) -> i32` | Stun duration timer in frames. |
| `fn ExBaseInfo::escape_enabled(&self) -> bool` | Whether flee/escape AI behavior is enabled. |
| `fn ExBaseInfo::reflect_enabled(&self) -> bool` | Whether projectile reflection is enabled. |
| `fn ExBaseInfo::base_exp(&self) -> i32` | Base experience points rewarded on defeat. |
| `fn ExBaseInfo::equip_weapon_obj(&self) -> Option<eObj>` | Object id of the equipped primary weapon, when enabled. |
| `fn ExBaseInfo::equip_sub_weapon_obj(&self) -> Option<eObj>` | Object id of the equipped secondary weapon, when enabled. |
| `fn ExBaseInfo::def_dist(&self) -> f32` | Default combat engagement distance in metres. |
| `fn ExBaseInfo::turn_rate(&self) -> f32` | Base turning speed rate. |
| `fn ExBaseInfo::turn_limit(&self) -> f32` | Maximum turning angle limit. |
| `fn ExBaseInfo::brand_enabled(&self) -> bool` | Whether brand/mark effects are allowed on this enemy. |
| `fn ExBaseInfo::control_hack_enabled(&self) -> bool` | Whether remote-control hacking is allowed on this enemy. |
| `fn ExBaseInfo::talk_dist(&self) -> f32` | Interaction talk distance in metres. |
| `fn ExBaseInfo::pod_jump_time(&self) -> f32` | Pod jump window duration in seconds. |
| `fn ExEnemyAreas::current_flags(&self) -> EnemyAreasFlags` | Current frame's enemy-area status flags. |
| `fn ExEnemyAreas::previous_flags(&self) -> EnemyAreasFlags` | Previous frame's enemy-area status flags. |
| `fn ExNpc::clear_and_save_flags(&mut self)` | Saves the current NPC extension flags into the previous-frame slots and clears the active flags. |
| `fn ExNpc::enable_and_save_flags(&mut self)` | Saves the current NPC extension flags into the previous-frame slots and enables the active flags. |

## `nierbindings::gameext::extension::ex_attack`

Source: [ex_attack.rs](../../../../nams/nierbindings/src/gameext/extension/ex_attack.rs)

| Item | What it does |
| --- | --- |
| `struct HitParams` | What a hit does on contact: `flags` is the reaction set (`0x65` = the plain enemy melee hit), `damage` the HP taken. |
| `fn ExAttack::new() -> Self` | A constructed extension without hits; call `attach` once the owner is spawned. |
| `fn ExAttack::try_init(&mut self, hits: u32) -> bool` | Allocates `hits` attack bodies on the scene work heap, returning `false` when allocation fails. |
| `fn ExAttack::attach(&mut self, owner: &mut Behavior, hits: u32)` | Enters the extension into `owner`'s extension map and allocates `hits` attack bodies. |
| `fn ExAttack::reset_hits(&mut self)` | Clears every hit body; call at the start of each frame before inserting again. |
| `fn ExAttack::destroy(&mut self)` | Frees the hit bodies and turns this into a plain extension; it is not taken out of its owner's extension map. |
| `fn ExAttack::hit_count(&self, index: u32) -> i32` | How often hit `index` connected since it was last inserted. |
| `fn ExAttack::has_hit_connected(&self) -> bool` | Whether any attack body on this extension has connected with a target. |
| `fn ExAttack::first_hit_entity(&self) -> Option<&Entity>` | Owner entity of the first hit body that recorded contact, or `None` when none connected. |
| `fn ExAttack::first_hit_entity_mut(&mut self) -> Option<&mut Entity>` | Mutable owner entity of the first hit body that recorded contact, or `None` when none connected. |
| `fn ExAttack::insert_sphere(&mut self, index: u32, types: i32, owner: &mut cObj, pos: cVec3, radius: f32, params: HitParams) -> bool` | Places hit `index` as a sphere of `radius` at `pos`, dealt by `owner`, with the damage `params`; `false` when there is no such hit. |
| `fn ExAttack::get_hit_by_index(&self, index: u32) -> Option<&cAtHit>` | Hit body `index` of this extension, `None` when `index` is not below the number of hit bodies. |
| `fn ExAttack::get_hit_by_index_mut(&mut self, index: u32) -> Option<&mut cAtHit>` | Hit body `index` of this extension for changes, `None` when `index` is not below the number of hit bodies. |

## `nierbindings::gameext::extension::ex_catch`

The entity a behavior is handling.

Source: [ex_catch.rs](../../../../nams/nierbindings/src/gameext/extension/ex_catch.rs)

| Item | What it does |
| --- | --- |
| `fn ExCatch::link(&mut self, entity: &mut Entity)` | Points the extension at `entity` and sets its flag. |
| `fn ExCatch::target_handle(&self) -> EntityHandle` | Handle of the currently linked target entity. |
| `fn ExCatch::is_linked(&self) -> bool` | Whether a target entity is currently linked. |
| `fn ExCatch::catch_state(&self) -> i32` | Current catch substate identifier. |
| `fn ExCatch::catch_matrix(&self) -> &Matrix4x4f` | Transform matrix used to position the caught target. |
| `fn ExCatch::catch_position(&self) -> cVec3` | Position offset applied to the caught target. |
| `fn ExCatch::set_catch_position(&mut self, pos: cVec3)` | Sets the position offset applied to the caught target. |
| `fn ExCatch::catch_rotation(&self) -> cVec3` | Euler rotation offset applied to the caught target. |
| `fn ExCatch::set_catch_rotation(&mut self, rot: cVec3)` | Sets the euler rotation offset applied to the caught target. |
| `fn ExCatch::apply_linked_transform(&mut self, target: &mut cModel)` | Copies the mutually linked partner's catch transform, position, and rotation onto `target`. |
| `fn ExCatch::linked_catch(&self) -> Option<&ExCatch>` | Borrows the partner `ExCatch` extension referenced by `target_handle`, or `None` when absent. |
| `fn ExCatch::linked_catch_mut(&mut self) -> Option<&mut ExCatch>` | Mutably borrows the partner `ExCatch` referenced by `target_handle`, returning `None` if absent or self-linked. |
| `fn ExCatch::is_mutually_linked(&self) -> bool` | Whether the target entity holds an active `ExCatch` that links back to this extension. |
| `fn ExCatch::is_linked_in_state2(&self) -> bool` | Whether the target entity's `ExCatch` is linked and in catch state 2. |
| `fn ExCatch::reset_state(&mut self)` | Clears the linked flag and resets `catch_state` to 0. |
| `fn ExCatch::owner_position(&self) -> Option<cVec3>` | World position of the owning behavior, or `None` when this extension has no owner. |

## `nierbindings::gameext::extension::ex_damage`

Source: [ex_damage.rs](../../../../nams/nierbindings/src/gameext/extension/ex_damage.rs)

| Item | What it does |
| --- | --- |
| `fn ExDamage::init(&mut self, receiver_count: u32, hit_count: u32) -> bool` | Allocates `receiver_count` hurtbox slots and `hit_count` recorded hit slots on the scene work heap. |
| `fn ExDamage::check_for_damage(&mut self) -> bool` | Resets the hit count and queries the damage manager for overlapping hits against this extension. |
| `fn ExDamage::append_hit(&mut self, hit: &cDmgHitWk)` | Appends a copy of `hit` into this extension's hit buffer when capacity permits. |
| `fn ExDamage::reset_hits(&mut self)` | Drops the hits this extension has gathered, its hit count back to 0, and clears the hit flag of each source attack body still registered. |
| `fn ExDamage::c_dmg_by_index_mut(&mut self, index: u32) -> Option<&mut cDmgWk>` | Returns the damage receiver at `index`, or `None` when out of bounds. |
| `fn ExDamage::set_receives_hits(&mut self, enabled: bool)` | Lets every damage receiver of this extension take hits again, or makes the damage check skip all of them. |
| `fn ExDamage::hit_count(&self) -> usize` | Number of hits currently recorded since the last reset. |
| `fn ExDamage::hits(&self) -> &[cDmgHitWk]` | Recorded hit entries accumulated since the last reset. |
| `fn ExDamage::hits_mut(&mut self) -> &mut [cDmgHitWk]` | Mutable recorded hit entries accumulated since the last reset. |
| `fn ExDamage::hit(&self, index: usize) -> Option<HitRef<'_>>` | Read view of recorded hit `index`, or `None` when out of range. |
| `fn ExDamage::hit_mut(&mut self, index: usize) -> Option<HitMut<'_>>` | Write view of recorded hit `index`, or `None` when out of range. |
| `fn ExDamage::receivers(&self) -> &[cDmgWk]` | All damage receiver hurtboxes owned by this extension. |
| `fn ExDamage::receivers_mut(&mut self) -> &mut [cDmgWk]` | Mutable access to all damage receiver hurtboxes owned by this extension. |
| `fn cDmgWk::receives_hits(&self) -> bool` | Whether this damage receiver accepts hits. |
| `fn cDmgWk::set_receives_hits(&mut self, enabled: bool)` | Lets this damage receiver take hits again, or makes the damage check skip it. |
| `fn cDmgWk::has_hit(&self) -> bool` | Whether this receiver recorded a contact. |
| `fn cDmgWk::hurtbox_group(&self) -> u32` | Hurtbox group identifier of this receiver. |
| `fn cDmgWk::hurtbox_flags(&self) -> u32` | Raw hurtbox status flags of this receiver. |
| `fn cDmgWk::shape_type(&self) -> i32` | Collision shape identifier of this receiver. |
| `fn cDmgWk::is_registered(&self) -> bool` | Whether this receiver is registered in the damage manager. |
| `fn cDmgWk::collision_radius(&self) -> f32` | Active collision radius in world units. |
| `fn cDmgWk::set_collision_radius(&mut self, radius: f32)` | Sets the active collision radius in world units, clamped at zero. |
| `fn cDmgWk::base_collision_radius(&self) -> f32` | Unscaled base collision radius in world units. |
| `fn cDmgWk::push_distance(&self) -> f32` | Active pushback separation distance in world units. |
| `fn cDmgWk::capsule_height(&self) -> f32` | Capsule height in world units. |
| `fn cDmgWk::damage_type(&self) -> DmgWkDamageType` | Damage reaction category of the last contact on this receiver. |
| `fn cDmgWk::damage_flags(&self) -> DamageTypeFlags` | Damage trait bitmask of the last contact on this receiver. |
| `fn cDmgWk::damage(&self) -> i32` | Damage value of the last contact on this receiver. |
| `fn cDmgWk::stun_damage(&self) -> i32` | Stun gauge damage of the last contact on this receiver. |
| `fn cDmgWk::damage_scale(&self) -> f32` | Damage multiplier of the last contact on this receiver. |
| `fn cDmgWk::critical_rate(&self) -> f32` | Critical hit rate of the last contact on this receiver. |
| `fn cDmgWk::hitstop_frames(&self) -> i32` | Hitstop duration in frames of the last contact on this receiver. |
| `fn cDmgWk::contact_point(&self) -> cVec3` | World position of the last contact on this receiver. |
| `fn cDmgWk::direction(&self) -> cVec3` | World direction of the last contact on this receiver. |
| `fn cDmgWk::ignores_reaction_thresholds(&self) -> bool` | Whether the last contact on this receiver ignores reaction damage thresholds. |
| `fn cDmgWk::source_entity(&self) -> EntityHandle` | Source entity handle of the last contact on this receiver. |
| `fn cDmgWk::damage_dealer(&self) -> EntityHandle` | Damage dealer entity handle of the last contact on this receiver. |
| `fn cDmgWk::weapon_id(&self) -> i32` | Weapon identifier of the last contact on this receiver. |
| `fn cDmgWk::init_sphere(&mut self, hurtbox_group: u32, owner: &mut Behavior, bone_idx: i32, mut offset: cVec4, radius: f32)` | Configures this receiver as a sphere hurtbox of `radius` on `owner` at `bone_idx` (`-1` for root) with local `offset`, and registers it in the damage manager. |
| `fn cDmgWk::init_obb_on_bone(&mut self, hurtbox_group: u32, owner: &mut Behavior, bone_id: i32, mut offset: cVec4, mut obb_size: cVec4)` | Configures this receiver as an oriented box hurtbox of `obb_size` on `owner` at `bone_id` (`-1` for root) with local `offset`, and registers it in the damage manager. |
| `fn cDmgWk::init_capsule(&mut self, hurtbox_group: u32, owner: &mut Behavior, bone_idx_a: i32, mut offset_a: cVec4, radius: f32, bone_idx_b: i32, mut offset_b: cVec4)` | Configures this receiver as a capsule hurtbox of `radius` between two bone-relative endpoints on `owner`, and registers it in the damage manager. |
| `fn cDmgWk::bind_bone(&mut self, bone_idx: i32, owner: &mut Behavior, endpoint_index: u8) -> bool` | Binds hurtbox endpoint `endpoint_index` (`0` or `1`) to `bone_idx` (`-1` for root) on `owner`, returning `false` when out of range or the bone is missing. |
| `fn cDmgWk::set_center_and_radius(&mut self, mut center: cVec4, radius: f32)` | Updates this receiver's local center offset and collision radius and refreshes its world bounds. |
| `fn cDmgWk::set_ignored_source_bit(&mut self, bit_index: u32)` | Marks attack source bit `bit_index` (`0..128`) as ignored by this receiver. |
| `fn cDmgWk::clear_ignored_source_bit(&mut self, bit_index: u32)` | Clears attack source bit `bit_index` (`0..128`) from this receiver's ignored mask. |
| `fn cDmgWk::set_allowed_source_bit(&mut self, bit_index: u32)` | Marks attack source bit `bit_index` (`0..128`) as allowed by this receiver. |

## `nierbindings::gameext::extension::ex_send_command`

Commands from a HAP list to a placed entity.

Source: [ex_send_command.rs](../../../../nams/nierbindings/src/gameext/extension/ex_send_command.rs)

| Item | What it does |
| --- | --- |
| `fn ExSendCommand::receive_command(&mut self, command: crc) -> bool` | Offers `command`, the crc of a label, to the extension; `true` when it took it, which ends the sending action in `DONE`. |
| `struct CommandReceiver` | A command extension that keeps the last label it was handed. |
| `fn CommandReceiver::new() -> Self` | Unbound, pointing at the shared vtable, until `Self::attach` binds it. |
| `fn CommandReceiver::attach(&mut self, owner: &mut Behavior) -> bool` | Unbinds a previous owner and enters the extension into `owner`'s extension map under the `ExSendCommand` type; from then on commands sent to the owner reach `Self::take`. |
| `fn CommandReceiver::take(&mut self) -> Option<u32>` | The crc of the last command label since the previous call (`crc32("OPEN")` for `<label>OPEN</label>`), `None` when nothing arrived. A later command overwrites an unread earlier one. |

## `nierbindings::gameext::extension::lock_on`

Source: [lock_on.rs](../../../../nams/nierbindings/src/gameext/extension/lock_on.rs)

| Item | What it does |
| --- | --- |
| `fn ExLockOn::set_mode(&mut self, mode: ExLockOnMode)` | Takes the owner's entity out of the lock-on list and adds it again under `mode`; the extension must have an owner, which is not checked. |
| `fn ExLockOn::get_lockon_location(&self) -> cVec3` | World position of the lock-on point: the custom lock-on point when one is set, else the lock-on offset placed on the lock-on bone or the model transform; the world origin without an owner or when the bone does not resolve. |
| `fn ExLockOn::is_targetable(&self) -> bool` | Whether lock-on searches, enemy aggro, camera focus, hacking and the player's head turn may pick this entity; it stays in the lock-on list either way, interaction prompts ignore it, and a player character has a second flag some paths set with it. |
| `fn ExLockOn::set_targetable(&mut self, on: bool)` | Lets lock-on searches, enemy aggro, camera focus, hacking and the player's head turn pick this entity, or hides it from them; it stays in the lock-on list and interaction prompts ignore the flag. |
| `fn ExLockOn::lockon_bone_id(&self) -> Option<u16>` | Model bone id the lock-on point sits on, `None` for the model's own transform; only the low 16 bits count, an id the model lacks puts the point at the world origin, and a custom lock-on point overrides it. |
| `fn ExLockOn::lockon_offset(&self) -> cVec3` | Offset of the lock-on point from its bone, in metres in the bone's space; the fourth lane is copied but never read. |
| `fn ExLockOn::radius(&self) -> f32` | Body radius in metres that proximity searches and AI follow take off the distance to the lock-on point and that the talk distance starts from; the main lock-on target search does not take it off. |
| `fn ExLockOn::set_radius(&mut self, metres: f32)` | Sets the body radius in metres that proximity searches and AI follow take off the distance to the lock-on point and that the talk distance starts from; the main lock-on target search does not take it off. |
| `fn ExLockOn::max_distance(&self) -> Option<f32>` | Farthest distance in metres this entity can be locked on from, `None` for no limit; only lock-on list searches read it, the main target search against the plain distance and the proximity search against the distance minus the body radius. |
| `fn ExLockOn::set_max_distance(&mut self, metres: Option<f32>)` | Sets the farthest distance in metres this entity can be locked on from, `None` or 0 and below for no limit; only lock-on list searches read it, the proximity search against the distance minus the body radius. |
| `fn ExLockOn::checks_line_of_sight(&self) -> bool` | Whether lock-on and interaction need a clear view of this entity; when off both work through walls, and a lock-on search run without the wall test ignores it. |
| `fn ExLockOn::set_check_line_of_sight(&mut self, on: bool)` | Makes lock-on and interaction need a clear view of this entity, or lets both work through walls; a lock-on search run without the wall test ignores it. |
| `fn ExLockOn::look_at_bone_id(&self) -> Option<u16>` | Model bone id the player's head turns toward on this entity, `None` for the model's own transform; only the player's head turn reads it, not during events, and setting the lock-on point resets it to the lock-on bone. |
| `fn ExLockOn::look_at_offset(&self) -> cVec3` | Offset of the look-at point from its bone, in metres in the bone's space; the fourth lane is never read, and setting the lock-on point resets it to the lock-on offset. |
| `fn ExLockOn::set_lockon_point(&mut self, bone_id: Option<u16>, mut offset: cVec3, radius: f32, max_distance: Option<f32>)` | Puts the lock-on point on bone `bone_id` (`None` for the model's own transform) at `offset` metres in the bone's space and sets the body radius and the farthest lock-on distance in metres (`None` for no limit); an unread value is zeroed and the look-at point is reset to the same bone and offset. |
| `fn ExLockOn::add_to_lockon_list(&mut self, mode: ExLockOnMode)` | Adds the owner's entity to the lock-on list under `mode` and stores the serial number it gets, without taking it out of the other mode lists, which only detaching does; does nothing while no behavior owns this extension. |
| `fn ExLockOn::set_look_at_point(&mut self, bone_id: Option<u16>, mut offset: cVec3)` | Puts the point the player's head turns toward on bone `bone_id` (`None` for the model's own transform) at `offset` metres in the bone's space; setting the lock-on point afterwards overwrites both. |
| `fn ExLockOn::look_at_location(&self) -> cVec3` | World position in metres the player's head turns toward on this entity, ignoring a custom lock-on point; the world origin without an owner or when the bone id does not resolve. |
| `fn ExLockOn::screen_check_world_position(&self) -> cVec4` | World position of the screen-visibility check point on this extension, or zero without an owner. |
| `fn ExLockOn::secondary_world_position(&self) -> cVec4` | World position of the secondary target point on this extension, or zero without an owner. |
| `fn ExLockOn::is_on_screen(&self) -> bool` | Whether the screen-visibility check point projects within the active viewport bounds. |
| `fn ExLockOn::set_secondary_point(&mut self, bone_id: Option<u16>, mut offset: cVec4)` | Sets the bone (`None` for model root) and local offset for the secondary target point. |
| `fn ExLockOn::detach(&mut self, _scene: &mut Scene<'_>)` | Removes the owning entity from the active lock-on list; does nothing while no behavior owns this extension. |
| `fn ExLockOn::set_bone_and_offset(&mut self, bone_id: i32, mut offset: cVec4)` | Sets the alternate bone id (`-1` for model root) and local offset vector stored on this lock-on extension. |
