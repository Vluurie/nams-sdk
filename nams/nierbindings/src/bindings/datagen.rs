#![doc = "Data symbols resolved by binding ID when the host loads the plugin."]
use crate::hooks::DataRef;
use std::sync::atomic::AtomicUsize;
# [doc = concat ! ("Binding id `" , stringify ! (0xa6738e63d7dd4474) , "`")]
pub static HAP_ACTION_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xe1dfa0fd6f856ab4) , "`")]
pub static HAP_ACTION_NODE: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x4ab90f5dea7e2afe) , "`")]
pub static HAP_ENTITY_LAYOUT_ACTION_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x6cbc12b980442e43) , "`")]
pub static HAP_ENTITY_LAYOUT_ACTION_NODE: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xffb5de9da9928689) , "`")]
pub static HAP_ACTION_CREATE_MIXIN_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xc877976c160afe7c) , "`")]
pub static HAP_ACTION_NODE_LIST_HEAD: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xe09d6be57c29ea04) , "`")]
pub static HAP_ACTION_MIXIN_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xa2de662933aa76d3) , "`")]
pub static HAP_ACTION_AREA_MIXIN_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xb059f0cfe008e003) , "`")]
pub static HAP_CONDITION_MIXIN_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x8f7ae2f52bfb3b93) , "`")]
pub static HAP_MULTI_CONDITION_MIXIN_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x81ff584e7f9cd263) , "`")]
pub static HAP_MULTI_CONDITION_ITEM_ARRAY_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x16df990dbec550c8) , "`")]
pub static HAP_BEZIER_CURVE_MIXIN_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xbe48a505f50825d8) , "`")]
pub static HAP_BEZIER_CONTROL_POINT_ARRAY_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xa9350a72803ebad8) , "`")]
pub static HAP_BEZIER_NODE_ARRAY_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xd34c52bd223701be) , "`")]
pub static HAP_DOCUMENT_ARCHIVE_Z_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x34c372b3859d7256) , "`")]
pub static BEGINTHREADEX: DataRef = DataRef::new();
static DATA_SLOTS: &[(&AtomicUsize, u64)] = &[
    (&HAP_ACTION_VT.0, 0xa6738e63d7dd4474),
    (&HAP_ACTION_NODE.0, 0xe1dfa0fd6f856ab4),
    (&HAP_ENTITY_LAYOUT_ACTION_VT.0, 0x4ab90f5dea7e2afe),
    (&HAP_ENTITY_LAYOUT_ACTION_NODE.0, 0x6cbc12b980442e43),
    (&HAP_ACTION_CREATE_MIXIN_VT.0, 0xffb5de9da9928689),
    (&HAP_ACTION_NODE_LIST_HEAD.0, 0xc877976c160afe7c),
    (&HAP_ACTION_MIXIN_VT.0, 0xe09d6be57c29ea04),
    (&HAP_ACTION_AREA_MIXIN_VT.0, 0xa2de662933aa76d3),
    (&HAP_CONDITION_MIXIN_VT.0, 0xb059f0cfe008e003),
    (&HAP_MULTI_CONDITION_MIXIN_VT.0, 0x8f7ae2f52bfb3b93),
    (&HAP_MULTI_CONDITION_ITEM_ARRAY_VT.0, 0x81ff584e7f9cd263),
    (&HAP_BEZIER_CURVE_MIXIN_VT.0, 0x16df990dbec550c8),
    (&HAP_BEZIER_CONTROL_POINT_ARRAY_VT.0, 0xbe48a505f50825d8),
    (&HAP_BEZIER_NODE_ARRAY_VT.0, 0xa9350a72803ebad8),
    (&HAP_DOCUMENT_ARCHIVE_Z_VT.0, 0xd34c52bd223701be),
    (&BEGINTHREADEX.0, 0x34c372b3859d7256),
];
#[doc = r" The slot and binding ID of every data symbol above; `nierbindings::hooks::resolve_bindings`"]
#[doc = r" writes the address the host knows for each ID into its slot."]
pub fn data_slots() -> &'static [(&'static AtomicUsize, u64)] {
    DATA_SLOTS
}
