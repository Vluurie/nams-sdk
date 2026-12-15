# `nierbindings::gameext::hacking`

_Generated from the comments in the source._

## `nierbindings::gameext::hacking`

Hacking.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/hacking/mod.rs)

| Item | What it does |
| --- | --- |
| `fn is_hacking_exit_active(_scene: &Scene<'_>) -> bool` | Whether the hacking manager's exit transition flag is currently active. |

## `nierbindings::gameext::hacking::behavior_hacking`

Hacking targets that are not enemies.

Source: [behavior_hacking.rs](../../../../nams/nierbindings/src/gameext/hacking/behavior_hacking.rs)

| Item | What it does |
| --- | --- |
| `fn BehaviorHacking::is_idle(&mut self) -> bool` | Whether the action state is WAIT with value 0 (for `BehaviorHackingAnim`: R_CLOSED). |
| `fn BehaviorHacking::bone0_position(&mut self) -> cVec4` | World position of bone 0. |
| `fn BehaviorHacking::is_hacking_clear_target(&mut self) -> bool` | Whether a finished hack ends in `vOnHackingClear` + `ON_HACKING_CLEAR` instead of the success path. |
| `fn BehaviorHacking::accepts_hacking_charge(&mut self) -> bool` | Whether the hacking charge may accumulate on this target this frame. |
| `fn BehaviorHacking::on_hacking_start(&mut self)` | Called once when the hacking charge starts. |
| `fn BehaviorHacking::start_lock(&mut self)` | Moves the action state from WAIT to LOCK and clears `can_hack`. |
| `fn BehaviorHacking::end_lock(&mut self)` | Moves the action state from LOCK to WAIT and sets `can_hack`. |
| `fn Bg6001::is_hacking_blocked(&mut self) -> bool` | Whether the shield is in R_CANT_HACKING or the access-check state, which makes a running hack fail. |
| `fn Bg6001::has_any_access_key(&mut self) -> bool` | Whether the player holds any of the three access keys. |

## `nierbindings::gameext::hacking::hacking_enemy`

Hacking session state, hacking enemy views, and hacking enemy manager access.

Source: [hacking_enemy.rs](../../../../nams/nierbindings/src/gameext/hacking/hacking_enemy.rs)

