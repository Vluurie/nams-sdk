use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};

use super::{Bank, MAX_NAMED_ID, container_of};

/// The effects of one phase group, such as `0x100` for `p100`. When the group has loaded, the
/// engine fills the bank from the `.eff` inside the group's archive; registered on its own, it
/// reads `effect/p###.eff`. The shipped data has only `effect/pf00.eff`, and no group archive
/// carries an `.eff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhaseBank(u16);

impl PhaseBank {
    /// `None` above `0xfff`, which gets no name.
    pub const fn new(group: u16) -> Option<Self> {
        if group > MAX_NAMED_ID {
            return None;
        }
        Some(Self(group))
    }

    /// The phase group number, 0 to `0xfff`, such as `0x100` for `p100`.
    pub const fn group(self) -> u16 {
        self.0
    }
}

impl Bank for PhaseBank {
    fn container(&self) -> EffectContainerId {
        container_of(EffectContainerKind::PHASE, i32::from(self.0))
    }
}
