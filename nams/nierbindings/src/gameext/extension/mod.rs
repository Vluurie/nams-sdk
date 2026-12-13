//! Extensions: what a behavior can take part in.
//!
//! An ability such as being a lock-on target is not inherited. It is an extension: an object of
//! its own that knows its owner, kept in a small map on the behavior and found by type, and the
//! behavior has the ability only while the extension is attached. `BehaviorAppBase` and `EmBase`
//! already carry a set of them; a custom behavior adds what it still needs. Every extension class
//! answers one type id, handed out once per class and compared by the map lookup and by the
//! extension's own type check, so an entry found under a type id is an instance of that class.
//!
//! # Example
//!
//! The player's lock-on target is the entity behind the lock-on handle, and the point aimed at is
//! what that entity's lock-on extension reports:
//!
//! ```ignore
//! pl.manual_lockon_entity.get_ex_lockon().map(|lockon| lockon.get_lockon_location())
//! ```
//!
//! Any extension class goes through the same lookup:
//!
//! ```ignore
//! if let Some(catch) = em.behav_ext_info.get_mut::<ExCatch>() { .. }
//! ```

pub mod ex_attack;
pub mod ex_catch;
pub mod ex_damage;
pub mod ex_send_command;
pub mod lock_on;

use crate::HasVTable;
use crate::bindings::cModel::Behavior::{Behavior, BehaviorExtensionInfo};
use crate::bindings::cModel::BehaviorEx::Damage::ExDamage;
use crate::bindings::cModel::BehaviorEx::ExPartsRegions::ExPartsRegionTable;
use crate::bindings::cModel::BehaviorEx::{
    BehaviorExtension, ExActionState, ExAnimationTable, ExAtkCombo, ExAttack, ExBaseInfo,
    ExBezierPath, ExCatch, ExCollision, ExEmInfo, ExEnemyAreas, ExExpInfo, ExHackingEnemyInfo,
    ExHackingEt0022Info, ExHackingEt0023Info, ExHackingEt0024Info, ExHackingInfo, ExIK,
    ExLayoutParent, ExLockOn, ExNpc, ExSendCommand, ExUVAnim, ExWaypoint, ExWeaponInfo,
    IsBehaviorExtensionChildClass,
};
use crate::bindings::funcgen::Funcs::{
    BehaviorExtension_Attach, BehaviorExtensionInfo_GetByTypeId, GetTypeId_ExActionState,
    GetTypeId_ExAnimationTable,
    GetTypeId_ExAtkCombo, GetTypeId_ExAttack, GetTypeId_ExBaseInfo, GetTypeId_ExBezierPath,
    GetTypeId_ExCatch, GetTypeId_ExCollision, GetTypeId_ExDamage, GetTypeId_ExEmInfo,
    GetTypeId_ExEnemyAreas, GetTypeId_ExExpInfo, GetTypeId_ExHackingEnemyInfo,
    GetTypeId_ExHackingEt0022Info, GetTypeId_ExHackingEt0023Info, GetTypeId_ExHackingEt0024Info,
    GetTypeId_ExHackingInfo, GetTypeId_ExIK, GetTypeId_ExLayoutParent, GetTypeId_ExLockOn,
    GetTypeId_ExNpc, GetTypeId_ExPartsRegionTable, GetTypeId_ExSendCommand, GetTypeId_ExUVAnim,
    GetTypeId_ExWaypoint, GetTypeId_ExWeaponInfo,
};
use crate::bindings::lib::TypeId;

/// An extension class: the type id its instances answer to, the key the extension map stores
/// them under.
pub trait ExtensionClass: IsBehaviorExtensionChildClass {
    fn type_id() -> TypeId;
}

macro_rules! extension_classes {
    ($($class:ident => $getter:ident),* $(,)?) => {
        $(
            #[allow(deprecated)]
            impl ExtensionClass for $class {
                fn type_id() -> TypeId {
                    unsafe { $getter() }
                }
            }
        )*
    };
}