| Item | What it does |
| --- | --- |
| `struct HackingSessionRef` | Read view of hacking session flags and state, valid while the `Scene` token is borrowed. |
| `fn HackingSessionRef::get(_scene: &'t Scene<'_>) -> Self` | Returns a read view of the current hacking session state. |
| `fn HackingSessionRef::state(self) -> HackingState` | Current hacking state machine phase. |
| `fn HackingSessionRef::is_gameplay_active(self) -> bool` | Whether hacking gameplay is currently active. |
| `fn HackingSessionRef::is_transitioning(self) -> bool` | Whether a hacking transition is currently in progress. |
| `fn HackingSessionRef::is_active_or_transitioning(self) -> bool` | Whether hacking gameplay is active or transitioning in or out. |
| `struct HackingEnemyRef` | Read view of a live `HackingEnemy` behavior, valid while the `Scene` token is borrowed. |
| `fn HackingEnemyRef::from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self>` | Resolves `handle` to a read view when it points to a live `HackingEnemy`. |
| `fn HackingEnemyRef::entity_handle(self) -> Option<EntityHandle>` | Live entity handle of this hacking enemy, if bound to an entity record. |
| `fn HackingEnemyRef::obj_id(self) -> eObj` | Object identifier of this hacking enemy. |
| `fn HackingEnemyRef::hp(self) -> i32` | Hacking-specific hit point counter. |
| `fn HackingEnemyRef::health(self) -> i32` | Base behavior health value. |
| `fn HackingEnemyRef::is_active(self) -> bool` | Whether this hacking enemy has finished model setup and is active. |
| `fn HackingEnemyRef::is_dead(self) -> bool` | Whether this hacking enemy has entered its dead state. |
| `fn HackingEnemyRef::is_hp_invulnerable(self) -> bool` | Whether hit point reduction is suppressed for this hacking enemy. |
| `fn HackingEnemyRef::is_damage_disabled(self) -> bool` | Whether damage reception is currently disabled on this hacking enemy. |
| `fn HackingEnemyRef::is_bg_object(self) -> bool` | Whether this object identifier is classified as a hacking background object. |
| `fn HackingEnemyRef::is_block(self) -> bool` | Whether this object identifier is a destructible hacking block. |
| `fn HackingEnemyRef::is_defense_target(self) -> bool` | Whether this object identifier is a defense target rather than a hostile enemy. |
| `fn HackingEnemyRef::is_defeatable(self) -> bool` | Whether this hacking enemy is an active, damageable hostile target. |
| `fn HackingEnemyRef::target_handle(self) -> Option<EntityHandle>` | Current target entity handle tracked by this hacking enemy, or `None` when unset. |
| `fn HackingEnemyRef::is_targeting_player(self) -> bool` | Whether this hacking enemy is currently targeting the player avatar. |
| `fn HackingEnemyRef::is_self_destruct_active(self) -> bool` | Whether this hacking enemy has an active self-destruct countdown. |
| `fn HackingEnemyRef::self_destruct_timer(self) -> f32` | Elapsed self-destruct countdown timer in seconds. |
| `fn HackingEnemyRef::self_destruct_duration(self) -> f32` | Configured total self-destruct countdown duration in seconds. |
| `fn HackingEnemyRef::is_moving(self) -> bool` | Whether this hacking enemy is actively moving. |
| `fn HackingEnemyRef::move_speed(self) -> f32` | Current movement speed of this hacking enemy. |
| `fn HackingEnemyRef::is_gun_enabled(self) -> bool` | Whether this hacking enemy's weapon emitter is enabled. |
| `fn HackingEnemyRef::is_firing(self) -> bool` | Whether this hacking enemy is currently firing bullets. |
| `fn HackingEnemyRef::orange_shots_fired(self) -> i32` | Number of destructible orange shots fired in the current volley cycle. |
| `fn HackingEnemyRef::blackshots_fired(self) -> i32` | Number of indestructible dark shots fired in the current volley cycle. |
| `fn HackingEnemyRef::spawned_child_handles(self) -> &'t [EntityHandle]` | Child entity handles spawned by this hacking enemy, at most 40. |
| `fn HackingEnemyRef::is_bomb_explosion_pending(self) -> bool` | Whether a bomb detonation is pending on this hacking enemy. |
| `fn HackingEnemyRef::shield_fade_timer(self) -> f32` | Remaining shield fade transition timer in seconds. |
| `fn HackingBomb::owner_handle(&self) -> Option<EntityHandle>` | Owner entity handle that spawned this hacking bomb, or `None` when unset. |
| `fn HackingBomb::fuse_duration(&self) -> f32` | Total fuse duration configured on this hacking bomb in seconds. |
| `fn HackingBomb::fuse_timer(&self) -> f32` | Elapsed fuse timer on this hacking bomb in seconds. |
| `fn HackingBomb::despawn_timer(&self) -> f32` | Remaining despawn timer on this hacking bomb in seconds. |
| `fn HackingBomb::explosion_radius(&self) -> f32` | Blast radius of this hacking bomb in world units. |
| `fn HackingBomb::explosion_power(&self) -> i32` | Configured damage power of this hacking bomb's explosion. |
| `fn HackingBomb::velocity(&self) -> cVec3` | World-space linear velocity vector of this hacking bomb. |
| `fn HackingBomb::spin_speed(&self) -> f32` | Angular spin speed of this hacking bomb. |
| `fn BehaviorHackingGround::hazard_level(&self) -> i32` | Current active hazard tier level of this hacking arena ground. |
| `fn BehaviorHackingGround::max_hazard_level(&self) -> i32` | Maximum hazard tier level configured on this hacking arena ground. |
| `fn BehaviorHackingGround::warning_level(&self) -> i32` | Active telegraph warning tier level on this hacking arena ground. |
| `fn BehaviorHackingGround::sign_duration(&self) -> f32` | Configured telegraph warning duration in seconds. |
| `fn BehaviorHackingGround::sign_timer(&self) -> f32` | Elapsed telegraph warning timer in seconds. |
| `fn BehaviorHackingGroundFlat::owner_handle(&self) -> Option<EntityHandle>` | Owner entity handle bound to this flat hacking ground arena, or `None` when unset. |
| `fn BehaviorHackingGroundFlat::active_tile_count(&self) -> usize` | Number of active hazard tiles configured on this flat hacking ground, capped at the tile buffer size. |
| `fn BehaviorHackingGroundFlat::hazard_mode(&self) -> i32` | Active hazard tile layout mode on this flat hacking ground. |
| `struct HackingEnemyMut` | Write view of a live `HackingEnemy` behavior, valid while the `Scene` token is borrowed exclusively. |
| `fn HackingEnemyMut::from_handle(scene: &'t mut Scene<'_>, handle: EntityHandle) -> Option<Self>` | Resolves `handle` to a write view when it points to a live `HackingEnemy`. |
| `fn HackingEnemyMut::as_ref(&self) -> HackingEnemyRef<'_>` | A read view that cannot outlive this write view. |
| `fn HackingEnemyMut::set_die_rtn(&mut self)` | Zeroes hit points and triggers the hacking enemy death routine. |
| `fn HackingEnemyMut::enable_damage(&mut self)` | Starts fading out damage immunity so this hacking enemy can take damage. |
| `fn HackingEnemyMut::disable_damage(&mut self)` | Disables damage reception and displays the shield effect on this hacking enemy. |
| `struct HackingEnemyManagerRef` | Read view of the hacking enemy manager, valid while the `Scene` token is borrowed. |
| `fn HackingEnemyManagerRef::get(_scene: &'t Scene<'_>) -> Option<Self>` | Returns a read view when the hacking enemy manager is allocated. |
| `fn HackingEnemyManagerRef::is_initial_wave(self) -> bool` | Whether no hostile hacking enemy has been defeated yet since the roster became empty. |
| `fn HackingEnemyManagerRef::enemy_handles(self) -> impl Iterator<Item = EntityHandle> + 't` | Registered hostile hacking enemy handles. |
| `fn HackingEnemyManagerRef::block_handles(self) -> impl Iterator<Item = EntityHandle> + 't` | Registered destructible hacking block handles. |
| `fn HackingEnemyManagerRef::endroll_enemy_handles(self) -> impl Iterator<Item = EntityHandle> + 't` | Registered end-credits shooting target handles. |
| `fn HackingEnemyManagerRef::enemies(self) -> impl Iterator<Item = HackingEnemyRef<'t>>` | Live `HackingEnemy` read views currently registered in the enemy roster. |
| `struct HackingEnemyManagerMut` | Write view of the hacking enemy manager, valid while the `Scene` token is borrowed exclusively. |
| `fn HackingEnemyManagerMut::get(scene: &'t mut Scene<'_>) -> Option<Self>` | Returns a write view when the hacking enemy manager is allocated. |
| `fn HackingEnemyManagerMut::as_ref(&self) -> HackingEnemyManagerRef<'_>` | A read view that cannot outlive this write view. |
| `fn HackingEnemyManagerMut::defeat_active_enemies(&mut self) -> usize` | Triggers the death routine on every active, damageable hostile enemy in the roster. |
