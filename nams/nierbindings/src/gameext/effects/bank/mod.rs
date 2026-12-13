mod archive;
mod event;
mod global;
mod map;
mod object;
mod phase;
mod room;

use std::ffi::CStr;

use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};
use crate::bindings::app::Enums::eObj;
use crate::bindings::funcgen::Funcs::EffectContainerId_GetObjIdAsString;
use crate::bindings::hap::Actions::PhaseAssetType;
use crate::zeroed_unchecked;

use super::{EffectError, EffectRef};

pub use archive::{EffArchive, EffLocation, SST_FIRST, entry_name};
pub use event::EventBank;
pub use global::GlobalBank;
pub use map::MapBank;
pub use object::ObjectBank;
pub use phase::PhaseBank;
pub use room::RoomBank;

/// The buffer the engine formats a container's name into before it registers the container.
const NAME_BUFFER_SIZE: usize = 0x40;

/// The highest id a phase, room or map container can have and still get a name.
const MAX_NAMED_ID: u16 = 0xfff;

/// A container of effects, found by its kind and id.
pub trait Bank {
    fn container(&self) -> EffectContainerId;

    /// Effect `no` of this bank.
    fn effect(self, no: i32) -> EffectRef<Self>
    where
        Self: Sized,
    {
        EffectRef::new(self, no)
    }

    /// The name the engine gives the container, such as `em1000`, `r200` or `CORE`.
    fn name(&self) -> Option<String> {
        let mut container = self.container();
        let mut buffer = [0u8; NAME_BUFFER_SIZE];
        let named = unsafe {
            EffectContainerId_GetObjIdAsString(
                buffer.as_mut_ptr().cast(),
                NAME_BUFFER_SIZE as u64,
                &mut container,
            )
        };
        if named == 0 {
            return None;
        }
        let name = CStr::from_bytes_until_nul(&buffer).ok()?.to_str().ok()?;
        Some(name.to_owned())
    }

    /// Where the container's archive lies in the game's archives, the path the engine opens for
    /// it.
    fn archive_path(&self) -> Option<String> {
        self.name().map(|name| format!("effect/{name}.eff"))
    }

    /// The bytes of effect `no`, read from the archive without touching the engine.
    fn read_est(&self, no: i32) -> Result<Vec<u8>, EffectError> {
        let path = self.archive_path().ok_or(EffectError::NotOnDisk {
            kind: self.container().kind,
        })?;
        Ok(EffArchive::open(&path)?.est(no)?.to_vec())
    }

    /// The numbers of the effects in the container's archive, lowest first, read without
    /// touching the engine.
    fn effect_numbers(&self) -> Result<Vec<i32>, EffectError> {
        let path = self.archive_path().ok_or(EffectError::NotOnDisk {
            kind: self.container().kind,
        })?;
        EffArchive::open(&path)?.numbers()
    }
}

/// The container of `kind` and `id`, the key the engine looks banks up by.
pub const fn container_of(kind: EffectContainerKind, id: i32) -> EffectContainerId {
    // SAFETY: two plain integers; all zeroes is a valid container.
    let mut container: EffectContainerId = unsafe { zeroed_unchecked() };
    container.kind = kind;
    container.id = id;
    container
}

impl EffectContainerId {
    /// The container the engine calls `name`, in any case: `core`, a room such as `r200`, a phase
    /// such as `pf00`, a map such as `gfffff`, an event such as `p100eve000`, or an object such
    /// as `pl0200`.
    pub const fn named(name: &str) -> Option<Self> {
        let bytes = name.as_bytes();
        if Self::same_name(bytes, b"core") {
            return Some(container_of(
                EffectContainerKind::GLOBAL,
                GlobalBank::Core.id(),
            ));
        }
        if Self::same_name(bytes, b"debug") {
            return Some(container_of(
                EffectContainerKind::GLOBAL,
                GlobalBank::Debug.id(),
            ));
        }
        if Self::same_name(bytes, b"edit") {
            return Some(container_of(
                EffectContainerKind::GLOBAL,
                GlobalBank::Edit.id(),
            ));
        }
        if let Some(event) = Self::event_named(bytes) {
            return Some(event);
        }
        let Some((first, digits)) = bytes.split_first() else {
            return None;
        };
        let kind = match first.to_ascii_lowercase() {
            b'r' if digits.len() == 3 => EffectContainerKind::ROOM,
            b'p' if digits.len() == 3 => EffectContainerKind::PHASE,
            b'g' if !digits.is_empty() => EffectContainerKind::MAP,
            _ => {
                let Some(object) = eObj::from_name(name) else {
                    return None;
                };
                if object.to_repr() == eObj::OBJ_CORE_EFFECTS.to_repr() {
                    return Some(container_of(
                        EffectContainerKind::GLOBAL,
                        GlobalBank::Core.id(),
                    ));
                }
                return Some(container_of(
                    EffectContainerKind::OBJECT,
                    object.to_repr() as i32,
                ));
            }
        };
        match Self::hex(digits) {
            Some(id) => Some(container_of(kind, id as i32)),
            None => None,
        }
    }

    /// The container of an event: `ev` and the event number, or `r` and a room or `p` and a
    /// phase, then `ev` and the event number, all in hex. The id packs the kind of event, the
    /// room or phase and the number.
    const fn event_named(name: &[u8]) -> Option<Self> {
        let (asset, owner, event) = match name.len() {
            6 => (PhaseAssetType::EVENT, 0, name),
            10 => {
                let (head, event) = name.split_at(4);
                let asset = match head[0].to_ascii_lowercase() {
                    b'r' => PhaseAssetType::ROOM_EVENT,
                    b'p' => PhaseAssetType::PHASE_EVENT,
                    _ => return None,
                };
                let Some(owner) = Self::hex(head.split_at(1).1) else {
                    return None;
                };
                (asset, owner, event)
            }
            _ => return None,
        };
        let (marker, number) = event.split_at(2);
        if !Self::same_name(marker, b"ev") {
            return None;
        }
        let Some(number) = Self::hex(number) else {
            return None;
        };
        let id = asset.to_repr() << 28 | owner << 16 | number;
        Some(container_of(EffectContainerKind::EVENT, id as i32))
    }

    /// The number the hex `digits` spell, in any case.
    const fn hex(digits: &[u8]) -> Option<u32> {
        let Ok(digits) = core::str::from_utf8(digits) else {
            return None;
        };
        match u32::from_str_radix(digits, 16) {
            Ok(number) => Some(number),
            Err(_) => None,
        }
    }

    /// Whether `name` is `known`, which is lower case, in any case.
    const fn same_name(name: &[u8], known: &[u8]) -> bool {
        if name.len() != known.len() {
            return false;
        }
        let mut at = 0;
        while at < name.len() {
            if name[at].to_ascii_lowercase() != known[at] {
                return false;
            }
            at += 1;
        }
        true
    }
}

/// The container the engine looks `container` up under. The core-effects object stands for the
/// core bank: the engine turns it into that bank before every lookup, and when it starts an
/// effect or hands a container on to the parts of one.
pub fn engine_container(container: EffectContainerId) -> EffectContainerId {
    if container.kind == EffectContainerKind::OBJECT
        && container.id == i32::from(eObj::OBJ_CORE_EFFECTS)
    {
        return GlobalBank::Core.container();
    }
    container
}
