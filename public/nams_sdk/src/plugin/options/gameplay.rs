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
    DamageEvent, DeathEvent, EnemyDamageEvent, FootstepEvent, HitEvent, PlayerDamageEvent,
};

impl InitOptions {
    /// Runs right before `Pl0000::vAwake` of every player that spawns, with that player.
    pub fn set_on_vawake_before(&mut self, handler: fn(&mut Pl0000)) {
        self.on_vawake_before.push(handler);
    }

    /// Runs right after `Pl0000::vAwake` of every player that spawns, with that player.
    pub fn set_on_vawake_after(&mut self, handler: fn(&mut Pl0000)) {
        self.on_vawake_after.push(handler);
    }

    /// Runs after `AssembleMeshes` built the meshes of a player, with the player and its object
    /// id. Use it to show or hide meshes.
    pub fn set_on_post_assemble_meshes(&mut self, handler: fn(&mut Pl0000, i32)) {
        self.on_post_assemble_meshes = Some(handler);
    }

    /// Runs when the character the player controls changes, i.e. when control passes between
    /// 2B, 9S and A2, with the new character.
    pub fn set_on_controlled_character_changed(&mut self, handler: fn(PlayerCharacterType)) {
        self.on_controlled_character_changed = Some(handler);
    }

    /// Runs when the player equips an accessory, with its accessory id, which is not its item
    /// id. Only called while the accessories content of NAMS is on.
    pub fn set_on_accessory_equipped(&mut self, handler: fn(u32)) {
        self.on_accessory_equipped = Some(handler);
    }

    /// Runs when the player takes off an accessory, also by equipping the one already worn, with
    /// its accessory id, which is not its item id. Only called while the accessories content of
    /// NAMS is on.
    pub fn set_on_accessory_unequipped(&mut self, handler: fn(u32)) {
        self.on_accessory_unequipped = Some(handler);
    }

    /// Runs when a weapon of the player's active weapon set is new since the last frame, with
    /// its weapon id: after equipping one, after a switch of the weapon set or of the character,
    /// and again for the same weapon when its level changed. Checked once at the start of every
    /// frame, before [`set_pre_update`](Self::set_pre_update).
    pub fn set_on_weapon_equipped(&mut self, handler: fn(i32)) {
        self.on_weapon_equipped = Some(handler);
    }

    /// Runs when a weapon is no longer in the player's active weapon set, with its weapon id:
    /// after unequipping it, after a switch of the weapon set or of the character, for a weapon
    /// whose level changed (followed by the equip callback), and for both weapons on scene
    /// cleanup. Checked once at the start of every frame, before
    /// [`set_pre_update`](Self::set_pre_update).
    pub fn set_on_weapon_unequipped(&mut self, handler: fn(i32)) {
        self.on_weapon_unequipped = Some(handler);
    }

    /// Runs whenever an object is created in the world, be it an enemy, an item, a prop or the
    /// player (`SpawnManager::SpawnEntityEx` returned it). The handler gets the entity's handle
    /// and its object id (`em1000`, `pl0000`, …) and runs on the thread that created the object,
    /// which can be a job thread. Use it to notice new enemies or to attach state of your own to
    /// them.
    pub fn set_on_entity_spawned(&mut self, handler: fn(EntityHandle, eObj)) {
        self.on_entity_spawned = Some(handler);
    }

    /// Runs when an object is about to be deleted (`cObj::terminate`), on the thread that
    /// deletes it, which can be a job thread. Return `true` to keep the object alive: the delete
    /// does not run. Return `false` to let it go; this is the moment to forget the object.
    pub fn set_on_before_terminate(&mut self, handler: fn(&mut cObj) -> bool) {
        self.on_before_terminate = Some(handler);
    }

    /// Runs when the player used an item from the inventory, with the item's id.
    pub fn set_on_item_used(&mut self, handler: fn(EItemId)) {
        self.on_item_used = Some(handler);
    }

