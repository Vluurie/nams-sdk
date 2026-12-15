use nierbindings::bindings::Hw::SaveData::PlayerCharacterType;
use nierbindings::bindings::app::Enums::eObj;
use nierbindings::bindings::cModel::Behavior::BAB::EItemId;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Behavior::EmBase::EmBase;
use nierbindings::bindings::cModel::Behavior::cObj;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::gameext::threads::Scene;

use super::InitOptions;
use crate::events::{
    CanDamageEvent, DamageEvent, DeathEvent, EnemyDamageEvent, ExpModifyEvent, FootstepEvent,
    HitEvent, ItemAcquireEvent, ItemAcquireResult, MoneyChangeEvent, PlayerDamageEvent,
    ShopCanTransactEvent, ShopTransactionEvent, ShopTransactionResult,
};
use crate::services::AnimationStateFn;

impl InitOptions {
    /// Runs right before `Pl0000::vAwake` of every spawning player, on the spawning thread (scene
    /// task or gameplay worker).
    pub fn set_on_vawake_before(&mut self, handler: fn(&mut Pl0000)) {
        self.on_vawake_before.push(handler);
    }

    /// Runs right after `Pl0000::vAwake` of every spawning player, on the spawning thread (scene
    /// task or gameplay worker).
    pub fn set_on_vawake_after(&mut self, handler: fn(&mut Pl0000)) {
        self.on_vawake_after.push(handler);
    }

    /// Runs after `AssembleMeshes` builds a player's meshes, on the caller thread (scene task or
    /// gameplay worker), with the player and its object id.
    pub fn set_on_post_assemble_meshes(&mut self, handler: fn(&mut Pl0000, i32)) {
        self.on_post_assemble_meshes = Some(handler);
    }

    /// Runs on the scene task when control passes between playable characters, with the new
    /// character.
    pub fn set_on_controlled_character_changed(&mut self, handler: fn(PlayerCharacterType)) {
        self.on_controlled_character_changed = Some(handler);
    }

    /// Runs on the caller thread (scene task or gameplay worker) when the player equips an
    /// accessory, with its accessory id. Only called while NAMS accessories content is enabled.
    pub fn set_on_accessory_equipped(&mut self, handler: fn(u32)) {
        self.on_accessory_equipped = Some(handler);
    }

    /// Runs on the caller thread (scene task or gameplay worker) when the player removes an
    /// accessory, with its accessory id. Only called while NAMS accessories content is enabled.
    pub fn set_on_accessory_unequipped(&mut self, handler: fn(u32)) {
        self.on_accessory_unequipped = Some(handler);
    }

    /// Runs on the scene task at the start of each frame (before
    /// [`set_pre_update`](Self::set_pre_update)) when a weapon of the active weapon set is new
    /// since the previous frame or changed level.
    pub fn set_on_weapon_equipped(&mut self, handler: fn(i32)) {
        self.on_weapon_equipped = Some(handler);
    }

    /// Runs on the scene task at the start of each frame (before
    /// [`set_pre_update`](Self::set_pre_update)) when a weapon leaves the active weapon set,
    /// changes level, or on scene cleanup.
    pub fn set_on_weapon_unequipped(&mut self, handler: fn(i32)) {
        self.on_weapon_unequipped = Some(handler);
    }

    /// Runs on the spawning thread (scene task or gameplay worker) whenever
    /// `SpawnManager::SpawnEntityEx` creates an object, with its handle and object id.
    pub fn set_on_entity_spawned(&mut self, handler: fn(EntityHandle, eObj)) {
        self.on_entity_spawned = Some(handler);
    }

    /// Runs on the terminating thread (scene task or gameplay worker) before `cObj::terminate`.
    /// Return `true` to keep the object alive, or `false` to let termination proceed.
    pub fn set_on_before_terminate(&mut self, handler: fn(&mut cObj) -> bool) {
        self.on_before_terminate = Some(handler);
    }

    /// Runs on the caller thread (scene task or gameplay worker) after `ItemManager::UseItem`
    /// consumes an item, with its item id.
    pub fn set_on_item_used(&mut self, handler: fn(EItemId)) {
        self.on_item_used = Some(handler);
    }

    /// Runs on a gameplay worker (`Lane`) before pickup or container loot is granted; return `true`
    /// when handled.
    pub fn set_on_item_drop_gotten(&mut self, handler: fn(&mut cObj, u32) -> bool) {
        self.on_item_drop_gotten = Some(handler);
    }

    /// Runs on the caller thread (scene task or gameplay worker) for positive experience gains
    /// before experience blocking rules run. Prefer [`set_on_exp_modify`](Self::set_on_exp_modify)
    /// to alter or cancel the gain.
    pub fn set_on_player_exp(&mut self, handler: fn(i32, bool)) {
        self.on_player_exp = Some(handler);
    }

