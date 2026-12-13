//! Commands from a HAP list to a placed entity.
//!
//! A HAP list sends a command label to an object it placed. Switching the object on and off and
//! its collision are handled by the placement; every other label is offered to the command
//! extension in the object's extension map, which answers whether it takes it. Taken: the sending
//! action is `DONE`; no extension or declined: `FAILURE`; object not placed yet: the action waits.
//! The base class leaves the receive slot abstract; only the hacking enemies have a concrete one.
//! Any other behavior embeds `CommandReceiver` as an `#[attach]` field, which is entered into the
//! extension map while the object is built, before its spawn fills the map.
//!
//! # Example
//!
//! ```ignore
//! #[init(default = CommandReceiver::new())]
//! #[attach]
//! commands: CommandReceiver,
//!
//! fn update(&mut self) {
//!     if self.commands.take() == Some(crc32("OPEN")) {
//!         self.open();
//!     }
//! }
//! ```

use std::mem::zeroed;
use std::ptr;
use std::sync::Once;

use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::cModel::BehaviorEx::{ExSendCommand, VT_ExSendCommand};
use crate::bindings::hap::crc;
use crate::gameext::custom_behavior::AttachExtension;
use crate::gameext::custom_class::Storage;
use crate::{HasVTable, VTClass};

static VTABLE: Storage<VT_ExSendCommand> = Storage::new();
static VTABLE_INIT: Once = Once::new();

impl ExSendCommand {
    /// Offers `command`, the crc of a label, to the extension; `true` when it took it, which ends
    /// the sending action in `DONE`.
    pub fn receive_command(&mut self, command: crc) -> bool {
        let receive = self.vt().vReceiveCommand;
        unsafe { receive(self, command) }
    }

    /// The class's own vtable, the one the hacking enemies' constructors start from.
    fn class_vtable() -> &'static VT_ExSendCommand {
        unsafe { &*(Self::vtable_address() as *const VT_ExSendCommand) }
    }
}

/// A command extension that keeps the last label it was handed.
///
/// Its vtable carries the six `ExSendCommand` base slots and a receive slot of its own, so the
/// type lookup treats it as a regular `ExSendCommand`. The owner embeds it; tearing the owner down
/// only clears the owner pointer in the map, nothing is freed.
#[repr(C)]
pub struct CommandReceiver {
    base: ExSendCommand,
    received: Option<u32>,
}

impl CommandReceiver {
    /// Unbound, pointing at the shared vtable, until [`Self::attach`] binds it.
    pub fn new() -> Self {
        let mut base: ExSendCommand = unsafe { zeroed() };
        base.vt = &raw mut vtable().base;
        Self {
            base,
            received: None,
        }
    }

    /// Unbinds a previous owner and enters the extension into `owner`'s extension map under the
    /// `ExSendCommand` type; from then on commands sent to the owner reach [`Self::take`].
    ///
    /// The map holds 16 types and a full map drops the entry without a word, so the result is
    /// checked against the map: `false` means the owner already carries 16 other types. A
    /// `BehaviorAppBase` enters 3 of them in its init and an `EmBase` up to 16 more while it spawns,
    /// so a behavior built on those marks the field `#[attach]`, which enters it before its spawn
    /// runs.
    pub fn attach(&mut self, owner: &mut Behavior) -> bool {
        self.base.attach(owner);
        owner
            .behav_ext_info
            .get_mut::<ExSendCommand>()
            .is_some_and(|registered| ptr::eq(registered, &self.base))
    }

    /// The crc of the last command label since the previous call (`crc32("OPEN")` for
    /// `<label>OPEN</label>`), `None` when nothing arrived. A later command overwrites an unread
    /// earlier one.
    pub fn take(&mut self) -> Option<u32> {
        self.received.take()
    }
}

impl Default for CommandReceiver {
    fn default() -> Self {
        Self::new()
    }
}

impl AttachExtension for CommandReceiver {
    fn attach(&mut self, owner: &mut Behavior) -> bool {
        CommandReceiver::attach(self, owner)
    }
}

/// The receiver's vtable: the base slots of `ExSendCommand`, the receive slot [`receive`].
fn vtable() -> &'static mut VT_ExSendCommand {
    VTABLE_INIT.call_once(|| {
        let class = ExSendCommand::class_vtable();
        let table = unsafe { &mut *VTABLE.get() };
        table.base.vFree = class.base.vFree;
        table.base.vGetTypeId = class.base.vGetTypeId;
        table.base.vIsTypeId = class.base.vIsTypeId;
        table.base.vGetTypeIds = class.base.vGetTypeIds;
        table.base.vOnAttach = class.base.vOnAttach;
        table.base.vOnDetach = class.base.vOnDetach;
        table.vReceiveCommand = receive;
    });
    unsafe { &mut *VTABLE.get() }
}

/// The receive slot: records the label and answers yes. Only an extension that carries the
/// receiver's vtable is a [`CommandReceiver`]; anything else answers no.
unsafe extern "C" fn receive(this: *mut ExSendCommand, command: crc) -> bool {
    let Some(ext) = (unsafe { this.as_mut() }) else {
        return false;
    };
    if ext.vt != &raw mut vtable().base {
        return false;
    }
    let receiver = unsafe { &mut *this.cast::<CommandReceiver>() };
    receiver.received = Some(u32::from(command));
    true
}