    /// Runs when the player picks up a dropped item or opens a container, before the loot is
    /// handed out. The handler gets the drop object and the id of its loot table (the
    /// `ItemTable` of its layout entry). Return `true` when you gave the player the loot
    /// yourself; nothing else is handed out then.
    pub fn set_on_item_drop_gotten(&mut self, handler: fn(&mut cObj, u32) -> bool) {
        self.on_item_drop_gotten = Some(handler);
    }

    /// Runs when the player gains experience, with the amount and whether it is a quest reward.
    /// It runs before NAMS decides whether the gain is blocked (Proof of Oath, effect rules), so
    /// the amount is the one requested.
    pub fn set_on_player_exp(&mut self, handler: fn(i32, bool)) {
        self.on_player_exp = Some(handler);
    }

    /// Runs when the player hacked into an enemy and took it over, with the enemy, the handle
    /// of the player and the hack type as passed to `EmBase::OnHijacked`.
    pub fn set_on_enemy_hijacked(&mut self, handler: fn(&mut EmBase, EntityHandle, i32)) {
        self.on_enemy_hijacked = Some(handler);
    }

    /// Runs when the player's remote control of a hacked enemy ends and the player is back in
    /// their own body, with the player.
    pub fn set_on_control_hack_ended(&mut self, handler: fn(&mut Pl0000)) {
        self.on_control_hack_ended = Some(handler);
    }

    /// Runs for every hit an object took during the previous frame, at the start of the next one
    /// before [`set_pre_update`](Self::set_pre_update). The hit is what the object's damage
    /// extension collected; whether it hurt is told by
    /// [`set_on_damage_dealt`](Self::set_on_damage_dealt).
    pub fn set_on_hit_received(&mut self, handler: fn(&HitEvent)) {
        self.on_hit_received = Some(handler);
    }

    /// Runs for every damage request an object's own damage function handled during the
    /// previous frame, with the health before and after, at the start of the next frame before
    /// [`set_pre_update`](Self::set_pre_update). Covers players and every enemy built on
    /// `EmBase`; boss parts, weapons and blocks (`Em*Parts`, `Em4000*`, `Em5000*`) take damage
    /// through their owner and send no event of their own.
    pub fn set_on_damage_dealt(&mut self, handler: fn(&DamageEvent)) {
        self.on_damage_dealt = Some(handler);
    }

    /// Runs once when an object that had health has none any more, at the start of a frame
    /// before [`set_pre_update`](Self::set_pre_update), with the cause of the last damage it
    /// took as the killer.
    pub fn set_on_death(&mut self, handler: fn(&DeathEvent)) {
        self.on_death = Some(handler);
    }

    /// Runs each time an enemy built on `EmBase` takes damage, with the enemy, hit metadata, and
    /// damage worked out from the hit's base damage and the level difference, before the hit's
    /// multiplier, the taunt, the damage scale and the shields are applied. Returns the damage
    /// the hit goes on with. With several plugins, each one receives the value the previous one
    /// returned in `event.damage`.
    pub fn set_on_enemy_damage(&mut self, handler: fn(&EnemyDamageEvent) -> i32) {
        self.on_enemy_damage = Some(handler);
    }

    /// Runs each time a player (`Pl0000`) is about to take damage, before health is reduced.
    /// Return the adjusted damage (`0` negates the hit). With several plugins, each one receives
    /// the value the previous one returned in `event.damage`.
    pub fn set_on_player_damage(&mut self, handler: fn(&PlayerDamageEvent) -> i32) {
        self.on_player_damage = Some(handler);
    }

    /// Runs for every step a playable character's motion made during the previous frame, and
    /// for every landing, at the start of the next frame before
    /// [`set_pre_update`](Self::set_pre_update). Covers the played character and the partner;
    /// enemies, animals and NPCs send no event.
    pub fn set_on_footstep(&mut self, handler: fn(&mut Scene, &FootstepEvent)) {
        self.on_footstep = Some(handler);
    }
}
