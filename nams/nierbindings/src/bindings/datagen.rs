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
# [doc = concat ! ("Binding id `" , stringify ! (0xfea31fd465c3cd9a) , "`")]
pub static HAP_SPHERE_AREA_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x2093a0c4a77e8ed2) , "`")]
pub static PL0000_VOID_COMMAND_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x9d69d03703de5280) , "`")]
pub static PL0000_VOID_EXPORT_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x8da8f6b9e574d5fc) , "`")]
pub static SQUESTSTATE_ARRAY_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x31f0df302ab73661) , "`")]
pub static CTEXTUREIMPL_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x72061773bfceaa6) , "`")]
pub static ENL_CMD_SYSTEM_INT_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x3a79f2844ea08ebe) , "`")]
pub static ENL_CMD_CUBE_MAP_INT_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x9a6d6bfc62690cf6) , "`")]
pub static ENL_CMD_PROBE_SET_INT_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x340a3eceb24ad58e) , "`")]
pub static ENL_CMD_SYSTEM_FLOAT_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x7064e76505eb506) , "`")]
pub static ENL_CMD_SYSTEM_VSLOT8_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x1bf62be84dabae9e) , "`")]
pub static ENL_CMD_SYSTEM_SET_LIGHT_GUID_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xeacdcd857bcb24db) , "`")]
pub static ENL_CMD_CUBE_MAP_SET_TEXTURES_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xd2f5451b958bac73) , "`")]
pub static ENL_CMD_CUBE_MAP_SET_LIGHT_GUID_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x38fcfc64546a226b) , "`")]
pub static ENL_CMD_DYNAMIC_OBJECT_SET_TRANSFORM_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xddcef094ddf0970f) , "`")]
pub static ENL_CMD_UPDATE_POINT_LIGHT_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x39a1e76c15e32c77) , "`")]
pub static ENL_CMD_UPDATE_SPOT_LIGHT_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x10ecf72572348c9f) , "`")]
pub static ENL_CMD_UPDATE_DIRECTIONAL_LIGHT_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xcdc6fd09750cb10e) , "`")]
pub static ENL_CMD_REMOVE_LIGHTS_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xd9213edaccd09e76) , "`")]
pub static ENL_CMD_REMOVE_DYNAMIC_OBJECTS_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xa9f3d56f032184c2) , "`")]
pub static DX11_TEXTURE_UPDATER_PG_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x3e5031b85646b731) , "`")]
pub static DX11_TEXTURE_UPDATER_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x870c7f852fa66c07) , "`")]
pub static GPU_TEXTURE_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xbb7b55d73b287167) , "`")]
pub static GPU_TEXTURE_ALLOCATOR_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x4455219108e044e9) , "`")]
pub static GEO_RELEASABLE_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x6bfc23652678a496) , "`")]
pub static TBB_THREAD_GROUP_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xd5f083eb4d3db02d) , "`")]
pub static FIXED_TIME_LIMITER_VT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x83f2a8cac8a6d04d) , "`")]
pub static ENLIGHTEN_ALLOCATOR_PS4: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x34c372b3859d7256) , "`")]
pub static BEGINTHREADEX: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x3028b7babc0230ec) , "`")]
pub static STEAM_API_IS_RUNNING_IAT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x22ad2d140fa3c7bc) , "`")]
pub static STEAM_API_INIT_IAT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0x1748b60abc7b2934) , "`")]
pub static STEAM_API_REGISTER_CALLBACK_IAT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xbca90eeef912c52c) , "`")]
pub static STEAM_API_CONTEXT_INIT_IAT: DataRef = DataRef::new();
# [doc = concat ! ("Binding id `" , stringify ! (0xdd1ce7a7552502a3) , "`")]
pub static STEAM_CONTEXT_INIT_FP: DataRef = DataRef::new();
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
    (&HAP_SPHERE_AREA_VT.0, 0xfea31fd465c3cd9a),
    (&PL0000_VOID_COMMAND_VT.0, 0x2093a0c4a77e8ed2),
    (&PL0000_VOID_EXPORT_VT.0, 0x9d69d03703de5280),
    (&SQUESTSTATE_ARRAY_VT.0, 0x8da8f6b9e574d5fc),
    (&CTEXTUREIMPL_VT.0, 0x31f0df302ab73661),
    (&ENL_CMD_SYSTEM_INT_VT.0, 0x72061773bfceaa6),
    (&ENL_CMD_CUBE_MAP_INT_VT.0, 0x3a79f2844ea08ebe),
    (&ENL_CMD_PROBE_SET_INT_VT.0, 0x9a6d6bfc62690cf6),
    (&ENL_CMD_SYSTEM_FLOAT_VT.0, 0x340a3eceb24ad58e),
    (&ENL_CMD_SYSTEM_VSLOT8_VT.0, 0x7064e76505eb506),
    (&ENL_CMD_SYSTEM_SET_LIGHT_GUID_VT.0, 0x1bf62be84dabae9e),
    (&ENL_CMD_CUBE_MAP_SET_TEXTURES_VT.0, 0xeacdcd857bcb24db),
    (&ENL_CMD_CUBE_MAP_SET_LIGHT_GUID_VT.0, 0xd2f5451b958bac73),
    (
        &ENL_CMD_DYNAMIC_OBJECT_SET_TRANSFORM_VT.0,
        0x38fcfc64546a226b,
    ),
    (&ENL_CMD_UPDATE_POINT_LIGHT_VT.0, 0xddcef094ddf0970f),
    (&ENL_CMD_UPDATE_SPOT_LIGHT_VT.0, 0x39a1e76c15e32c77),
    (&ENL_CMD_UPDATE_DIRECTIONAL_LIGHT_VT.0, 0x10ecf72572348c9f),
    (&ENL_CMD_REMOVE_LIGHTS_VT.0, 0xcdc6fd09750cb10e),
    (&ENL_CMD_REMOVE_DYNAMIC_OBJECTS_VT.0, 0xd9213edaccd09e76),
    (&DX11_TEXTURE_UPDATER_PG_VT.0, 0xa9f3d56f032184c2),
    (&DX11_TEXTURE_UPDATER_VT.0, 0x3e5031b85646b731),
    (&GPU_TEXTURE_VT.0, 0x870c7f852fa66c07),
    (&GPU_TEXTURE_ALLOCATOR_VT.0, 0xbb7b55d73b287167),
    (&GEO_RELEASABLE_VT.0, 0x4455219108e044e9),
    (&TBB_THREAD_GROUP_VT.0, 0x6bfc23652678a496),
    (&FIXED_TIME_LIMITER_VT.0, 0xd5f083eb4d3db02d),
    (&ENLIGHTEN_ALLOCATOR_PS4.0, 0x83f2a8cac8a6d04d),
    (&BEGINTHREADEX.0, 0x34c372b3859d7256),
    (&STEAM_API_IS_RUNNING_IAT.0, 0x3028b7babc0230ec),
    (&STEAM_API_INIT_IAT.0, 0x22ad2d140fa3c7bc),
    (&STEAM_API_REGISTER_CALLBACK_IAT.0, 0x1748b60abc7b2934),
    (&STEAM_API_CONTEXT_INIT_IAT.0, 0xbca90eeef912c52c),
    (&STEAM_CONTEXT_INIT_FP.0, 0xdd1ce7a7552502a3),
];
#[doc = r" The slot and binding ID of every data symbol above; `nierbindings::hooks::resolve_bindings`"]
#[doc = r" writes the address the host knows for each ID into its slot."]
pub fn data_slots() -> &'static [(&'static AtomicUsize, u64)] {
    DATA_SLOTS
}
