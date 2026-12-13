//! The map of a behavior's extensions.
//!
//! Every behavior carries one: its owner and the extensions attached to it, each stored under its
//! type. Asking it for an extension the behavior does not have gives nothing, which is how code
//! tells a lock-on target from an object that is none. What the extensions are is described in
//! `extension`.

use crate::bindings::cModel::{
    Behavior::BehaviorExtensionInfo,
    BehaviorEx::{BehaviorExtension, ExLockOn},
};

impl BehaviorExtensionInfo {
    /// The lock-on extension of this behavior, `None` when it carries none.
    pub fn get_ex_lockon_mut(&mut self) -> Option<&mut ExLockOn> {
        self.get_mut()
    }
}

impl BehaviorExtension {
    /// Whether this extension points to a behavior's extension map, which attaching sets; the owner itself can still be missing, which [`Self::owner`] checks.
    pub const fn has_owner(&self) -> bool {
        // BehaviorExtension::has_owner
        !self.owner.is_null()
    }
}
