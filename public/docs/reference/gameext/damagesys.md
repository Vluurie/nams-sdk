# `nierbindings::gameext::damagesys`

_Generated from the comments in the source._

## `nierbindings::gameext::damagesys::attack_manager`

Active attack hitbox pool inspection and registration.

Source: [attack_manager.rs](../../../../nams/nierbindings/src/gameext/damagesys/attack_manager.rs)

| Item | What it does |
| --- | --- |
| `const ATTACK_SLOT_COUNT` | Total number of slots in the attack hitbox pool. |
| `enum AttackShape` | Geometry of an active attack hitbox slot. |
| `struct AttackDamageSpec` | Damage and timing parameters for registering an attack hitbox. |
| `struct AttackSlotSnapshot` | Owned snapshot of an active attack hitbox slot. |
| `struct AttackSlotRef` | Read view of an active attack hitbox slot, valid while the `Scene` token is borrowed. |
| `fn AttackSlotRef::index(self) -> usize` | Pool index of this attack slot. |
| `fn AttackSlotRef::owner(self) -> Option<EntityHandle>` | Owner entity handle of this attack slot, if non-zero. |
| `fn AttackSlotRef::shape(self) -> Option<AttackShape>` | Geometry of this attack slot, if the shape kind is valid. |
| `fn AttackSlotRef::damage(self) -> i32` | Base damage configured on this attack slot. |
| `fn AttackSlotRef::damage_scale(self) -> f32` | Damage scale multiplier configured on this attack slot. |
| `fn AttackSlotRef::hit_types(self) -> i32` | Target hit-type mask configured on this attack slot. |
| `fn AttackSlotRef::hit_flags(self) -> u32` | Hit reaction flag bitmask configured on this attack slot. |
| `fn AttackSlotRef::knockback_dir(self) -> cVec3` | Knockback direction vector configured on this attack slot. |
| `fn AttackSlotRef::use_timer(self) -> bool` | Whether duration expiry is enabled. |
| `fn AttackSlotRef::timer(self) -> f32` | Remaining lifetime in seconds. |
| `fn AttackSlotRef::use_hit_count(self) -> bool` | Whether hit-count expiry is enabled. |
| `fn AttackSlotRef::remaining_hits(self) -> i32` | Remaining hit allowance before hit-count expiry. |
| `fn AttackSlotRef::delay(self) -> f32` | Remaining startup delay in seconds. |
| `fn AttackSlotRef::hit_interval(self) -> f32` | Multi-hit reset interval in seconds. |
| `fn AttackSlotRef::hit_interval_timer(self) -> f32` | Remaining time in seconds until ignored hit targets reset. |
| `fn AttackSlotRef::has_hit(self) -> bool` | Whether the embedded hit record registered a contact. |
| `fn AttackSlotRef::hit_count(self) -> i32` | Number of contacts recorded on the embedded hit record. |
| `fn AttackSlotRef::contact_point(self) -> cVec3` | Last contact world position recorded on the embedded hit record. |
| `fn AttackSlotRef::is_start_attached(self) -> bool` | Whether the primary position is attached to a live object. |
| `fn AttackSlotRef::start_attach_parts_no(self) -> Option<i32>` | Attached bone part identifier for the primary endpoint, or `None` when using the root transform. |
| `fn AttackSlotRef::start_attach_offset(self) -> cVec3` | Local offset vector of the primary attachment. |
| `fn AttackSlotRef::is_end_attached(self) -> bool` | Whether the capsule end position is attached to a live object. |
| `fn AttackSlotRef::end_attach_parts_no(self) -> Option<i32>` | Attached bone part identifier for the capsule end endpoint, or `None` when using the root transform. |
| `fn AttackSlotRef::end_attach_offset(self) -> cVec3` | Local offset vector of the capsule end attachment. |
| `fn AttackSlotRef::snapshot(self) -> AttackSlotSnapshot` | Copies this active attack slot into an owned snapshot. |
| `struct AttackSlotMut` | Write view of an active attack hitbox slot, valid while the `Scene` token is borrowed exclusively. |
| `fn AttackSlotMut::as_ref(&self) -> AttackSlotRef<'_>` | A read view that cannot outlive this write view. |
| `fn AttackSlotMut::set_pos(&mut self, pos: cVec3)` | Updates the primary world position (sphere center, capsule start, or box center). |
| `fn AttackSlotMut::set_capsule_end(&mut self, end: cVec3)` | Updates the capsule end world position. |
| `fn AttackSlotMut::set_radius(&mut self, radius: f32)` | Updates the sphere or capsule radius. |
| `fn AttackSlotMut::set_knockback_dir(&mut self, mut dir: cVec3)` | Updates the knockback direction vector through the manager. |
| `fn AttackSlotMut::set_hit_interval(&mut self, interval: f32)` | Updates the multi-hit reset interval and resets the interval countdown. |
| `fn AttackSlotMut::set_lifetime(&mut self, use_timer: bool, duration: f32, use_hit_count: bool, remaining_hits: i32)` | Updates timer and hit-count expiry controls through the manager. |
| `fn AttackSlotMut::attach_to_owner(&mut self, parts_no: Option<i32>, mut offset: cVec3, mut rotation: cVec3) -> bool` | Attaches the primary endpoint to this slot's owner entity or one of its bone parts. |
| `fn AttackSlotMut::attach_capsule_to_owner(&mut self, start_parts_no: Option<i32>, mut start_offset: cVec3, mut start_rotation: cVec3, end_parts_no: Option<i32>, mut end_offset: cVec3, mut end_rotation: cVec3) -> bool` | Attaches both capsule endpoints to this slot's owner entity or its bone parts. |
| `fn AttackSlotMut::detach(&mut self)` | Detaches the primary endpoint so the hitbox uses its world-space position. |
| `fn AttackSlotMut::detach_capsule(&mut self)` | Detaches both capsule endpoints so the capsule uses its world-space positions. |
| `fn AttackSlotMut::expire(&mut self)` | Marks this attack slot to expire on the next manager update. |
| `struct AttackManagerRef` | Read view of the attack manager, valid while the `Scene` token is borrowed. |
| `fn AttackManagerRef::get(_scene: &'t Scene<'_>) -> Option<Self>` | Returns a read view when the attack manager is allocated and initialized. |
| `fn AttackManagerRef::slot(self, index: usize) -> Option<AttackSlotRef<'t>>` | Returns an active attack slot at `index`, or `None` if inactive or out of range. |
| `fn AttackManagerRef::active_slots(self) -> impl Iterator<Item = AttackSlotRef<'t>>` | Iterates over all currently active attack slots. |
| `fn AttackManagerRef::active_count(self) -> usize` | Number of currently active attack slots. |
| `fn AttackManagerRef::entries(self) -> &'t [AttackParameter; ATTACK_SLOT_COUNT]` | All attack parameter slots in the pool, including inactive entries. |
| `struct AttackManagerMut` | Write view of the attack manager, valid while the `Scene` token is borrowed exclusively. |
| `fn AttackManagerMut::get(_scene: &'t mut Scene<'_>) -> Option<Self>` | Returns a write view when the attack manager is allocated and initialized. |
| `fn AttackManagerMut::as_ref(&self) -> AttackManagerRef<'_>` | A read view that cannot outlive this write view. |
| `fn AttackManagerMut::entries_mut(&mut self) -> &mut [AttackParameter; ATTACK_SLOT_COUNT]` | Mutable access to all attack parameter slots in the pool, including inactive entries. |
| `fn AttackManagerMut::attack_param_mut(&mut self, index: i32) -> Option<&mut AttackParameter>` | Returns mutable access to the attack parameter slot at `index`, or `None` when out of range. |
| `fn AttackManagerMut::slot_mut(&mut self, index: usize) -> Option<AttackSlotMut<'_>>` | Returns a write view of active attack slot `index`, or `None` if inactive or out of range. |
| `fn AttackManagerMut::register_sphere_for(&mut self, owner: &mut cObj, mut center: cVec3, radius: f32, spec: AttackDamageSpec) -> Option<usize>` | Registers a spherical attack hitbox owned by `owner`, returning its slot index if space is available. |
| `fn AttackManagerMut::register_sphere(&mut self, owner: EntityHandle, center: cVec3, radius: f32, spec: AttackDamageSpec) -> Option<usize>` | Registers a spherical attack hitbox owned by `owner`, returning its slot index if space is available. |
| `fn AttackManagerMut::register_capsule_for(&mut self, owner: &mut cObj, mut start: cVec3, mut end: cVec3, radius: f32, spec: AttackDamageSpec) -> Option<usize>` | Registers a capsule attack hitbox owned by `owner`, returning its slot index if space is available. |
| `fn AttackManagerMut::register_capsule(&mut self, owner: EntityHandle, start: cVec3, end: cVec3, radius: f32, spec: AttackDamageSpec) -> Option<usize>` | Registers a capsule attack hitbox owned by `owner`, returning its slot index if space is available. |
| `fn AttackManagerMut::register_box(&mut self, owner: EntityHandle, mut center: cVec3, mut rotation_euler: cVec3, mut size: cVec3, spec: AttackDamageSpec) -> Option<usize>` | Registers an oriented box attack hitbox owned by `owner`, returning its slot index if space is available. |
| `fn AttackManagerMut::attach_to_owner(&mut self, index: usize, parts_no: Option<i32>, offset: cVec3, rotation: cVec3) -> bool` | Attaches slot `index` to its owner entity or one of its bone parts. |
| `fn AttackManagerMut::attach_capsule_to_owner(&mut self, index: usize, start_parts_no: Option<i32>, start_offset: cVec3, start_rotation: cVec3, end_parts_no: Option<i32>, end_offset: cVec3, end_rotation: cVec3) -> bool` | Attaches both capsule endpoints of slot `index` to its owner entity or its bone parts. |
| `fn AttackManagerMut::set_lifetime(&mut self, index: usize, use_timer: bool, duration: f32, use_hit_count: bool, remaining_hits: i32) -> bool` | Updates lifetime controls on active slot `index`. |
| `fn AttackManagerMut::set_hit_interval(&mut self, index: usize, interval: f32) -> bool` | Updates the multi-hit interval on active slot `index`. |
| `fn AttackManagerMut::set_knockback_dir(&mut self, index: usize, dir: cVec3) -> bool` | Updates the knockback direction vector on active slot `index`. |
| `fn AttackManagerMut::expire(&mut self, index: usize) -> bool` | Marks active slot `index` to expire on the next manager update. |

