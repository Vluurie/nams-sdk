use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};
use crate::bindings::hap::Actions::PhaseAssetType;

use super::{Bank, MAX_NAMED_ID, container_of};

/// The effects of one event: `effect/ev####.eff` for an event of its own, `effect/p###ev####.eff`
/// for an event of a phase and `effect/r###ev####.eff` for an event of a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventBank {
    kind: PhaseAssetType,
    owner: u16,
    event: u16,
}

impl EventBank {
    /// An event that belongs to no phase or room.
    pub const fn event(event: u16) -> Self {
        Self {
            kind: PhaseAssetType::EVENT,
            owner: 0,
            event,
        }
    }

    /// An event of phase `phase`; `None` above `0xfff`, which gets no name.
    pub const fn phase_event(phase: u16, event: u16) -> Option<Self> {
        Self::owned(PhaseAssetType::PHASE_EVENT, phase, event)
    }

    /// An event of room `room`; `None` above `0xfff`, which gets no name.
    pub const fn room_event(room: u16, event: u16) -> Option<Self> {
        Self::owned(PhaseAssetType::ROOM_EVENT, room, event)
    }

    const fn owned(kind: PhaseAssetType, owner: u16, event: u16) -> Option<Self> {
        if owner > MAX_NAMED_ID {
            return None;
        }
        Some(Self { kind, owner, event })
    }
}

impl Bank for EventBank {
    /// The kind in the top four bits, the phase or room in the twelve below and the event number
    /// in the low sixteen, the layout the engine unpacks to name the bank.
    fn container(&self) -> EffectContainerId {
        let id = self.kind.to_repr() << 28 | (self.owner as u32) << 16 | self.event as u32;
        container_of(EffectContainerKind::EVENT, id as i32)
    }
}
