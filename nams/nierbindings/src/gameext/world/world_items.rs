//! Items lying in the world.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::mem::zeroed;

use crate::bindings::BOOL;
use crate::bindings::UI::RewardData;
use crate::bindings::cModel::Behavior::BAB::{BehaviorAppBase, EItemId};
use crate::bindings::cModel::Behavior::BehaviorItem::{
    BehaviorDrop, BehaviorDropItem, BehaviorItem, BehaviorSetItem,
};
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorSetItem_EnterPickedUpState, ResolveEnemyDropReward, SpawnDropItem,
};
use crate::gameext::playerext::played_character;
use crate::gameext::threads::Scene;

impl BehaviorSetItem {
    /// Whether the pickup is locked: no prompt and no auto-collect while set.
    pub fn is_locked(&self) -> bool {
        self.locked.get()
    }

    /// Locks or unlocks the pickup.
    pub fn set_locked(&mut self, locked: bool) {
        self.locked = BOOL::from(locked);
    }

    /// Whether picking up is switched off for this item, as it is for feed items.
    pub fn is_pickup_disabled(&self) -> bool {
        self.pickup_disabled.get()
    }

    /// Seconds of game time the scanner reveal effect still runs.
    pub fn scan_effect_time_left(&self) -> f32 {
        self.scan_effect_timer
    }

    /// Runs the scanner reveal effect for `seconds` of game time, at least 0.
    pub fn reveal_for(&mut self, seconds: f32) {
        self.scan_effect_timer = seconds.max(0.0);
    }

    /// Moves the pickup into its picked-up state; does nothing while picking up is switched off.
    #[allow(deprecated)]
    pub fn enter_picked_up_state(&mut self) {
        // SAFETY: `self` is a live set item, exclusively borrowed for the call.
        unsafe { BehaviorSetItem_EnterPickedUpState(self) };
    }
}

impl BehaviorDropItem {
    /// Item this drop grants when collected.
    pub fn drop_item_id(&self) -> EItemId {
        self.drop_item_id
    }

    /// Sets the item this drop grants when collected.
    pub fn set_drop_item_id(&mut self, item: EItemId) {
        self.drop_item_id = item;
    }

    /// Whether a player collected this drop.
    pub fn was_picked_up(&self) -> bool {
        self.picked_up.get()
    }
}

impl BehaviorItem {
    /// Handle of the object this item was dropped from, kept from the moment the drop was spawned; empty for an item that was not spawned as a drop.
    pub fn source(&self) -> EntityHandle {
        self.source_handle
    }
}

impl BehaviorDrop {
    /// Seconds of game time until the drop fades out; it counts down only while the drop idles.
    pub fn vanish_time_left(&self) -> f32 {
        self.vanish_timer
    }

    /// Sets the seconds of game time until the drop fades out, at least 0.
    pub fn set_vanish_time_left(&mut self, seconds: f32) {
        self.vanish_timer = seconds.max(0.0);
    }
}

/// One roll of an enemy's drop table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DropRoll {
    /// Items rolled, at most 20.
    pub items: Vec<EItemId>,
    /// Gold rolled.
    pub gold: i32,
    /// Experience rolled.
    pub exp: i32,
}

/// Rolls the drop table row of `enemy`, with the played character's drop rate chip counted in, and spawns or grants nothing; `None` when no row matches the enemy or no character is played; steps the main RNG once per roll.
#[allow(deprecated)]
pub fn roll_enemy_drops(_scene: &Scene<'_>, enemy: &mut BehaviorAppBase) -> Option<DropRoll> {
    played_character()?;
    // SAFETY: `RewardData` is plain data, and every item slot gets its empty value before the call.
    let mut data: RewardData = unsafe { zeroed() };
    data.items.fill(EItemId::invalid);
    // SAFETY: `enemy` is live and a character is played, which the callee reads without a check.
    if !unsafe { ResolveEnemyDropReward(&mut data, enemy) }.get() {
        return None;
    }
    let items = data
        .items
        .into_iter()
        .filter(|&item| item != EItemId::invalid)
        .collect();
    Some(DropRoll {
        items,
        gold: data.gold,
        exp: data.exp,
    })
}

/// Spawns a drop of `item` at `source`; false only for an invalid item id, true even when nothing spawned; for an enemy on a shooting path `item` is ignored: the call steps the main RNG and one time in six spawns object 0x70010 at the enemy instead.
#[allow(deprecated)]
pub fn spawn_drop_item(_scene: &mut Scene<'_>, item: EItemId, source: &mut BehaviorAppBase) -> bool {
    // SAFETY: `&mut Scene` allows creating entities and `source` is live for the call.
    unsafe { SpawnDropItem(item, source) }.get()
}
