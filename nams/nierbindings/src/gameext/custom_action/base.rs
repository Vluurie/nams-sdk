use std::ptr::without_provenance_mut;

use crate::bindings::datagen::{
    HAP_ACTION_NODE, HAP_ACTION_VT, HAP_ENTITY_LAYOUT_ACTION_NODE, HAP_ENTITY_LAYOUT_ACTION_VT,
};
use crate::bindings::hap::EntityLayoutAction;
use crate::bindings::hap::{Action, VTHapAction};
use crate::bindings::lib::Archive;

/// A vanilla action a custom action is built on, held as the custom action's first field.
///
/// # Safety
///
/// The vtable and node addresses must be the type's own, `VTABLE_SLOTS` must not exceed its
/// vtable, and the type must start with `Action`.
pub unsafe trait ActionBase: Sized {
    const VTABLE_SLOTS: usize;

    /// The address of the base class's own vtable in the running game.
    fn vtable_address() -> usize;

    /// The address of the base class's action node.
    fn node_address() -> usize;

    /// Constructs the base in place on zeroed memory, linking its own mixins to it.
    fn construct(&mut self);

    /// Reads the base's part of the package; `false` fails the parse.
    fn parse(&mut self, archive: &mut Archive) -> bool;

    fn action(&self) -> &Action;

    fn action_mut(&mut self) -> &mut Action;
}

unsafe impl ActionBase for Action {
    const VTABLE_SLOTS: usize = 17;

    fn vtable_address() -> usize {
        HAP_ACTION_VT.address()
    }

    fn node_address() -> usize {
        HAP_ACTION_NODE.address()
    }

    /// The `Action` part of `EntityLayoutAction::construct`: an empty mixin list (head `-1`, owned
    /// by the action itself); everything else stays zero.
    fn construct(&mut self) {
        let this: *mut Action = self;
        self.mixins.head = without_provenance_mut(usize::MAX);
        self.mixins.owner = this;
    }

    /// The parse in `Action`'s own vtable: `name`, `id` and `attribute`.
    fn parse(&mut self, archive: &mut Archive) -> bool {
        let vtable = Self::vtable_address() as *const VTHapAction;
        unsafe { ((*vtable).parse)(self, archive) }
    }

    fn action(&self) -> &Action {
        self
    }

    fn action_mut(&mut self) -> &mut Action {
        self
    }
}

unsafe impl ActionBase for EntityLayoutAction {
    const VTABLE_SLOTS: usize = 18;

    fn vtable_address() -> usize {
        HAP_ENTITY_LAYOUT_ACTION_VT.address()
    }

    fn node_address() -> usize {
        HAP_ENTITY_LAYOUT_ACTION_NODE.address()
    }

    fn construct(&mut self) {
        EntityLayoutAction::construct(self);
    }

    /// The `Action` part, then the `normal`, `hard` and `extream` layout sets of `layouts`.
    fn parse(&mut self, archive: &mut Archive) -> bool {
        <Action as ActionBase>::parse(self.action_mut(), archive)
            && archive.read_entity_layouts_property(c"layouts", &mut self.layouts)
    }

    fn action(&self) -> &Action {
        self
    }

    fn action_mut(&mut self) -> &mut Action {
        self
    }
}
