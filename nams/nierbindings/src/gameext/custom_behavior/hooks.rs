use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::bindings::BOOL;
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::cModel::Behavior::BAB::{BehaviorAppBase, VTableBehaviorAppBase};
use crate::bindings::cModel::Behavior::BehaviorItem::{
    BehaviorItem, BehaviorSetItem, VTableBehaviorItem, VTableBehaviorSetItem,
};
use crate::bindings::cModel::Behavior::EmBase::{EmBase, VTableEmBase};
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::cDmgHitWk;

use super::base::{
    AnimBase, BaBase, BabBase, BehaviorBase, BgBase, EmBaseBase, ItemBase, PlainBase, SetItemBase,
};
use super::class::BehaviorLayout;

/// The hooks every behavior has. Each runs around the base class's own handler, in the order
/// subclasses keep.
pub trait BehaviorHooks {
    /// After the base spawned the object; not called when the base failed. `false` fails the
    /// spawn.
    fn on_spawn(&mut self) -> bool {
        true
    }

    /// Before the base unloads the object from the scene.
    fn on_unload(&mut self) {}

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

    /// After the base's post-update.
    fn post_update(&mut self) {}

    /// When accessed by interaction; `true` skips the base's access handler.
    fn on_access(&mut self) -> bool {
        false
    }

    /// Before the behavior's fields are dropped and the base frees it.
    fn on_free(&mut self) {}
}

/// Optional hooks for a behavior built on `BehaviorItem`, enabled with `#[behavior(..., hooks)]`.
pub trait ItemHooks: BehaviorHooks + BehaviorLayout<Base = ItemBase> {
    /// Whether the player is within attraction range; `None` delegates to the base.
    fn is_in_attract_range(&mut self) -> Option<bool> {
        None
    }

    /// Pulls the item toward the player; `true` skips the base handler.
    fn attract_to_player(&mut self) -> bool {
        false
    }

    /// Whether the player is within pickup range; `None` delegates to the base.
    fn is_in_pickup_range(&mut self) -> Option<bool> {
        None
    }
}

/// The hooks a behavior built on `BehaviorSetItem` adds.
pub trait SetItemHooks: BehaviorHooks + BehaviorLayout<Base = SetItemBase> {
    /// After the base picked the item up and gave it.
    fn on_pickup(&mut self) {}

    /// Whether the player is within attraction range; `None` delegates to the base.
    fn is_in_attract_range(&mut self) -> Option<bool> {
        None
    }

    /// Pulls the item toward the player; `true` skips the base handler.
    fn attract_to_player(&mut self) -> bool {
        false
    }

    /// Whether the player is within pickup range; `None` delegates to the base.
    fn is_in_pickup_range(&mut self) -> Option<bool> {
        None
    }

    /// Dispatches the item's state machine; `true` skips the base handler.
    fn update_state(&mut self) -> bool {
        false
    }

    /// Runs the idle state; `true` skips the base handler.
    fn state_idle(&mut self) -> bool {
        false
    }

    /// Runs the collect state; `true` skips the base handler.
    fn state_collect(&mut self) -> bool {
        false
    }

    /// Runs the vanish state; `true` skips the base handler.
    fn state_vanish(&mut self) -> bool {
        false
    }

    /// Runs the terminate state; `true` skips the base handler.
    fn state_terminate(&mut self) -> bool {
        false
    }

    /// Grants the pickup's reward or effect; `true` skips the base handler.
    fn apply_pickup_effect(&mut self) -> bool {
        false
    }
}

/// Optional hooks for a behavior built on `BehaviorAppBase`, enabled with `#[behavior(..., hooks)]`.
pub trait BabHooks: BehaviorHooks + BehaviorLayout<Base = BabBase> {
    /// Applies HP loss with optional non-lethal floor; `true` skips the base handler.
    fn hurt(&mut self, _damage: i32, _keep_alive: bool) -> bool {
        false
    }

    /// Restores HP up to max health; `true` skips the base handler.
    fn heal(&mut self, _amount: i32) -> bool {
        false
    }

    /// Transitions back to the neutral animation state; `true` skips the base handler.
    fn go_to_neutral_state(&mut self) -> bool {
        false
    }

