use crate::HasVTable;
use crate::bindings::cModel::Behavior::BehaviorItem::{BehaviorDropItem, BehaviorSetItem};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{BehaviorSetItem_pick, BehaviorSetItem_vOnPickup};

impl BehaviorSetItem {
    #[allow(deprecated)]
    pub fn on_pickup(&mut self) {
        unsafe { BehaviorSetItem_vOnPickup(self) };
    }

    /// Starts the player pickup flow for this set item.
    #[allow(deprecated)]
    pub fn pick(&mut self) {
        // SAFETY: `self` is a valid mutable `BehaviorSetItem`.
        unsafe { BehaviorSetItem_pick(self) };
    }
}

impl BehaviorDropItem {
    /// Moves the item into the picked-up animation state.
    pub fn enter_picked_up_state(&mut self) {
        unsafe { (self.vt().vEnterPickedUpState)(self) }
    }
}
