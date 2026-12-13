use std::mem::size_of;

use nierbindings::abi::Abi;
use nierbindings::bindings::cModel::Entity::EntityHandle;

/// An object stopped being alive: it had health last frame and has none now. Delivered once per
/// object, on the main thread at the start of a frame, before that frame's updates.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct DeathEvent {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    pub dying: EntityHandle,
    /// The cause of the last damage the object took, zero when none was seen.
    pub killer: EntityHandle,
    pub dying_obj: u32,
    pub killer_obj: u32,
    /// See the `DeathEvent::*` constants.
    pub flags: u32,
}

impl DeathEvent {
    pub const DYING_IS_PLAYER: u32 = 1;
    pub const KILLER_IS_PLAYER: u32 = 2;

    #[doc(hidden)]
    pub const fn new(
        dying: EntityHandle,
        killer: EntityHandle,
        dying_obj: u32,
        killer_obj: u32,
        flags: u32,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            dying,
            killer,
            dying_obj,
            killer_obj,
            flags,
        }
    }
}
