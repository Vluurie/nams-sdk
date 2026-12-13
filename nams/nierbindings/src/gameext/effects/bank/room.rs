use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};

use super::{Bank, MAX_NAMED_ID, SST_FIRST, container_of};

/// The effects of one room, `effect/r###.eff`. Besides its `.est` files a room archive carries
/// `.sst` files, numbered from [`SST_FIRST`] on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RoomBank(u16);

impl RoomBank {
    /// `None` above `0xfff`, which gets no name.
    pub const fn new(room: u16) -> Option<Self> {
        if room > MAX_NAMED_ID {
            return None;
        }
        Some(Self(room))
    }

    /// The room number, 0 to `0xfff`, such as `0x200` for `r200`.
    pub const fn room(self) -> u16 {
        self.0
    }

    /// The effect number of the room's `NNN.sst`; `None` from 1000 on, which has no such file.
    pub const fn sst_no(file: u16) -> Option<i32> {
        let file = file as i32;
        if file >= SST_FIRST {
            return None;
        }
        Some(SST_FIRST + file)
    }
}

impl Bank for RoomBank {
    fn container(&self) -> EffectContainerId {
        container_of(EffectContainerKind::ROOM, i32::from(self.0))
    }
}
