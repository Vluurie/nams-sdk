use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};

use super::{Bank, container_of};

/// The three banks the engine keeps in a table of their own instead of its bank tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlobalBank {
    /// The effects every object shares, `effect/core.eff`.
    Core,
    /// The debug effects. A release build never loads them, since the heap they would load into
    /// is never set up; the archive still ships as `debug/debug.eff`.
    Debug,
    /// The editor bank. A release build never loads it and releases it only when it shuts down,
    /// so NAMS keeps its own effects here. No archive for it ships.
    Edit,
}

impl GlobalBank {
    pub(super) const fn id(self) -> i32 {
        match self {
            Self::Core => 0,
            Self::Debug => 1,
            Self::Edit => 2,
        }
    }
}

impl Bank for GlobalBank {
    fn container(&self) -> EffectContainerId {
        container_of(EffectContainerKind::GLOBAL, self.id())
    }

    fn archive_path(&self) -> Option<String> {
        match self {
            Self::Core => Some("effect/core.eff".to_owned()),
            Self::Debug => Some("debug/debug.eff".to_owned()),
            Self::Edit => None,
        }
    }
}
