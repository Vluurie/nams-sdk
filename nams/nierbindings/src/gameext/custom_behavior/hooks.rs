use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::bindings::BOOL;
use crate::bindings::cModel::Behavior::BehaviorItem::{BehaviorSetItem, VTableBehaviorSetItem};
use crate::bindings::cModel::Behavior::EmBase::{EmBase, VTableEmBase};
use crate::bindings::cModel::cDmgHitWk;

use super::base::{
    AnimBase, BaBase, BabBase, BehaviorBase, BgBase, EmBaseBase, ItemBase, PlainBase, SetItemBase,
};
use super::class::BehaviorLayout;

/// The hooks every behavior has. Each runs around the base class's own handler, in the order
/// the game's subclasses keep.
pub trait BehaviorHooks {
    /// After the base spawned the object; not called when the base failed. `false` fails the
    /// spawn.
    fn on_spawn(&mut self) -> bool {
        true
    }

    /// After the base's pre-update.
    fn pre_update(&mut self) {}

    /// Before the base's update, which ends by putting the model where the behavior stands: a
    /// position or rotation set here shows this frame.
    fn update(&mut self) {}

    /// Asked after `update`; `true` skips the base's update and `after_update` this frame.
    fn skip_base_update(&self) -> bool {
        false
    }

    /// After the base's update.
    fn after_update(&mut self) {}

    /// Before the behavior's fields are dropped and the base frees it.
    fn on_free(&mut self) {}
}

/// The hooks a behavior built on `BehaviorSetItem` adds.
pub trait SetItemHooks: BehaviorHooks + BehaviorLayout<Base = SetItemBase> {
    /// After the base picked the item up and gave it.
    fn on_pickup(&mut self) {}
}

/// The hooks a behavior built on `EmBase` adds.
pub trait EmBaseHooks: BehaviorHooks + BehaviorLayout<Base = EmBaseBase> {
    /// Whether to dodge `hit`; `None` leaves the decision to the base.
    fn try_dodge(&mut self, _hit: &mut cDmgHitWk) -> Option<bool> {
        None
    }

    /// Before the base applies `damage` scaled by `scale`; `hit` is the hit that dealt it, when
    /// there is one.
    fn on_damage(&mut self, _damage: i32, _hit: Option<&mut cDmgHitWk>, _scale: f32) {}

    /// Before the base fades the model out when the camera comes close.
    fn update_camera_alpha(&mut self) {}

    /// The number of entries the enemy viewer shows for this enemy; `None` leaves it to the base.
    fn viewer_counter_total(&mut self) -> Option<i32> {
        None
    }

    /// The entry the enemy viewer shows as current; `None` leaves it to the base.
    fn viewer_counter_current(&mut self) -> Option<i32> {
        None
    }
}

/// Puts the hooks a base adds into the behavior's vtable.
pub trait InstallHooks<Base: BehaviorBase> {
    fn install(vtable: &mut Base::VTable);
}

macro_rules! no_added_hooks {
    ($($base:ty),*) => {
        $(
            impl<B: BehaviorLayout<Base = $base> + BehaviorHooks> InstallHooks<$base> for B {
                fn install(_vtable: &mut <$base as BehaviorBase>::VTable) {}
            }
        )*
    };
}

no_added_hooks!(PlainBase, BaBase, BgBase, AnimBase, BabBase, ItemBase);

impl<B: SetItemHooks> InstallHooks<SetItemBase> for B {
    fn install(vtable: &mut VTableBehaviorSetItem) {
        vtable.vOnPickup = on_pickup::<B>;
    }
}

unsafe extern "C" fn on_pickup<B: SetItemHooks>(this: *mut BehaviorSetItem) {
    unsafe {
        (SetItemBase::vtable().vOnPickup)(this);
        if let Some(item) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| item.on_pickup()));
        }
    }
}

impl<B: EmBaseHooks> InstallHooks<EmBaseBase> for B {
    fn install(vtable: &mut VTableEmBase) {
        vtable.vTryDodge = try_dodge::<B>;
        vtable.vOnDamage = on_damage::<B>;
        vtable.vUpdateCameraAlpha = update_camera_alpha::<B>;
        vtable.vGetViewerCounterTotal = viewer_counter_total::<B>;
        vtable.vGetViewerCounterCurrent = viewer_counter_current::<B>;
    }
}

unsafe extern "C" fn on_damage<B: EmBaseHooks>(
    this: *mut EmBase,
    damage: i32,
    hit: *mut cDmgHitWk,
    scale: f32,
) -> u32 {
    unsafe {
        if let Some(enemy) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                enemy.on_damage(damage, hit.as_mut(), scale);
            }));
        }
        (EmBaseBase::vtable().vOnDamage)(this, damage, hit, scale)
    }
}

unsafe extern "C" fn update_camera_alpha<B: EmBaseHooks>(this: *mut EmBase) {
    unsafe {
        if let Some(enemy) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| enemy.update_camera_alpha()));
        }
        (EmBaseBase::vtable().vUpdateCameraAlpha)(this);
    }
}

unsafe extern "C" fn viewer_counter_total<B: EmBaseHooks>(this: *mut EmBase) -> i32 {
    unsafe {
        let total = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>().as_mut().and_then(B::viewer_counter_total)
        }))
        .ok()
        .flatten();
        match total {
            Some(total) => total,
            None => (EmBaseBase::vtable().vGetViewerCounterTotal)(this),
        }
    }
}

unsafe extern "C" fn viewer_counter_current<B: EmBaseHooks>(this: *mut EmBase) -> i32 {
    unsafe {
        let current = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>()
                .as_mut()
                .and_then(B::viewer_counter_current)
        }))
        .ok()
        .flatten();
        match current {
            Some(current) => current,
            None => (EmBaseBase::vtable().vGetViewerCounterCurrent)(this),
        }
    }
}

unsafe extern "C" fn try_dodge<B: EmBaseHooks>(this: *mut EmBase, hit: *mut cDmgHitWk) -> BOOL {
    unsafe {
        let decision = catch_unwind(AssertUnwindSafe(|| {
            match (this.cast::<B>().as_mut(), hit.as_mut()) {
                (Some(enemy), Some(hit)) => enemy.try_dodge(hit),
                _ => None,
            }
        }))
        .ok()
        .flatten();
        match decision {
            Some(dodge) => BOOL::from(dodge),
            None => (EmBaseBase::vtable().vTryDodge)(this, hit),
        }
    }
}
