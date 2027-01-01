//! HAP actions: `hap::Action`, the base of every action class, created and owned by a list.
#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;

use crate::bindings::funcgen::Funcs::{
    GetActionNodeByTypeId, hap_Action_Reset, hap_Action_isEnabled,
    hap_Action_set_state_by_key_value,
};
use crate::bindings::hap::hapArea::HapActionNode;
use crate::bindings::hap::{
    Action, ActionExtElevatorAction, HapActionAttributes, IsActionChildClass, hap_action_state,
};
use crate::bindings::lib::TypeId;
use crate::gameext::HashedStr;
use crate::gameext::custom_action::CustomAction;
use crate::gameext::mixins::ActionMixinClass;
use crate::gameext::scenestate::crc32;
use crate::gameext::threads::{CanReadHap, Scene};
use crate::rtti::Class;
use crate::{VTClass, game_globals};

use super::action_class::ActionClass;
use super::list::ListHandle;
use super::system::HapSystem;

/// Names an action by the id it carries in its list's file. After its list is read again it finds
/// the new action with that id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActionHandle(u32);

impl ActionHandle {
    /// Names the action whose `id` in its list's file is `id`; nothing is looked up until `get`.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// The action id the handle names, the `id` the action has in its list's file.
    pub const fn id(self) -> u32 {
        self.0
    }

    /// A read view of the action.
    pub fn get<'t>(self, hap: &'t impl CanReadHap) -> Option<ActionRef<'t>> {
        HapSystem::get(hap).action(self)
    }

    /// A write view of the action.
    pub fn get_mut<'t>(self, scene: &'t mut Scene<'_>) -> Option<ActionMut<'t>> {
        self.get(&*scene).map(|inner| ActionMut { inner })
    }

    /// The action, without a token.
    ///
    /// # Safety
    /// No list is built or freed during the call, and nothing else touches or frees the action
    /// while the reference lives.
    pub unsafe fn get_unchecked<'a>(self) -> Option<&'a mut Action> {
        let system = game_globals().g_HAP_SYSTEM.as_ptr();
        // SAFETY: the caller's contract.
        let (active, pending) =
            unsafe { ((*system).active_haps.as_slice(), (*system).pending_haps.as_slice()) };
        active
            .iter()
            .chain(pending)
            .filter_map(|&list| unsafe { list.as_ref() })
            .flat_map(|list| list.hapActionArray.as_slice())
            .filter_map(|&action| unsafe { action.as_mut() })
            .find(|action| action.id == self.0)
    }
}

impl Action {
    /// The action as its class `T`, when it is one.
    pub fn downcast_mut<T: IsActionChildClass + VTClass>(&mut self) -> Option<&mut T> {
        let is = Class::of_vtable(self.vt as usize).is_some_and(Class::is::<T>);
        // SAFETY: the vtable is `T`'s or a subclass's.
        is.then(|| unsafe { &mut *(self as *mut Action).cast::<T>() })
    }

    /// The type id of the action's class.
    pub fn type_id(&self) -> u32 {
        let action = (self as *const Action).cast_mut();
        // SAFETY: a live action has its class's vtable.
        unsafe { u32::from(((*self.vt).getTypeId)(action)) }
    }

    /// The node of the action's class.
    pub fn node(&self) -> Option<&'static HapActionNode> {
        // SAFETY: class nodes are never freed.
        unsafe { GetActionNodeByTypeId(TypeId::new_unchecked(self.type_id())).as_ref() }
    }

    /// Resets the action to its start state.
    pub fn reset(&mut self) {
        // SAFETY: `self` is a live action.
        unsafe { hap_Action_Reset(self) }
    }

    /// Sets and signals the action's state by crc and value; false when unchanged.
    #[allow(deprecated)]
    pub fn set_state(&mut self, key: hap_action_state, value: i32) -> bool {
        // SAFETY: `self` is a live action held exclusively.
        unsafe { hap_Action_set_state_by_key_value(self, key, value) }
    }

    /// Updates the numeric state value on this action; returns false when unchanged.
    pub fn set_state_value(&mut self, value: i32) -> bool {
        if self.state.state_value == value {
            return false;
        }
        self.state.state_value = value;
        true
    }

    /// Interns `name` and sets and signals the action's state; false when unchanged.
    pub fn set_state_named(&mut self, name: &str, value: i32) -> bool {
        let _interned = HashedStr::new(name);
        // SAFETY: `hap_action_state` accepts any 32-bit CRC32 state key.
        let key = unsafe { hap_action_state::new_unchecked(crc32(name)) };
        self.set_state(key, value)
    }
}

