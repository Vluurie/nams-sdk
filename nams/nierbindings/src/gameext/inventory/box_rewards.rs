//! Rewards of item boxes.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::mem::zeroed;

use crate::bindings::Hw::cVec3;
use crate::bindings::UI::RewardData;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::BAB::EItemId;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::ResolveBoxDropReward;
use crate::gameext::threads::Scene;
use crate::gameext::world_items::DropRoll;

/// Rolls the box drop table row that a box object of kind `box_kind` with item table `table` at `position` uses, without the drop rate chip, and spawns or grants nothing; `None` when no row matches or no box data is loaded; steps the main RNG.
#[allow(deprecated)]
pub fn roll_box_drops(
    _scene: &Scene<'_>,
    box_kind: eObj,
    table: u32,
    mut position: cVec3,
) -> Option<DropRoll> {
    // SAFETY: `RewardData` is plain data, and every item slot gets its empty value before the call.
    let mut data: RewardData = unsafe { zeroed() };
    data.items.fill(EItemId::invalid);
    // SAFETY: `data` and `position` are locals for the call; the callee reads `position`, the box table and the map tables, and never the played character.
    if !unsafe { ResolveBoxDropReward(&mut data, box_kind, table, &mut position) }.get() {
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