    /// When an attack hits `target`; `true` skips the base handler.
    fn on_hit_target(
        &mut self,
        _target: Option<&mut Entity>,
        _hit: Option<&mut cDmgHitWk>,
    ) -> bool {
        false
    }

    /// Starts dialogue in `mode`; `true` skips the base handler.
    fn start_talk(&mut self, _mode: i32) -> bool {
        false
    }

    /// Ends dialogue; `true` skips the base handler.
    fn end_talk(&mut self) -> bool {
        false
    }

    /// Ticks active dialogue state; `true` skips the base handler.
    fn update_talk_state(&mut self) -> bool {
        false
    }

    /// Handles player interaction; `true` skips the base handler.
    fn on_interact(&mut self) -> bool {
        false
    }

    /// Whether the actor accepts talk prompts; `None` delegates to the base.
    fn can_be_talked_to(&mut self) -> Option<bool> {
        None
    }

    /// Dispatches pending NPC requests; `true` skips the base handler.
    fn dispatch_npc_request_state(&mut self) -> bool {
        false
    }

    /// Ticks the NPC idle state; `true` skips the base handler.
    fn update_npc_idle_state(&mut self) -> bool {
        false
    }

    /// Prepares the NPC talk state; `true` skips the base handler.
    fn pre_npc_talk_state(&mut self) -> bool {
        false
    }

    /// Ticks the NPC talk state; `true` skips the base handler.
    fn update_npc_talk_state(&mut self) -> bool {
        false
    }

    /// Prepares the NPC move state; `true` skips the base handler.
    fn pre_npc_move_state(&mut self) -> bool {
        false
    }

    /// Ticks the NPC move state; `true` skips the base handler.
    fn update_npc_move_state(&mut self) -> bool {
        false
    }

    /// Prepares the NPC path state; `true` skips the base handler.
    fn pre_npc_path_state(&mut self) -> bool {
        false
    }

    /// Ticks the NPC path state; `true` skips the base handler.
    fn update_npc_path_state(&mut self) -> bool {
        false
    }

    /// Prepares the NPC motion state; `true` skips the base handler.
    fn pre_npc_motion_state(&mut self) -> bool {
        false
    }

    /// Ticks active motion requests; `true` skips the base handler.
    fn update_motion_request(&mut self) -> bool {
        false
    }

    /// Prepares the NPC turn state; `true` skips the base handler.
    fn pre_npc_turn_state(&mut self) -> bool {
        false
    }

    /// Ticks the NPC turn state; `true` skips the base handler.
    fn update_npc_turn_state(&mut self) -> bool {
        false
    }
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

    /// After damage has been applied to the enemy.
    fn on_damage_applied(&mut self, _hit: Option<&mut cDmgHitWk>, _damage: u32) {}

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

    /// Applies HP loss with optional non-lethal floor; `true` skips the base handler.
    fn hurt(&mut self, _damage: i32, _keep_alive: bool) -> bool {
        false
    }

    /// Restores HP up to max health; `true` skips the base handler.
    fn heal(&mut self, _amount: i32) -> bool {
        false
    }

    /// Transitions back to the neutral animation state; `true` skips the base handler.
    fn go_to_neutral_state(&mut self) -> bool {
        false
    }

    /// When an attack hits `target`; `true` skips the base handler.
    fn on_hit_target(
        &mut self,
        _target: Option<&mut Entity>,
        _hit: Option<&mut cDmgHitWk>,
    ) -> bool {
        false
    }

    /// Handles player interaction; `true` skips the base handler.
    fn on_interact(&mut self) -> bool {
        false
    }

    /// Whether the enemy accepts talk prompts; `None` delegates to the base.
    fn can_be_talked_to(&mut self) -> Option<bool> {
        None
    }

    /// Enters the death routine when health reaches zero; `true` skips the base handler.
    fn set_die_rtn(&mut self) -> bool {
        false
    }

    /// After the base entered `state`.
    fn on_enter_state(&mut self, _state: AnimationState) {}

    /// Before the base leaves `state`.
    fn on_leave_state(&mut self, _state: AnimationState) {}

    /// Runs state transition logic; `true` skips the base state-logic switch.
    fn update_state_logic(&mut self) -> bool {
        false
    }