## `nierbindings::gameext::damagesys::cAtHit`

Source: [cAtHit.rs](../../../../nams/nierbindings/src/gameext/damagesys/cAtHit.rs)

| Item | What it does |
| --- | --- |
| `fn cAtHit::insert_sphere(&mut self, types: i32, owner: &mut cObj, pos: cVec3, radius: f32)` | Places this hit as a sphere of `radius` at `pos`, dealt by `owner`, and activates it for the current frame. |
| `fn cAtHit::insert_directional_sphere(&mut self, types: i32, owner: &mut cObj, mut pos: cVec3, radius: f32, mut dir: cVec4)` | Places this hit as a directional sphere of `radius` at `pos` with knockback direction `dir`, dealt by `owner`, and registers it in the damage manager. |
| `fn cAtHit::insert_obb(&mut self, types: i32, owner: &mut cObj, transform: &Matrix4x4f, mut size: cVec4)` | Places this hit as an oriented box of `size` at `transform`, dealt by `owner`, and registers it in the damage manager. |
| `fn cAtHit::insert_obb_with_dir(&mut self, types: i32, owner: &mut cObj, transform: &Matrix4x4f, mut size: cVec4, mut dir: cVec4)` | Places this hit as an oriented box of `size` at `transform` with knockback direction `dir`, dealt by `owner`, and registers it in the damage manager. |
| `fn cAtHit::insert_capsule(&mut self, types: i32, owner: &mut cObj, mut start: cVec4, mut end: cVec4, radius: f32)` | Places this hit as a capsule of `radius` from `start` to `end`, dealt by `owner`, and registers it in the damage manager. |
| `fn cAtHit::remove_from_list(&mut self)` | Unregisters this attack body from the active attack list if present. |
| `fn cAtHit::insert_in_world(&mut self, param2: i32, dealer_maybe: EntityHandle, location: &cVec3, param5: f32)` | `Self::insert_sphere` with the dealer given by handle, `param2` as `types` and `param5` as the radius; a handle that resolves to no object makes the call read through a null pointer. |
| `fn cAtHit::set_params(&mut self, param1: u32, param2: i32, param3: i32, param4: f32, param5: i32, param6: i32)` |  |
| `fn cAtHit::is_active(&self) -> bool` | Whether this attack body is active for collision checks. |
| `fn cAtHit::has_hit(&self) -> bool` | Whether this attack body has registered a contact. |
| `fn cAtHit::hit_count(&self) -> i32` | Number of contacts registered by this attack body. |
| `fn cAtHit::hit_group_mode(&self) -> i32` | Target hurtbox group filter mode for this attack body. |
| `fn cAtHit::shape_kind(&self) -> i32` | Geometry shape identifier of this attack body. |
| `fn cAtHit::attack_source_flags(&self) -> u32` | Attack source category bitmask. |
| `fn cAtHit::damage_type(&self) -> DmgWkDamageType` | Damage reaction category of this attack body. |
| `fn cAtHit::set_damage_type(&mut self, damage_type: DmgWkDamageType)` | Sets the damage reaction category of this attack body. |
| `fn cAtHit::damage_flags(&self) -> DamageTypeFlags` | Damage trait bitmask of this attack body. |
| `fn cAtHit::set_damage_flags(&mut self, flags: DamageTypeFlags)` | Sets the damage trait bitmask of this attack body. |
| `fn cAtHit::damage(&self) -> i32` | Base damage in hit points dealt by this attack body. |
| `fn cAtHit::set_damage(&mut self, damage: i32)` | Sets the base damage in hit points dealt by this attack body. |
| `fn cAtHit::stun_damage(&self) -> i32` | Stun gauge damage dealt by this attack body. |
| `fn cAtHit::set_stun_damage(&mut self, stun: i32)` | Sets the stun gauge damage dealt by this attack body. |
| `fn cAtHit::damage_scale(&self) -> f32` | Damage multiplier configured on this attack body. |
| `fn cAtHit::set_damage_scale(&mut self, scale: f32)` | Sets the damage multiplier configured on this attack body. |
| `fn cAtHit::critical_rate(&self) -> f32` | Critical hit rate from 0 to 1 configured on this attack body. |
| `fn cAtHit::set_critical_rate(&mut self, rate: f32)` | Sets the critical hit rate, clamped at zero. |
| `fn cAtHit::hitstop_frames(&self) -> i32` | Hitstop duration in frames configured on this attack body. |
| `fn cAtHit::set_hitstop_frames(&mut self, frames: i32)` | Sets the hitstop duration in frames, clamped at zero. |
| `fn cAtHit::weapon_id(&self) -> i32` | Weapon identifier associated with this attack body. |
| `fn cAtHit::knockback_angle(&self) -> f32` | Knockback angle in radians configured on this attack body. |
| `fn cAtHit::contact_point(&self) -> cVec3` | World position of the last contact recorded by this attack body. |
| `fn cAtHit::direction(&self) -> cVec3` | Knockback direction vector of this attack body. |
| `fn cAtHit::world_pos(&self) -> cVec3` | World origin position of this attack body. |
| `fn cAtHit::capsule_end(&self) -> cVec3` | Secondary capsule endpoint position in world space. |
| `fn cAtHit::damage_receiver(&self) -> EntityHandle` | Entity handle of the damage receiver targeted by this attack body. |
| `fn cAtHit::damage_dealer(&self) -> EntityHandle` | Entity handle of the damage dealer for this attack body. |
| `fn cAtHit::hit_priority(&self) -> i32` | Priority used when resolving simultaneous hits. |
| `fn cAtHit::set_hit_priority(&mut self, priority: i32)` | Sets the priority used when resolving simultaneous hits. |
| `fn cAtHit::damage_mode(&self) -> i32` | Configured damage calculation mode of this attack body. |
| `fn cAtHit::max_health_damage_ratio(&self) -> f32` | Configured fraction of target maximum health dealt when using max-health damage mode. |
| `fn cAtHit::set_damage_mode(&mut self, damage_mode: i32, max_health_damage_ratio: f32)` | Sets the damage calculation mode and target maximum health ratio of this attack body. |
| `fn cAtHit::set_fixed_damage_mode(&mut self, damage_mode: i32, fixed_damage: i32)` | Sets the damage calculation mode and fixed damage value of this attack body. |
| `fn cAtHit::set_hit_effect(&mut self, effect_obj_id: i32, effect_id: i32)` | Sets the visual effect bank object id and effect id played when this attack hits. |
| `fn cAtHit::ignores_reaction_thresholds(&self) -> bool` | Whether this attack ignores reaction damage thresholds on the receiver. |
| `fn cAtHit::set_ignores_reaction_thresholds(&mut self, ignore: bool)` | Enables or disables ignoring reaction damage thresholds on the receiver. |
| `fn cAtHit::ignores_hurtbox_groups_3_4(&self) -> bool` | Whether this attack skips hurtbox groups 3 and 4. |
| `fn cAtHit::set_ignores_hurtbox_groups_3_4(&mut self, ignore: bool)` | Enables or disables skipping hurtbox groups 3 and 4. |