extension_classes! {
    ExActionState => GetTypeId_ExActionState,
    ExAnimationTable => GetTypeId_ExAnimationTable,
    ExAtkCombo => GetTypeId_ExAtkCombo,
    ExAttack => GetTypeId_ExAttack,
    ExBaseInfo => GetTypeId_ExBaseInfo,
    ExBezierPath => GetTypeId_ExBezierPath,
    ExCatch => GetTypeId_ExCatch,
    ExCollision => GetTypeId_ExCollision,
    ExDamage => GetTypeId_ExDamage,
    ExEmInfo => GetTypeId_ExEmInfo,
    ExEnemyAreas => GetTypeId_ExEnemyAreas,
    ExExpInfo => GetTypeId_ExExpInfo,
    ExHackingEnemyInfo => GetTypeId_ExHackingEnemyInfo,
    ExHackingEt0022Info => GetTypeId_ExHackingEt0022Info,
    ExHackingEt0023Info => GetTypeId_ExHackingEt0023Info,
    ExHackingEt0024Info => GetTypeId_ExHackingEt0024Info,
    ExHackingInfo => GetTypeId_ExHackingInfo,
    ExIK => GetTypeId_ExIK,
    ExLayoutParent => GetTypeId_ExLayoutParent,
    ExLockOn => GetTypeId_ExLockOn,
    ExNpc => GetTypeId_ExNpc,
    ExPartsRegionTable => GetTypeId_ExPartsRegionTable,
    ExSendCommand => GetTypeId_ExSendCommand,
    ExUVAnim => GetTypeId_ExUVAnim,
    ExWaypoint => GetTypeId_ExWaypoint,
    ExWeaponInfo => GetTypeId_ExWeaponInfo,
}

impl BehaviorExtension {
    /// Binds this extension to `owner`: a previous owner is unbound first, then the extension is
    /// entered into `owner`'s extension map under the type ids it reports and its own attach hook
    /// runs. `false` when that hook declines; the entry is removed again in that case.
    #[allow(deprecated)]
    pub fn attach(&mut self, owner: &mut Behavior) -> bool {
        unsafe { BehaviorExtension_Attach(self, owner) }
    }

    /// The behavior this extension is attached to, `None` before it is attached or when the extension map it points to names no owner.
    pub fn owner(&self) -> Option<&Behavior> {
        // SAFETY: `self.owner` is null or points to the owner slot holding a live `Behavior` pointer.
        unsafe { self.owner.as_ref().and_then(|slot| slot.as_ref()) }
    }

    /// Mutable access to the behavior this extension is attached to, `None` before it is attached or when the extension map it points to names no owner.
    pub fn owner_mut(&mut self) -> Option<&mut Behavior> {
        // SAFETY: `self.owner` is null or points to the owner slot holding a live `Behavior` pointer.
        unsafe { self.owner.as_ref().and_then(|slot| slot.as_mut()) }
    }

    /// This extension as `E` when its own type check answers `E`'s type id, `None` otherwise.
    pub fn downcast_mut<E: ExtensionClass>(&mut self) -> Option<&mut E> {
        let is_type = self.vt().vIsTypeId;
        if unsafe { is_type(self, E::type_id()) } {
            Some(unsafe { &mut *(self as *mut Self).cast::<E>() })
        } else {
            None
        }
    }
}

impl BehaviorExtensionInfo {
    /// The extension of class `E` attached to this behavior, `None` when it carries none.
    #[allow(deprecated)]
    pub fn get_mut<E: ExtensionClass>(&mut self) -> Option<&mut E> {
        unsafe { BehaviorExtensionInfo_GetByTypeId(self, E::type_id()).as_mut() }?.downcast_mut()
    }

    /// The extension that holds a placed entity's HAP state (`CREATED`, `DISABLE`, …), the one a
    /// `ConditionBlock` entity-state condition reads; `None` for an entity no layout placed.
    pub fn get_ex_action_state_mut(&mut self) -> Option<&mut ExActionState> {
        self.get_mut()
    }

    /// The extension that takes the command labels a `SendCommand` addresses to this entity;
    /// `None` for a behavior without one, which answers every such command with no.
    pub fn get_ex_send_command_mut(&mut self) -> Option<&mut ExSendCommand> {
        self.get_mut()
    }
}