    /// Runs active state motion; `true` skips the base state-motion switch.
    fn update_state_motion(&mut self) -> bool {
        false
    }

    /// Runs state transition logic for custom animation states unhandled by the base.
    fn custom_state_logic(&mut self) {}

    /// Runs state motion for custom animation states unhandled by the base.
    fn custom_state_motion(&mut self) {}

    /// Runs dodge state transition logic; `true` skips the base handler.
    fn dodge_state_logic(&mut self) -> bool {
        false
    }

    /// Runs dodge state motion; `true` skips the base handler.
    fn dodge_state_motion(&mut self) -> bool {
        false
    }

    /// Selects and starts an attack; `None` delegates to the base.
    fn try_attack(&mut self) -> Option<bool> {
        None
    }

    /// Updates head look-at tracking; `true` skips the base handler.
    fn update_look_at(&mut self) -> bool {
        false
    }

    /// Updates attack sequence flags and hit windows; `true` skips the base handler.
    fn update_attack_flags(&mut self) -> bool {
        false
    }

    /// Runs every frame after state motion and before look-at, recoil, and physics.
    fn post_state_update(&mut self) {}

    /// Whether the enemy is currently allowed to dodge; `None` delegates to the base.
    fn can_dodge(&mut self) -> Option<bool> {
        None
    }
}

/// Puts the hooks a base adds into the behavior's vtable.
pub trait InstallHooks<Base: BehaviorBase> {
    fn install(vtable: &mut Base::VTable);
}