impl Deref for ActionExtElevatorAction {
    type Target = Action;

    fn deref(&self) -> &Action {
        // SAFETY: the action is at offset 0.
        unsafe { &*(self as *const Self).cast::<Action>() }
    }
}

impl DerefMut for ActionExtElevatorAction {
    fn deref_mut(&mut self) -> &mut Action {
        // SAFETY: as above.
        unsafe { &mut *(self as *mut Self).cast::<Action>() }
    }
}

/// The state an action is in: the crc of the state's name and its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionState {
    pub key: hap_action_state,
    pub value: i32,
}

/// An action, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct ActionRef<'t> {
    ptr: NonNull<Action>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> ActionRef<'t> {
    /// # Safety
    /// `ptr` is a fully built action held by an active list of the HAP system, and a token that
    /// may read the HAP system lives for `'t`.
    pub(super) unsafe fn new(ptr: NonNull<Action>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// A handle to this action by its id, which finds the action again after its list is read again.
    pub fn handle(&self) -> ActionHandle {
        ActionHandle(self.id())
    }

    /// The action's `id` from its list's file.
    pub fn id(&self) -> u32 {
        unsafe { (*self.ptr.as_ptr()).id }
    }

    /// The type id of the action's class.
    pub fn type_id(&self) -> u32 {
        let action = self.ptr.as_ptr();
        // SAFETY: the action is live and fully built, so its vtable is its class's; slot 1
        // `getTypeId` takes the action and returns the id in EAX.
        unsafe { u32::from(((*(*action).vt).getTypeId)(action)) }
    }

    /// The registered class of the action.
    pub fn class(&self) -> Option<ActionClass<'t>> {
        // SAFETY: an `ActionRef<'t>` exists only while a token that may read the HAP system lives
        // for `'t`.
        unsafe { ActionClass::by_type_id(self.type_id()) }
    }

    /// The action's name from its file.
    pub fn name(&self) -> String {
        unsafe { (*self.ptr.as_ptr()).name.to_string() }
    }

    /// The list that holds the action.
    pub fn list(&self) -> Option<ListHandle> {
        unsafe {
            let list = (*self.ptr.as_ptr()).hap;
            (!list.is_null()).then(|| ListHandle::new((*list).id))
        }
    }

    /// The state the action is in now: the crc of the state's name and its value.
    pub fn state(&self) -> ActionState {
        let action = self.ptr.as_ptr();
        unsafe {
            ActionState {
                key: (*action).state.crc,
                value: (*action).state.state_value,
            }
        }
    }

    /// The action's attribute flags: the ones its file's `attribute` sets plus the ones set while it runs, such as the runtime switch-off that `disable` sets.
    pub fn attribute(&self) -> HapActionAttributes {
        unsafe { (*self.ptr.as_ptr()).attribute }
    }

    /// Whether the action, its list and its group chain are switched on; `DONE` still counts as on.
    pub fn is_on(&self) -> bool {
        // SAFETY: the action is live for `'t`; the call only reads it and its list and groups.
        unsafe { hap_Action_isEnabled(self.ptr.as_ptr()) }
    }

    fn is_a<T: VTClass>(&self) -> bool {
        // SAFETY: the action is live for `'t`.
        let vtable = unsafe { (*self.ptr.as_ptr()).vt } as usize;
        Class::of_vtable(vtable).is_some_and(Class::is::<T>)
    }

    /// The action as its class `T`, when it is one.
    pub fn downcast<T: IsActionChildClass + VTClass>(self) -> Option<&'t T> {
        // SAFETY: the vtable is `T`'s or one of a class built on it, and `T` has that class's
        // layout.
        self.is_a::<T>().then(|| unsafe { self.ptr.cast::<T>().as_ref() })
    }

    /// The action as the custom action `A`, when it is one.
    pub fn custom<A: CustomAction>(self) -> Option<&'t A> {
        // SAFETY: the action is live for `'t`.
        let vtable = unsafe { (*self.ptr.as_ptr()).vt };
        // SAFETY: only actions built as an `A` run on `A`'s vtable.
        A::slots()
            .vtable
            .owns(vtable)
            .then(|| unsafe { self.ptr.cast::<A>().as_ref() })
    }

    /// The action's mixins of class `T` or of a class built on it, the last linked first.
    pub fn mixins<T: ActionMixinClass + 't>(self) -> impl Iterator<Item = &'t T> {
        // SAFETY: the action is live for `'t`, and no write view exists while the token is shared.
        let mixins = unsafe { &(*self.ptr.as_ptr()).mixins };
        // SAFETY: as above.
        unsafe { mixins.all::<T>() }
    }
}

