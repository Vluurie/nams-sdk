//! HAP actions.
//!
//! A HAP package is a list of actions, and every action type is a node in the engine's action node
//! list. When a package is parsed, the node whose name hash matches the action's `<code>` creates
//! and parses the action, and the HAP executes it from then on. An action of ours is one more node:
//! a struct built on one of the vanilla action bases, parsed from the package's properties and
//! executed like a built-in one. A node with the same name hash or type id already present means
//! the registration is skipped.
//!
//! The example plugin's action:
//!
//! ```ignore
//! #[derive(CustomAction)]
//! #[action(name = "ExampleAction")]
//! #[repr(C)]
//! pub struct ExampleAction {
//!     #[base]
//!     base: EntityLayoutAction,
//!     #[field("count", default = 1)]
//!     count: i32,
//! }
//!
//! impl CustomAction for ExampleAction {
//!     fn on_execute(&mut self, _tick: &mut Tick<'_, '_>) {
//!         info!("ExampleAction: count = {}", self.count);
//!     }
//! }
//!
//! fn init(load: &mut PluginLoad) {
//!     custom_action::register::<ExampleAction>(load);
//! }
//! ```

mod addresses;
mod base;
mod class;
mod create_mixin;
mod field;
mod mixin_fields;
mod node;
mod tick;
mod vtable;

pub use base::ActionBase;
pub use class::{
    ActionLayout, CustomAction, CustomActionSlots, last_parse_error, type_id_of,
};
pub use field::{ActionField, ActionRecord, ParseError, read_record};
pub use nams_sdk_derive::{ActionEnum, ActionRecord, CustomAction};
pub use tick::Tick;

use crate::gameext::threads::CanRegisterActionClasses;

/// Registers `A` as a HAP action class, so an action whose `<code>` is the crc of `A`'s name is created and parsed as an `A`; false when `A` is already registered or a class with the same name crc or type id exists.
pub fn register<A: CustomAction>(_token: &mut impl CanRegisterActionClasses) -> bool {
    let slots = A::slots();
    if slots.is_registered() {
        return false;
    }

    let name_crc = node::name_crc::<A>();
    if node::is_taken::<A>(name_crc) {
        return false;
    }

    vtable::build::<A>();
    node::install::<A>(name_crc);
    slots.mark_registered();
    true
}
