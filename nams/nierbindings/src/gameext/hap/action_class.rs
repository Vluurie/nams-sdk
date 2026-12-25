//! HAP action classes: the class list every action type registers its node in.
#![deny(unsafe_op_in_unsafe_fn)]

use std::iter::successors;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::datagen::HAP_ACTION_NODE_LIST_HEAD;
use crate::bindings::func_ptr::{ActionCreateMixin_NewByName, ActionCreateMixin_NewByParse};
use crate::bindings::funcgen::Funcs::{GetActionNodeByCRC32, hap_ActionCreateMixin_GetTypeID};
use crate::bindings::hap::{ActionCreateMixin, crc};
use crate::bindings::hap::hapArea::HapActionNode;
use crate::gameext::mruby::diagnostics::cstr_to_utf8;

impl HapActionNode {
    /// Registered action descriptor matching `name_crc`, if present.
    pub fn by_crc32(name_crc: crc) -> Option<&'static Self> {
        // SAFETY: action descriptor nodes are registered once and never freed.
        unsafe { GetActionNodeByCRC32(name_crc).as_ref() }
    }
}

/// One registered action class, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct ActionClass<'t> {
    node: NonNull<HapActionNode>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> ActionClass<'t> {
    fn new(node: NonNull<HapActionNode>) -> Self {
        Self {
            node,
            _token: PhantomData,
        }
    }

    fn node(&self) -> &'t HapActionNode {
        // SAFETY: nodes are never freed, and registering a class only links a new node in front.
        unsafe { self.node.as_ref() }
    }

    /// Every registered class, the last registered first.
    ///
    /// # Safety
    /// A token that may read the HAP system lives for `'t`, so no class is registered meanwhile.
    pub(super) unsafe fn all() -> impl Iterator<Item = ActionClass<'t>> {
        // SAFETY: the head is a static the class list starts at; by the contract nothing writes it.
        let head = unsafe { *HAP_ACTION_NODE_LIST_HEAD.as_ptr::<*mut HapActionNode>() };
        successors(NonNull::new(head), |node| {
            NonNull::new(unsafe { node.as_ref() }.next)
        })
        .map(Self::new)
    }

    /// # Safety
    /// As for [`ActionClass::all`].
    pub(super) unsafe fn by_type_id(type_id: u32) -> Option<Self> {
        unsafe { Self::all() }.find(|class| class.type_id() == type_id)
    }

    /// # Safety
    /// As for [`ActionClass::all`].
    pub(super) unsafe fn by_name_crc(name_crc: u32) -> Option<Self> {
        unsafe { Self::all() }.find(|class| class.name_crc() == name_crc)
    }

    /// The type id of the class, the one every action of the class reports.
    pub fn type_id(&self) -> u32 {
        u32::from(self.node().type_id)
    }

    /// The class name, such as `BattleBgmAction`, whose crc is `name_crc`; `None` when the class has no name.
    pub fn name(&self) -> Option<String> {
        let name = self.node().name;
        // SAFETY: a registered class name is a NUL-terminated static string.
        (!name.is_null()).then(|| unsafe { cstr_to_utf8(name.cast()) })
    }

    /// The crc of the name, the key a file's `<code>` is looked up by.
    pub fn name_crc(&self) -> u32 {
        u32::from(self.node().name_crc32)
    }

    /// The size of an action of this class in bytes.
    pub fn size(&self) -> usize {
        self.node().size as usize
    }

    /// The class this one is built on.
    pub fn parent(&self) -> Option<ActionClass<'t>> {
        NonNull::new(self.node().parent).map(Self::new)
    }

    /// The create mixin of this class, not of a class it is built on.
    fn create_mixin(&self) -> Option<&'t ActionCreateMixin> {
        let type_id = unsafe { hap_ActionCreateMixin_GetTypeID() };
        let mut link = self.node().mixins.head;
        while !link.is_null() && link as usize != usize::MAX {
            // SAFETY: a class node's list links its static class mixins.
            let mixin = unsafe { &*link };
            if mixin.is(type_id) {
                // SAFETY: a mixin that accepts the create mixin's type id is a create mixin.
                return Some(unsafe { &*link.cast::<ActionCreateMixin>() });
            }
            link = mixin.m_next;
        }
        None
    }

    /// Whether the class makes new actions by parse.
    pub fn creatable(&self) -> bool {
        self.new_by_parse().is_some()
    }

    pub(super) fn new_by_parse(&self) -> Option<ActionCreateMixin_NewByParse> {
        let mixin = self.create_mixin()?;
        // SAFETY: the slot is read as an `Option`, which has the layout of the function pointer.
        unsafe {
            (&raw const mixin.new_by_parse)
                .cast::<Option<ActionCreateMixin_NewByParse>>()
                .read()
        }
    }

    pub(super) fn new_by_name(&self) -> Option<ActionCreateMixin_NewByName> {
        let mixin = self.create_mixin()?;
        // SAFETY: as for `new_by_parse`.
        unsafe {
            (&raw const mixin.new_by_name)
                .cast::<Option<ActionCreateMixin_NewByName>>()
                .read()
        }
    }
}