## `nierbindings::gameext::damagesys::hit_record`

Hit records.

Source: [hit_record.rs](../../../../nams/nierbindings/src/gameext/damagesys/hit_record.rs)

| Item | What it does |
| --- | --- |
| `enum HitDamageMode` | How a hit record turns into damage on its receiver. |
| `struct HitRef` | Read view of a hit record, valid while the record is borrowed. |
| `fn HitRef::new(hit: &'t cDmgHitWk) -> Self` | Wraps a borrowed hit record for reading. |
| `fn HitRef::damage_mode(self) -> HitDamageMode` | How the record turns into damage, with the value its mode uses. |
| `fn HitRef::damage(self) -> i32` | Damage in health points before the receiver's own scaling. |
| `fn HitRef::critical_rate(self) -> f32` | Chance from 0 to 1 that the hit is critical; only enemy and animal receivers roll it. |
| `fn HitRef::contact_point(self) -> cVec3` | World position where the hit landed. |
| `fn HitRef::direction(self) -> cVec3` | World direction of the hit. |
| `fn HitRef::dealer(self) -> EntityHandle` | Handle of the object that dealt the hit: the attacker, or a bullet or weapon of it. |
| `fn HitRef::hitstop_frames(self) -> i32` | Hit stop in frames; 0 means a default chosen by damage type. |
| `fn HitRef::has_hit(self) -> bool` | Whether this hit record holds a recorded contact. |
| `fn HitRef::damage_type(self) -> DmgWkDamageType` | Damage reaction category of the hit. |
| `fn HitRef::damage_flags(self) -> DamageTypeFlags` | Bitmask of damage traits carried by the hit. |
| `fn HitRef::attack_source_type(self) -> i32` | Attack source category identifier. |
| `fn HitRef::stun_damage(self) -> i32` | Stun gauge damage dealt by the hit. |
| `fn HitRef::damage_multiplier(self) -> f32` | Multiplier applied to the hit damage. |
| `fn HitRef::knockback_angle(self) -> f32` | Knockback angle in radians carried by the hit. |
| `fn HitRef::source_entity(self) -> EntityHandle` | Handle of the originating entity behind the attack. |
| `fn HitRef::weapon_id(self) -> i32` | Weapon identifier associated with the hit. |
| `fn HitRef::rotation_euler(self) -> cVec3` | Euler rotation recorded at the hit contact. |
| `fn HitRef::hit_effect_obj_id(self) -> i32` | Object identifier of the hit visual effect bank. |
| `fn HitRef::hit_effect_id(self) -> i32` | Effect number played on hit contact. |
| `fn HitRef::hit_attr_flags(self) -> u32` | Attribute flags carried on the hit record. |
| `fn HitRef::hit_part_index(self) -> i32` | Index of the hit part that received the contact. |
| `fn HitRef::ignores_reaction_thresholds(self) -> bool` | Whether this hit ignores reaction damage thresholds on the receiver. |
| `struct HitMut` | Write view of a hit record, valid while the record is borrowed exclusively. |
| `fn HitMut::new(hit: &'t mut cDmgHitWk) -> Self` | Wraps an exclusively borrowed hit record for changes. |
| `fn HitMut::as_ref(&self) -> HitRef<'_>` | A read view that cannot outlive this write view. |
| `fn HitMut::set_damage_mode(&mut self, mode: HitDamageMode)` | Sets how the record turns into damage, together with the value that mode uses. |
| `fn HitMut::set_damage(&mut self, damage: i32)` | Sets the damage in health points before the receiver's own scaling. |
| `fn HitMut::set_critical_rate(&mut self, rate: f32)` | Sets the critical chance, at least 0; 1 or more makes every rolled hit critical. |
| `fn HitMut::set_hitstop_frames(&mut self, frames: i32)` | Sets the hit stop in frames, at least 0; 0 selects the default by damage type. |
| `fn HitMut::set_damage_type(&mut self, damage_type: DmgWkDamageType)` | Sets the damage reaction category of the hit. |
| `fn HitMut::set_damage_flags(&mut self, flags: DamageTypeFlags)` | Sets the damage trait bitmask of the hit. |
| `fn HitMut::set_stun_damage(&mut self, stun: i32)` | Sets the stun gauge damage dealt by the hit. |
| `fn HitMut::set_damage_multiplier(&mut self, multiplier: f32)` | Sets the multiplier applied to the hit damage. |
| `fn HitMut::set_knockback_angle(&mut self, angle: f32)` | Sets the knockback angle in radians carried by the hit. |
| `fn HitMut::set_contact_point(&mut self, point: cVec3)` | Sets the world position where the hit landed. |
| `fn HitMut::set_direction(&mut self, dir: cVec3)` | Sets the world direction of the hit. |
| `fn HitMut::set_hit_attr_flags(&mut self, flags: u32)` | Sets the attribute flags carried on the hit record. |
| `fn HitMut::set_ignores_reaction_thresholds(&mut self, ignore: bool)` | Enables or disables ignoring reaction damage thresholds on the receiver. |
| `fn HitMut::attack_is_active(&mut self) -> bool` | Whether the attack behind this hit is still registered in its attack list. |
| `fn HitMut::active_attack_mut(&mut self) -> Option<&mut cAtHit>` | Mutable access to the attack body behind this hit while it is still registered in its attack list. |
| `fn HitMut::cancel_attack_contact(&mut self)` | Clears the contact flag of the attack behind this hit while that attack is still registered. |
| `fn cDmgHitWk::copy_from(&mut self, src: &Self)` | Copies all hit record fields from `src` into `self`. |
| `fn cDmgHitWk::active_attack_mut(&mut self, _scene: &mut Scene<'_>) -> Option<&mut cAtHit>` | Mutable access to the attack body behind this hit while it is still registered in its attack list. |
| `fn cAtHit::resolve_damage_dealer(&self) -> Option<&mut Behavior>` | Resolves the behavior that dealt this attack hit, if still live. |
