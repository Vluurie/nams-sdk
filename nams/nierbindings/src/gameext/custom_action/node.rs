use std::mem::size_of;

use crate::CStrPtr;
use crate::bindings::datagen::{HAP_ACTION_CREATE_MIXIN_VT, HAP_ACTION_NODE_LIST_HEAD};
use crate::bindings::funcgen::Funcs::{GetActionNodeByCRC32, GetActionNodeByTypeId, crc32};
use crate::bindings::hap::crc;
use crate::bindings::hap::hapArea::HapActionNode;
use crate::bindings::lib::TypeId;

use super::base::ActionBase;
use super::class::CustomAction;
use super::vtable;

pub(crate) fn name_crc<A: CustomAction>() -> crc {
    unsafe { crc32(A::NAME.as_cptr()) }
}

pub(crate) fn is_taken<A: CustomAction>(name_crc: crc) -> bool {
    unsafe {
        !GetActionNodeByCRC32(u32::from(name_crc)).is_null()
            || !GetActionNodeByTypeId(TypeId::new_unchecked(A::TYPE_ID)).is_null()
    }
}

pub(crate) fn install<A: CustomAction>(name_crc: crc) {
    let slots = A::slots();

    unsafe {
        let mixin = &mut *slots.mixin.get();
        mixin.vt = HAP_ACTION_CREATE_MIXIN_VT.address() as *const _;
        mixin.m_next = std::ptr::null_mut();
        mixin.m_union = 0;
        mixin.new_by_parse = Some(vtable::factory::<A>());
        mixin.new_by_name = None;

        let node = &mut *slots.node.get();
        node.parent = A::Base::node_address() as *mut HapActionNode;
        node.type_id = TypeId::new_unchecked(A::TYPE_ID);
        node.name_crc32 = name_crc;
        node.size = size_of::<A>() as u64;
        node.name = A::NAME.as_cptr();
        node.mixins.head = slots.mixin.get().cast();
        node.mixins.owner = node;

        let head = HAP_ACTION_NODE_LIST_HEAD.as_ptr::<*mut HapActionNode>();
        node.next = *head;
        *head = node;
    }
}