/// Puts opt-in base hooks into the behavior's vtable when `#[behavior(..., hooks)]` is used.
pub trait InstallOptInHooks<Base: BehaviorBase> {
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

macro_rules! forward_opt_in_hooks {
    ($($base:ty),*) => {
        $(
            impl<B: BehaviorLayout<Base = $base> + BehaviorHooks + InstallHooks<$base>>
                InstallOptInHooks<$base> for B
            {
                fn install(vtable: &mut <$base as BehaviorBase>::VTable) {
                    <B as InstallHooks<$base>>::install(vtable);
                }
            }
        )*
    };
}

no_added_hooks!(PlainBase, BaBase, BgBase, AnimBase, BabBase, ItemBase);
forward_opt_in_hooks!(PlainBase, BaBase, BgBase, AnimBase, SetItemBase, EmBaseBase);

macro_rules! void_skip_trampoline {
    ($fn_name:ident, $trait:ident, $base_marker:ty, $raw_this:ty, $method:ident, $slot:ident) => {
        unsafe extern "C" fn $fn_name<B: $trait>(this: *mut $raw_this) {
            unsafe {
                let handled = catch_unwind(AssertUnwindSafe(|| {
                    this.cast::<B>().as_mut().is_some_and(B::$method)
                }))
                .unwrap_or(false);
                if !handled {
                    (<$base_marker as BehaviorBase>::vtable().$slot)(this);
                }
            }
        }
    };
}

macro_rules! opt_bool_trampoline {
    ($fn_name:ident, $trait:ident, $base_marker:ty, $raw_this:ty, $method:ident, $slot:ident) => {
        unsafe extern "C" fn $fn_name<B: $trait>(this: *mut $raw_this) -> BOOL {
            unsafe {
                let decision = catch_unwind(AssertUnwindSafe(|| {
                    this.cast::<B>().as_mut().and_then(B::$method)
                }))
                .ok()
                .flatten();
                match decision {
                    Some(value) => BOOL::from(value),
                    None => (<$base_marker as BehaviorBase>::vtable().$slot)(this),
                }
            }
        }
    };
}

macro_rules! void_after_base_trampoline {
    ($fn_name:ident, $trait:ident, $base_marker:ty, $raw_this:ty, $method:ident, $slot:ident) => {
        unsafe extern "C" fn $fn_name<B: $trait>(this: *mut $raw_this) {
            unsafe {
                (<$base_marker as BehaviorBase>::vtable().$slot)(this);
                if let Some(obj) = this.cast::<B>().as_mut() {
                    let _ = catch_unwind(AssertUnwindSafe(|| obj.$method()));
                }
            }
        }
    };
}

impl<B: ItemHooks> InstallOptInHooks<ItemBase> for B {
    fn install(vtable: &mut VTableBehaviorItem) {
        vtable.vIsInAttractRange = item_is_in_attract_range::<B>;
        vtable.vAttractToPlayer = item_attract_to_player::<B>;
        vtable.vIsInPickupRange = item_is_in_pickup_range::<B>;
    }
}

opt_bool_trampoline!(
    item_is_in_attract_range,
    ItemHooks,
    ItemBase,
    BehaviorItem,
    is_in_attract_range,
    vIsInAttractRange
);
void_skip_trampoline!(
    item_attract_to_player,
    ItemHooks,
    ItemBase,
    BehaviorItem,
    attract_to_player,
    vAttractToPlayer
);
opt_bool_trampoline!(
    item_is_in_pickup_range,
    ItemHooks,
    ItemBase,
    BehaviorItem,
    is_in_pickup_range,
    vIsInPickupRange
);

impl<B: SetItemHooks> InstallHooks<SetItemBase> for B {
    fn install(vtable: &mut VTableBehaviorSetItem) {
        vtable.vIsInAttractRange = set_item_is_in_attract_range::<B>;
        vtable.vAttractToPlayer = set_item_attract_to_player::<B>;
        vtable.vIsInPickupRange = set_item_is_in_pickup_range::<B>;
        vtable.vUpdateState = set_item_update_state::<B>;
        vtable.vStateIdle = set_item_state_idle::<B>;
        vtable.vOnPickup = on_pickup::<B>;
        vtable.vStateCollect = set_item_state_collect::<B>;
        vtable.vStateVanish = set_item_state_vanish::<B>;
        vtable.vStateTerminate = set_item_state_terminate::<B>;
        vtable.vApplyPickupEffect = set_item_apply_pickup_effect::<B>;
    }
}

opt_bool_trampoline!(
    set_item_is_in_attract_range,
    SetItemHooks,
    SetItemBase,
    BehaviorItem,
    is_in_attract_range,
    vIsInAttractRange
);
void_skip_trampoline!(
    set_item_attract_to_player,
    SetItemHooks,
    SetItemBase,
    BehaviorItem,
    attract_to_player,
    vAttractToPlayer
);
opt_bool_trampoline!(
    set_item_is_in_pickup_range,
    SetItemHooks,
    SetItemBase,
    BehaviorItem,
    is_in_pickup_range,
    vIsInPickupRange
);
void_skip_trampoline!(
    set_item_update_state,
    SetItemHooks,
    SetItemBase,
    BehaviorSetItem,
    update_state,
    vUpdateState
);
void_skip_trampoline!(
    set_item_state_idle,
    SetItemHooks,
    SetItemBase,
    BehaviorSetItem,
    state_idle,
    vStateIdle
);
void_skip_trampoline!(
    set_item_state_collect,
    SetItemHooks,
    SetItemBase,
    BehaviorSetItem,
    state_collect,
    vStateCollect
);
void_skip_trampoline!(
    set_item_state_vanish,
    SetItemHooks,
    SetItemBase,
    BehaviorSetItem,
    state_vanish,
    vStateVanish
);
void_skip_trampoline!(
    set_item_state_terminate,
    SetItemHooks,
    SetItemBase,
    BehaviorSetItem,
    state_terminate,
    vStateTerminate
);
void_skip_trampoline!(
    set_item_apply_pickup_effect,
    SetItemHooks,
    SetItemBase,
    BehaviorSetItem,
    apply_pickup_effect,
    vApplyPickupEffect
);

unsafe extern "C" fn on_pickup<B: SetItemHooks>(this: *mut BehaviorSetItem) {
    unsafe {
        (SetItemBase::vtable().vOnPickup)(this);
        if let Some(item) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| item.on_pickup()));
        }
    }
}

