//! Items lying in the world.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::mem::zeroed;

use nams_sdk_derive::with_unchecked;

use crate::HasVTable;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::UI::RewardData;
use crate::bindings::cModel::Behavior::BAB::{BehaviorAppBase, EItemId};
use crate::bindings::cModel::Behavior::BehaviorItem::{
    BehaviorDrop, BehaviorDropItem, BehaviorItem, BehaviorSetItem,
};
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorDrop_UpdateDropGravityAndBounce, BehaviorDrop_vActivateDrop,
    BehaviorSetItem_EnterPickedUpState, DropDataManager_GetActiveDropCount,
    DropDataManager_HasActiveDropWithinRadius, DropDataManager_ResetPickupCount,
    DropManager_ClearActiveDropsAndPickups, DropManager_ClearSecondaryDrops,
    ResolveEnemyDropReward, SpawnDropItem,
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

    /// Whether the glowing drop particle effect is suppressed for this item.
    pub fn is_drop_effect_suppressed(&self) -> bool {
        self.suppress_drop_effect.get()
    }

    /// Sets whether the glowing drop particle effect is suppressed for this item.
    pub fn set_drop_effect_suppressed(&mut self, suppressed: bool) {
        self.suppress_drop_effect = BOOL::from(suppressed);
    }
}

impl BehaviorItem {
    /// Item identifier granted when this world item is collected.
    pub fn item_id(&self) -> EItemId {
        self.item_id
    }

    /// Sets the item identifier granted when this world item is collected.
    pub fn set_item_id(&mut self, item: EItemId) {
        self.item_id = item;
    }

    /// Handle of the object this item was dropped from, kept from the moment the drop was spawned; empty for an item that was not spawned as a drop.
    pub fn source(&self) -> EntityHandle {
        self.source_handle
    }

    /// Whether the played character is currently within this item's magnet attraction range.
    pub fn is_in_attract_range(&mut self) -> bool {
        // SAFETY: `self` is a live `BehaviorItem` subclass whose vtable slot checks for a null played character.
        unsafe { (self.vt().vIsInAttractRange)(self) }.get()
    }

    /// Whether the played character is currently within this item's pickup collection range.
    pub fn is_in_pickup_range(&mut self) -> bool {
        // SAFETY: `self` is a live `BehaviorItem` subclass whose vtable slot checks for a null played character.
        unsafe { (self.vt().vIsInPickupRange)(self) }.get()
    }

    /// Pulls this world item toward the played character.
    pub fn attract_to_player(&mut self) {
        // SAFETY: `self` is a live `BehaviorItem` subclass whose vtable slot handles null played character.
        unsafe { (self.vt().vAttractToPlayer)(self) };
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

    /// Activates the drop's idle state, visibility, pickup particle effect, and gravity registration.
    #[allow(deprecated)]
    pub fn activate(&mut self) {
        // SAFETY: `self` is a live `BehaviorDrop`, exclusively borrowed for the call.
        unsafe { BehaviorDrop_vActivateDrop(self) };
    }

    /// Current linear velocity vector of this bouncing world drop.
    pub fn velocity(&self) -> cVec3 {
        self.velocity
    }

    /// Number of ground bounces completed by this world drop.
    pub fn bounce_count(&self) -> i32 {
        self.bounce_count
    }

    /// Advances the idle spin rotation of this world drop's model.
    pub fn spin_model(&mut self) {
        // SAFETY: `self` is a live `BehaviorDrop` subclass and the slot comes from its own vtable.
        unsafe { (self.vt().vSpinDropModel)(self) };
    }

    /// Applies the pickup reward and feedback effect for this world drop.
    pub fn apply_pickup_effect(&mut self) {
        // SAFETY: `self` is a live `BehaviorDrop` subclass and the slot comes from its own vtable.
        unsafe { (self.vt().vApplyPickupEffect)(self) };
    }

    /// Steps gravity and ground bounce physics on this world drop, returning whether it settled on the ground.
    #[allow(deprecated)]
    pub fn update_gravity_and_bounce(&mut self) -> bool {
        // SAFETY: `self` is a live `BehaviorDrop`, exclusively borrowed for the call.
        unsafe { BehaviorDrop_UpdateDropGravityAndBounce(self) }.get()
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

/// Number of active world item drops currently registered with the drop manager.
#[allow(deprecated)]
pub fn active_drop_count(_scene: &Scene<'_>) -> usize {
    // SAFETY: `&Scene` excludes concurrent scene teardown while the callee locks its own drop mutex.
    let count = unsafe { DropDataManager_GetActiveDropCount() };
    usize::try_from(count).unwrap_or(usize::MAX)
}

/// Whether any active world item drop lies strictly within `radius` world units of `pos`; false when inputs are non-finite or non-positive.
#[allow(deprecated)]
pub fn has_active_drop_within_radius(_scene: &Scene<'_>, pos: cVec3, radius: f32) -> bool {
    if !(pos.is_finite() && radius.is_finite() && radius > 0.0) {
        return false;
    }
    let mut center = cVec4::new(pos.x, pos.y, pos.z, 1.0);
    // SAFETY: `&Scene` prevents concurrent drop entity destruction while the callee locks its drop mutex.
    unsafe { DropDataManager_HasActiveDropWithinRadius(&mut center, radius) }.get()
}

/// Resets the drop manager's accumulated item pickup counter to zero.
#[allow(deprecated)]
pub fn reset_drop_pickup_count(_scene: &mut Scene<'_>) {
    // SAFETY: `&mut Scene` guarantees exclusive scene access while the callee locks its drop mutex.
    unsafe { DropDataManager_ResetPickupCount() };
}

/// Clears all active world drops and pickups registered with the drop manager.
#[with_unchecked]
#[allow(deprecated)]
pub fn clear_active_drops(_scene: &mut Scene<'_>) {
    // SAFETY: `&mut Scene` or caller guarantees exclusive scene access while clearing active drops.
    unsafe { DropManager_ClearActiveDropsAndPickups() };
}

/// Clears secondary world drops registered with the drop manager.
#[with_unchecked]
#[allow(deprecated)]
pub fn clear_secondary_drops(_scene: &mut Scene<'_>) {
    // SAFETY: `&mut Scene` or caller guarantees exclusive scene access while clearing secondary drops.
    unsafe { DropManager_ClearSecondaryDrops() };
}
