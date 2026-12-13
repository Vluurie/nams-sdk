use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};

use super::{Bank, MAX_NAMED_ID, container_of};

/// The effects of one map grid, `effect/g<hex>.eff` with the grid number in hex without leading
/// zeros. The shipped data has no archive of this kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MapBank(u16);

impl MapBank {
    /// `None` above `0xfff`, which gets no name.
    pub const fn new(grid: u16) -> Option<Self> {
        if grid > MAX_NAMED_ID {
            return None;
        }
        Some(Self(grid))
    }

    /// The grid number, 0 to `0xfff`, written in hex in the bank's name.
    pub const fn grid(self) -> u16 {
        self.0
    }
}

impl Bank for MapBank {
    fn container(&self) -> EffectContainerId {
        container_of(EffectContainerKind::MAP, i32::from(self.0))
    }
}