    /// Runs on a gameplay worker thread (`Lane`) after `EmBase::OnHijacked` transfers control of an
    /// enemy to the player.
    pub fn set_on_enemy_hijacked(&mut self, handler: fn(&mut EmBase, EntityHandle, i32)) {
        self.on_enemy_hijacked = Some(handler);
    }

    /// Runs on the caller thread (scene task or gameplay worker) at the end of
    /// `Pl0000::endControlHack` when remote enemy control ends.
    pub fn set_on_control_hack_ended(&mut self, handler: fn(&mut Pl0000)) {
        self.on_control_hack_ended = Some(handler);
    }

    /// Runs on the scene task at the start of the next frame (before
    /// [`set_pre_update`](Self::set_pre_update)) for every hit collected during the previous frame.
    pub fn set_on_hit_received(&mut self, handler: fn(&HitEvent)) {
        self.on_hit_received = Some(handler);
    }

    /// Runs on the scene task at the start of the next frame (before
    /// [`set_pre_update`](Self::set_pre_update)) for every damage request handled during the
    /// previous frame.
    pub fn set_on_damage_dealt(&mut self, handler: fn(&DamageEvent)) {
        self.on_damage_dealt = Some(handler);
    }

    /// Runs on the scene task at the start of the next frame (before
    /// [`set_pre_update`](Self::set_pre_update)) once when an object transitions from alive to zero
    /// health.
    pub fn set_on_death(&mut self, handler: fn(&DeathEvent)) {
        self.on_death = Some(handler);
    }

    /// Runs on a gameplay worker thread (`Lane`) each time an `EmBase` enemy takes damage, before
    /// final scaling and shields. Return the adjusted damage; multiple plugins chain via
    /// `event.damage`.
    pub fn set_on_enemy_damage(&mut self, handler: fn(&EnemyDamageEvent) -> i32) {
        self.on_enemy_damage = Some(handler);
    }

    /// Runs on a gameplay worker thread (`Lane`) each time a player (`Pl0000`) is about to take
    /// damage, before health is reduced. Return the adjusted damage (`0` negates the hit).
    pub fn set_on_player_damage(&mut self, handler: fn(&PlayerDamageEvent) -> i32) {
        self.on_player_damage = Some(handler);
    }

    /// Runs on the scene task at the start of the next frame (before
    /// [`set_pre_update`](Self::set_pre_update)) with `&mut Scene` for every playable-character
    /// footstep or landing from the previous frame.
    pub fn set_on_footstep(&mut self, handler: fn(&mut Scene, &FootstepEvent)) {
        self.on_footstep = Some(handler);
    }

    /// Runs on the caller thread (scene task or gameplay worker) right after
    /// `Pl0000::SetAnimationState` applies a state to a playable character.
    pub fn set_on_animation_state(&mut self, handler: AnimationStateFn) {
        self.on_animation_state = Some(handler);
    }

    /// Runs on the scene task before a shop transaction mutates inventory or currency.
    pub fn set_on_shop_transaction(
        &mut self,
        handler: fn(&ShopTransactionEvent) -> ShopTransactionResult,
    ) {
        self.on_shop_transaction = Some(handler);
    }

    /// Runs on the scene task when the shop UI checks whether an item can be transacted; returns
    /// the final availability.
    pub fn set_on_shop_can_transact(&mut self, handler: fn(&ShopCanTransactEvent) -> bool) {
        self.on_shop_can_transact = Some(handler);
    }

    /// Runs on the caller context before an item is added to player inventory.
    pub fn set_on_item_acquire(&mut self, handler: fn(&ItemAcquireEvent) -> ItemAcquireResult) {
        self.on_item_acquire = Some(handler);
    }

    /// Runs on the caller context before player currency changes; return the adjusted signed delta
    /// (`0` cancels).
    pub fn set_on_money_change(&mut self, handler: fn(&MoneyChangeEvent) -> i32) {
        self.on_money_change = Some(handler);
    }

    /// Runs on the caller context before positive experience is added; return the adjusted amount
    /// (`<= 0` cancels).
    pub fn set_on_exp_modify(&mut self, handler: fn(&ExpModifyEvent) -> i32) {
        self.on_exp_modify = Some(handler);
    }

    /// Runs on a gameplay worker (`Lane`) right after hitbox overlap succeeds, before the hit is
    /// applied; return `false` to cancel.
    pub fn set_on_can_damage(&mut self, handler: fn(&CanDamageEvent) -> bool) {
        self.on_can_damage = Some(handler);
    }
}
