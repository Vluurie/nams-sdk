use crate::VTClass;
use crate::bindings::cModel::Behavior::BAB::{
    BehaviorAppBase, VTableBehavior, VTableBehaviorAppBase,
};
use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorBa;
use crate::bindings::cModel::Behavior::BehaviorBg::BehaviorBg;
use crate::bindings::cModel::Behavior::BehaviorItem::{
    BehaviorItem, BehaviorSetItem, VTableBehaviorItem, VTableBehaviorSetItem,
};
use crate::bindings::cModel::Behavior::EmBase::{EmBase, VTableEmBase};
use crate::bindings::funcgen::Funcs::{
    Behavior_ctor, BehaviorAnim_ctor, BehaviorAppBase_ctor, BehaviorItem_Ctor,
    BehaviorSetItem_ctor, EmBase_ctor,
};
use crate::bindings::hap::BehaviorAnim;

/// Native behavior base class a custom behavior can extend.
///
/// # Safety
/// `Self::Class` must be a `Behavior` subclass whose vtable matches `Self::VTable` and has at least `VTABLE_SLOTS` entries, and `new` must construct `Self::Class` in place.
pub unsafe trait BehaviorBase {
    const VTABLE_SLOTS: usize;
    type Class: VTClass;
    type VTable;

    /// Constructs `Self::Class` in place at `this`.
    ///
    /// # Safety
    /// `this` must point to zeroed, writable memory properly sized and aligned for `Self::Class`.
    #[allow(clippy::new_ret_no_self)]
    unsafe fn new(this: *mut Behavior);

    /// The address of the base class's own vtable in the running game.
    fn vtable_address() -> usize {
        <Self::Class as VTClass>::vtable_address()
    }

    /// The base class's own vtable, for calling an overridden method's original.
    fn vtable() -> &'static Self::VTable {
        unsafe { &*(Self::vtable_address() as *const Self::VTable) }
    }
}

/// The marker of a game behavior class, which `#[base]` names by the class itself.
pub trait BaseClass {
    type Base: BehaviorBase;
}

macro_rules! behavior_base {
    ($(#[$doc:meta])* $marker:ident : $class:ty, $vtable:ty, $slots:literal, $ctor:path) => {
        $(#[$doc])*
        pub struct $marker;

        impl BaseClass for $class {
            type Base = $marker;
        }

        unsafe impl BehaviorBase for $marker {
            const VTABLE_SLOTS: usize = $slots;
            type Class = $class;
            type VTable = $vtable;

            unsafe fn new(this: *mut Behavior) {
                unsafe {
                    $ctor(this.cast());
                }
            }
        }
    };
}

behavior_base!(
    /// Plain `Behavior`.
    PlainBase: Behavior, VTableBehavior, 65, Behavior_ctor
);

behavior_base!(
    /// `BehaviorBa`, background actors.
    BaBase: BehaviorBa, VTableBehavior, 67, Behavior_ctor
);

behavior_base!(
    /// `BehaviorBg`, background objects.
    BgBase: BehaviorBg, VTableBehavior, 67, Behavior_ctor
);

behavior_base!(
    /// `BehaviorAnim`, animated background actors.
    AnimBase: BehaviorAnim, VTableBehavior, 76, BehaviorAnim_ctor
);

behavior_base!(
    /// `BehaviorAppBase`, players, enemies and NPCs.
    BabBase: BehaviorAppBase, VTableBehaviorAppBase, 149, BehaviorAppBase_ctor
);

behavior_base!(
    /// `EmBase`, enemies.
    EmBaseBase: EmBase, VTableEmBase, 219, EmBase_ctor
);

behavior_base!(
    /// Vanilla `BehaviorItem`. On spawn it reads the item from the `ItemTable` parameter, and it
    /// can check whether the player is close and pull itself towards the player. On its own it
    /// does not glow, shows no interact prompt and never gives the item.
    ItemBase: BehaviorItem, VTableBehaviorItem, 68, BehaviorItem_Ctor
);

behavior_base!(
    /// Vanilla `BehaviorSetItem`, a complete pickup on top of [`ItemBase`]. It glows, shows the
    /// interact prompt when the player is close, plays the player's pickup animation, gives the
    /// item from `ItemTable`, then fades out and stays gone in the save. With object flag 0x1000
    /// the interact button sends the HAP signal `ON_CHECK` instead of picking it up. Map markers,
    /// auto collect and the money, hacking and pod rewards only exist for fixed vanilla item ids,
    /// a new item id still gets the prompt and the pickup.
    SetItemBase: BehaviorSetItem, VTableBehaviorSetItem, 75, BehaviorSetItem_ctor
);
