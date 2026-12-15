# `nierbindings::gameext::extension`

_Generated from the comments in the source._

## `nierbindings::gameext::extension`

Extensions: what a behavior can take part in.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/extension/mod.rs)

| Item | What it does |
| --- | --- |
| `trait ExtensionClass` | An extension class: the type id its instances answer to, the key the extension map stores them under. |
| `fn BehaviorExtension::attach(&mut self, owner: &mut Behavior) -> bool` | Binds this extension to `owner`: a previous owner is unbound first, then the extension is entered into `owner`'s extension map under the type ids it reports and its own attach hook runs. `false` when that hook declines; the entry is removed again in that case. |
| `fn BehaviorExtension::owner(&self) -> Option<&Behavior>` | The behavior this extension is attached to, `None` before it is attached or when the extension map it points to names no owner. |
| `fn BehaviorExtension::owner_mut(&mut self) -> Option<&mut Behavior>` | Mutable access to the behavior this extension is attached to, `None` before it is attached or when the extension map it points to names no owner. |
| `fn BehaviorExtension::downcast_mut<E: ExtensionClass>(&mut self) -> Option<&mut E>` | This extension as `E` when its own type check answers `E`'s type id, `None` otherwise. |
| `fn BehaviorExtensionInfo::get_mut<E: ExtensionClass>(&mut self) -> Option<&mut E>` | The extension of class `E` attached to this behavior, `None` when it carries none. |
| `fn BehaviorExtensionInfo::get_ex_action_state_mut(&mut self) -> Option<&mut ExActionState>` | The extension that holds a placed entity's HAP state (`CREATED`, `DISABLE`, …), the one a `ConditionBlock` entity-state condition reads; `None` for an entity no layout placed. |
| `fn BehaviorExtensionInfo::get_ex_send_command_mut(&mut self) -> Option<&mut ExSendCommand>` | The extension that takes the command labels a `SendCommand` addresses to this entity; `None` for a behavior without one, which answers every such command with no. |

## `nierbindings::gameext::extension::ex_attack`

Source: [ex_attack.rs](../../../../nams/nierbindings/src/gameext/extension/ex_attack.rs)

| Item | What it does |
| --- | --- |
| `struct HitParams` | What a hit does on contact: `flags` is the reaction set (`0x65` = the plain enemy melee hit), `damage` the HP taken. |
| `fn ExAttack::new() -> Self` | A constructed extension without hits; call `attach` once the owner is spawned. |
| `fn ExAttack::attach(&mut self, owner: &mut Behavior, hits: u32)` | Enters the extension into `owner`'s extension map and allocates `hits` attack bodies. |
| `fn ExAttack::reset_hits(&mut self)` | Clears every hit body; call at the start of each frame before inserting again. |
| `fn ExAttack::destroy(&mut self)` | Frees the hit bodies and turns this into a plain extension; it is not taken out of its owner's extension map. |
| `fn ExAttack::hit_count(&self, index: u32) -> i32` | How often hit `index` connected since it was last inserted. |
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

## `nierbindings::gameext::extension::ex_damage`

Source: [ex_damage.rs](../../../../nams/nierbindings/src/gameext/extension/ex_damage.rs)

| Item | What it does |
| --- | --- |
| `fn ExDamage::reset_hits(&mut self)` | Drops the hits this extension has gathered, its hit count back to 0, and clears the hit flag of each source attack body still registered. |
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
