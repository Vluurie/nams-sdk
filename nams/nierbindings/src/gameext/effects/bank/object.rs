use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};
use crate::bindings::app::Enums::eObj;

use super::{Bank, GlobalBank, container_of};

/// The effects of one object, `effect/<object>.eff`, such as `effect/em1000.eff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectBank(eObj);

impl ObjectBank {
    /// The bank of `object`; for [`eObj::OBJ_CORE_EFFECTS`] it stands for the core bank.
    pub const fn new(object: eObj) -> Self {
        Self(object)
    }

    /// The object whose bank this is.
    pub const fn object(self) -> eObj {
        self.0
    }
}

impl Bank for ObjectBank {
    /// The core bank for [`eObj::OBJ_CORE_EFFECTS`], as every effect lookup of the engine turns
    /// it into; looking it up as an object yields no valid bank.
    fn container(&self) -> EffectContainerId {
        if self.0 == eObj::OBJ_CORE_EFFECTS {
            return GlobalBank::Core.container();
        }
        container_of(EffectContainerKind::OBJECT, i32::from(self.0))
    }
}