impl<B: BabHooks> InstallOptInHooks<BabBase> for B {
    fn install(vtable: &mut VTableBehaviorAppBase) {
        vtable.vHurt = bab_hurt::<B>;
        vtable.vHeal = bab_heal::<B>;
        vtable.vGoToNeutralState = bab_go_to_neutral_state::<B>;
        vtable.vOnHitTarget = bab_on_hit_target::<B>;
        vtable.vStartTalk = bab_start_talk::<B>;
        vtable.vEndTalk = bab_end_talk::<B>;
        vtable.vUpdateTalkState = bab_update_talk_state::<B>;
        vtable.vOnInteract = bab_on_interact::<B>;
        vtable.vCanBeTalkedTo = bab_can_be_talked_to::<B>;
        vtable.vDispatchNpcRequestState = bab_dispatch_npc_request_state::<B>;
        vtable.vUpdateNpcIdleState = bab_update_npc_idle_state::<B>;
        vtable.vPreNpcTalkState = bab_pre_npc_talk_state::<B>;
        vtable.vUpdateNpcTalkState = bab_update_npc_talk_state::<B>;
        vtable.vPreNpcMoveState = bab_pre_npc_move_state::<B>;
        vtable.vUpdateNpcMoveState = bab_update_npc_move_state::<B>;
        vtable.vPreNpcPathState = bab_pre_npc_path_state::<B>;
        vtable.vUpdateNpcPathState = bab_update_npc_path_state::<B>;
        vtable.vPreNpcMotionState = bab_pre_npc_motion_state::<B>;
        vtable.vUpdateMotionRequest = bab_update_motion_request::<B>;
        vtable.vPreNpcTurnState = bab_pre_npc_turn_state::<B>;
        vtable.vUpdateNpcTurnState = bab_update_npc_turn_state::<B>;
    }
}

unsafe extern "C" fn bab_hurt<B: BabHooks>(
    this: *mut BehaviorAppBase,
    damage: i32,
    keep_alive: BOOL,
) {
    unsafe {
        let handled = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>()
                .as_mut()
                .is_some_and(|bab| bab.hurt(damage, keep_alive.get()))
        }))
        .unwrap_or(false);
        if !handled {
            (BabBase::vtable().vHurt)(this, damage, keep_alive);
        }
    }
}

unsafe extern "C" fn bab_heal<B: BabHooks>(this: *mut BehaviorAppBase, amount: i32) {
    unsafe {
        let handled = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>()
                .as_mut()
                .is_some_and(|bab| bab.heal(amount))
        }))
        .unwrap_or(false);
        if !handled {
            (BabBase::vtable().vHeal)(this, amount);
        }
    }
}

unsafe extern "C" fn bab_on_hit_target<B: BabHooks>(
    this: *mut BehaviorAppBase,
    target: *mut Entity,
    hit: *mut cDmgHitWk,
) {
    unsafe {
        let handled = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>()
                .as_mut()
                .is_some_and(|bab| bab.on_hit_target(target.as_mut(), hit.as_mut()))
        }))
        .unwrap_or(false);
        if !handled {
            (BabBase::vtable().vOnHitTarget)(this, target, hit);
        }
    }
}

unsafe extern "C" fn bab_start_talk<B: BabHooks>(this: *mut BehaviorAppBase, mode: i32) {
    unsafe {
        let handled = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>()
                .as_mut()
                .is_some_and(|bab| bab.start_talk(mode))
        }))
        .unwrap_or(false);
        if !handled {
            (BabBase::vtable().vStartTalk)(this, mode);
        }
    }
}

unsafe extern "C" fn bab_can_be_talked_to<B: BabHooks>(this: *mut BehaviorAppBase) -> i32 {
    unsafe {
        let decision = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>().as_mut().and_then(B::can_be_talked_to)
        }))
        .ok()
        .flatten();
        match decision {
            Some(can_talk) => i32::from(can_talk),
            None => (BabBase::vtable().vCanBeTalkedTo)(this),
        }
    }
}