/// An action, writable while the `Scene` token is borrowed exclusively.
pub struct ActionMut<'t> {
    inner: ActionRef<'t>,
}

impl<'t> ActionMut<'t> {
    /// # Safety
    /// `&mut Scene` is held for `'t`, and no other view of the action exists.
    pub(super) unsafe fn of(inner: ActionRef<'t>) -> Self {
        Self { inner }
    }
}

impl ActionMut<'_> {
    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> ActionRef<'_> {
        self.inner
    }

    fn set_runtime_disabled(&mut self, off: bool) {
        // SAFETY: `self` holds exclusive access to the live `Action`.
        let attribute = unsafe { &mut (*self.inner.ptr.as_ptr()).attribute };
        attribute.set_flag(HapActionAttributes::RUNTIME_DISABLED, off);
    }

    /// Switches the action back on at runtime.
    pub fn enable(&mut self) {
        self.set_runtime_disabled(false);
    }

    /// Switches the action off at runtime.
    pub fn disable(&mut self) {
        self.set_runtime_disabled(true);
    }

    /// The action's pointer as its class `T`, when it is one.
    pub(super) fn class_ptr<T: IsActionChildClass + VTClass>(&self) -> Option<NonNull<T>> {
        self.inner.is_a::<T>().then(|| self.inner.ptr.cast::<T>())
    }

    /// Resets the action to its start state; skipped while it, its list or its group chain is off.
    /// Consumes the view, since the class's reset can run any code.
    pub fn reset(self) {
        // SAFETY: the action is live and `&mut Scene` is held; no reference into HAP memory exists
        // during the call.
        unsafe { hap_Action_Reset(self.inner.ptr.as_ptr()) }
    }

    /// Sets and signals the action's state; false when it already was in it. Consumes the view.
    pub fn set_state(self, state: ActionState) -> bool {
        // SAFETY: the action is live and `&mut Scene` is held; no reference into HAP memory exists
        // during the call.
        unsafe {
            hap_Action_set_state_by_key_value(self.inner.ptr.as_ptr(), state.key, state.value)
        }
    }

    /// Interns `name` and sets and signals the action's state; false when unchanged. Consumes the view.
    pub fn set_state_named(self, name: &str, value: i32) -> bool {
        let _interned = HashedStr::new(name);
        // SAFETY: `hap_action_state` accepts any 32-bit CRC32 state key.
        let key = unsafe { hap_action_state::new_unchecked(crc32(name)) };
        self.set_state(ActionState { key, value })
    }

    /// The action as its class `T`, when it is one, writable.
    ///
    /// # Safety
    /// Only plain value fields declared by `T` are written. Never written: the `Action` base
    /// (`vt`, `hap`, `name`, `id`, `attribute`, `state`, `mixins`), `T` as a whole
    /// (`*t = ..`, `mem::swap`, `mem::replace`), and any pointer, length, capacity or index that
    /// other code follows to reach memory.
    pub unsafe fn downcast_mut<T: IsActionChildClass + VTClass>(&mut self) -> Option<&mut T> {
        let ptr = self.inner.ptr;
        // SAFETY: the vtable is `T`'s or one of a class built on it, `T` has that class's layout,
        // and `&mut Scene` is held, so this is the only reference to the action.
        self.inner
            .is_a::<T>()
            .then(|| unsafe { ptr.cast::<T>().as_mut() })
    }

    /// The action's mixins of class `T` or of a class built on it, writable.
    ///
    /// # Safety
    /// Only plain value fields of a mixin are written. Never written: its `Mixin_Action` base, the
    /// mixin as a whole, and any pointer, length, capacity or index that other code follows to
    /// reach memory.
    pub unsafe fn mixins_mut<'a, T: ActionMixinClass + 'a>(
        &'a mut self,
    ) -> impl Iterator<Item = &'a mut T> {
        // SAFETY: the action is live and `&mut Scene` is held, so this is the only reference into
        // its mixins.
        let mixins = unsafe { &mut (*self.inner.ptr.as_ptr()).mixins };
        // SAFETY: as above; a list links each mixin once.
        unsafe { mixins.all_mut::<T>() }
    }
}
