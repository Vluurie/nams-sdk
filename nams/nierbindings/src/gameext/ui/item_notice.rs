//! Item and gold lines of the HUD's notification log.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::cModel::Behavior::BAB::EItemId;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{UIPlHudManager_QueueGoldNotice, notifyItemAcquired};
use crate::gameext::threads::CanTouchUi;

/// Puts the line for `item` into the HUD's notification log, the obtained line or with `not_added` the line for an item that could not be added, plus a line for each quest that asks for the item; nothing while HUD requests are off, and no item is added.
#[with_unchecked]
#[allow(deprecated)]
pub fn show_item_notice(_ui: &impl CanTouchUi, item: EItemId, not_added: bool) {
    // SAFETY: the callee takes the HUD lock and the quest lock itself, and any item id only finds no name.
    unsafe { notifyItemAcquired(item, BOOL::from(not_added)) };
}

/// Adds `gold` to the pending gold line of the HUD's notification log, which shows the sum once 30 frames at 60 fps of scene time pass without another add; nothing for 0 or less or while HUD requests are off, and no money is added.
#[allow(deprecated)]
pub fn show_gold_notice(_ui: &impl CanTouchUi, gold: i32) {
    if gold <= 0 {
        return;
    }
    // SAFETY: the callee takes the HUD lock itself and only adds to the pending sum and resets its timer.
    unsafe { UIPlHudManager_QueueGoldNotice(gold) };
}