void_skip_trampoline!(
    bab_go_to_neutral_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    go_to_neutral_state,
    vGoToNeutralState
);
void_skip_trampoline!(
    bab_end_talk,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    end_talk,
    vEndTalk
);
void_skip_trampoline!(
    bab_update_talk_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    update_talk_state,
    vUpdateTalkState
);
void_skip_trampoline!(
    bab_on_interact,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    on_interact,
    vOnInteract
);
void_skip_trampoline!(
    bab_dispatch_npc_request_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    dispatch_npc_request_state,
    vDispatchNpcRequestState
);
void_skip_trampoline!(
    bab_update_npc_idle_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    update_npc_idle_state,
    vUpdateNpcIdleState
);
void_skip_trampoline!(
    bab_pre_npc_talk_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    pre_npc_talk_state,
    vPreNpcTalkState
);
void_skip_trampoline!(
    bab_update_npc_talk_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    update_npc_talk_state,
    vUpdateNpcTalkState
);
void_skip_trampoline!(
    bab_pre_npc_move_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    pre_npc_move_state,
    vPreNpcMoveState
);
void_skip_trampoline!(
    bab_update_npc_move_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    update_npc_move_state,
    vUpdateNpcMoveState
);
void_skip_trampoline!(
    bab_pre_npc_path_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    pre_npc_path_state,
    vPreNpcPathState
);
void_skip_trampoline!(
    bab_update_npc_path_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    update_npc_path_state,
    vUpdateNpcPathState
);
void_skip_trampoline!(
    bab_pre_npc_motion_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    pre_npc_motion_state,
    vPreNpcMotionState
);
void_skip_trampoline!(
    bab_update_motion_request,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    update_motion_request,
    vUpdateMotionRequest
);
void_skip_trampoline!(
    bab_pre_npc_turn_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    pre_npc_turn_state,
    vPreNpcTurnState
);
void_skip_trampoline!(
    bab_update_npc_turn_state,
    BabHooks,
    BabBase,
    BehaviorAppBase,
    update_npc_turn_state,
    vUpdateNpcTurnState
);

impl<B: EmBaseHooks> InstallHooks<EmBaseBase> for B {
    fn install(vtable: &mut VTableEmBase) {
        vtable.vHurt = em_hurt::<B>;
        vtable.vHeal = em_heal::<B>;
        vtable.vGoToNeutralState = em_go_to_neutral_state::<B>;
        vtable.vOnHitTarget = em_on_hit_target::<B>;
        vtable.vOnInteract = em_on_interact::<B>;
        vtable.vCanBeTalkedTo = em_can_be_talked_to::<B>;
        vtable.vOnDamage = on_damage::<B>;
        vtable.vOnDamageApplied = em_on_damage_applied::<B>;
        vtable.vSetDieRtn = em_set_die_rtn::<B>;
        vtable.vOnEnterAnimationState = em_on_enter_state::<B>;
        vtable.vOnLeaveAnimationState = em_on_leave_state::<B>;
        vtable.vUpdateStateLogic = em_update_state_logic::<B>;
        vtable.vUpdateStateMotion = em_update_state_motion::<B>;
        vtable.vCustomStateLogic = em_custom_state_logic::<B>;
        vtable.vCustomStateMotion = em_custom_state_motion::<B>;
        vtable.vDodgeStateLogic = em_dodge_state_logic::<B>;
        vtable.vDodgeStateMotion = em_dodge_state_motion::<B>;
        vtable.vTryAttack = em_try_attack::<B>;
        vtable.vUpdateLookAt = em_update_look_at::<B>;
        vtable.vUpdateAttackFlags = em_update_attack_flags::<B>;
        vtable.vPostStateUpdate = em_post_state_update::<B>;
        vtable.vUpdateCameraAlpha = update_camera_alpha::<B>;
        vtable.vCanDodge = em_can_dodge::<B>;
        vtable.vTryDodge = try_dodge::<B>;
        vtable.vGetViewerCounterTotal = viewer_counter_total::<B>;
        vtable.vGetViewerCounterCurrent = viewer_counter_current::<B>;
    }
}

unsafe extern "C" fn em_hurt<B: EmBaseHooks>(
    this: *mut BehaviorAppBase,
    damage: i32,
    keep_alive: BOOL,
) {
    unsafe {
        let handled = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>()
                .as_mut()
                .is_some_and(|enemy| enemy.hurt(damage, keep_alive.get()))
        }))
        .unwrap_or(false);
        if !handled {
            (EmBaseBase::vtable().vHurt)(this, damage, keep_alive);
        }
    }
}

unsafe extern "C" fn em_heal<B: EmBaseHooks>(this: *mut BehaviorAppBase, amount: i32) {
    unsafe {
        let handled = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>()
                .as_mut()
                .is_some_and(|enemy| enemy.heal(amount))
        }))
        .unwrap_or(false);
        if !handled {
            (EmBaseBase::vtable().vHeal)(this, amount);
        }
    }
}

unsafe extern "C" fn em_on_hit_target<B: EmBaseHooks>(
    this: *mut BehaviorAppBase,
    target: *mut Entity,
    hit: *mut cDmgHitWk,
) {
    unsafe {
        let handled = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>()
                .as_mut()
                .is_some_and(|enemy| enemy.on_hit_target(target.as_mut(), hit.as_mut()))
        }))
        .unwrap_or(false);
        if !handled {
            (EmBaseBase::vtable().vOnHitTarget)(this, target, hit);
        }
    }
}

unsafe extern "C" fn em_can_be_talked_to<B: EmBaseHooks>(this: *mut BehaviorAppBase) -> i32 {
    unsafe {
        let decision = catch_unwind(AssertUnwindSafe(|| {
            this.cast::<B>().as_mut().and_then(B::can_be_talked_to)
        }))
        .ok()
        .flatten();
        match decision {
            Some(can_talk) => i32::from(can_talk),
            None => (EmBaseBase::vtable().vCanBeTalkedTo)(this),
        }
    }
}

void_skip_trampoline!(
    em_go_to_neutral_state,
    EmBaseHooks,
    EmBaseBase,
    BehaviorAppBase,
    go_to_neutral_state,
    vGoToNeutralState
);
void_skip_trampoline!(
    em_on_interact,
    EmBaseHooks,
    EmBaseBase,
    BehaviorAppBase,
    on_interact,
    vOnInteract
);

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

unsafe extern "C" fn em_on_damage_applied<B: EmBaseHooks>(
    this: *mut EmBase,
    hit: *mut cDmgHitWk,
    damage: u32,
) {
    unsafe {
        (EmBaseBase::vtable().vOnDamageApplied)(this, hit, damage);
        if let Some(enemy) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                enemy.on_damage_applied(hit.as_mut(), damage);
            }));
        }
    }
}

unsafe extern "C" fn em_on_enter_state<B: EmBaseHooks>(
    this: *mut EmBase,
    state: AnimationState,
) {
    unsafe {
        (EmBaseBase::vtable().vOnEnterAnimationState)(this, state);
        if let Some(enemy) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| enemy.on_enter_state(state)));
        }
    }
}

unsafe extern "C" fn em_on_leave_state<B: EmBaseHooks>(
    this: *mut EmBase,
    state: AnimationState,
) {
    unsafe {
        if let Some(enemy) = this.cast::<B>().as_mut() {
            let _ = catch_unwind(AssertUnwindSafe(|| enemy.on_leave_state(state)));
        }
        (EmBaseBase::vtable().vOnLeaveAnimationState)(this, state);
    }
}

void_skip_trampoline!(
    em_set_die_rtn,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    set_die_rtn,
    vSetDieRtn
);
void_skip_trampoline!(
    em_update_state_logic,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    update_state_logic,
    vUpdateStateLogic
);
void_skip_trampoline!(
    em_update_state_motion,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    update_state_motion,
    vUpdateStateMotion
);
void_after_base_trampoline!(
    em_custom_state_logic,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    custom_state_logic,
    vCustomStateLogic
);
void_after_base_trampoline!(
    em_custom_state_motion,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    custom_state_motion,
    vCustomStateMotion
);
void_skip_trampoline!(
    em_dodge_state_logic,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    dodge_state_logic,
    vDodgeStateLogic
);
void_skip_trampoline!(
    em_dodge_state_motion,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    dodge_state_motion,
    vDodgeStateMotion
);
opt_bool_trampoline!(
    em_try_attack,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    try_attack,
    vTryAttack
);
void_skip_trampoline!(
    em_update_look_at,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    update_look_at,
    vUpdateLookAt
);
void_skip_trampoline!(
    em_update_attack_flags,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    update_attack_flags,
    vUpdateAttackFlags
);
void_after_base_trampoline!(
    em_post_state_update,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    post_state_update,
    vPostStateUpdate
);
opt_bool_trampoline!(
    em_can_dodge,
    EmBaseHooks,
    EmBaseBase,
    EmBase,
    can_dodge,
    vCanDodge
);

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
