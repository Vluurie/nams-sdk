pub type ActionAreaMixin_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::Actions::Mixins::ActionAreaMixin,
        u32,
    ) -> *mut crate::bindings::hap::Actions::Mixins::ActionAreaMixin;
pub type ActionAreaMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type ActionAreaMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type ActionAreaMixin_vOnUninstall = unsafe extern "C" fn();
pub type ActionAreaMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::Actions::Mixins::ActionAreaMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type ActionCreateMixin_NewByName = unsafe extern "C" fn(
    *mut crate::bindings::hap::Hap,
    *mut crate::bindings::hap::HashedString,
) -> *mut crate::bindings::hap::Action;
pub type ActionCreateMixin_NewByParse = unsafe extern "C" fn(
    *mut crate::bindings::hap::Hap,
    *mut crate::bindings::lib::Archive,
) -> *mut crate::bindings::hap::Action;
pub type ActionCreateMixin_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ActionCreateMixin,
        u32,
    ) -> *mut crate::bindings::hap::ActionCreateMixin;
pub type ActionCreateMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type ActionCreateMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type ActionCreateMixin_vOnUninstall = unsafe extern "C" fn();
pub type ActionCreateMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::ActionCreateMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type ActionMixin_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::Actions::Mixins::ActionMixin,
        u32,
    ) -> *mut crate::bindings::hap::Actions::Mixins::ActionMixin;
pub type ActionMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type ActionMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type ActionMixin_vOnUninstall = unsafe extern "C" fn();
pub type ActionMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::Actions::Mixins::ActionMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type ActionVariablesMixin_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ActionVariablesMixin,
        u32,
    ) -> *mut crate::bindings::hap::ActionVariablesMixin;
pub type ActionVariablesMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type ActionVariablesMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type ActionVariablesMixin_vOnUninstall = unsafe extern "C" fn();
pub type ActionVariablesMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::ActionVariablesMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type AfterClearance_dbFlag_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::Debug::AfterClearance_dbFlag,
        u32,
    ) -> *mut crate::bindings::UI::Debug::AfterClearance_dbFlag;
pub type AfterClearance_dbFlag_vGetInputState =
    unsafe extern "C" fn(*mut crate::bindings::UI::Debug::AfterClearance_dbFlag) -> u32;
pub type AfterClearance_dbFlag_vVoid =
    unsafe extern "C" fn(*mut crate::bindings::UI::Debug::AfterClearance_dbFlag);
pub type AirRouteMixinT_AirRouteNode_add_node_at_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixinT_AirRouteNode,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type AirRouteMixinT_AirRouteNode_get_node__type_id =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type AirRouteMixinT_AirRouteNode_insert_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixinT_AirRouteNode,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type AirRouteMixinT_AirRouteNode_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixinT_AirRouteNode,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type AirRouteMixinT_AirRouteNode_remove_node_at =
    unsafe extern "C" fn(*mut crate::bindings::hap::AirRouteMixinT_AirRouteNode, u64) -> bool;
pub type AirRouteMixinT_AirRouteNode_reverse_node_order =
    unsafe extern "C" fn(*mut crate::bindings::hap::AirRouteMixinT_AirRouteNode);
pub type AirRouteMixinT_AirRouteNode_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::AirRouteMixinT_AirRouteNode,
        u32,
    ) -> *mut crate::bindings::hap::AirRouteMixinT_AirRouteNode;
pub type AirRouteMixinT_AirRouteNode_vGetTypeID =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type AirRouteMixinT_AirRouteNode_vOnInstall = unsafe extern "C" fn() -> bool;
pub type AirRouteMixinT_AirRouteNode_vOnUninstall = unsafe extern "C" fn();
pub type AirRouteMixinT_AirRouteNode_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixinT_AirRouteNode,
    crate::bindings::lib::TypeId,
) -> bool;
pub type AirRouteMixin_add_node_at_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixin,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type AirRouteMixin_clear_all_nodes =
    unsafe extern "C" fn(*mut crate::bindings::hap::AirRouteMixin);
pub type AirRouteMixin_get_node =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::AirRouteMixin,
        u64,
    ) -> *mut crate::bindings::hap::impl_::RouteNode;
pub type AirRouteMixin_get_node_checked =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::AirRouteMixin,
        u64,
    ) -> *mut crate::bindings::hap::impl_::RouteNode;
pub type AirRouteMixin_get_node_count =
    unsafe extern "C" fn(*mut crate::bindings::hap::AirRouteMixin) -> u64;
pub type AirRouteMixin_get_node__type_id = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type AirRouteMixin_get_point_count =
    unsafe extern "C" fn(*mut crate::bindings::hap::AirRouteMixin) -> u64;
pub type AirRouteMixin_insert_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixin,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type AirRouteMixin_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixin,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type AirRouteMixin_remove_node_at =
    unsafe extern "C" fn(*mut crate::bindings::hap::AirRouteMixin, u64) -> bool;
pub type AirRouteMixin_reverse_node_order =
    unsafe extern "C" fn(*mut crate::bindings::hap::AirRouteMixin);
pub type AirRouteMixin_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixin,
    u32,
) -> *mut crate::bindings::hap::AirRouteMixin;
pub type AirRouteMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type AirRouteMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type AirRouteMixin_vOnUninstall = unsafe extern "C" fn();
pub type AirRouteMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirRouteMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type Always0 = unsafe extern "C" fn() -> crate::bindings::undefined8;
pub type Always1 = unsafe extern "C" fn() -> crate::bindings::BOOL;
pub type AnimationManagerHook_vModifyBones = unsafe extern "C" fn(
    *mut crate::bindings::Animation::AnimationManagerHook,
) -> crate::bindings::BOOL;
pub type AnimationManagerHook_vOnAdvance =
    unsafe extern "C" fn(*mut crate::bindings::Animation::AnimationManagerHook, f32);
pub type AnimationManagerHook_vOnLateUpdate =
    unsafe extern "C" fn(*mut crate::bindings::Animation::AnimationManagerHook);
pub type AnimationManagerHook_vOnPrePose =
    unsafe extern "C" fn(*mut crate::bindings::Animation::AnimationManagerHook);
pub type Archive_endSection = unsafe extern "C" fn(
    *mut crate::bindings::lib::Archive,
    *mut crate::c_str,
    crate::bindings::lib::TypeId,
) -> bool;
pub type Archive_findNode = unsafe extern "C" fn(
    *mut crate::bindings::lib::Archive,
    *mut crate::c_str,
    crate::bindings::lib::TypeId,
) -> bool;
pub type Archive_formatQuery = unsafe extern "C" fn(*mut crate::bindings::lib::Archive) -> bool;
pub type Archive_hasData = unsafe extern "C" fn(*mut crate::bindings::lib::Archive) -> bool;
pub type Archive_readString = unsafe extern "C" fn(
    *mut crate::bindings::lib::Archive,
    *mut crate::generics::Array<[crate::c_char; 1usize]>,
) -> bool;
pub type Archive_serializeBool =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut bool) -> bool;
pub type Archive_serializeFloat32 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut f32) -> bool;
pub type Archive_serializeFloat64 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut f64) -> bool;
pub type Archive_serializeInt16 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut i16) -> bool;
pub type Archive_serializeInt32 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut i32) -> bool;
pub type Archive_serializeInt64 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut i64) -> bool;
pub type Archive_serializeInt8 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut i8) -> bool;
pub type Archive_serializeUInt16 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut u16) -> bool;
pub type Archive_serializeUInt32 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut u32) -> bool;
pub type Archive_serializeUInt64 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut u64) -> bool;
pub type Archive_serializeUInt8 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut u8) -> bool;
pub type Archive_vFree = unsafe extern "C" fn(
    *mut crate::bindings::lib::Archive,
    u32,
) -> *mut crate::bindings::lib::Archive;
pub type Archive_writeBool =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut bool) -> bool;
pub type Archive_writeFloat32 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut f32) -> bool;
pub type Archive_writeFloat64 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut f64) -> bool;
pub type Archive_writeInt16 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut i16) -> bool;
pub type Archive_writeInt32 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut i32) -> bool;
pub type Archive_writeInt64 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut i64) -> bool;
pub type Archive_writeInt8 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut i8) -> bool;
pub type Archive_writeString =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut crate::c_str) -> bool;
pub type Archive_writeUInt16 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut u16) -> bool;
pub type Archive_writeUInt32 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut u32) -> bool;
pub type Archive_writeUInt64 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut u64) -> bool;
pub type Archive_writeUInt8 =
    unsafe extern "C" fn(*mut crate::bindings::lib::Archive, *mut u8) -> bool;
pub type AreaGet_getCenter = unsafe extern "C" fn(
    *mut crate::bindings::app::AreaGet,
    *mut crate::bindings::Math::cVec4,
    *mut (),
) -> bool;
pub type AreaGet_isHit = unsafe extern "C" fn(
    *mut crate::bindings::app::AreaGet,
    *mut crate::bindings::Math::cVec4,
    *mut (),
) -> bool;
pub type AreaGet_vFree = unsafe extern "C" fn(
    *mut crate::bindings::app::AreaGet,
    u32,
) -> *mut crate::bindings::app::AreaGet;
pub type AreaGet_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type AreaGet_vOnInstall = unsafe extern "C" fn() -> bool;
pub type AreaGet_vOnUninstall = unsafe extern "C" fn();
pub type AreaGet_vValidateTypeID =
    unsafe extern "C" fn(*mut crate::bindings::app::AreaGet, crate::bindings::lib::TypeId) -> bool;
pub type Area_copy = unsafe extern "C" fn(
    *mut crate::bindings::app::area::Area,
    *mut crate::bindings::lib::variants::AllocateType,
) -> *mut crate::bindings::app::area::Area;
pub type Area_get_intersect_point = unsafe extern "C" fn(
    *mut crate::bindings::app::area::Area,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type Area_get_shape_kind = unsafe extern "C" fn() -> i32;
pub type Area_get__type_id = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type Area_has_intersection = unsafe extern "C" fn(
    *mut crate::bindings::app::area::Area,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type Area_inherits_from = unsafe extern "C" fn(
    *mut crate::bindings::app::area::Area,
    crate::bindings::lib::TypeId,
) -> bool;
pub type Area_is_hit = unsafe extern "C" fn(
    *mut crate::bindings::app::area::Area,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type Area_normalize = unsafe extern "C" fn(*mut crate::bindings::app::area::Area);
pub type Area_vFree = unsafe extern "C" fn(
    *mut crate::bindings::app::area::Area,
    u32,
) -> *mut crate::bindings::app::area::Area;
pub type Area_vParse = unsafe extern "C" fn(
    *mut crate::bindings::app::area::Area,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type ArrayVTable_reserve = unsafe extern "C" fn(*mut (), u64) -> bool;
pub type AttackManager_vEnableDebugDraw =
    unsafe extern "C" fn(*mut crate::bindings::sys::AttackManager, i32);
pub type AttackManager_vFree = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    u32,
) -> *mut crate::bindings::sys::AttackManager;
pub type AttackManager_vGetAttackParam =
    unsafe extern "C" fn(
        *mut crate::bindings::sys::AttackManager,
        i32,
    ) -> *mut crate::bindings::cModel::AttackParameter;
pub type AttackManager_vRegisterBox = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    *mut crate::bindings::cModel::Behavior::cObj,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Hw::cVec3,
    i32,
    i32,
    u32,
    i32,
    f32,
    f32,
) -> i32;
pub type AttackManager_vRegisterCapsule = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    *mut crate::bindings::cModel::Behavior::cObj,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Hw::cVec3,
    f32,
    i32,
    i32,
    u32,
    i32,
    f32,
    f32,
) -> i32;
pub type AttackManager_vRegisterSphere = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    *mut crate::bindings::cModel::Behavior::cObj,
    *mut crate::bindings::Hw::cVec3,
    f32,
    i32,
    i32,
    u32,
    i32,
    f32,
    f32,
) -> i32;
pub type AttackManager_vSetBoxAttach = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    i32,
    *mut crate::bindings::cModel::Behavior::cObj,
    i32,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Hw::cVec3,
);
pub type AttackManager_vSetCapsuleAttach = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    i32,
    *mut crate::bindings::cModel::Behavior::cObj,
    i32,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::cModel::Behavior::cObj,
    i32,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Hw::cVec3,
);
pub type AttackManager_vSetHitInterval =
    unsafe extern "C" fn(*mut crate::bindings::sys::AttackManager, i32, f32);
pub type AttackManager_vSetKnockbackDir = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    i32,
    *mut crate::bindings::Hw::cVec3,
);
pub type AttackManager_vSetLifetime = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    i32,
    crate::bindings::BOOL,
    f32,
    crate::bindings::BOOL,
    i32,
);
pub type AttackManager_vSetSphereAttach = unsafe extern "C" fn(
    *mut crate::bindings::sys::AttackManager,
    i32,
    *mut crate::bindings::cModel::Behavior::cObj,
    i32,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Hw::cVec3,
);
pub type AttackManager_vUpdate = unsafe extern "C" fn(*mut crate::bindings::sys::AttackManager);
pub type Ba0104_vAddBlendChild = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    *mut crate::c_str,
    u32,
    i32,
    i32,
    i32,
    f32,
    crate::bindings::Animation::Motion::MotionNodeFlags,
    u32,
) -> i32;
pub type Ba0104_vGetAnimSlotDuration = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u32,
) -> f32;
pub type Ba0104_vGetAnimSlotTime = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u32,
) -> f32;
pub type Ba0104_vHasAnimFlagTrackLayer = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u32,
) -> crate::bindings::BOOL;
pub type Ba0104_vHasAnimSlotNode = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    i32,
) -> crate::bindings::BOOL;
pub type Ba0104_vHasSeqFlagBit = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u32,
    u8,
) -> u32;
pub type Ba0104_vIsAnimSlotFinished = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u32,
) -> crate::bindings::BOOL;
pub type Ba0104_vLoadSeqFile = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    *mut crate::c_str,
    u32,
) -> i32;
pub type Ba0104_vMakeNodeGridBlend = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    *mut crate::c_str,
    u32,
    f32,
    crate::bindings::Animation::Motion::MotionNodeFlags,
    i32,
) -> i32;
pub type Ba0104_vMakeNodeRingBlend = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    *mut crate::c_str,
    u32,
    f32,
    crate::bindings::Animation::Motion::MotionNodeFlags,
    i32,
) -> i32;
pub type Ba0104_vPlayAnim0004 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
);
pub type Ba0104_vSetAnimBlendPoint = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u32,
    f32,
    f32,
    f32,
);
pub type Ba0104_vSetAnimSpeed = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u32,
    f32,
);
pub type Ba0104_vSetMotionCameraMode = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    crate::bindings::BOOL,
);
pub type Ba0104_vSetSeqFlagLayerBit = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u8,
    crate::bindings::BOOL,
);
pub type Ba0104_vStopAnimSlot = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0104,
    u32,
    f32,
);
pub type Ba0105_vEmitLiftMoveEndSound = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0105,
);
pub type Ba0105_vEmitLiftMoveStartSound = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0105,
);
pub type Ba0210_vCheckInteractCondition =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210) -> i32;
pub type Ba0210_vIsOutsideAreaA = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210,
    *mut crate::bindings::Math::cVec4,
) -> i32;
pub type Ba0210_vIsOutsideAreaB = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210,
    *mut crate::bindings::Math::cVec4,
) -> i32;
pub type Ba0210_vIsPlayerOutsideElevatorCab = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210,
) -> crate::bindings::BOOL;
pub type Ba0210_vIsPointInsideElevatorZone = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type Ba0210_vPlayAnimSlot75 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vPlayAnimSlot77 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vPlayAnimSlot78 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vPlayAnimSlot79 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vPlayDoorAnim =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vUpdateElevatorLightsAndFx =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vUpdateElevatorTriggerBoxes =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vUpdateState69 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vUpdateState70 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vUpdateState71 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vUpdateState72 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0210_vUpdateState73 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210);
pub type Ba0601_vUpdateOnCheckState = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba0601,
);
pub type Ba1004_vUpdatePlayerElevatorRide = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba1004,
);
pub type Ba2014_vComputeInteractTransform = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::Ba2014,
    *mut crate::bindings::Managers::Parsing::Xml::PrimAtData::PrimAtHexahedronHigh,
    *mut crate::bindings::Math::cVec4,
    f32,
    f32,
    f32,
    *mut crate::bindings::Math::Matrix4x4f,
);
pub type BaAccess_vUpdateInteractionPrompt = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::BaAccess,
);
pub type BaAccess_vUpdateState68 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::BaAccess,
);
pub type BaAnimal_vGetRiderEntity =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal,
    ) -> *mut crate::bindings::cModel::Behavior::Entity;
pub type BaAnimal_vOnAttackNearTrigger = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal,
    *mut crate::bindings::cModel::cDmgHitWk,
);
pub type BaAnimal_vOnDamageHit = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal,
    *mut crate::bindings::cModel::cDmgHitWk,
);
pub type BaAnimal_vOnStateReset =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal, i32);
pub type BaAnimal_vProcessDamageHits =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal);
pub type BaAnimal_vResetTimeScale =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal);
pub type BaAnimal_vSpawnFootstepParticles =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal, i32);
pub type BaAnimal_vUpdateBehavior =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal);
pub type BaAnimal_vUpdateStateMachine =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal, u32);
pub type BaAnimal_vUpdateStateMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal);
pub type BaBreakable_vIsAlive = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BaBreakable,
) -> crate::bindings::BOOL;
pub type Behavior_SetAnimationState = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    crate::bindings::app::Enums::AnimationState,
    crate::bindings::undefined,
    crate::bindings::undefined4,
    crate::bindings::undefined4,
);
pub type Behavior_SetAnimationState_conflict = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    crate::bindings::app::Enums::AnimationState,
    crate::bindings::undefined,
    crate::bindings::undefined4,
    crate::bindings::undefined4,
);
pub type BehaviorAnim_vDropItemTable =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vMethod = unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vPlayAnim0000 = unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vPlayAnim0001 = unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vPlayAnim0002 = unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vPlayAnim0003 = unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vUpdateState68 =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vUpdateState69 =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vUpdateState70 =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAnim_vUpdateState71 =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim);
pub type BehaviorAppBase_v82 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vAddBlendChild =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
        *mut crate::c_str,
        u32,
        i32,
        i32,
        i32,
        f32,
        crate::bindings::Animation::Motion::MotionNodeFlags,
        u32,
    ) -> crate::bindings::Animation::Motion::HandledWorkAnimHandle;
pub type BehaviorAppBase_vBoolStub = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vCanBeTalkedTo =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> i32;
pub type BehaviorAppBase_vCancelAnimation =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u32, f32);
pub type BehaviorAppBase_vCheckAnimDone = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vClearNpcFlags =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vDebugDrawAnimName =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vEnableNpcFlags =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vEndTalk =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vGetAnimName = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> *mut crate::c_str;
pub type BehaviorAppBase_vGetAnimationDuration =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u32) -> f32;
pub type BehaviorAppBase_vGetBoneAttachment =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    )
        -> *mut crate::bindings::cModel::Behavior::BAB::Player::BoneAttachment;
pub type BehaviorAppBase_vGetIconType = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::UI::IconType;
pub type BehaviorAppBase_vGetLevel =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> i32;
pub type BehaviorAppBase_vGetObjID = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::app::Enums::eObj;
pub type BehaviorAppBase_vGetProgressInSecs =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u32) -> f32;
pub type BehaviorAppBase_vGetSeqFlagTrackBit = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
    u8,
) -> u32;
pub type BehaviorAppBase_vGetVoiceObjId = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
)
    -> crate::bindings::app::Enums::eObj;
pub type BehaviorAppBase_vGoToNeutralState =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vHasAnimationPlaying = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    i32,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vHeal =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, i32);
pub type BehaviorAppBase_vHurt = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    i32,
    crate::bindings::BOOL,
);
pub type BehaviorAppBase_vIsDeadOrGone = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsInSimpleState = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsMotionOrAnimTableRequested =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    ) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsMoveRequested = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsNotDLCMachineType =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> i32;
pub type BehaviorAppBase_vIsNpc =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> i32;
pub type BehaviorAppBase_vIsPathOrRouteRequested = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsPlayerControlled = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsSeqFlagLayerEnabled = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsStationaryVariant_maybe =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> i32;
pub type BehaviorAppBase_vIsTalking = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsTurnRequested = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vIsValidNpcTarget = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
) -> crate::bindings::BOOL;
pub type BehaviorAppBase_vLoadSeqFile = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::c_str,
    u32,
) -> i32;
pub type BehaviorAppBase_vMakeNodeGridBlend =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
        *mut crate::c_str,
        u32,
        f32,
        crate::bindings::Animation::Motion::MotionNodeFlags,
        i32,
    ) -> crate::bindings::Animation::Motion::HandledWorkAnimHandle;
pub type BehaviorAppBase_vMakeNodeRingBlend = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::c_str,
    u32,
    f32,
    crate::bindings::Animation::Motion::MotionNodeFlags,
    i32,
) -> i32;
pub type BehaviorAppBase_vOnHackingTransition = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    crate::bindings::BOOL,
);
pub type BehaviorAppBase_vOnHitReducedReaction =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vOnHitTarget = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::cModel::Behavior::Entity,
    *mut crate::bindings::cModel::cDmgHitWk,
);
pub type BehaviorAppBase_vOnInteract =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vPlayAnimation = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::c_str,
    u32,
    f32,
    crate::bindings::Animation::Motion::MotionNodeFlags,
    f32,
    f32,
    f32,
) -> i32;
pub type BehaviorAppBase_vPullout =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> i32;
pub type BehaviorAppBase_vRequestAnim =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, i32);
pub type BehaviorAppBase_vRequestAnimOp = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::HashedString,
    *mut crate::generics::DynamicArray<
        crate::generics::pair<
            crate::bindings::hap::HashedString,
            crate::bindings::lib::variants::Variant,
        >,
    >,
);
pub type BehaviorAppBase_vRequestAnimTable = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::HashedString,
);
pub type BehaviorAppBase_vRequestMotion = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::HashedString,
);
pub type BehaviorAppBase_vRequestMotionCamera =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u32);
pub type BehaviorAppBase_vRequestMove = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::Math::cVec4,
    i32,
);
pub type BehaviorAppBase_vRequestPath =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, i32);
pub type BehaviorAppBase_vRequestPathBlockStop =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vRequestPathWait =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vRequestRoute = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::Puid,
    i32,
);
pub type BehaviorAppBase_vRequestRouteOp = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::hap::VariantMap,
);
pub type BehaviorAppBase_vRequestTalk =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, i32);
pub type BehaviorAppBase_vRequestTurn = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::Puid,
);
pub type BehaviorAppBase_vRotateTowardPoint = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::Hw::cVec3,
    f32,
    f32,
);
pub type BehaviorAppBase_vSearchOn =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u32) -> bool;
pub type BehaviorAppBase_vSetAnimationSpeed =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u32, f32);
pub type BehaviorAppBase_vSetBlendPoint = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
    f32,
    f32,
    f32,
) -> i32;
pub type BehaviorAppBase_vSetLevel =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, i32) -> bool;
pub type BehaviorAppBase_vSetSeqFlagLayer =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u8, u32);
pub type BehaviorAppBase_vStartTalk =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, i32);
pub type BehaviorAppBase_vStateHook =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vUpdateMotionRequest =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vUpdateNoticeArea =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vUpdateTalkState =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAppBase_vVoidStub =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type BehaviorAutoDoor_vIsOpen =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAutoDoor) -> crate::bindings::BOOL;
pub type BehaviorAutoDoor_vSetKeylockMeshVisible =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAutoDoor, i32);
pub type BehaviorAutoDoor_vToggleOpen =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAutoDoor);
pub type BehaviorAutoDoor_vUpdateDoorState =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAutoDoor);
pub type BehaviorAutoDoor_vUpdateStateLogic =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAutoDoor);
pub type BehaviorBa_vPlayAnimation = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorBa,
    *mut crate::c_str,
    u32,
    f32,
    crate::bindings::Animation::Motion::MotionNodeFlags,
    f32,
    f32,
    f32,
) -> i32;
pub type BehaviorBg_vFadeOutOrEmitEffect = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBg::BehaviorBg,
    crate::bindings::BOOL,
);
pub type BehaviorBg_vSetEffectHidden = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBg::BehaviorBg,
    crate::bindings::BOOL,
);
pub type BehaviorCommunBase_vStartCommunAnim = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorCommunBase::BehaviorCommunBase,
    i32,
);
pub type BehaviorCommunBase_vStopCommun = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorCommunBase::BehaviorCommunBase,
);
pub type BehaviorCommunChara_vHide = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorCommunBase :: BehaviorCommunChara :: BehaviorCommunChara) ;
pub type BehaviorCommunChara_vShow = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorCommunBase :: BehaviorCommunChara :: BehaviorCommunChara) ;
pub type BehaviorCommunHair_vHide = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorCommunBase :: BehaviorCommunHair :: BehaviorCommunHair) ;
pub type BehaviorCommunHair_vShow = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorCommunBase :: BehaviorCommunHair :: BehaviorCommunHair) ;
pub type BehaviorDropItem_vEnterPickedUpState =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDropItem);
pub type BehaviorDrop_vActivateDrop =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vApplyPickupEffect =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vEnterFallState =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vMethod =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vSpinDropModel =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vStateIdle =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vStatePickup =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vStateSpawnLaunch =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vStateTerminate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vStateVanish =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vStateWaitPickup =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vUpdateLayoutParent =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorDrop_vUpdateState =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type BehaviorHackingAnim_vDropItemTable = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingAnim_vHasOpenSceneState = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) -> crate :: bindings :: BOOL ;
pub type BehaviorHackingAnim_vIsOpenSceneStateSet = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) -> crate :: bindings :: BOOL ;
pub type BehaviorHackingAnim_vPlayClosedAnim = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingAnim_vPlayClosingAnim = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingAnim_vPlayOpenedAnim = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingAnim_vPlayOpeningAnim = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingAnim_vUpdateClosed = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingAnim_vUpdateClosing = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingAnim_vUpdateOpened = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingAnim_vUpdateOpening = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) ;
pub type BehaviorHackingGround_vUpdateAttachedEntityTransform = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorHackingGround,
    *mut crate::bindings::cModel::Entity::EntityHandle,
    f32,
);
pub type BehaviorHackingGround_vUpdateGridMeshesAndEffects =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHackingGround);
pub type BehaviorHackingGround_vUpdateHazardAttack =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHackingGround);
pub type BehaviorHackingGround_vUpdateHazardState =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHackingGround);
pub type BehaviorHacking_vAcceptsHackingCharge = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorHacking::BehaviorHacking,
) -> crate::bindings::BOOL;
pub type BehaviorHacking_vGetBone0Position = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorHacking::BehaviorHacking,
    *mut crate::bindings::Math::cVec4,
);
pub type BehaviorHacking_vIsHackingClearTarget = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorHacking::BehaviorHacking,
) -> crate::bindings::BOOL;
pub type BehaviorHacking_vIsIdle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorHacking::BehaviorHacking,
) -> crate::bindings::BOOL;
pub type BehaviorHacking_vOnHackingStart =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::BehaviorHacking);
pub type BehaviorItem_vAttractToPlayer =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorItem);
pub type BehaviorItem_vIsInAttractRange = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorItem,
) -> crate::bindings::BOOL;
pub type BehaviorItem_vIsInPickupRange = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorItem,
) -> crate::bindings::BOOL;
pub type BehaviorSetItemCorpse_vSetVariantMesh = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItemCorpse,
    i32,
);
pub type BehaviorSetItemFeed_vStateConsumeDespawn =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItemFeed);
pub type BehaviorSetItem_OnPickup =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItem);
pub type BehaviorSetItem_vApplyPickupEffect =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItem);
pub type BehaviorSetItem_vStateCollect =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItem);
pub type BehaviorSetItem_vStateIdle =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItem);
pub type BehaviorSetItem_vStateTerminate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItem);
pub type BehaviorSetItem_vStateVanish =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItem);
pub type BehaviorSetItem_vUpdateState =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItem);
pub type BehaviorTransporterBa_vCheckAccessPrompt = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vClearActivateRequest = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vPlayIdleAnimation = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vPlayOpenAnim = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vRequestActivate = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vStartLeaveTransport = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vStateAccess = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vStateBooting = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vStateEnterTransport = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vStateIdle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vStateLeaveTransport = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorTransporterBa_vStateStartTransport = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type BehaviorWeapon_vEmitSoundAtPos = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorWeapon,
    *mut crate::c_str,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
    crate::bindings::cModel::Behavior::SoundEventFlags,
) -> u32;
pub type Behavior_FinalizeSkeletonAndCollision =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_v4 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> f32;
pub type Behavior_vBoolStub =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> crate::bindings::BOOL;
pub type Behavior_vBuildAccessBox = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::sys::PrimAtData,
    *mut crate::bindings::Math::cVec4,
    f32,
    f32,
    f32,
);
pub type Behavior_vCanUpdate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> crate::bindings::BOOL;
pub type Behavior_vCatchEntity = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::cModel::Behavior::Entity,
) -> i32;
pub type Behavior_vEmitSound = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::c_str,
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
    u32,
    u32,
) -> i32;
pub type Behavior_vEmitSoundAtPos = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::c_str,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
    crate::bindings::cModel::Behavior::SoundEventFlags,
    u32,
) -> u32;
pub type Behavior_vEmitSoundGlobal = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::c_str,
    crate::bindings::cModel::Behavior::SoundEventFlags,
) -> u32;
pub type Behavior_vEventRno = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::Event::DataId,
    i32,
);
pub type Behavior_vFree = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    u32,
) -> *mut crate::bindings::cModel::Behavior::Behavior;
pub type Behavior_vGetAccessAnimationState =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::Behavior,
    ) -> crate::bindings::app::Enums::AnimationState;
pub type Behavior_vGetChildEntityByObjId =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::Behavior,
        *mut crate::bindings::Event::DataId,
        crate::bindings::app::Enums::eObj,
        i32,
    ) -> *mut crate::bindings::cModel::Behavior::Entity;
pub type Behavior_vGetDowncastList =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> *mut ();
pub type Behavior_vGetEffectLevel =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> i32;
pub type Behavior_vGetHackingStageLabel =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> *mut crate::c_str;
pub type Behavior_vGetHealth =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> i32;
pub type Behavior_vGetHpRate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> f32;
pub type Behavior_vGetMainBoneId =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> i32;
pub type Behavior_vGetMaxHealth =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> i32;
pub type Behavior_vGetTimeScale =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> f32;
pub type Behavior_vIsA2 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> crate::bindings::BOOL;
pub type Behavior_vIsAlive =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> crate::bindings::BOOL;
pub type Behavior_vIsBerserkActive =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> crate::bindings::BOOL;
pub type Behavior_vIsDead =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> i32;
pub type Behavior_vIsDyingOrVanishing =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> i32;
pub type Behavior_vIsLockedOrIconType =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> i32;
pub type Behavior_vMakeParticleTargetInfo = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::cModel::Behavior::ParticleTargetInfo,
    u32,
) -> i32;
pub type Behavior_vOffsetPositionScroll = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::Math::cVec4,
);
pub type Behavior_vOnAccess =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vOnHackingClear =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vOnHackingFailed =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, u32);
pub type Behavior_vOnHackingSuccess =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, i32) -> i32;
pub type Behavior_vOnPhaseEnter = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::Event::DataId,
);
pub type Behavior_vOnPhaseLeave = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::Event::DataId,
);
pub type Behavior_vOnSpawn =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> crate::bindings::BOOL;
pub type Behavior_vPlayHitEffectAndSound = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::Effect::ParticleSocket,
    *mut crate::bindings::cModel::cDmgHitWk,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    i32,
    u32,
);
pub type Behavior_vPlaySoundRelated = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::c_str,
    u32,
) -> u32;
pub type Behavior_vPostUpdate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vPreDestroy =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vPreSpawn =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, *mut i32);
pub type Behavior_vPreUpdate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vPushAccessEvent =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, i32, i32, i32, f32);
pub type Behavior_vPushCatchEvent =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vRefreshModel =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vSetCollisionEnabledByFlag =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, crate::bindings::BOOL);
pub type Behavior_vSetCollisionOff =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vSetCollisionOn =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vSetHitStop =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, i32, f32, i32);
pub type Behavior_vSetHitStop_maybe =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, i32, f32, i32);
pub type Behavior_vSetSuspend =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, i32);
pub type Behavior_vSetSuspendedByFlag =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, crate::bindings::BOOL);
pub type Behavior_vSlot0x88 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vTickAnimManager =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vTransformAroundScrollCamera = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::Math::Matrix4x4f,
);
pub type Behavior_vTransformPosition = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::Math::Matrix4x4f,
);
pub type Behavior_vTransformRotation = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::Math::Matrix4x4f,
);
pub type Behavior_vUnload = unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vUpdate = unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vUpdateAnimationManager =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vUpdatePhysics =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type Behavior_vVoidStub =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type BezierCurveMixinT_AirBezierAction_MyNode_add_node_at_position =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
        u64,
        *mut crate::bindings::Math::cVec4,
    ) -> bool;
pub type BezierCurveMixinT_AirBezierAction_MyNode_clear_all_nodes = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
);
pub type BezierCurveMixinT_AirBezierAction_MyNode_get_next_node_wrapping =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::AirBezier::MyNode;
pub type BezierCurveMixinT_AirBezierAction_MyNode_get_node =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::AirBezier::MyNode;
pub type BezierCurveMixinT_AirBezierAction_MyNode_get_node_checked =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::AirBezier::MyNode;
pub type BezierCurveMixinT_AirBezierAction_MyNode_get_node__type_id =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type BezierCurveMixinT_AirBezierAction_MyNode_insert_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type BezierCurveMixinT_AirBezierAction_MyNode_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type BezierCurveMixinT_AirBezierAction_MyNode_remove_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
    u64,
) -> bool;
pub type BezierCurveMixinT_AirBezierAction_MyNode_reverse_node_order = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
);
pub type BezierCurveMixinT_AirBezierAction_MyNode_vFree = unsafe extern "C" fn (* mut crate :: bindings :: hap :: AirBezier :: BezierCurveMixinT_AirBezierAction_MyNode , u32) -> * mut crate :: bindings :: hap :: AirBezier :: BezierCurveMixinT_AirBezierAction_MyNode ;
pub type BezierCurveMixinT_AirBezierAction_MyNode_vGetTypeID =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type BezierCurveMixinT_AirBezierAction_MyNode_vOnInstall = unsafe extern "C" fn() -> bool;
pub type BezierCurveMixinT_AirBezierAction_MyNode_vOnUninstall = unsafe extern "C" fn();
pub type BezierCurveMixinT_AirBezierAction_MyNode_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::AirBezier::BezierCurveMixinT_AirBezierAction_MyNode,
    crate::bindings::lib::TypeId,
) -> bool;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_add_node_at_position =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
        u64,
        *mut crate::bindings::Math::cVec4,
    ) -> bool;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_clear_all_nodes =
    unsafe extern "C" fn(*mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode);
pub type BezierCurveMixinT_BezierCurveAction_MyNode_get_next_node_wrapping =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::MyNode;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_get_node =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::MyNode;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_get_node_checked =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::MyNode;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_get_node__type_id =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_insert_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_remove_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
    u64,
) -> bool;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_reverse_node_order =
    unsafe extern "C" fn(*mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode);
pub type BezierCurveMixinT_BezierCurveAction_MyNode_set_node_world_position =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
        u64,
        *mut crate::bindings::Math::cVec4,
    ) -> bool;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
        u32,
    )
        -> *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_vGetTypeID =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_vOnInstall = unsafe extern "C" fn() -> bool;
pub type BezierCurveMixinT_BezierCurveAction_MyNode_vOnUninstall = unsafe extern "C" fn();
pub type BezierCurveMixinT_BezierCurveAction_MyNode_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixinT_BezierCurveAction_MyNode,
    crate::bindings::lib::TypeId,
) -> bool;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_add_node_at_position =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
        u64,
        *mut crate::bindings::Math::cVec4,
    ) -> bool;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_clear_all_nodes =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
    );
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_get_next_node_wrapping =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::ShootingEnemy::MyNode;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_get_node =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::ShootingEnemy::MyNode;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_get_node_checked =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
        u64,
    ) -> *mut crate::bindings::hap::ShootingEnemy::MyNode;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_get_node__type_id =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_insert_node_at =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
        u64,
        *mut crate::bindings::lib::Archive,
    ) -> bool;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_remove_node_at =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
        u64,
    ) -> bool;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_reverse_node_order =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
    );
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_vFree = unsafe extern "C" fn (* mut crate :: bindings :: hap :: ShootingEnemy :: BezierCurveMixinT_ShootingEnemyCurveAction_MyNode , u32) -> * mut crate :: bindings :: hap :: ShootingEnemy :: BezierCurveMixinT_ShootingEnemyCurveAction_MyNode ;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_vGetTypeID =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_vOnInstall =
    unsafe extern "C" fn() -> bool;
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_vOnUninstall = unsafe extern "C" fn();
pub type BezierCurveMixinT_ShootingEnemyCurveAction_MyNode_vValidateTypeID =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ShootingEnemy::BezierCurveMixinT_ShootingEnemyCurveAction_MyNode,
        crate::bindings::lib::TypeId,
    ) -> bool;
pub type BezierCurveMixin_get_next_node_wrapping =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::BezierCurveMixin,
        u64,
    ) -> *mut crate::bindings::hap::impl_::RouteNode;
pub type BezierCurveMixin_parse_node = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixin,
    *mut crate::bindings::lib::Archive,
    u64,
) -> bool;
pub type BezierCurveMixin_set_node_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixin,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type BezierCurveMixin_set_node_world_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixin,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type BezierCurveMixin_set_parent = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixin,
    *mut crate::bindings::app::MatrixPuid,
);
pub type BezierCurveMixin_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::BezierCurveMixin,
        u32,
    ) -> *mut crate::bindings::hap::BezierCurveMixin;
pub type BezierCurveMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type BezierCurveMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type BezierCurveMixin_vOnUninstall = unsafe extern "C" fn();
pub type BezierCurveMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::BezierCurveMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type Bg6001_vCheckAccessKeyAndSet =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type Bg6001_vEnableNotHackingTimer =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type Bg6001_vHasAnyAccessKey = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001,
) -> crate::bindings::BOOL;
pub type Bg6001_vIsHackingBlocked = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001,
) -> crate::bindings::BOOL;
pub type Bg6001_vUpdateAccessCheck =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type Bg6001_vUpdateBarrierOff =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type Bg6001_vUpdateCanHacking =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type Bg6001_vUpdateCantHacking =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type Bg6001_vUpdateHacked =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type Bg6001_vUpdateOffHacked =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type Bg6001_vUpdatePlayerNearEffect =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type BgAccess_vPushInteractActEvent =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::BgAccess);
pub type BgAccess_vStateAccessed =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::BgAccess);
pub type BgAccess_vStateWaitAccess =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::BgAccess);
pub type BgLegendalyWp_vGiveLegendaryWeapon = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBg::BgLegendalyWp,
) -> crate::bindings::BOOL;
pub type BgLegendalyWp_vStateOpenAndGrantWeapon =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::BgLegendalyWp);
pub type Bgb001_vStateAccessed =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bgb001);
pub type Bgb001_vUpdateInteractArea =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bgb001);
pub type Bunker_vHide =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bunker);
pub type CCallbackBase_vGetCallbackSizeBytes =
    unsafe extern "C" fn(*mut crate::bindings::steam::CCallbackBase) -> i32;
pub type CCallbackBase_vRun =
    unsafe extern "C" fn(*mut crate::bindings::steam::CCallbackBase, *mut ());
pub type CCallbackBase_vRunCallResult =
    unsafe extern "C" fn(*mut crate::bindings::steam::CCallbackBase, *mut (), bool, u64);
pub type CollectionMixinT_ActionPuid_AddEmptyTypeAtPosition =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ActionPuid, u64) -> bool;
pub type CollectionMixinT_ActionPuid_InsertDefaultType =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ActionPuid) -> bool;
pub type CollectionMixinT_ActionPuid_Parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ActionPuid,
    *mut crate::bindings::lib::Archive,
    u64,
) -> bool;
pub type CollectionMixinT_ActionPuid_ParseItems = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ActionPuid,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_ActionPuid_RearrangeEntries =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ActionPuid);
pub type CollectionMixinT_ActionPuid_RemoveTypeAtIndex =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ActionPuid, u64) -> bool;
pub type CollectionMixinT_ActionPuid_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::CollectionMixinT_ActionPuid,
        u32,
    ) -> *mut crate::bindings::hap::CollectionMixinT_ActionPuid;
pub type CollectionMixinT_ActionPuid_vParseType = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ActionPuid,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_EnemyGenerator_Item_AddEmptyTypeAtPosition = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::CollectionMixinT_EnemyGenerator_Item,
    u64,
)
    -> bool;
pub type CollectionMixinT_EnemyGenerator_Item_Clear = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::CollectionMixinT_EnemyGenerator_Item,
);
pub type CollectionMixinT_EnemyGenerator_Item_InsertDefaultType = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::CollectionMixinT_EnemyGenerator_Item,
) -> bool;
pub type CollectionMixinT_EnemyGenerator_Item_Parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::CollectionMixinT_EnemyGenerator_Item,
    *mut crate::bindings::lib::Archive,
    u64,
) -> bool;
pub type CollectionMixinT_EnemyGenerator_Item_ParseItems = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::CollectionMixinT_EnemyGenerator_Item,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_EnemyGenerator_Item_RearrangeEntries = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::CollectionMixinT_EnemyGenerator_Item,
);
pub type CollectionMixinT_EnemyGenerator_Item_RemoveTypeAtIndex = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::CollectionMixinT_EnemyGenerator_Item,
    u64,
) -> bool;
pub type CollectionMixinT_EnemyGenerator_Item_vFree = unsafe extern "C" fn (* mut crate :: bindings :: hap :: Generator :: CollectionMixinT_EnemyGenerator_Item , u32) -> * mut crate :: bindings :: hap :: Generator :: CollectionMixinT_EnemyGenerator_Item ;
pub type CollectionMixinT_EnemyGenerator_Item_vParseType = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::CollectionMixinT_EnemyGenerator_Item,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_RandomCommands_Item_AddEmptyTypeAtPosition = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item,
    u64,
)
    -> bool;
pub type CollectionMixinT_RandomCommands_Item_Clear =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item);
pub type CollectionMixinT_RandomCommands_Item_InsertDefaultType =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item) -> bool;
pub type CollectionMixinT_RandomCommands_Item_Parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item,
    *mut crate::bindings::lib::Archive,
    u64,
) -> bool;
pub type CollectionMixinT_RandomCommands_Item_ParseItems = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_RandomCommands_Item_RearrangeEntries =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item);
pub type CollectionMixinT_RandomCommands_Item_RemoveTypeAtIndex = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item,
    u64,
) -> bool;
pub type CollectionMixinT_RandomCommands_Item_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item,
        u32,
    ) -> *mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item;
pub type CollectionMixinT_RandomCommands_Item_vParseType = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_RandomCommands_Item,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_ResourceGet_ProxyT_AddEmptyTypeAtPosition = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT,
    u64,
) -> bool;
pub type CollectionMixinT_ResourceGet_ProxyT_InsertDefaultType =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT) -> bool;
pub type CollectionMixinT_ResourceGet_ProxyT_Parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT,
    *mut crate::bindings::lib::Archive,
    u64,
) -> bool;
pub type CollectionMixinT_ResourceGet_ProxyT_ParseItems = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_ResourceGet_ProxyT_RearrangeEntries =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT);
pub type CollectionMixinT_ResourceGet_ProxyT_RemoveTypeAtIndex = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT,
    u64,
) -> bool;
pub type CollectionMixinT_ResourceGet_ProxyT_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT,
        u32,
    ) -> *mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT;
pub type CollectionMixinT_ResourceGet_ProxyT_vParseType = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ResourceGet_ProxyT,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_ScrollMap_Item_AddEmptyTypeAtPosition =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item, u64) -> bool;
pub type CollectionMixinT_ScrollMap_Item_InsertDefaultType =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item) -> bool;
pub type CollectionMixinT_ScrollMap_Item_Parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item,
    *mut crate::bindings::lib::Archive,
    u64,
) -> bool;
pub type CollectionMixinT_ScrollMap_Item_ParseItems = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixinT_ScrollMap_Item_RearrangeEntries =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item);
pub type CollectionMixinT_ScrollMap_Item_RemoveTypeAtIndex =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item, u64) -> bool;
pub type CollectionMixinT_ScrollMap_Item_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item,
        u32,
    ) -> *mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item;
pub type CollectionMixinT_ScrollMap_Item_vParseType = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixinT_ScrollMap_Item,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixin_AddEmptyTypeAtPosition =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixin, u64) -> bool;
pub type CollectionMixin_Clear = unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixin);
pub type CollectionMixin_GetCount =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixin) -> u64;
pub type CollectionMixin_InsertDefaultType =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixin) -> bool;
pub type CollectionMixin_Parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixin,
    *mut crate::bindings::lib::Archive,
    u64,
) -> bool;
pub type CollectionMixin_ParseItems = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixin,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixin_RearrangeEntries =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixin);
pub type CollectionMixin_RemoveTypeAtIndex =
    unsafe extern "C" fn(*mut crate::bindings::hap::CollectionMixin, u64) -> bool;
pub type CollectionMixin_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixin,
    u32,
)
    -> *mut crate::bindings::hap::CollectionMixin;
pub type CollectionMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type CollectionMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type CollectionMixin_vOnUninstall = unsafe extern "C" fn();
pub type CollectionMixin_vParseType = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixin,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CollectionMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::CollectionMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type CollisionHitCallbackFn = unsafe extern "C" fn(
    *mut crate::bindings::Fw::CollisionHitInfo,
    *mut crate::bindings::Fw::RaytraceParam,
);
pub type CollisionHitCallback_OnHit = unsafe extern "C" fn(
    *mut crate::bindings::Fw::CollisionHitInfo,
    *mut crate::bindings::Fw::RaytraceParam,
);
pub type CommandSend_execute = unsafe extern "C" fn(
    *mut crate::bindings::hap::CommandSend,
    *mut crate::bindings::hap::State,
    *mut (),
) -> i32;
pub type CommandSend_slot6 = unsafe extern "C" fn(*mut crate::bindings::hap::CommandSend) -> bool;
pub type CommandSend_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::CommandSend,
    u32,
) -> *mut crate::bindings::hap::CommandSend;
pub type CommandSend_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type CommandSend_vOnInstall = unsafe extern "C" fn() -> bool;
pub type CommandSend_vOnUninstall = unsafe extern "C" fn();
pub type CommandSend_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::CommandSend,
    crate::bindings::lib::TypeId,
) -> bool;
pub type CommandsMixin_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::CommandsMixin::CommandsMixin,
        u32,
    ) -> *mut crate::bindings::hap::CommandsMixin::CommandsMixin;
pub type CommandsMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type CommandsMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type CommandsMixin_vOnUninstall = unsafe extern "C" fn();
pub type CommandsMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::CommandsMixin::CommandsMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type ConditionMixin_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::ConditionMixin,
    u32,
) -> *mut crate::bindings::hap::ConditionMixin;
pub type ConditionMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type ConditionMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type ConditionMixin_vOnUninstall = unsafe extern "C" fn();
pub type ConditionMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::ConditionMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type ConstructorInfo = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cHeapInfo,
)
    -> *mut crate::bindings::cModel::Behavior::Behavior;
pub type ControlNode_v6 = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Control::Node,
    u32,
    u32,
) -> crate::bindings::BOOL;
pub type ControlNode_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Control::Node,
    u32,
)
    -> *mut crate::bindings::Animation::Control::Node;
pub type ControlNode_vInsertChild = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Control::Node,
    *mut crate::bindings::Animation::Control::Node,
    *mut crate::bindings::Animation::Control::Node,
) -> crate::bindings::BOOL;
pub type ControlNode_vStub =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Control::Node) -> crate::bindings::BOOL;
pub type ControlNode_vTick =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Control::Node, f32);
pub type ControlNode_vVoid = unsafe extern "C" fn(*mut crate::bindings::Animation::Control::Node);
pub type CurveMixinT_RouteNode_get_point_count =
    unsafe extern "C" fn(*mut crate::bindings::hap::Mixins::CurveMixinT_RouteNode) -> u64;
pub type CurveMixinT_RouteNode_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::Mixins::CurveMixinT_RouteNode,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type CurveMixinT_RouteNode_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::Mixins::CurveMixinT_RouteNode,
        u32,
    ) -> *mut crate::bindings::hap::Mixins::CurveMixinT_RouteNode;
pub type CurveMixinT_RouteNode_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type CurveMixinT_RouteNode_vOnInstall = unsafe extern "C" fn() -> bool;
pub type CurveMixinT_RouteNode_vOnUninstall = unsafe extern "C" fn();
pub type CurveMixinT_RouteNode_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::Mixins::CurveMixinT_RouteNode,
    crate::bindings::lib::TypeId,
) -> bool;
pub type DocumentArchive_readStringToken =
    unsafe extern "C" fn(*mut crate::bindings::hap::detail::DocumentArchiveZ, *mut ()) -> bool;
pub type DocumentArchive_stub =
    unsafe extern "C" fn(*mut crate::bindings::hap::detail::DocumentArchiveZ) -> bool;
pub type EffectControllerMakeFn =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::EffectObjectPool,
    ) -> *mut crate::bindings::Effect::ControllerNormalImpl;
pub type Em0030Parts_vIsAlive = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Em0030Parts,
) -> crate::bindings::BOOL;
pub type Em1050_vSlot0x6d8 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em1050);
pub type Em1050_vTerminateWithTimer =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em1050);
pub type Em3000_vCalcAndApplyPartDamage = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::Em3000,
    i32,
    *mut crate::bindings::cModel::cDmgHitWk,
) -> u32;
pub type Em8800Parts_vOnStateEvent =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Em8800Parts, i32);
pub type Em9000Parts_vIsPartAlive = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Em9000Parts,
) -> crate::bindings::BOOL;
pub type EmBaseManager_vAddExpToControlled = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    i32,
);
pub type EmBaseManager_vAddExpToHijacked = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    i32,
);
pub type EmBaseManager_vAnyEnemyAggressive = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> i32;
pub type EmBaseManager_vAnyEnemyInBattle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> i32;
pub type EmBaseManager_vAnyHijackedFlagged_0x2ad24 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> i32;
pub type EmBaseManager_vClearBoosted =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement);
pub type EmBaseManager_vClearControlledEnemy =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement);
pub type EmBaseManager_vCountHijackedEm1080 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> i32;
pub type EmBaseManager_vCountHijackedNotEm1080 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> i32;
pub type EmBaseManager_vFindNearestAlive =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
        *mut crate::bindings::Hw::cVec3,
        i32,
    ) -> *mut crate::bindings::cModel::Behavior::EmBase::EmBase;
pub type EmBaseManager_vFindNearestHostile =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
        *mut crate::bindings::Hw::cVec3,
        i32,
    ) -> *mut crate::bindings::cModel::Behavior::EmBase::EmBase;
pub type EmBaseManager_vFindNearestLockonCandidate =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
        *mut crate::bindings::Hw::cVec3,
        i32,
    ) -> *mut crate::bindings::cModel::Behavior::EmBase::EmBase;
pub type EmBaseManager_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
        u64,
    )
        -> *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement;
pub type EmBaseManager_vGetAllEnemies = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> *mut crate::generics::StaticArray<
    crate::bindings::cModel::Entity::EntityHandle,
    256,
>;
pub type EmBaseManager_vGetBoosted = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> *mut crate::generics::StaticArray<
    crate::bindings::cModel::Entity::EntityHandle,
    256,
>;
pub type EmBaseManager_vGetControlledEnemy =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    ) -> *mut crate::bindings::cModel::Behavior::EmBase::EmBase;
pub type EmBaseManager_vGetControlledEnemy2 =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    ) -> *mut crate::bindings::cModel::Behavior::EmBase::EmBase;
pub type EmBaseManager_vGetEnemyCount = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> i32;
pub type EmBaseManager_vGetHijacked = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> *mut crate::generics::StaticArray<
    crate::bindings::cModel::Entity::EntityHandle,
    256,
>;
pub type EmBaseManager_vGetHostileEnemies =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    ) -> *mut crate::generics::StaticArray<
        crate::bindings::cModel::Entity::EntityHandle,
        256,
    >;
pub type EmBaseManager_vGetLockonCandidates =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    ) -> *mut crate::generics::StaticArray<
        crate::bindings::cModel::Entity::EntityHandle,
        256,
    >;
pub type EmBaseManager_vHasControlledEnemy = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> i32;
pub type EmBaseManager_vHasControlledEnemyEntity = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::Entity,
) -> i32;
pub type EmBaseManager_vHasControlledEnemyHandle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Entity::EntityHandle,
) -> i32;
pub type EmBaseManager_vIsBoosted = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> i32;
pub type EmBaseManager_vIsBoostedEntity = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::Entity,
) -> i32;
pub type EmBaseManager_vIsBoostedHandle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Entity::EntityHandle,
) -> i32;
pub type EmBaseManager_vIsCounter0x1508Positive = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> i32;
pub type EmBaseManager_vIsHijacked = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> i32;
pub type EmBaseManager_vIsHijackedEntity = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::Entity,
) -> i32;
pub type EmBaseManager_vIsHijackedHandle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Entity::EntityHandle,
) -> i32;
pub type EmBaseManager_vIsRandomAttackReady = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> i32;
pub type EmBaseManager_vIsRegistered = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> i32;
pub type EmBaseManager_vIsRegisteredEntity = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::Entity,
) -> i32;
pub type EmBaseManager_vIsRegisteredHandle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Entity::EntityHandle,
) -> i32;
pub type EmBaseManager_vKillOldestHijacked =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement);
pub type EmBaseManager_vPurgeAndTickTimers =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement);
pub type EmBaseManager_vRebuildTargetLists =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement);
pub type EmBaseManager_vRegisterBoosted = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
);
pub type EmBaseManager_vRegisterEnemy = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
);
pub type EmBaseManager_vRegisterHijacked = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
);
pub type EmBaseManager_vRerollRandomAttackCooldown =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement);
pub type EmBaseManager_vSetControlledEnemy = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
);
pub type EmBaseManager_vSetLockonCandidateRadius = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    f32,
);
pub type EmBaseManager_vTerminateHijacked = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
    i32,
);
pub type EmBase_vActivate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vAppearStateLogic =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vAppearStateMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vApplyDamage = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    u32,
    *mut crate::bindings::cModel::cDmgHitWk,
) -> u32;
pub type EmBase_vApplyHackingDamage =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase, i32);
pub type EmBase_vApplyShieldDamage = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    *mut crate::bindings::cModel::cDmgHitWk,
    i32,
);
pub type EmBase_vCallEnemy =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vCanApplyFlashBombEffect = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vCanApplyNetEffect = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vCanApplyVoltEffect = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vCanBeHacked = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vCanDespawn = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vCanDodge = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vCanEnterNoticeState = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vCanEnterNoticeState_maybe =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> i32;
pub type EmBase_vCustomStateLogic =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vCustomStateMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vDeactivate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vDespawnCheck_maybe =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> i32;
pub type EmBase_vDestroyChildEntities =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vDodgeStateLogic =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vDodgeStateMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vEmitSoundAtPos = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    *mut crate::c_str,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
    crate::bindings::cModel::Behavior::SoundEventFlags,
) -> u32;
pub type EmBase_vGetAttackRange =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> f32;
pub type EmBase_vGetAttackRange_maybe =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> f32;
pub type EmBase_vGetFloat_0x2c180 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> f32;
pub type EmBase_vGetHackingCharge =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> f32;
pub type EmBase_vGetHackingRangeWeight =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> f32;
pub type EmBase_vGetViewerCounterCurrent =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> i32;
pub type EmBase_vGetViewerCounterTotal =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> i32;
pub type EmBase_vGetViewerViewDistance =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> f32;
pub type EmBase_vHackingFlag_0x530 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vHasHackingChargeOverride = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vInitDamageWork =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vInitLockOn =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vIsActionLocked = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vIsAggressive = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vIsAttackAllowed = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    i32,
) -> crate::bindings::BOOL;
pub type EmBase_vIsInBattle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vIsShieldSprintState = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vNeutralTargetHook_maybe =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> i32;
pub type EmBase_vOnCrcSignal =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase, u32) -> bool;
pub type EmBase_vOnDamage = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    i32,
    *mut crate::bindings::cModel::cDmgHitWk,
    f32,
) -> u32;
pub type EmBase_vOnDamageApplied = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    *mut crate::bindings::cModel::cDmgHitWk,
    u32,
);
pub type EmBase_vOnEnterAnimationState = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    crate::bindings::app::Enums::AnimationState,
);
pub type EmBase_vOnHijacked =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vOnHitPreCheck = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    *mut crate::bindings::cModel::cDmgHitWk,
) -> crate::bindings::BOOL;
pub type EmBase_vOnLeaveAnimationState = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    crate::bindings::app::Enums::AnimationState,
);
pub type EmBase_vOnState8eHook = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vPostStateUpdate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vPreUpdateHook =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vProcessDamageHits = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vSetChildEntityParam =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase, f32);
pub type EmBase_vSetDieRtn =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vSetTargetIcon =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vSpawnEquipment =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vState0x7bLogic =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vState0x7bMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vState0x7cLogic =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vState0x7cMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vState0x8eHook_maybe =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase) -> i32;
pub type EmBase_vState0x9fLogic =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vState0x9fMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vStunStateLogic =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vStunStateMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vTryAttack = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vTryDodge = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    *mut crate::bindings::cModel::cDmgHitWk,
) -> crate::bindings::BOOL;
pub type EmBase_vTryPartnerAction = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vTrySpecialAction = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
) -> crate::bindings::BOOL;
pub type EmBase_vUpdateAttackFlags =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vUpdateCameraAlpha =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vUpdateLockonAimAngle =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vUpdateLookAt =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vUpdateShieldPartFlag =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vUpdateStateLogic =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vUpdateStateMotion =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EmBase_vUpdateWeaponActiveFlags =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type EnlightenMeshDrawCallback = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Graphics::cGraphicsRenderContext,
    *mut crate::bindings::cModel::cModelWork::cEnlightenMeshDraw,
    *mut (),
);
pub type EntityCollectionMixin_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::EntityCollectionMixin,
        u32,
    ) -> *mut crate::bindings::hap::EntityCollectionMixin;
pub type EntityCollectionMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type EntityCollectionMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type EntityCollectionMixin_vOnUninstall = unsafe extern "C" fn();
pub type EntityCollectionMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::EntityCollectionMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type EntityGet_for_each =
    unsafe extern "C" fn(*mut crate::bindings::app::EntityGet, *mut ()) -> bool;
pub type EntityGet_get_entity =
    unsafe extern "C" fn(
        *mut crate::bindings::app::EntityGet,
        *mut (),
    ) -> *mut crate::bindings::cModel::Behavior::Entity;
pub type EntityGet_get_location = unsafe extern "C" fn(
    *mut crate::bindings::app::EntityGet,
    *mut crate::bindings::Math::cVec4,
    *mut (),
) -> bool;
pub type EntityGet_get_obj_id = unsafe extern "C" fn(
    *mut crate::bindings::app::EntityGet,
    *mut (),
) -> crate::bindings::app::Enums::eObj;
pub type EntityGet_set_suspend =
    unsafe extern "C" fn(*mut crate::bindings::app::EntityGet, bool, *mut ()) -> bool;
pub type EntityGet_set_suspend_by_name =
    unsafe extern "C" fn(*mut crate::bindings::app::EntityGet, *mut crate::c_str, bool);
pub type EntityGet_vFree = unsafe extern "C" fn(
    *mut crate::bindings::app::EntityGet,
    u32,
) -> *mut crate::bindings::app::EntityGet;
pub type EntityGet_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type EntityGet_vOnInstall = unsafe extern "C" fn() -> bool;
pub type EntityGet_vOnUninstall = unsafe extern "C" fn();
pub type EntityGet_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::app::EntityGet,
    crate::bindings::lib::TypeId,
) -> bool;
pub type EntityLayoutsMixin_vFree = unsafe extern "C" fn (* mut crate :: bindings :: hap :: Actions :: Mixins :: EntityLayout :: EntityLayoutsMixin , u32) -> * mut crate :: bindings :: hap :: Actions :: Mixins :: EntityLayout :: EntityLayoutsMixin ;
pub type EntityLayoutsMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type EntityLayoutsMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type EntityLayoutsMixin_vOnUninstall = unsafe extern "C" fn();
pub type EntityLayoutsMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::Actions::Mixins::EntityLayout::EntityLayoutsMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type EspLightRegisterFn = unsafe extern "C" fn(*mut crate::bindings::Effect::EspEntry);
pub type Et0022_vUpdateAttackPattern =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::Et0022);
pub type EventDataHolder_vClear = unsafe extern "C" fn(*mut crate::bindings::Event::DataHolderBase);
pub type EventDataHolder_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Event::DataHolderBase,
        u32,
    ) -> *mut crate::bindings::Event::DataHolderBase;
pub type EventDataHolder_vGetVersion =
    unsafe extern "C" fn(*mut crate::bindings::Event::DataHolderBase, *mut ()) -> i32;
pub type EventDataHolder_vInit = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    *mut (),
) -> crate::bindings::BOOL;
pub type EventDataHolder_vIntBool =
    unsafe extern "C" fn(*mut crate::bindings::Event::DataHolderBase, i32) -> crate::bindings::BOOL;
pub type EventDataHolder_vParse = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    *mut (),
) -> crate::bindings::BOOL;
pub type EventDataHolder_vPtrBool = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    *mut (),
) -> crate::bindings::BOOL;
pub type EventDataHolder_vRemoveSeq = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    i32,
    i32,
) -> crate::bindings::BOOL;
pub type EventDataHolder_vResizeCut = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    i32,
    i32,
    i32,
) -> crate::bindings::BOOL;
pub type EventRead_v11 =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit, *mut ()) -> i32;
pub type EventRead_v12 =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit, *mut ()) -> crate::bindings::BOOL;
pub type EventRead_v13 = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
    i32,
    i32,
    i32,
) -> crate::bindings::BOOL;
pub type EventRead_v9 =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit, i32, i32) -> crate::bindings::BOOL;
pub type EventRead_vBool1 = unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit) -> bool;
pub type EventRead_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
    u32,
) -> *mut crate::bindings::Event::ReadUnit;
pub type EventRead_vGetName =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit, *mut crate::c_str, u32);
pub type EventRead_vGetSceneData = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
) -> *mut crate::bindings::Event::DataId;
pub type EventRead_vInit = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
    *mut crate::bindings::Event::DataId,
    u32,
    i32,
) -> bool;
pub type EventRead_vIsReleasing =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit) -> crate::bindings::BOOL;
pub type EventRead_vVoid = unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit);
pub type ExBezierPath_vAdvance = unsafe extern "C" fn(
    *mut crate::bindings::cModel::BehaviorEx::ExBezierPath,
    f32,
) -> crate::bindings::BOOL;
pub type ExBezierPath_vAdvanceSpeed = unsafe extern "C" fn(
    *mut crate::bindings::cModel::BehaviorEx::ExBezierPath,
    f32,
    f32,
) -> crate::bindings::BOOL;
pub type FDD_v25ce70 = unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceDx11);
pub type FDD_v25ce90 = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    crate::bindings::undefined8,
);
pub type FDD_v25cea0 = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::RenderTarget::cRenderTargetImpl,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    crate::bindings::undefined8,
);
pub type FDD_v25d060 = unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceDx11);
pub type FDD_v25d080 = unsafe extern "C" fn();
pub type FDD_v25d090 = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::cVertexBufferImpl,
    *mut crate::bindings::Hw::Graphics::cVertexBufferResourceDesc,
);
pub type FDD_v25d290 = unsafe extern "C" fn();
pub type FDD_v25d3a0 = unsafe extern "C" fn();
pub type FDD_v25d3b0 = unsafe extern "C" fn();
pub type FDD_v25d3c0 = unsafe extern "C" fn();
pub type FDD_v25d4a0 = unsafe extern "C" fn();
pub type FDD_v25d4b0 = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
    i64,
    *mut crate::bindings::Hw::cHeapInfo,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSetDesc,
) -> crate::bindings::BOOL;
pub type FDD_v25d4c0 = unsafe extern "C" fn();
pub type FDD_v25d4e0 = unsafe extern "C" fn();
pub type FDD_v25d7f0 = unsafe extern "C" fn();
pub type FDD_vBuildContentTextureFromDds = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    *mut crate::bindings::Hw::Texture::Request::TextureLoadRequest,
) -> i32;
pub type FDD_vCreateBlendState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::BlendState::cBlendStateImpl,
    *mut crate::bindings::Hw::Graphics::cBlendStateDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateBlitResources = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cBlitShaderBlobs,
) -> crate::bindings::BOOL;
pub type FDD_vCreateBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::cModel::cModelWork::cConstantBufferImpl,
    *mut (),
    u64,
) -> crate::bindings::BOOL;
pub type FDD_vCreateComputeBufferSet = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
    i64,
    *mut crate::bindings::Hw::cHeapInfo,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSetDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateComputeContext = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cComputeContextManager,
    *mut crate::bindings::Hw::Graphics::cComputeContextDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateComputeShader = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut *mut crate::ID3D11ComputeShader,
    *mut (),
    u64,
) -> crate::bindings::BOOL;
pub type FDD_vCreateConstantBufferStorage = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::cModel::cModelWork::cConstantBufferImpl,
    u32,
    i32,
) -> crate::bindings::BOOL;
pub type FDD_vCreateDepthStencilState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::DepthStencilState::cDepthStencilStateImpl,
    *mut crate::bindings::Hw::Graphics::cDepthStencilStateDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateDepthSurface = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceImpl,
    *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceRequest,
) -> crate::bindings::BOOL;
pub type FDD_vCreateDynamicIndexBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
    u32,
    u32,
) -> crate::bindings::BOOL;
pub type FDD_vCreateDynamicVertexBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::cVertexBufferImpl,
    u32,
) -> crate::bindings::BOOL;
pub type FDD_vCreateIndexBufferWithData = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
    *mut (),
    u32,
    u32,
) -> crate::bindings::BOOL;
pub type FDD_vCreateIndirectArgsBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
    *mut crate::bindings::Hw::cHeapInfo,
    *mut crate::bindings::Effect::cIndirectArgsDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateInputLayout = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::cVertexLayoutImpl,
    *mut crate::bindings::Hw::Graphics::cVertexElementDesc,
    u32,
    *mut crate::bindings::Hw::Graphics::cShaderObject,
) -> crate::bindings::BOOL;
pub type FDD_vCreateOcclusionQuery = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cOcclusionQueryImpl,
) -> crate::bindings::BOOL;
pub type FDD_vCreateOffscreenRenderTarget = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cSecondaryDisplayTarget,
    crate::HWND,
    *mut crate::bindings::Hw::Graphics::cOffscreenTargetSize,
) -> crate::bindings::BOOL;
pub type FDD_vCreatePixelShader = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cShaderObject,
    *mut (),
    u64,
) -> crate::bindings::BOOL;
pub type FDD_vCreateRasterizerState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::RasterizeState::cRasterizeStateImpl,
    *mut crate::bindings::Hw::Graphics::cRasterizerStateDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateRenderTargetTexture = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::RenderTarget::cRenderTargetImpl,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    *mut crate::bindings::Hw::Graphics::RenderTargetTexConf,
) -> i32;
pub type FDD_vCreateRwBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
    *mut crate::bindings::Hw::Graphics::cRwBufferDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateSamplerState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cSamplerStateImpl,
    *mut crate::bindings::Hw::Graphics::cSamplerStateDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateSrvForDepthStencil = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceImpl,
) -> crate::bindings::BOOL;
pub type FDD_vCreateTexture2D = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceImpl,
    *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceRequest,
) -> crate::bindings::BOOL;
pub type FDD_vCreateTextureResource = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    *mut crate::bindings::Hw::Texture::Request::TextureDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateTextureWithSrv = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    *mut crate::bindings::Hw::Graphics::GraphicsVBConfig,
) -> crate::bindings::BOOL;
pub type FDD_vCreateVertexBufferResource = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::cVertexBufferImpl,
    *mut crate::bindings::Hw::Graphics::cVertexBufferResourceDesc,
) -> crate::bindings::BOOL;
pub type FDD_vCreateVertexBufferWithData = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::cVertexBufferImpl,
    *mut (),
    *mut crate::bindings::Hw::cVertexLayoutImpl,
    u32,
    u32,
) -> crate::bindings::BOOL;
pub type FDD_vCreateVertexShader = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cShaderObject,
    *mut crate::bindings::Hw::Graphics::cShaderBytecodeDesc,
) -> crate::bindings::BOOL;
pub type FDD_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    u32,
) -> *mut crate::bindings::Hw::cGraphicDeviceDx11;
pub type FDD_vGetActiveGpuAndMonitor = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cGpuMonitorSelection,
);
pub type FDD_vGetActiveMonitorResolution = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::ResolutionInfo,
);
pub type FDD_vGetCurrentGpuAndMonitor = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cGpuMonitorSelection,
);
pub type FDD_vGetDisplayMode = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
) -> crate::bindings::Hw::eDisplayMode;
pub type FDD_vGetMonitorRect = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::RECT,
) -> *mut crate::RECT;
pub type FDD_vGetRefreshRate =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceDx11) -> f32;
pub type FDD_vGetVideoCard =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::cGraphicDeviceDx11,
        i32,
    ) -> *mut crate::bindings::Hw::Graphics::PrivateVideoCardArray;
pub type FDD_vGetVideoCardCount =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceDx11) -> i32;
pub type FDD_vInit = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::cModel::cModelWork::cDisplayImpl,
    crate::HWND,
    *mut crate::bindings::Hw::Graphics::cGraphicsInitConfig,
) -> crate::bindings::BOOL;
pub type FDD_vIsFullscreenNotAcquired =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceWinBase) -> crate::bindings::BOOL;
pub type FDD_vIsMsaaLevelSupported = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    i32,
) -> crate::bindings::BOOL;
pub type FDD_vNop0 = unsafe extern "C" fn() -> i32;
pub type FDD_vNop1 = unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceWinBase) -> i32;
pub type FDD_vNop1b =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceDx11, *mut *mut ()) -> i32;
pub type FDD_vNop1c =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceDx11, *mut *mut ()) -> i32;
pub type FDD_vNop1d = unsafe extern "C" fn() -> i32;
pub type FDD_vNop1e = unsafe extern "C" fn() -> i32;
pub type FDD_vNop1f = unsafe extern "C" fn() -> i32;
pub type FDD_vNopDebug = unsafe extern "C" fn();
pub type FDD_vPresent = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::cModel::cModelWork::cGraphics,
    *mut i32,
    *mut crate::bindings::cModel::cModelWork::cDisplayImpl,
) -> i32;
pub type FDD_vPresentSecondaryDisplay = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cSecondaryDisplayTarget,
);
pub type FDD_vReturns4 = unsafe extern "C" fn() -> u32;
pub type FDD_vSetCurrentGpuAndMonitor = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicDeviceDx11,
    *mut crate::bindings::Hw::Graphics::cGpuMonitorSelection,
) -> i32;
pub type FDD_vShutdown = unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicDeviceDx11);
pub type FDOT_vFree = unsafe extern "C" fn(*mut crate::bindings::Hw::cOtManager, u8);
pub type FDOT_vIsSlotSkipped =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cOtManager, u8, u8) -> i32;
pub type FD_AllocatorProxy_vAlloc = unsafe extern "C" fn(
    *mut crate::bindings::cModel::BehaviorEx::AllocatorProxy_CoreByHeap,
    u64,
) -> *mut ();
pub type FD_AllocatorProxy_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::BehaviorEx::AllocatorProxy_CoreByHeap,
        u32,
    )
        -> *mut crate::bindings::cModel::BehaviorEx::AllocatorProxy_CoreByHeap;
pub type FD_AllocatorProxy_vFreeMem = unsafe extern "C" fn(
    *mut crate::bindings::cModel::BehaviorEx::AllocatorProxy_CoreByHeap,
    *mut (),
);
pub type FD_BaseWorker_IsWorkerThreadRunning = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManagerWorker,
) -> bool;
pub type FD_BaseWorker_RemoveDynamicObject = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManagerWorker,
    *mut crate::bindings::Effect::Enlighten::Manager::EnlightenRemoveDynamicObjectArg,
);
pub type FD_BaseWorker_UpdateLight = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManagerWorker,
    *mut (),
);
pub type FD_BehaviorExtension_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::BehaviorEx::BehaviorExtension,
        u32,
    ) -> *mut crate::bindings::cModel::BehaviorEx::BehaviorExtension;
pub type FD_BehaviorExtension_vGetTypeId = unsafe extern "C" fn(
    *mut crate::bindings::cModel::BehaviorEx::BehaviorExtension,
) -> crate::bindings::lib::TypeId;
pub type FD_BehaviorExtension_vGetTypeIds = unsafe extern "C" fn(
    *mut crate::bindings::cModel::BehaviorEx::BehaviorExtension,
    *mut crate::generics::StaticArray<
        crate::generics::pair<
            crate::bindings::lib::TypeId,
            *mut crate::bindings::cModel::BehaviorEx::BehaviorExtension,
        >,
        16,
    >,
) -> bool;
pub type FD_BehaviorExtension_vIsTypeId = unsafe extern "C" fn(
    *mut crate::bindings::cModel::BehaviorEx::BehaviorExtension,
    crate::bindings::lib::TypeId,
) -> bool;
pub type FD_BehaviorExtension_vOnAttach =
    unsafe extern "C" fn(*mut crate::bindings::cModel::BehaviorEx::BehaviorExtension) -> bool;
pub type FD_BehaviorExtension_vOnDetach =
    unsafe extern "C" fn(*mut crate::bindings::cModel::BehaviorEx::BehaviorExtension);
pub type FD_ComputeCtx_Always1 = unsafe extern "C" fn() -> i32;
pub type FD_ComputeCtx_nullsub = unsafe extern "C" fn();
pub type FD_ComputeCtx_slot2_Always1 =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11) -> i32;
pub type FD_ComputeCtx_slot3_nullsub =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11);
pub type FD_ComputeCtx_slot4_Always1 =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11) -> i32;
pub type FD_ComputeCtx_vClearBufferSetUnorderedAccessView = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
    u32,
) -> i32;
pub type FD_ComputeCtx_vClearShaderResource =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11, u32) -> i32;
pub type FD_ComputeCtx_vClearUnorderedAccessViewSlot =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11, u32) -> i32;
pub type FD_ComputeCtx_vCopyBufferSet = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
) -> i32;
pub type FD_ComputeCtx_vCopyBufferStructureCount = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
    u32,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
) -> i32;
pub type FD_ComputeCtx_vCopyIndirectArgs = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
) -> i32;
pub type FD_ComputeCtx_vCopyResource = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Hw::Graphics::cComputeContextRecord,
    u32,
) -> i32;
pub type FD_ComputeCtx_vCopyTextureStructureCount = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
    u32,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
) -> i32;
pub type FD_ComputeCtx_vDispatch = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Hw::Graphics::cComputeDispatchParams,
) -> i32;
pub type FD_ComputeCtx_vDispatchIndirect = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Hw::Graphics::cComputeDispatchIndirectParams,
) -> i32;
pub type FD_ComputeCtx_vEnableCompute =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11) -> i32;
pub type FD_ComputeCtx_vFlush =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11);
pub type FD_ComputeCtx_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
        u32,
    ) -> *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11;
pub type FD_ComputeCtx_vMapBufferSetStaging = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut *mut (),
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
) -> i32;
pub type FD_ComputeCtx_vMapIndirectArgsStaging = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut *mut (),
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
) -> i32;
pub type FD_ComputeCtx_vReleaseDeviceContext =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11);
pub type FD_ComputeCtx_vSetBackBufferUnorderedAccessView =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11, u32) -> i32;
pub type FD_ComputeCtx_vSetBufferShaderResource = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
) -> i32;
pub type FD_ComputeCtx_vSetBufferUnorderedAccessView = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
) -> i32;
pub type FD_ComputeCtx_vSetComputeShader = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut *mut crate::bindings::Hw::Graphics::cComputeShaderCell,
) -> i32;
pub type FD_ComputeCtx_vSetConstantBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::cModel::cModelWork::cConstantBufferImpl,
) -> i32;
pub type FD_ComputeCtx_vSetDisplayTextureShaderResource =
    unsafe extern "C" fn(*mut crate::bindings::Hw::ComputeContext::cComputeContextDx11, u32) -> i32;
pub type FD_ComputeCtx_vSetShaderResource = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
) -> i32;
pub type FD_ComputeCtx_vSetShaderResourceFromView = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Hw::cVertexBufferImpl,
) -> i32;
pub type FD_ComputeCtx_vSetStructuredShaderResource = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
) -> i32;
pub type FD_ComputeCtx_vSetStructuredUnorderedAccessView = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
) -> i32;
pub type FD_ComputeCtx_vSetUnorderedAccessView = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
) -> i32;
pub type FD_ComputeCtx_vSetUnorderedAccessViewFromView = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Hw::cVertexBufferImpl,
) -> i32;
pub type FD_ComputeCtx_vUnmapBufferSetStaging = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
) -> i32;
pub type FD_ComputeCtx_vUnmapIndirectArgsStaging = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
) -> i32;
pub type FD_ComputeCtx_vUpdateAndSetShaderResource = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
) -> i32;
pub type FD_ComputeCtx_vUpdateAndSetUnorderedAccessView = unsafe extern "C" fn(
    *mut crate::bindings::Hw::ComputeContext::cComputeContextDx11,
    u32,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
) -> i32;
pub type FD_D3DCtx_AddRef = unsafe extern "C" fn(crate::ID3D11DeviceContext) -> u32;
pub type FD_D3DCtx_Begin = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut ());
pub type FD_D3DCtx_CSGetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_CSGetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_CSGetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut *mut (), *mut ());
pub type FD_D3DCtx_CSGetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_CSGetUnorderedAccessViews =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_CSSetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_CSSetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_CSSetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut (), u32);
pub type FD_D3DCtx_CSSetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_CSSetUnorderedAccessViews =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut (), *mut ());
pub type FD_D3DCtx_ClearDepthStencilView =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32, f32, u8);
pub type FD_D3DCtx_ClearRenderTargetView =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut ());
pub type FD_D3DCtx_ClearState = unsafe extern "C" fn(crate::ID3D11DeviceContext);
pub type FD_D3DCtx_ClearUnorderedAccessViewFloat =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut ());
pub type FD_D3DCtx_ClearUnorderedAccessViewUint =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut ());
pub type FD_D3DCtx_CopyResource =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut ());
pub type FD_D3DCtx_CopyStructureCount =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32, *mut ());
pub type FD_D3DCtx_CopySubresourceRegion = unsafe extern "C" fn(
    crate::ID3D11DeviceContext,
    *mut (),
    u32,
    u32,
    u32,
    u32,
    *mut (),
    u32,
    *mut (),
);
pub type FD_D3DCtx_DSGetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_DSGetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_DSGetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut *mut (), *mut ());
pub type FD_D3DCtx_DSGetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_DSSetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_DSSetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_DSSetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut (), u32);
pub type FD_D3DCtx_DSSetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_Dispatch = unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, u32);
pub type FD_D3DCtx_DispatchIndirect =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32);
pub type FD_D3DCtx_Draw = unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32);
pub type FD_D3DCtx_DrawAuto = unsafe extern "C" fn(crate::ID3D11DeviceContext);
pub type FD_D3DCtx_DrawIndexed = unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, i32);
pub type FD_D3DCtx_DrawIndexedInstanced =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, u32, i32, u32);
pub type FD_D3DCtx_DrawIndexedInstancedIndirect =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32);
pub type FD_D3DCtx_DrawInstanced =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, u32, u32);
pub type FD_D3DCtx_DrawInstancedIndirect =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32);
pub type FD_D3DCtx_End = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut ());
pub type FD_D3DCtx_ExecuteCommandList =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), i32);
pub type FD_D3DCtx_FinishCommandList =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, i32, *mut *mut ()) -> i32;
pub type FD_D3DCtx_Flush = unsafe extern "C" fn(crate::ID3D11DeviceContext);
pub type FD_D3DCtx_GSGetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_GSGetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_GSGetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut *mut (), *mut ());
pub type FD_D3DCtx_GSGetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_GSSetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_GSSetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_GSSetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut (), u32);
pub type FD_D3DCtx_GSSetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_GenerateMips = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut ());
pub type FD_D3DCtx_GetContextFlags = unsafe extern "C" fn(crate::ID3D11DeviceContext) -> u32;
pub type FD_D3DCtx_GetData =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut (), u32, u32) -> i32;
pub type FD_D3DCtx_GetDevice = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut ());
pub type FD_D3DCtx_GetPredication =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut ());
pub type FD_D3DCtx_GetPrivateData = unsafe extern "C" fn(crate::ID3D11DeviceContext) -> i32;
pub type FD_D3DCtx_GetResourceMinLOD =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut ()) -> f32;
pub type FD_D3DCtx_GetType = unsafe extern "C" fn(crate::ID3D11DeviceContext) -> u32;
pub type FD_D3DCtx_HSGetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_HSGetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_HSGetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut *mut (), *mut ());
pub type FD_D3DCtx_HSGetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_HSSetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_HSSetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_HSSetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut (), u32);
pub type FD_D3DCtx_HSSetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_IAGetIndexBuffer =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut (), *mut ());
pub type FD_D3DCtx_IAGetInputLayout =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut ());
pub type FD_D3DCtx_IAGetPrimitiveTopology =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut ());
pub type FD_D3DCtx_IAGetVertexBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut (), *mut (), *mut ());
pub type FD_D3DCtx_IASetIndexBuffer =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32, u32);
pub type FD_D3DCtx_IASetInputLayout = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut ());
pub type FD_D3DCtx_IASetPrimitiveTopology = unsafe extern "C" fn(crate::ID3D11DeviceContext, u32);
pub type FD_D3DCtx_IASetVertexBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut (), *mut (), *mut ());
pub type FD_D3DCtx_Map =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32, u32, u32, *mut ()) -> i32;
pub type FD_D3DCtx_OMGetBlendState =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut (), *mut ());
pub type FD_D3DCtx_OMGetDepthStencilState =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut ());
pub type FD_D3DCtx_OMGetRenderTargets =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, *mut *mut (), *mut *mut ());
pub type FD_D3DCtx_OMGetRenderTargetsAndUnorderedAccessViews = unsafe extern "C" fn(
    crate::ID3D11DeviceContext,
    u32,
    *mut *mut (),
    *mut *mut (),
    u32,
    u32,
    *mut *mut (),
);
pub type FD_D3DCtx_OMSetBlendState =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut (), u32);
pub type FD_D3DCtx_OMSetDepthStencilState =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32);
pub type FD_D3DCtx_OMSetRenderTargets =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, *mut (), *mut ());
pub type FD_D3DCtx_OMSetRenderTargetsAndUnorderedAccessViews = unsafe extern "C" fn(
    crate::ID3D11DeviceContext,
    u32,
    *mut (),
    *mut (),
    u32,
    u32,
    *mut (),
    *mut (),
);
pub type FD_D3DCtx_PSGetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_PSGetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_PSGetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut *mut (), *mut ());
pub type FD_D3DCtx_PSGetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_PSSetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_PSSetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_PSSetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut (), u32);
pub type FD_D3DCtx_PSSetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_QueryInterface =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DCtx_RSGetScissorRects =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut ());
pub type FD_D3DCtx_RSGetState = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut ());
pub type FD_D3DCtx_RSGetViewports =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut ());
pub type FD_D3DCtx_RSSetScissorRects =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, *mut ());
pub type FD_D3DCtx_RSSetState = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut ());
pub type FD_D3DCtx_RSSetViewports = unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, *mut ());
pub type FD_D3DCtx_Release = unsafe extern "C" fn(crate::ID3D11DeviceContext) -> u32;
pub type FD_D3DCtx_ResolveSubresource =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32, *mut (), u32, u32);
pub type FD_D3DCtx_SOGetTargets =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, *mut *mut ());
pub type FD_D3DCtx_SOSetTargets =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, *mut (), *mut ());
pub type FD_D3DCtx_SetPredication = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), i32);
pub type FD_D3DCtx_SetPrivateData = unsafe extern "C" fn(crate::ID3D11DeviceContext) -> i32;
pub type FD_D3DCtx_SetPrivateDataInterface =
    unsafe extern "C" fn(crate::ID3D11DeviceContext) -> i32;
pub type FD_D3DCtx_SetResourceMinLOD =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), f32);
pub type FD_D3DCtx_Unmap = unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32);
pub type FD_D3DCtx_UpdateSubresource =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), u32, *mut (), *mut (), u32, u32);
pub type FD_D3DCtx_VSGetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_VSGetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_VSGetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut *mut (), *mut *mut (), *mut ());
pub type FD_D3DCtx_VSGetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut *mut ());
pub type FD_D3DCtx_VSSetConstantBuffers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_VSSetSamplers =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DCtx_VSSetShader =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, *mut (), *mut (), u32);
pub type FD_D3DCtx_VSSetShaderResources =
    unsafe extern "C" fn(crate::ID3D11DeviceContext, u32, u32, *mut ());
pub type FD_D3DDev_AddRef = unsafe extern "C" fn(crate::ID3D11Device) -> u32;
pub type FD_D3DDev_CheckCounter = unsafe extern "C" fn(crate::ID3D11Device) -> i32;
pub type FD_D3DDev_CheckCounterInfo = unsafe extern "C" fn(crate::ID3D11Device, *mut ());
pub type FD_D3DDev_CheckFeatureSupport =
    unsafe extern "C" fn(crate::ID3D11Device, u32, *mut (), u32) -> i32;
pub type FD_D3DDev_CheckFormatSupport =
    unsafe extern "C" fn(crate::ID3D11Device, u32, *mut ()) -> i32;
pub type FD_D3DDev_CheckMultisampleQualityLevels =
    unsafe extern "C" fn(crate::ID3D11Device, u32, u32, *mut ()) -> i32;
pub type FD_D3DDev_CreateBlendState =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateBuffer = unsafe extern "C" fn(
    crate::ID3D11Device,
    *mut crate::D3D11_BUFFER_DESC,
    *mut crate::D3D11_SUBRESOURCE_DATA,
    *mut crate::ID3D11Buffer,
) -> i32;
pub type FD_D3DDev_CreateClassLinkage =
    unsafe extern "C" fn(crate::ID3D11Device, *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateComputeShader =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), u64, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateCounter =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateDeferredContext =
    unsafe extern "C" fn(crate::ID3D11Device, u32, *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateDepthStencilState =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateDepthStencilView =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateDomainShader =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), u64, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateGeometryShader =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), u64, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateGeometryShaderWithStreamOutput =
    unsafe extern "C" fn(crate::ID3D11Device) -> i32;
pub type FD_D3DDev_CreateHullShader =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), u64, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateInputLayout =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), u32, *mut (), u64, *mut *mut ()) -> i32;
pub type FD_D3DDev_CreatePixelShader =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), u64, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreatePredicate =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateQuery =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateRasterizerState =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateRenderTargetView = unsafe extern "C" fn(
    crate::ID3D11Device,
    crate::ID3D11Resource,
    *mut crate::D3D11_RENDER_TARGET_VIEW_DESC,
    *mut crate::ID3D11RenderTargetView,
) -> i32;
pub type FD_D3DDev_CreateSamplerState =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateShaderResourceView = unsafe extern "C" fn(
    crate::ID3D11Device,
    crate::ID3D11Resource,
    *mut crate::D3D11_SHADER_RESOURCE_VIEW_DESC,
    *mut crate::ID3D11ShaderResourceView,
) -> i32;
pub type FD_D3DDev_CreateTexture1D =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateTexture2D =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateTexture3D =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_CreateUnorderedAccessView = unsafe extern "C" fn(
    crate::ID3D11Device,
    crate::ID3D11Resource,
    *mut crate::D3D11_UNORDERED_ACCESS_VIEW_DESC,
    *mut crate::ID3D11UnorderedAccessView,
) -> i32;
pub type FD_D3DDev_CreateVertexShader =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), u64, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_GetCreationFlags = unsafe extern "C" fn(crate::ID3D11Device) -> u32;
pub type FD_D3DDev_GetDeviceRemovedReason = unsafe extern "C" fn(crate::ID3D11Device) -> i32;
pub type FD_D3DDev_GetExceptionMode = unsafe extern "C" fn(crate::ID3D11Device) -> u32;
pub type FD_D3DDev_GetFeatureLevel = unsafe extern "C" fn(crate::ID3D11Device) -> u32;
pub type FD_D3DDev_GetImmediateContext = unsafe extern "C" fn(crate::ID3D11Device, *mut *mut ());
pub type FD_D3DDev_GetPrivateData = unsafe extern "C" fn(crate::ID3D11Device) -> i32;
pub type FD_D3DDev_OpenSharedResource =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_QueryInterface =
    unsafe extern "C" fn(crate::ID3D11Device, *mut (), *mut *mut ()) -> i32;
pub type FD_D3DDev_Release = unsafe extern "C" fn(crate::ID3D11Device) -> u32;
pub type FD_D3DDev_SetExceptionMode = unsafe extern "C" fn(crate::ID3D11Device, u32) -> i32;
pub type FD_D3DDev_SetPrivateData = unsafe extern "C" fn(crate::ID3D11Device) -> i32;
pub type FD_D3DDev_SetPrivateDataInterface = unsafe extern "C" fn(crate::ID3D11Device) -> i32;
pub type FD_D3DView_GetDevice = unsafe extern "C" fn(crate::ID3D11View, *mut *mut ());
pub type FD_D3DView_GetPrivateData =
    unsafe extern "C" fn(crate::ID3D11View, *mut crate::GUID, *mut u32, *mut ()) -> i32;
pub type FD_D3DView_GetResource =
    unsafe extern "C" fn(crate::ID3D11View, *mut crate::ID3D11Resource);
pub type FD_D3DView_SetPrivateData =
    unsafe extern "C" fn(crate::ID3D11View, *mut crate::GUID, u32, *mut ()) -> i32;
pub type FD_D3DView_SetPrivateDataInterface =
    unsafe extern "C" fn(crate::ID3D11View, *mut crate::GUID, *mut ()) -> i32;
pub type FD_DXGI_Adapter_AddRef = unsafe extern "C" fn(crate::IDXGIAdapter) -> u32;
pub type FD_DXGI_Adapter_CheckInterfaceSupport =
    unsafe extern "C" fn(crate::IDXGIAdapter, *mut (), *mut ()) -> i32;
pub type FD_DXGI_Adapter_EnumOutputs =
    unsafe extern "C" fn(crate::IDXGIAdapter, u32, *mut *mut ()) -> i32;
pub type FD_DXGI_Adapter_GetDesc = unsafe extern "C" fn(crate::IDXGIAdapter, *mut ()) -> i32;
pub type FD_DXGI_Adapter_GetParent =
    unsafe extern "C" fn(crate::IDXGIAdapter, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Adapter_GetPrivateData = unsafe extern "C" fn(crate::IDXGIAdapter) -> i32;
pub type FD_DXGI_Adapter_QueryInterface =
    unsafe extern "C" fn(crate::IDXGIAdapter, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Adapter_Release = unsafe extern "C" fn(crate::IDXGIAdapter) -> u32;
pub type FD_DXGI_Adapter_SetPrivateData = unsafe extern "C" fn(crate::IDXGIAdapter) -> i32;
pub type FD_DXGI_Adapter_SetPrivateDataInterface = unsafe extern "C" fn(crate::IDXGIAdapter) -> i32;
pub type FD_DXGI_Factory2_AddRef = unsafe extern "C" fn(crate::IDXGIFactory2) -> u32;
pub type FD_DXGI_Factory2_CreateSoftwareAdapter =
    unsafe extern "C" fn(crate::IDXGIFactory2, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Factory2_CreateSwapChain =
    unsafe extern "C" fn(crate::IDXGIFactory2, *mut (), *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Factory2_CreateSwapChainForComposition =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_CreateSwapChainForCoreWindow =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_CreateSwapChainForHwnd = unsafe extern "C" fn(
    crate::IDXGIFactory2,
    *mut (),
    *mut (),
    *mut (),
    *mut (),
    *mut (),
    *mut *mut (),
) -> i32;
pub type FD_DXGI_Factory2_EnumAdapters =
    unsafe extern "C" fn(crate::IDXGIFactory2, u32, *mut *mut ()) -> i32;
pub type FD_DXGI_Factory2_EnumAdapters1 =
    unsafe extern "C" fn(crate::IDXGIFactory2, u32, *mut *mut ()) -> i32;
pub type FD_DXGI_Factory2_GetParent =
    unsafe extern "C" fn(crate::IDXGIFactory2, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Factory2_GetPrivateData = unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_GetSharedResourceAdapterLuid =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_GetWindowAssociation =
    unsafe extern "C" fn(crate::IDXGIFactory2, *mut *mut ()) -> i32;
pub type FD_DXGI_Factory2_IsCurrent = unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_IsWindowedStereoEnabled =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_MakeWindowAssociation =
    unsafe extern "C" fn(crate::IDXGIFactory2, *mut (), u32) -> i32;
pub type FD_DXGI_Factory2_QueryInterface =
    unsafe extern "C" fn(crate::IDXGIFactory2, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Factory2_RegisterOcclusionStatusEvent =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_RegisterOcclusionStatusWindow =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_RegisterStereoStatusEvent =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_RegisterStereoStatusWindow =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_Release = unsafe extern "C" fn(crate::IDXGIFactory2) -> u32;
pub type FD_DXGI_Factory2_SetPrivateData = unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_SetPrivateDataInterface =
    unsafe extern "C" fn(crate::IDXGIFactory2) -> i32;
pub type FD_DXGI_Factory2_UnregisterOcclusionStatus =
    unsafe extern "C" fn(crate::IDXGIFactory2, u32);
pub type FD_DXGI_Factory2_UnregisterStereoStatus = unsafe extern "C" fn(crate::IDXGIFactory2, u32);
pub type FD_DXGI_Output_AddRef = unsafe extern "C" fn(crate::IDXGIOutput) -> u32;
pub type FD_DXGI_Output_CheckHardwareCompositionSupport =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_CheckOverlayColorSpaceSupport =
    unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_CheckOverlaySupport = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_DuplicateOutput =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Output_DuplicateOutput1 = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_FindClosestMatchingMode =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut (), *mut (), *mut ()) -> i32;
pub type FD_DXGI_Output_FindClosestMatchingMode1 = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_GetDesc = unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_GetDesc1 = unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_GetDisplayModeList =
    unsafe extern "C" fn(crate::IDXGIOutput, u32, u32, *mut (), *mut ()) -> i32;
pub type FD_DXGI_Output_GetDisplayModeList1 = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_GetDisplaySurface =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_GetDisplaySurfaceData1 =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_GetFrameStatistics =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_GetGammaControl = unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_GetGammaControlCapabilities =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_GetParent =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Output_GetPrivateData = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_QueryInterface =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_Output_Release = unsafe extern "C" fn(crate::IDXGIOutput) -> u32;
pub type FD_DXGI_Output_ReleaseOwnership = unsafe extern "C" fn(crate::IDXGIOutput);
pub type FD_DXGI_Output_SetDisplaySurface =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_SetGammaControl = unsafe extern "C" fn(crate::IDXGIOutput, *mut ()) -> i32;
pub type FD_DXGI_Output_SetPrivateData = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_SetPrivateDataInterface = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_SupportsOverlays = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_Output_TakeOwnership =
    unsafe extern "C" fn(crate::IDXGIOutput, *mut (), i32) -> i32;
pub type FD_DXGI_Output_WaitForVBlank = unsafe extern "C" fn(crate::IDXGIOutput) -> i32;
pub type FD_DXGI_SwapChain1_AddRef = unsafe extern "C" fn(crate::IDXGISwapChain1) -> u32;
pub type FD_DXGI_SwapChain1_CheckColorSpaceSupport =
    unsafe extern "C" fn(crate::IDXGISwapChain1, u32, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetBackgroundColor =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetBuffer =
    unsafe extern "C" fn(crate::IDXGISwapChain1, u32, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetContainingOutput =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetCoreWindow =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetCurrentBackBufferIndex =
    unsafe extern "C" fn(crate::IDXGISwapChain1) -> u32;
pub type FD_DXGI_SwapChain1_GetDesc = unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetDesc1 = unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetDevice =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetFrameLatencyWaitableObject =
    unsafe extern "C" fn(crate::IDXGISwapChain1) -> i32;
pub type FD_DXGI_SwapChain1_GetFrameStatistics =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetFullscreenDesc =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetFullscreenState =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetHwnd =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetLastPresentCount =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetMatrixTransform =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetMaximumFrameLatency =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetParent =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetPrivateData = unsafe extern "C" fn(crate::IDXGISwapChain1) -> i32;
pub type FD_DXGI_SwapChain1_GetRestrictToOutput =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetRotation =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_GetSourceSize =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut (), *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_IsTemporaryMonoSupported =
    unsafe extern "C" fn(crate::IDXGISwapChain1) -> i32;
pub type FD_DXGI_SwapChain1_Present = unsafe extern "C" fn(crate::IDXGISwapChain1, u32, u32) -> i32;
pub type FD_DXGI_SwapChain1_Present1 =
    unsafe extern "C" fn(crate::IDXGISwapChain1, u32, u32, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_QueryInterface =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut (), *mut *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_Release = unsafe extern "C" fn(crate::IDXGISwapChain1) -> u32;
pub type FD_DXGI_SwapChain1_ResizeBuffers =
    unsafe extern "C" fn(crate::IDXGISwapChain1, u32, u32, u32, u32, u32) -> i32;
pub type FD_DXGI_SwapChain1_ResizeBuffers1 = unsafe extern "C" fn(crate::IDXGISwapChain1) -> i32;
pub type FD_DXGI_SwapChain1_ResizeTarget =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_SetBackgroundColor =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_SetColorSpace1 =
    unsafe extern "C" fn(crate::IDXGISwapChain1, u32) -> i32;
pub type FD_DXGI_SwapChain1_SetFullscreenState =
    unsafe extern "C" fn(crate::IDXGISwapChain1, i32, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_SetHDRMetaData =
    unsafe extern "C" fn(crate::IDXGISwapChain1, u32, u32, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_SetMatrixTransform =
    unsafe extern "C" fn(crate::IDXGISwapChain1, *mut ()) -> i32;
pub type FD_DXGI_SwapChain1_SetMaximumFrameLatency =
    unsafe extern "C" fn(crate::IDXGISwapChain1, u32) -> i32;
pub type FD_DXGI_SwapChain1_SetPrivateData = unsafe extern "C" fn(crate::IDXGISwapChain1) -> i32;
pub type FD_DXGI_SwapChain1_SetPrivateDataInterface =
    unsafe extern "C" fn(crate::IDXGISwapChain1) -> i32;
pub type FD_DXGI_SwapChain1_SetRotation = unsafe extern "C" fn(crate::IDXGISwapChain1, u32) -> i32;
pub type FD_DXGI_SwapChain1_SetSourceSize =
    unsafe extern "C" fn(crate::IDXGISwapChain1, u32, u32) -> i32;
pub type FD_DataHolderBase_vExportOrRemapActor = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    *mut crate::bindings::Event::ActorReplaceDesc,
) -> crate::bindings::BOOL;
pub type FD_DataHolderBase_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Event::DataHolderBase,
        u32,
    ) -> *mut crate::bindings::Event::DataHolderBase;
pub type FD_DataHolderBase_vLoadDebugStep =
    unsafe extern "C" fn(*mut crate::bindings::Event::DataHolderBase, *mut ()) -> i32;
pub type FD_DataHolderBase_vOnActorDeleted = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    crate::bindings::app::Enums::eObj,
    i32,
    i32,
) -> crate::bindings::BOOL;
pub type FD_DataHolderBase_vOnCutDeleted =
    unsafe extern "C" fn(*mut crate::bindings::Event::DataHolderBase, i32) -> crate::bindings::BOOL;
pub type FD_DataHolderBase_vOnCutInserted =
    unsafe extern "C" fn(*mut crate::bindings::Event::DataHolderBase, i32) -> crate::bindings::BOOL;
pub type FD_DataHolderBase_vOnCutLengthChanged = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    i32,
    i32,
    i32,
) -> crate::bindings::BOOL;
pub type FD_DataHolderBase_vParse = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    *mut crate::bindings::Hw::cFmerge,
) -> crate::bindings::BOOL;
pub type FD_DataHolderBase_vRelease =
    unsafe extern "C" fn(*mut crate::bindings::Event::DataHolderBase);
pub type FD_DataHolderBase_vReset =
    unsafe extern "C" fn(*mut crate::bindings::Event::DataHolderBase, i32) -> crate::bindings::BOOL;
pub type FD_DataHolderBase_vSetOwner = unsafe extern "C" fn(
    *mut crate::bindings::Event::DataHolderBase,
    *mut crate::bindings::Event::SceneData,
) -> crate::bindings::BOOL;
pub type FD_DlcSlotInstalled = unsafe extern "C" fn(u32, *mut crate::c_str);
pub type FD_DlcSlotUninstalled = unsafe extern "C" fn(u32);
pub type FD_Dx11TextureUpdater_GetFaceSystemMem = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater,
    i32,
) -> *mut ();
pub type FD_Dx11TextureUpdater_GetMipCount = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater,
) -> i32;
pub type FD_Dx11TextureUpdater_GetRowPitch = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater,
) -> i32;
pub type FD_Dx11TextureUpdater_GetSlicePitch = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater,
) -> i32;
pub type FD_Dx11TextureUpdater_Release =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater);
pub type FD_Dx11TextureUpdater_Update =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater);
pub type FD_Dx11TextureUpdater_UpdateBox = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater,
    *mut crate::bindings::Effect::Enlighten::EnlightenBox,
);
pub type FD_Dx11TextureUpdater_dtor =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater,
        u64,
    )
        -> *mut crate::bindings::Effect::Enlighten::Enlighten_Dx11TextureUpdater;
pub type FD_EaAtInfo_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::sys::EffectAreaAtInfoData,
        u32,
    ) -> *mut crate::bindings::sys::EffectAreaAtInfoData;
pub type FD_EaAtInfo_vParse = unsafe extern "C" fn(
    *mut crate::bindings::sys::EffectAreaAtInfoData,
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
) -> i32;
pub type FD_EnlCommand_Execute = unsafe extern "C" fn(
    *mut (),
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManagerWorker,
);
pub type FD_EnlCommand_dtor = unsafe extern "C" fn(*mut (), u64) -> *mut ();
pub type FD_EnlightenGpuTextureAllocator_Create2D =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::EnlightenGpuTextureAllocator,
        u32,
        u32,
        i32,
    ) -> *mut crate::bindings::Effect::Enlighten::EnlightenGpuTexture;
pub type FD_EnlightenGpuTextureAllocator_CreateCubeMap =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::EnlightenGpuTextureAllocator,
        u32,
        i32,
    ) -> *mut crate::bindings::Effect::Enlighten::EnlightenGpuTexture;
pub type FD_EnlightenGpuTextureAllocator_CreateVolume =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::EnlightenGpuTextureAllocator,
        u32,
        u32,
        u32,
        i32,
    ) -> *mut crate::bindings::Effect::Enlighten::EnlightenGpuTexture;
pub type FD_EnlightenGpuTextureAllocator_dtor =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::EnlightenGpuTextureAllocator,
        u64,
    )
        -> *mut crate::bindings::Effect::Enlighten::EnlightenGpuTextureAllocator;
pub type FD_EnlightenGpuTexture_GetTexture =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::EnlightenGpuTexture,
    ) -> *mut crate::bindings::Hw::Graphics::cTexture;
pub type FD_EnlightenGpuTexture_Release =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::EnlightenGpuTexture);
pub type FD_EnlightenGpuTexture_dtor =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::EnlightenGpuTexture,
        u64,
    ) -> *mut crate::bindings::Effect::Enlighten::EnlightenGpuTexture;
pub type FD_EnlightenMemberFn = unsafe extern "C" fn(*mut (), *mut ());
pub type FD_EspPrimitiveFactory_Create =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::cHeapInfo,
    ) -> *mut crate::bindings::Effect::EspPrimitiveWorkBase;
pub type FD_EspPrimitiveWorkBase_vCreateBuffers = unsafe extern "C" fn(
    *mut crate::bindings::Effect::EspPrimitiveWorkBase,
    *mut crate::bindings::Hw::cHeapInfo,
    *mut crate::bindings::Hw::cHeapInfo,
) -> i32;
pub type FD_EspPrimitiveWorkBase_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::EspPrimitiveWorkBase,
        u32,
    ) -> *mut crate::bindings::Effect::EspPrimitiveWorkBase;
pub type FD_EspPrimitiveWorkBase_vGetIndexCount =
    unsafe extern "C" fn(*mut crate::bindings::Effect::EspPrimitiveWorkBase) -> u32;
pub type FD_EspPrimitiveWorkBase_vRender = unsafe extern "C" fn(
    *mut crate::bindings::Effect::EspPrimitiveWorkBase,
    *mut crate::bindings::Hw::Graphics::cGraphicsRenderContext,
    *mut crate::bindings::Effect::OtWorkItem,
);
pub type FD_ExSendCommand_vReceiveCommand = unsafe extern "C" fn(
    *mut crate::bindings::cModel::BehaviorEx::ExSendCommand,
    crate::bindings::hap::crc,
) -> bool;
pub type FD_FixedTimeLimiter_IsOutOfTime = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_FixedTimeLimiter,
) -> bool;
pub type FD_FixedTimeLimiter_Release =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_FixedTimeLimiter);
pub type FD_FixedTimeLimiter_Reset =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_FixedTimeLimiter);
pub type FD_FixedTimeLimiter_dtor =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::Enlighten_FixedTimeLimiter,
        u32,
    )
        -> *mut crate::bindings::Effect::Enlighten::Enlighten_FixedTimeLimiter;
pub type FD_FlightUnitManager_vCountUnitsInRange = unsafe extern "C" fn(
    *mut crate::bindings::cModel::FlightUnitManagerImplement,
    *mut crate::bindings::Hw::cVec3,
    f32,
) -> i32;
pub type FD_FlightUnitManager_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::FlightUnitManagerImplement,
        u32,
    ) -> *mut crate::bindings::cModel::FlightUnitManagerImplement;
pub type FD_FlightUnitManager_vGetName = unsafe extern "C" fn(
    *mut crate::bindings::cModel::FlightUnitManagerImplement,
) -> *mut crate::c_str;
pub type FD_FlightUnitManager_vGetNearestFlightUnit =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::FlightUnitManagerImplement,
        *mut crate::bindings::Hw::cVec3,
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorFlightUnit,
    ) -> *mut crate::bindings::cModel::Behavior::BAB::BehaviorFlightUnit;
pub type FD_FlightUnitManager_vRegisterEntity = unsafe extern "C" fn(
    *mut crate::bindings::cModel::FlightUnitManagerImplement,
    *mut crate::bindings::cModel::Behavior::Behavior,
);
pub type FD_FlightUnitManager_vUpdate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::FlightUnitManagerImplement);
pub type FD_GraphicCtx_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::cGraphicContextDx11,
        u32,
    ) -> *mut crate::bindings::Hw::cGraphicContextDx11;
pub type FD_GraphicObj_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicObjectBase,
    u32,
)
    -> *mut crate::bindings::Hw::cGraphicObjectBase;
pub type FD_GraphicObj_vOnDeviceResourcesRecreate = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicObjectBase,
    *mut crate::bindings::cModel::cModelWork::cGraphics,
) -> i32;
pub type FD_GraphicObj_vOnDeviceResourcesRelease = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicObjectBase,
    *mut crate::bindings::cModel::cModelWork::cGraphics,
) -> i32;
pub type FD_GraphicRes_vFree = unsafe extern "C" fn(*mut (), u32) -> *mut ();
pub type FD_ID3D11DeviceChild_GetDevice =
    unsafe extern "C" fn(crate::ID3D11Resource, *mut crate::ID3D11Device);
pub type FD_ID3D11Texture2D_GetDesc =
    unsafe extern "C" fn(crate::ID3D11Texture2D, *mut crate::D3D11_TEXTURE2D_DESC);
pub type FD_ISteamUser_BLoggedOn =
    unsafe extern "C" fn(*mut crate::bindings::steam::ISteamUser) -> bool;
pub type FD_ISteamUtils_GetServerRealTime =
    unsafe extern "C" fn(*mut crate::bindings::steam::ISteamUtils) -> u32;
pub type FD_ITfCompartmentMgr_GetCompartment = *mut ();
pub type FD_ITfComposition_EndComposition =
    unsafe extern "C" fn(*mut crate::bindings::Hw::Ime::ITfComposition, u32) -> i32;
pub type FD_ITfComposition_GetRange = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfComposition,
    *mut *mut crate::bindings::Hw::Ime::ITfRange,
) -> i32;
pub type FD_ITfContext_GetDocumentMgr = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfContext,
    *mut *mut crate::bindings::Hw::Ime::ITfDocumentMgr,
) -> i32;
pub type FD_ITfContext_GetSelection = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfContext,
    u32,
    u32,
    u32,
    *mut crate::bindings::Hw::Ime::TF_SELECTION,
    *mut u32,
) -> i32;
pub type FD_ITfContext_RequestEditSession = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfContext,
    u32,
    *mut crate::bindings::Hw::Ime::ITfEditSession,
    u32,
    *mut i32,
) -> i32;
pub type FD_ITfContext_SetSelection = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfContext,
    u32,
    u32,
    *mut crate::bindings::Hw::Ime::TF_SELECTION,
) -> i32;
pub type FD_ITfDocumentMgr_GetTop = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfDocumentMgr,
    *mut *mut crate::bindings::Hw::Ime::ITfContext,
) -> i32;
pub type FD_ITfEditSession_DoEditSession =
    unsafe extern "C" fn(*mut crate::bindings::Hw::Ime::ITfEditSession, u32) -> i32;
pub type FD_ITfEditSession_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::Ime::ITfEditSession,
        u32,
    ) -> *mut crate::bindings::Hw::Ime::ITfEditSession;
pub type FD_ITfRange_Collapse =
    unsafe extern "C" fn(*mut crate::bindings::Hw::Ime::ITfRange, u32, i32) -> i32;
pub type FD_ITfRange_CompareEnd = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfRange,
    u32,
    *mut crate::bindings::Hw::Ime::ITfRange,
    i32,
    *mut i32,
) -> i32;
pub type FD_ITfRange_CompareStart = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfRange,
    u32,
    *mut crate::bindings::Hw::Ime::ITfRange,
    i32,
    *mut i32,
) -> i32;
pub type FD_ITfRange_SetText = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfRange,
    u32,
    u32,
    *mut crate::c_wstr,
    i32,
) -> i32;
pub type FD_ITfRange_ShiftEndToRange = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfRange,
    u32,
    *mut crate::bindings::Hw::Ime::ITfRange,
    i32,
) -> i32;
pub type FD_ITfSource_AdviseSink = *mut ();
pub type FD_ITfSource_UnadviseSink =
    unsafe extern "C" fn(*mut crate::bindings::Hw::Ime::ITfSource, u32) -> i32;
pub type FD_ITfThreadMgr_GetFocus = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Ime::ITfThreadMgr,
    *mut *mut crate::bindings::Hw::Ime::ITfDocumentMgr,
) -> i32;
pub type FD_IUnknown_AddRef = unsafe extern "C" fn(*mut ()) -> u32;
pub type FD_IUnknown_Release = unsafe extern "C" fn(*mut ()) -> u32;
pub type FD_PuidCaller_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::PuidCaller,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidCaller_format_argument_names =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::PuidCaller,
        *mut crate::bindings::hap::HashedString,
    ) -> *mut crate::bindings::hap::HashedString;
pub type FD_PuidCaller_format_signature =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::PuidCaller,
        *mut crate::bindings::hap::HashedString,
        *mut crate::c_str,
    ) -> *mut crate::bindings::hap::HashedString;
pub type FD_PuidCaller_is_const =
    unsafe extern "C" fn(*mut crate::bindings::hap::PuidCaller) -> bool;
pub type FD_PuidCaller_transfer_arguments = unsafe extern "C" fn(
    *mut crate::bindings::hap::PuidCaller,
    *mut crate::bindings::lib::Archive,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type FD_PuidCaller_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::PuidCaller,
    u64,
) -> *mut crate::bindings::hap::PuidCaller;
pub type FD_PuidClassCall2_Action_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Action::PuidClassCall2_Action_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Action_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::Action) -> bool;
pub type FD_PuidClassCall2_Action_Bool_StateRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Action::PuidClassCall2_Action_Bool_StateRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Action_Bool_StateRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::hap::State,
) -> bool;
pub type FD_PuidClassCall2_Action_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Action::PuidClassCall2_Action_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Action_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::Action);
pub type FD_PuidClassCall2_AreaAction_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::AreaAction::PuidClassCall2_AreaAction_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_AreaAction_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::AreaAction) -> bool;
pub type FD_PuidClassCall2_AutoRun_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::AutoRun::PuidClassCall2_AutoRun_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_AutoRun_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::Actions::AutoRun);
pub type FD_PuidClassCall2_Ba0011_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0011::PuidClassCall2_Ba0011_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0011_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0011, i32);
pub type FD_PuidClassCall2_Ba0011_Void_PuidProxyRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0011::PuidClassCall2_Ba0011_Void_PuidProxyRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0011_Void_PuidProxyRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0011,
    *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
);
pub type FD_PuidClassCall2_Ba0011_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0011::PuidClassCall2_Ba0011_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0011_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0011);
pub type FD_PuidClassCall2_Ba0014_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0014::PuidClassCall2_Ba0014_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0014_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0014);
pub type FD_PuidClassCall2_Ba0106_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0106::PuidClassCall2_Ba0106_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0106_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0106) -> bool;
pub type FD_PuidClassCall2_Ba0106_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0106::PuidClassCall2_Ba0106_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0106_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0106, bool);
pub type FD_PuidClassCall2_Ba0109_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0109::PuidClassCall2_Ba0109_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0109_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0109, i32);
pub type FD_PuidClassCall2_Ba0202_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0202::PuidClassCall2_Ba0202_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0202_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0202);
pub type FD_PuidClassCall2_Ba0210_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0210::PuidClassCall2_Ba0210_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0210_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210, bool);
pub type FD_PuidClassCall2_Ba0210_Void_Int_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0210::PuidClassCall2_Ba0210_Void_Int_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0210_Void_Int_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0210, i32, bool);
pub type FD_PuidClassCall2_Ba0410_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0410::PuidClassCall2_Ba0410_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0410_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Ba0410);
pub type FD_PuidClassCall2_Ba0420_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0420::PuidClassCall2_Ba0420_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0420_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0420) -> bool;
pub type FD_PuidClassCall2_Ba0420_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0420::PuidClassCall2_Ba0420_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0420_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0420, bool);
pub type FD_PuidClassCall2_Ba0435_Void_PuidProxyRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0435::PuidClassCall2_Ba0435_Void_PuidProxyRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0435_Void_PuidProxyRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0435,
    *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
);
pub type FD_PuidClassCall2_Ba0435_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0435::PuidClassCall2_Ba0435_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0435_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0435);
pub type FD_PuidClassCall2_Ba0630_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba0630::PuidClassCall2_Ba0630_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba0630_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba0630);
pub type FD_PuidClassCall2_Ba2000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba2000::PuidClassCall2_Ba2000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba2000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba2000);
pub type FD_PuidClassCall2_Ba2003_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba2003::PuidClassCall2_Ba2003_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba2003_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Ba2003) -> bool;
pub type FD_PuidClassCall2_Ba2003_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba2003::PuidClassCall2_Ba2003_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba2003_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Ba2003, bool);
pub type FD_PuidClassCall2_Ba2017_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba2017::PuidClassCall2_Ba2017_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba2017_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Ba2017);
pub type FD_PuidClassCall2_Ba2018_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba2018::PuidClassCall2_Ba2018_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba2018_Void_Bool_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorHacking::BehaviorHackingAnim::Ba2018,
    bool,
);
pub type FD_PuidClassCall2_Ba3100_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba3100::PuidClassCall2_Ba3100_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba3100_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba3100, f32);
pub type FD_PuidClassCall2_Ba3100_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba3100::PuidClassCall2_Ba3100_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba3100_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba3100);
pub type FD_PuidClassCall2_Ba4220_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Ba4220::PuidClassCall2_Ba4220_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Ba4220_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Ba4220);
pub type FD_PuidClassCall2_BaAnimal_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BaAnimal::PuidClassCall2_BaAnimal_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BaAnimal_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::BaAnimal);
pub type FD_PuidClassCall2_Baa000_Void_Vec4Ref_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Baa000::PuidClassCall2_Baa000_Void_Vec4Ref,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Baa000_Void_Vec4Ref_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BaAnimal::Baa000,
    *mut crate::bindings::Math::cVec4,
);
pub type FD_PuidClassCall2_Baa000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Baa000::PuidClassCall2_Baa000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Baa000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::Baa000);
pub type FD_PuidClassCall2_Baa010_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Baa010::PuidClassCall2_Baa010_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Baa010_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BaAnimal::Baa010);
pub type FD_PuidClassCall2_Bab000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bab000::PuidClassCall2_Bab000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bab000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBa::Bab000);
pub type FD_PuidClassCall2_BehaviorAnim_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorAnim::PuidClassCall2_BehaviorAnim_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorAnim_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim) -> bool;
pub type FD_PuidClassCall2_BehaviorAnim_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorAnim::PuidClassCall2_BehaviorAnim_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorAnim_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAnim, bool);
pub type FD_PuidClassCall2_BehaviorAppBase_Bool_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Bool_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Bool_Bool_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    bool,
) -> bool;
pub type FD_PuidClassCall2_BehaviorAppBase_Bool_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Bool_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Bool_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, i32) -> bool;
pub type FD_PuidClassCall2_BehaviorAppBase_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorAppBase::PuidClassCall2_BehaviorAppBase_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorAppBase_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> bool;
pub type FD_PuidClassCall2_BehaviorAppBase_ConstInt_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_ConstInt_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_ConstInt_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> i32;
pub type FD_PuidClassCall2_BehaviorAppBase_Float_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Float_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Float_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> f32;
pub type FD_PuidClassCall2_BehaviorAppBase_Int_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Int_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase) -> i32;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_Float_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Void_Float , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, f32);
pub type FD_PuidClassCall2_BehaviorAppBase_Void_HashedStringRef_VariantMapRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Void_HashedStringRef_VariantMapRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_HashedStringRef_VariantMapRef_member =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
        *mut crate::bindings::hap::HashedString,
        *mut crate::bindings::hap::VariantMap,
    );
pub type FD_PuidClassCall2_BehaviorAppBase_Void_HashedStringRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Void_HashedStringRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_HashedStringRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::HashedString,
);
pub type FD_PuidClassCall2_BehaviorAppBase_Void_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Void_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, i32);
pub type FD_PuidClassCall2_BehaviorAppBase_Void_PuidRef_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Void_PuidRef_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_PuidRef_Int_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::Puid,
    i32,
);
pub type FD_PuidClassCall2_BehaviorAppBase_Void_PuidRef_VariantMapRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Void_PuidRef_VariantMapRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_PuidRef_VariantMapRef_member =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
        *mut crate::bindings::hap::Puid,
        *mut crate::bindings::hap::VariantMap,
    );
pub type FD_PuidClassCall2_BehaviorAppBase_Void_PuidRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Void_PuidRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_PuidRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::hap::Puid,
);
pub type FD_PuidClassCall2_BehaviorAppBase_Void_Vec4Ref_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAppBase :: PuidClassCall2_BehaviorAppBase_Void_Vec4Ref_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_Vec4Ref_Int_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::Math::cVec4,
    i32,
);
pub type FD_PuidClassCall2_BehaviorAppBase_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorAppBase::PuidClassCall2_BehaviorAppBase_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorAppBase_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase);
pub type FD_PuidClassCall2_BehaviorAutoDoor_Void_Bool_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAutoDoor :: PuidClassCall2_BehaviorAutoDoor_Void_Bool_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAutoDoor_Void_Bool_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAutoDoor, bool, bool);
pub type FD_PuidClassCall2_BehaviorAutoDoor_Void_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorAutoDoor :: PuidClassCall2_BehaviorAutoDoor_Void_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorAutoDoor_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorAutoDoor, bool);
pub type FD_PuidClassCall2_BehaviorBeltConveyor_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorBeltConveyor :: PuidClassCall2_BehaviorBeltConveyor_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorBeltConveyor_Bool_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorBeltConveyor,
) -> bool;
pub type FD_PuidClassCall2_BehaviorBeltConveyor_Void_Float_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorBeltConveyor :: PuidClassCall2_BehaviorBeltConveyor_Void_Float , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorBeltConveyor_Void_Float_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorBeltConveyor,
    f32,
);
pub type FD_PuidClassCall2_BehaviorBg_Void_HashedStringRef_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorBg :: PuidClassCall2_BehaviorBg_Void_HashedStringRef_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorBg_Void_HashedStringRef_Int_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBg::BehaviorBg,
    *mut crate::bindings::hap::HashedString,
    i32,
);
pub type FD_PuidClassCall2_BehaviorBh_Int_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorBh::PuidClassCall2_BehaviorBh_Int_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorBh_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBh) -> i32;
pub type FD_PuidClassCall2_BehaviorBh_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorBh::PuidClassCall2_BehaviorBh_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorBh_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBh, i32);
pub type FD_PuidClassCall2_BehaviorC4Bomb_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorC4Bomb :: PuidClassCall2_BehaviorC4Bomb_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorC4Bomb_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorC4Bomb) -> bool;
pub type FD_PuidClassCall2_BehaviorC4Bomb_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorC4Bomb::PuidClassCall2_BehaviorC4Bomb_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorC4Bomb_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorC4Bomb, bool);
pub type FD_PuidClassCall2_BehaviorC4Bomb_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorC4Bomb::PuidClassCall2_BehaviorC4Bomb_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorC4Bomb_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorC4Bomb);
pub type FD_PuidClassCall2_BehaviorDoor_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorDoor::PuidClassCall2_BehaviorDoor_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorDoor_Bool_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorDoor,
) -> bool;
pub type FD_PuidClassCall2_BehaviorDoor_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorDoor::PuidClassCall2_BehaviorDoor_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorDoor_Void_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorDoor,
);
pub type FD_PuidClassCall2_BehaviorDrop_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorDrop::PuidClassCall2_BehaviorDrop_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorDrop_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorDrop);
pub type FD_PuidClassCall2_BehaviorElevDoor_Void_Float_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorElevDoor :: PuidClassCall2_BehaviorElevDoor_Void_Float , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorElevDoor_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorElevDoor, f32);
pub type FD_PuidClassCall2_BehaviorElevDoor_Void_Int_Float_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorElevDoor :: PuidClassCall2_BehaviorElevDoor_Void_Int_Float_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorElevDoor_Void_Int_Float_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::BehaviorElevDoor, i32, f32, bool);
pub type FD_PuidClassCall2_BehaviorFlightUnit_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorFlightUnit :: PuidClassCall2_BehaviorFlightUnit_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorFlightUnit_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorFlightUnit);
pub type FD_PuidClassCall2_BehaviorGate_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorGate::PuidClassCall2_BehaviorGate_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorGate_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::BehaviorGate, f32);
pub type FD_PuidClassCall2_BehaviorHackingAnim_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorHackingAnim :: PuidClassCall2_BehaviorHackingAnim_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorHackingAnim_Bool_Const_member = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim) -> bool ;
pub type FD_PuidClassCall2_BehaviorHackingAnim_Void_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorHackingAnim :: PuidClassCall2_BehaviorHackingAnim_Void_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorHackingAnim_Void_Bool_member = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: BehaviorHacking :: BehaviorHackingAnim :: BehaviorHackingAnim , bool) ;
pub type FD_PuidClassCall2_BehaviorHackingStage_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorHackingStage :: PuidClassCall2_BehaviorHackingStage_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorHackingStage_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHackingStage);
pub type FD_PuidClassCall2_BehaviorHacking_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorHacking::PuidClassCall2_BehaviorHacking_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorHacking_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::BehaviorHacking);
pub type FD_PuidClassCall2_BehaviorLibraryAccessPoint_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorLibraryAccessPoint :: PuidClassCall2_BehaviorLibraryAccessPoint_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorLibraryAccessPoint_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorLibraryAccessPoint);
pub type FD_PuidClassCall2_BehaviorScaffolding_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorScaffolding :: PuidClassCall2_BehaviorScaffolding_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorScaffolding_Bool_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorScaffolding,
) -> bool;
pub type FD_PuidClassCall2_BehaviorScaffolding_Void_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorScaffolding :: PuidClassCall2_BehaviorScaffolding_Void_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorScaffolding_Void_Bool_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorScaffolding,
    bool,
);
pub type FD_PuidClassCall2_BehaviorSetItem_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BehaviorSetItem::PuidClassCall2_BehaviorSetItem_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BehaviorSetItem_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorItem::BehaviorSetItem);
pub type FD_PuidClassCall2_BehaviorSwitchEffect_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorSwitchEffect :: PuidClassCall2_BehaviorSwitchEffect_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorSwitchEffect_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::BehaviorSwitchEffect);
pub type FD_PuidClassCall2_BehaviorTowerControl_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorTowerControl :: PuidClassCall2_BehaviorTowerControl_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorTowerControl_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorTowerControl);
pub type FD_PuidClassCall2_BehaviorTransporterBa_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorTransporterBa :: PuidClassCall2_BehaviorTransporterBa_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorTransporterBa_Void_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorTransporterBa,
);
pub type FD_PuidClassCall2_BehaviorTransporter_Void_From_Behavior_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BehaviorTransporter :: PuidClassCall2_BehaviorTransporter_Void_From_Behavior , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BehaviorTransporter_Void_From_Behavior_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type FD_PuidClassCall2_Behavior_Bool_StateRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Behavior::PuidClassCall2_Behavior_Bool_StateRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Behavior_Bool_StateRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::hap::State,
) -> bool;
pub type FD_PuidClassCall2_Behavior_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Behavior::PuidClassCall2_Behavior_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Behavior_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior) -> bool;
pub type FD_PuidClassCall2_Behavior_Int_Const_From_cObj_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Behavior::PuidClassCall2_Behavior_Int_Const_From_cObj,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Behavior_Int_Const_From_cObj_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::cObj) -> i32;
pub type FD_PuidClassCall2_Behavior_Void_From_cObj_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Behavior::PuidClassCall2_Behavior_Void_From_cObj,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Behavior_Void_From_cObj_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::cObj);
pub type FD_PuidClassCall2_Behavior_Void_HashedStringRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Behavior::PuidClassCall2_Behavior_Void_HashedStringRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Behavior_Void_HashedStringRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::bindings::hap::HashedString,
);
pub type FD_PuidClassCall2_Behavior_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Behavior::PuidClassCall2_Behavior_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Behavior_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior, i32);
pub type FD_PuidClassCall2_Behavior_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Behavior::PuidClassCall2_Behavior_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Behavior_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type FD_PuidClassCall2_Bg0130_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg0130::PuidClassCall2_Bg0130_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg0130_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bg0130);
pub type FD_PuidClassCall2_Bg4021_Void_Int_Float_Float_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg4021::PuidClassCall2_Bg4021_Void_Int_Float_Float_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg4021_Void_Int_Float_Float_Int_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BehaviorBg::Bg4021,
    i32,
    f32,
    f32,
    i32,
);
pub type FD_PuidClassCall2_Bg4021_Void_Int_Float_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg4021::PuidClassCall2_Bg4021_Void_Int_Float_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg4021_Void_Int_Float_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bg4021, i32, f32, i32);
pub type FD_PuidClassCall2_Bg4021_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg4021::PuidClassCall2_Bg4021_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg4021_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bg4021, i32);
pub type FD_PuidClassCall2_Bg4021_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg4021::PuidClassCall2_Bg4021_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg4021_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bg4021);
pub type FD_PuidClassCall2_Bg5032_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg5032::PuidClassCall2_Bg5032_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg5032_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bg5032);
pub type FD_PuidClassCall2_Bg503a_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg503a::PuidClassCall2_Bg503a_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg503a_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bg503a);
pub type FD_PuidClassCall2_Bg6000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg6000::PuidClassCall2_Bg6000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg6000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6000);
pub type FD_PuidClassCall2_Bg6001_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg6001::PuidClassCall2_Bg6001_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg6001_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorHacking::Bg6001);
pub type FD_PuidClassCall2_Bg6004_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bg6004::PuidClassCall2_Bg6004_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bg6004_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bg6004);
pub type FD_PuidClassCall2_BgAccess_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BgAccess::PuidClassCall2_BgAccess_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BgAccess_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::BgAccess);
pub type FD_PuidClassCall2_Bga010_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bga010::PuidClassCall2_Bga010_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bga010_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bga010);
pub type FD_PuidClassCall2_Bga201_Void_Uint_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bga201::PuidClassCall2_Bga201_Void_Uint,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bga201_Void_Uint_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bga201, u32);
pub type FD_PuidClassCall2_Bga201_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bga201::PuidClassCall2_Bga201_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bga201_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bga201);
pub type FD_PuidClassCall2_BunkerAction_Bool_MatrixPuidRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: BunkerAction :: PuidClassCall2_BunkerAction_Bool_MatrixPuidRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_BunkerAction_Bool_MatrixPuidRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::BunkerAction,
    *mut crate::bindings::app::MatrixPuid,
) -> bool;
pub type FD_PuidClassCall2_BunkerAction_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::BunkerAction::PuidClassCall2_BunkerAction_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_BunkerAction_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::BunkerAction) -> bool;
pub type FD_PuidClassCall2_Bunker_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Bunker::PuidClassCall2_Bunker_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Bunker_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BehaviorBg::Bunker);
pub type FD_PuidClassCall2_ColosseumAction_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: ColosseumAction :: PuidClassCall2_ColosseumAction_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_ColosseumAction_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ColosseumAction) -> bool;
pub type FD_PuidClassCall2_ColosseumAction_Void_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: ColosseumAction :: PuidClassCall2_ColosseumAction_Void_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_ColosseumAction_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ColosseumAction, i32);
pub type FD_PuidClassCall2_ColosseumAction_Void_PuidProxyRef_Int_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: ColosseumAction :: PuidClassCall2_ColosseumAction_Void_PuidProxyRef_Int_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_ColosseumAction_Void_PuidProxyRef_Int_Int_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ColosseumAction,
        *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
        i32,
        i32,
    );
pub type FD_PuidClassCall2_ColosseumAction_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ColosseumAction::PuidClassCall2_ColosseumAction_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ColosseumAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ColosseumAction);
pub type FD_PuidClassCall2_ContinueState_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ContinueState::PuidClassCall2_ContinueState_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ContinueState_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ContinueState, i32);
pub type FD_PuidClassCall2_CullingControllAction_Void_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: CullingControllAction :: PuidClassCall2_CullingControllAction_Void_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_CullingControllAction_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::CullingControllAction, bool);
pub type FD_PuidClassCall2_DelayAction_Int_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::DelayAction::PuidClassCall2_DelayAction_Int_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_DelayAction_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::DelayAction) -> i32;
pub type FD_PuidClassCall2_ElevatorAction_Int_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ElevatorAction::PuidClassCall2_ElevatorAction_Int_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ElevatorAction_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ElevatorAction) -> i32;
pub type FD_PuidClassCall2_ElevatorAction_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ElevatorAction::PuidClassCall2_ElevatorAction_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ElevatorAction_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ElevatorAction, bool);
pub type FD_PuidClassCall2_Em0010_Void_Vec4Ref_Float_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em0010::PuidClassCall2_Em0010_Void_Vec4Ref_Float_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em0010_Void_Vec4Ref_Float_Int_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::Em0010,
    *mut crate::bindings::Math::cVec4,
    f32,
    i32,
);
pub type FD_PuidClassCall2_Em0110_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em0110::PuidClassCall2_Em0110_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em0110_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em0110);
pub type FD_PuidClassCall2_Em1000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em1000::PuidClassCall2_Em1000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em1000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em1000);
pub type FD_PuidClassCall2_Em1050_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em1050::PuidClassCall2_Em1050_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em1050_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em1050);
pub type FD_PuidClassCall2_Em1090_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em1090::PuidClassCall2_Em1090_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em1090_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em1090);
pub type FD_PuidClassCall2_Em1100_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em1100::PuidClassCall2_Em1100_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em1100_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em1100) -> bool;
pub type FD_PuidClassCall2_Em1100_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em1100::PuidClassCall2_Em1100_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em1100_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em1100, i32);
pub type FD_PuidClassCall2_Em1100_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em1100::PuidClassCall2_Em1100_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em1100_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em1100);
pub type FD_PuidClassCall2_Em3000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em3000::PuidClassCall2_Em3000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em3000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em3000);
pub type FD_PuidClassCall2_Em4000_Void_Int_Float_Float_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em4000::PuidClassCall2_Em4000_Void_Int_Float_Float_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em4000_Void_Int_Float_Float_Int_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::Em4000,
    i32,
    f32,
    f32,
    i32,
);
pub type FD_PuidClassCall2_Em4000_Void_Int_Float_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em4000::PuidClassCall2_Em4000_Void_Int_Float_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em4000_Void_Int_Float_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em4000, i32, f32, i32);
pub type FD_PuidClassCall2_Em4000_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em4000::PuidClassCall2_Em4000_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em4000_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em4000, i32);
pub type FD_PuidClassCall2_Em4000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em4000::PuidClassCall2_Em4000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em4000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em4000);
pub type FD_PuidClassCall2_Em5000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em5000::PuidClassCall2_Em5000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em5000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em5000);
pub type FD_PuidClassCall2_Em7000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em7000::PuidClassCall2_Em7000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em7000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em7000);
pub type FD_PuidClassCall2_Em8000_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em8000::PuidClassCall2_Em8000_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em8000_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em8000, f32);
pub type FD_PuidClassCall2_Em8000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em8000::PuidClassCall2_Em8000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em8000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em8000);
pub type FD_PuidClassCall2_Em8800_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Em8800::PuidClassCall2_Em8800_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Em8800_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::Em8800);
pub type FD_PuidClassCall2_EmBase_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EmBase::PuidClassCall2_EmBase_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EmBase_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase, f32);
pub type FD_PuidClassCall2_EmBase_Void_From_Behavior_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EmBase::PuidClassCall2_EmBase_Void_From_Behavior,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EmBase_Void_From_Behavior_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type FD_PuidClassCall2_EmBase_Void_HashedStringRef_From_Behavior_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: EmBase :: PuidClassCall2_EmBase_Void_HashedStringRef_From_Behavior , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_EmBase_Void_HashedStringRef_From_Behavior_member =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::Behavior,
        *mut crate::bindings::hap::HashedString,
    );
pub type FD_PuidClassCall2_EmBase_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EmBase::PuidClassCall2_EmBase_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EmBase_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase, i32);
pub type FD_PuidClassCall2_EmBase_Void_PuidProxyRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EmBase::PuidClassCall2_EmBase_Void_PuidProxyRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EmBase_Void_PuidProxyRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
);
pub type FD_PuidClassCall2_EmBase_Void_Vec4Ref_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EmBase::PuidClassCall2_EmBase_Void_Vec4Ref,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EmBase_Void_Vec4Ref_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBase,
    *mut crate::bindings::Math::cVec4,
);
pub type FD_PuidClassCall2_EmBase_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EmBase::PuidClassCall2_EmBase_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EmBase_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::EmBase);
pub type FD_PuidClassCall2_EnemyGenerator_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EnemyGenerator::PuidClassCall2_EnemyGenerator_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EnemyGenerator_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::EnemyGenerator) -> bool;
pub type FD_PuidClassCall2_EnemyGenerator_Uint_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EnemyGenerator::PuidClassCall2_EnemyGenerator_Uint,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EnemyGenerator_Uint_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::EnemyGenerator) -> u32;
pub type FD_PuidClassCall2_EnemyGenerator_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EnemyGenerator::PuidClassCall2_EnemyGenerator_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EnemyGenerator_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::EnemyGenerator);
pub type FD_PuidClassCall2_EnemySetAction_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: EnemySetAction :: PuidClassCall2_EnemySetAction_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_EnemySetAction_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::EnemySetAction) -> bool;
pub type FD_PuidClassCall2_EnemySetState_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EnemySetState::PuidClassCall2_EnemySetState_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EnemySetState_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::EnemySetState);
pub type FD_PuidClassCall2_EntityCollectionArea_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: EntityCollectionArea :: PuidClassCall2_EntityCollectionArea_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_EntityCollectionArea_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::EntityCollectionArea) -> bool;
pub type FD_PuidClassCall2_EntityCollectionArea_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: EntityCollectionArea :: PuidClassCall2_EntityCollectionArea_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_EntityCollectionArea_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::EntityCollectionArea);
pub type FD_PuidClassCall2_EntityLayoutAction_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: EntityLayoutAction :: PuidClassCall2_EntityLayoutAction_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_EntityLayoutAction_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::EntityLayoutAction) -> bool;
pub type FD_PuidClassCall2_EntityLayout_Bool_Const_From_EntityLayoutBase_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: EntityLayout :: PuidClassCall2_EntityLayout_Bool_Const_From_EntityLayoutBase , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_EntityLayout_Bool_Const_From_EntityLayoutBase_member =
    unsafe extern "C" fn(*mut crate::bindings::app::EntityLayout) -> bool;
pub type FD_PuidClassCall2_EntityLayout_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::EntityLayout::PuidClassCall2_EntityLayout_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_EntityLayout_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::app::EntityLayout);
pub type FD_PuidClassCall2_Et002c_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Et002c::PuidClassCall2_Et002c_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Et002c_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Et002c);
pub type FD_PuidClassCall2_Et002e_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Et002e::PuidClassCall2_Et002e_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Et002e_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Et002e);
pub type FD_PuidClassCall2_FadeAction_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::FadeAction::PuidClassCall2_FadeAction_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_FadeAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::FadeAction);
pub type FD_PuidClassCall2_FastTravel_Bool_HashedStringRef_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: FastTravel :: PuidClassCall2_FastTravel_Bool_HashedStringRef_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_FastTravel_Bool_HashedStringRef_Bool_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::FastTravel,
        *mut crate::bindings::hap::HashedString,
        bool,
    ) -> bool;
pub type FD_PuidClassCall2_FastTravel_Bool_HashedStringRef_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: FastTravel :: PuidClassCall2_FastTravel_Bool_HashedStringRef_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_FastTravel_Bool_HashedStringRef_Const_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::FastTravel,
        *mut crate::bindings::hap::HashedString,
    ) -> bool;
pub type FD_PuidClassCall2_FastTravel_Bool_HashedStringRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: FastTravel :: PuidClassCall2_FastTravel_Bool_HashedStringRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_FastTravel_Bool_HashedStringRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::FastTravel,
    *mut crate::bindings::hap::HashedString,
) -> bool;
pub type FD_PuidClassCall2_GAControllAction_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::GAControllAction::PuidClassCall2_GAControllAction_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_GAControllAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::GAControllAction);
pub type FD_PuidClassCall2_Group_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Group::PuidClassCall2_Group_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Group_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::GroupImpl) -> bool;
pub type FD_PuidClassCall2_Group_Bool_StateRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Group::PuidClassCall2_Group_Bool_StateRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Group_Bool_StateRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::GroupImpl,
    *mut crate::bindings::hap::State,
) -> bool;
pub type FD_PuidClassCall2_Group_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Group::PuidClassCall2_Group_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Group_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::GroupImpl);
pub type FD_PuidClassCall2_HackingEnemy_Void_Float_Float_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: HackingEnemy :: PuidClassCall2_HackingEnemy_Void_Float_Float , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_HackingEnemy_Void_Float_Float_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy,
    f32,
    f32,
);
pub type FD_PuidClassCall2_HackingEnemy_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::HackingEnemy::PuidClassCall2_HackingEnemy_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_HackingEnemy_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy, f32);
pub type FD_PuidClassCall2_HackingEnemy_Void_Int_Int_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: HackingEnemy :: PuidClassCall2_HackingEnemy_Void_Int_Int_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_HackingEnemy_Void_Int_Int_Int_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy,
    i32,
    i32,
    i32,
);
pub type FD_PuidClassCall2_HackingEnemy_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::HackingEnemy::PuidClassCall2_HackingEnemy_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_HackingEnemy_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy, i32);
pub type FD_PuidClassCall2_HackingEnemy_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::HackingEnemy::PuidClassCall2_HackingEnemy_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_HackingEnemy_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type FD_PuidClassCall2_Hap_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Hap::PuidClassCall2_Hap_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Hap_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::Hap) -> bool;
pub type FD_PuidClassCall2_Hap_Bool_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Hap::PuidClassCall2_Hap_Bool_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Hap_Bool_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::Hap, i32) -> bool;
pub type FD_PuidClassCall2_InputState_Int_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::InputState::PuidClassCall2_InputState_Int_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_InputState_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::InputState) -> i32;
pub type FD_PuidClassCall2_LoopElevatorAction_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: LoopElevatorAction :: PuidClassCall2_LoopElevatorAction_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_LoopElevatorAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::LoopElevatorAction);
pub type FD_PuidClassCall2_MiscState_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::MiscState) -> bool;
pub type FD_PuidClassCall2_MiscState_Bool_HashedStringRef_HashedStringRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: MiscState :: PuidClassCall2_MiscState_Bool_HashedStringRef_HashedStringRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_MiscState_Bool_HashedStringRef_HashedStringRef_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::MiscState,
        *mut crate::bindings::hap::HashedString,
        *mut crate::bindings::hap::HashedString,
    ) -> bool;
pub type FD_PuidClassCall2_MiscState_ConstBool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_ConstBool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_ConstBool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::MiscState) -> bool;
pub type FD_PuidClassCall2_MiscState_ConstBool_Int_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_ConstBool_Int_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_ConstBool_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::MiscState, i32) -> bool;
pub type FD_PuidClassCall2_MiscState_ConstUint_Uint_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: MiscState :: PuidClassCall2_MiscState_ConstUint_Uint_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_MiscState_ConstUint_Uint_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::MiscState, u32) -> u32;
pub type FD_PuidClassCall2_MiscState_Int_DISP_FLAG_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Int_DISP_FLAG_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Int_DISP_FLAG_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    crate::bindings::lib::Game::DISP_FLAG,
) -> i32;
pub type FD_PuidClassCall2_MiscState_Int_GAME_FLAG_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Int_GAME_FLAG_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Int_GAME_FLAG_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    crate::bindings::lib::Game::GAME_FLAG,
) -> i32;
pub type FD_PuidClassCall2_MiscState_Int_HashedStringRef_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: MiscState :: PuidClassCall2_MiscState_Int_HashedStringRef_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_MiscState_Int_HashedStringRef_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    *mut crate::bindings::hap::HashedString,
)
    -> i32;
pub type FD_PuidClassCall2_MiscState_Int_STA_FLAG_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Int_STA_FLAG_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Int_STA_FLAG_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    crate::bindings::lib::Game::STA_FLAG,
) -> i32;
pub type FD_PuidClassCall2_MiscState_Int_STP_FLAG_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Int_STP_FLAG_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Int_STP_FLAG_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    crate::bindings::lib::Game::STOP_FLAG,
) -> i32;
pub type FD_PuidClassCall2_MiscState_Void_Bool_Vec4Ref_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void_Bool_Vec4Ref,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_Bool_Vec4Ref_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    bool,
    *mut crate::bindings::Math::cVec4,
);
pub type FD_PuidClassCall2_MiscState_Void_DISP_FLAG_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void_DISP_FLAG,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_DISP_FLAG_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    crate::bindings::lib::Game::DISP_FLAG,
);
pub type FD_PuidClassCall2_MiscState_Void_GAME_FLAG_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void_GAME_FLAG,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_GAME_FLAG_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    crate::bindings::lib::Game::GAME_FLAG,
);
pub type FD_PuidClassCall2_MiscState_Void_HashedStringRef_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: MiscState :: PuidClassCall2_MiscState_Void_HashedStringRef_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_MiscState_Void_HashedStringRef_Bool_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    *mut crate::bindings::hap::HashedString,
    bool,
);
pub type FD_PuidClassCall2_MiscState_Void_HashedStringRef_Float_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: MiscState :: PuidClassCall2_MiscState_Void_HashedStringRef_Float , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_MiscState_Void_HashedStringRef_Float_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    *mut crate::bindings::hap::HashedString,
    f32,
);
pub type FD_PuidClassCall2_MiscState_Void_HashedStringRef_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: MiscState :: PuidClassCall2_MiscState_Void_HashedStringRef_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_MiscState_Void_HashedStringRef_Int_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    *mut crate::bindings::hap::HashedString,
    i32,
);
pub type FD_PuidClassCall2_MiscState_Void_HashedStringRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: MiscState :: PuidClassCall2_MiscState_Void_HashedStringRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_MiscState_Void_HashedStringRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    *mut crate::bindings::hap::HashedString,
);
pub type FD_PuidClassCall2_MiscState_Void_Int_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void_Int_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_Int_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::MiscState, i32, i32);
pub type FD_PuidClassCall2_MiscState_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::MiscState, i32);
pub type FD_PuidClassCall2_MiscState_Void_STA_FLAG_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void_STA_FLAG,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_STA_FLAG_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    crate::bindings::lib::Game::STA_FLAG,
);
pub type FD_PuidClassCall2_MiscState_Void_STP_FLAG_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void_STP_FLAG,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_STP_FLAG_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    crate::bindings::lib::Game::STOP_FLAG,
);
pub type FD_PuidClassCall2_MiscState_Void_Uint_HashedStringRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: MiscState :: PuidClassCall2_MiscState_Void_Uint_HashedStringRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_MiscState_Void_Uint_HashedStringRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::MiscState,
    u32,
    *mut crate::bindings::hap::HashedString,
);
pub type FD_PuidClassCall2_MiscState_Void_Uint_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void_Uint,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_Uint_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::MiscState, u32);
pub type FD_PuidClassCall2_MiscState_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::MiscState::PuidClassCall2_MiscState_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_MiscState_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::MiscState);
pub type FD_PuidClassCall2_NPC_Puid_Const_From_BehaviorAppBase_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::NPC::PuidClassCall2_NPC_Puid_Const_From_BehaviorAppBase,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_NPC_Puid_Const_From_BehaviorAppBase_member =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
        *mut crate::bindings::hap::Puid,
    ) -> *mut crate::bindings::hap::Puid;
pub type FD_PuidClassCall2_NPC_Void_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::NPC::PuidClassCall2_NPC_Void_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_NPC_Void_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::NPC, bool);
pub type FD_PuidClassCall2_NPC_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::NPC::PuidClassCall2_NPC_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_NPC_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::NPC);
pub type FD_PuidClassCall2_NoiseAction_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::NoiseAction::PuidClassCall2_NoiseAction_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_NoiseAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::NoiseAction);
pub type FD_PuidClassCall2_PhaseEventAction_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::PhaseEventAction::PuidClassCall2_PhaseEventAction_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_PhaseEventAction_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::PhaseEventAction) -> bool;
pub type FD_PuidClassCall2_Pl0000_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000, f32);
pub type FD_PuidClassCall2_Pl0000_Void_From_Behavior_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Void_From_Behavior,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_From_Behavior_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Behavior);
pub type FD_PuidClassCall2_Pl0000_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000, i32);
pub type FD_PuidClassCall2_Pl0000_Void_PuidRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Void_PuidRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_PuidRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000,
    *mut crate::bindings::hap::Puid,
);
pub type FD_PuidClassCall2_Pl0000_Void_Vec4Ref_FloatRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Void_Vec4Ref_FloatRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_Vec4Ref_FloatRef_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000,
    *mut crate::bindings::Math::cVec4,
    *mut f32,
);
pub type FD_PuidClassCall2_Pl0000_Void_Vec4Ref_Vec4Ref_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Void_Vec4Ref_Vec4Ref,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_Vec4Ref_Vec4Ref_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
);
pub type FD_PuidClassCall2_Pl0000_Void_Vec4Ref_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Void_Vec4Ref,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_Vec4Ref_member = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000,
    *mut crate::bindings::Math::cVec4,
);
pub type FD_PuidClassCall2_Pl0000_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0000::PuidClassCall2_Pl0000_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0000_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000);
pub type FD_PuidClassCall2_Pl0013_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl0013::PuidClassCall2_Pl0013_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl0013_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::lib::StaticArrays::Pl0013);
pub type FD_PuidClassCall2_Pl1010_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::Pl1010::PuidClassCall2_Pl1010_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_Pl1010_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::Pl1010);
pub type FD_PuidClassCall2_PlParts_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::PlParts::PuidClassCall2_PlParts_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_PlParts_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::lib::StaticArrays::PlParts);
pub type FD_PuidClassCall2_PlayerTurnOffAction_Void_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: PlayerTurnOffAction :: PuidClassCall2_PlayerTurnOffAction_Void , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_PlayerTurnOffAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::PlayerTurnOffAction);
pub type FD_PuidClassCall2_QuestBindArea_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::QuestBindArea::PuidClassCall2_QuestBindArea_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_QuestBindArea_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::QuestBindArea);
pub type FD_PuidClassCall2_QuestState_Bool_QuestId_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: QuestState :: PuidClassCall2_QuestState_Bool_QuestId_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_QuestState_Bool_QuestId_Const_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::QuestState,
    crate::bindings::app::QuestId,
) -> bool;
pub type FD_PuidClassCall2_QuestState_Void_QuestId_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::QuestState::PuidClassCall2_QuestState_Void_QuestId,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_QuestState_Void_QuestId_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::QuestState, crate::bindings::app::QuestId);
pub type FD_PuidClassCall2_ResourceControlAction_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: ResourceControlAction :: PuidClassCall2_ResourceControlAction_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_ResourceControlAction_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ResourceControlAction) -> bool;
pub type FD_PuidClassCall2_ResourceControlAction_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: ResourceControlAction :: PuidClassCall2_ResourceControlAction_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_ResourceControlAction_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ResourceControlAction) -> bool;
pub type FD_PuidClassCall2_RouteAction_Int_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::RouteAction::PuidClassCall2_RouteAction_Int_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_RouteAction_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteAction) -> i32;
pub type FD_PuidClassCall2_RouteAction_Vec4_Int_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::RouteAction::PuidClassCall2_RouteAction_Vec4_Int_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_RouteAction_Vec4_Int_Const_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::RouteAction,
        *mut crate::bindings::Math::cVec4,
        i32,
    ) -> *mut crate::bindings::Math::cVec4;
pub type FD_PuidClassCall2_RouteMove_Float_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::RouteMove::PuidClassCall2_RouteMove_Float_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_RouteMove_Float_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMove) -> f32;
pub type FD_PuidClassCall2_RouteMove_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::RouteMove::PuidClassCall2_RouteMove_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_RouteMove_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMove, f32);
pub type FD_PuidClassCall2_RouteMove_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::RouteMove::PuidClassCall2_RouteMove_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_RouteMove_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMove);
pub type FD_PuidClassCall2_SQ090_Layout_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::SQ090_Layout::PuidClassCall2_SQ090_Layout_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::SQ090_Layout) -> bool;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: SQ090_Layout :: PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef_Const_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::SQ090_Layout,
        *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
    ) -> bool;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef_Int_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: SQ090_Layout :: PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef_Int_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef_Int_Const_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::SQ090_Layout,
        *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
        i32,
    ) -> bool;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: SQ090_Layout :: PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_PuidProxyRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::SQ090_Layout,
    *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
) -> bool;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::SQ090_Layout::PuidClassCall2_SQ090_Layout_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_SQ090_Layout_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::SQ090_Layout) -> bool;
pub type FD_PuidClassCall2_SaveState_Bool_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::SaveState::PuidClassCall2_SaveState_Bool_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_SaveState_Bool_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::SaveState, bool) -> bool;
pub type FD_PuidClassCall2_SaveState_Bool_HashedStringRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: SaveState :: PuidClassCall2_SaveState_Bool_HashedStringRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_SaveState_Bool_HashedStringRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::SaveState,
    *mut crate::bindings::hap::HashedString,
) -> bool;
pub type FD_PuidClassCall2_SaveState_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::SaveState::PuidClassCall2_SaveState_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_SaveState_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::SaveState) -> bool;
pub type FD_PuidClassCall2_SceneStateSystem_Bool_SceneStateNameRef_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: SceneStateSystem :: PuidClassCall2_SceneStateSystem_Bool_SceneStateNameRef_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_SceneStateSystem_Bool_SceneStateNameRef_Const_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::scene_state::SceneStateSystem,
        *mut crate::bindings::hap::SceneStateName,
    ) -> bool;
pub type FD_PuidClassCall2_SceneStateSystem_Bool_SceneStateNameRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: SceneStateSystem :: PuidClassCall2_SceneStateSystem_Bool_SceneStateNameRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_SceneStateSystem_Bool_SceneStateNameRef_member =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::scene_state::SceneStateSystem,
        *mut crate::bindings::hap::SceneStateName,
    ) -> bool;
pub type FD_PuidClassCall2_SceneStateSystem_Void_HashedStringRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: SceneStateSystem :: PuidClassCall2_SceneStateSystem_Void_HashedStringRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_SceneStateSystem_Void_HashedStringRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::scene_state::SceneStateSystem,
    *mut crate::bindings::hap::HashedString,
);
pub type FD_PuidClassCall2_SceneStateSystem_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::SceneStateSystem::PuidClassCall2_SceneStateSystem_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_SceneStateSystem_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::scene_state::SceneStateSystem);
pub type FD_PuidClassCall2_ScriptAction_Void_VariantMapRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: ScriptAction :: PuidClassCall2_ScriptAction_Void_VariantMapRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_ScriptAction_Void_VariantMapRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::ScriptAction,
    *mut crate::bindings::hap::VariantMap,
);
pub type FD_PuidClassCall2_ScrollMap_Int_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ScrollMap::PuidClassCall2_ScrollMap_Int_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ScrollMap_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScrollMap) -> i32;
pub type FD_PuidClassCall2_ScrollMap_Void_Float_Float_Float_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: ScrollMap :: PuidClassCall2_ScrollMap_Void_Float_Float_Float , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_ScrollMap_Void_Float_Float_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScrollMap, f32, f32, f32);
pub type FD_PuidClassCall2_ScrollMap_Void_Float_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ScrollMap::PuidClassCall2_ScrollMap_Void_Float_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ScrollMap_Void_Float_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScrollMap, f32, f32);
pub type FD_PuidClassCall2_ScrollMap_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ScrollMap::PuidClassCall2_ScrollMap_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ScrollMap_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScrollMap, f32);
pub type FD_PuidClassCall2_ScrollMap_Void_Int_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ScrollMap::PuidClassCall2_ScrollMap_Void_Int_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ScrollMap_Void_Int_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScrollMap, i32, i32);
pub type FD_PuidClassCall2_ScrollMap_Void_Int_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ScrollMap::PuidClassCall2_ScrollMap_Void_Int,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ScrollMap_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScrollMap, i32);
pub type FD_PuidClassCall2_ScrollMap_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::ScrollMap::PuidClassCall2_ScrollMap_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_ScrollMap_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScrollMap);
pub type FD_PuidClassCall2_SoundNovelAction_Bool_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::SoundNovelAction::PuidClassCall2_SoundNovelAction_Bool,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_SoundNovelAction_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::SoundNovelAction) -> bool;
pub type FD_PuidClassCall2_SoundNovelAction_Void_HashedStringRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: SoundNovelAction :: PuidClassCall2_SoundNovelAction_Void_HashedStringRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_SoundNovelAction_Void_HashedStringRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::SoundNovelAction,
    *mut crate::bindings::hap::HashedString,
);
pub type FD_PuidClassCall2_SoundNovelAction_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::SoundNovelAction::PuidClassCall2_SoundNovelAction_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_SoundNovelAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::SoundNovelAction);
pub type FD_PuidClassCall2_StateObject_Bool_StateRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::StateObject::PuidClassCall2_StateObject_Bool_StateRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_StateObject_Bool_StateRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::StateObject,
    *mut crate::bindings::hap::State,
) -> bool;
pub type FD_PuidClassCall2_TalkMan_Bool_PuidProxy_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::TalkMan::PuidClassCall2_TalkMan_Bool_PuidProxy,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_TalkMan_Bool_PuidProxy_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::TalkMan,
    *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
) -> bool;
pub type FD_PuidClassCall2_TalkMan_Void_PuidProxy_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::TalkMan::PuidClassCall2_TalkMan_Void_PuidProxy,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_TalkMan_Void_PuidProxy_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::TalkMan,
    *mut crate::bindings::app::entity_layout::EntityGetPuidProxy,
);
pub type FD_PuidClassCall2_TimeCountAction_Bool_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: TimeCountAction :: PuidClassCall2_TimeCountAction_Bool_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_TimeCountAction_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::TimeCountAction) -> bool;
pub type FD_PuidClassCall2_TimeCountAction_Uint64_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: TimeCountAction :: PuidClassCall2_TimeCountAction_Uint64_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_TimeCountAction_Uint64_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::TimeCountAction) -> u64;
pub type FD_PuidClassCall2_TimeCountAction_Uint_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: TimeCountAction :: PuidClassCall2_TimeCountAction_Uint_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_TimeCountAction_Uint_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::TimeCountAction) -> u32;
pub type FD_PuidClassCall2_TimeCountAction_Void_Int_StateRef_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: TimeCountAction :: PuidClassCall2_TimeCountAction_Void_Int_StateRef , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_TimeCountAction_Void_Int_StateRef_member = unsafe extern "C" fn(
    *mut crate::bindings::hap::TimeCountAction,
    i32,
    *mut crate::bindings::hap::State,
);
pub type FD_PuidClassCall2_TimeCountAction_Void_Int_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: TimeCountAction :: PuidClassCall2_TimeCountAction_Void_Int , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_TimeCountAction_Void_Int_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::TimeCountAction, i32);
pub type FD_PuidClassCall2_TimeCountAction_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::TimeCountAction::PuidClassCall2_TimeCountAction_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_TimeCountAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::TimeCountAction);
pub type FD_PuidClassCall2_TravelPointAction_Bool_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: TravelPointAction :: PuidClassCall2_TravelPointAction_Bool , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_TravelPointAction_Bool_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::TravelPointAction) -> bool;
pub type FD_PuidClassCall2_TravelPointAction_Void_Int_Const_call = unsafe extern "C" fn (* mut crate :: bindings :: hap :: detail :: puid :: TravelPointAction :: PuidClassCall2_TravelPointAction_Void_Int_Const , * mut i32 , * mut crate :: bindings :: hap :: Puid , * mut crate :: bindings :: lib :: InputArchive) -> bool ;
pub type FD_PuidClassCall2_TravelPointAction_Void_Int_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::TravelPointAction, i32);
pub type FD_PuidClassCall2_UITimerAction_Bool_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::UITimerAction::PuidClassCall2_UITimerAction_Bool_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_UITimerAction_Bool_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::UITimerAction) -> bool;
pub type FD_PuidClassCall2_UITimerAction_Uint_Const_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::UITimerAction::PuidClassCall2_UITimerAction_Uint_Const,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_UITimerAction_Uint_Const_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::UITimerAction) -> u32;
pub type FD_PuidClassCall2_UITimerAction_Void_Float_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::UITimerAction::PuidClassCall2_UITimerAction_Void_Float,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_UITimerAction_Void_Float_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::UITimerAction, f32);
pub type FD_PuidClassCall2_UITimerAction_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::UITimerAction::PuidClassCall2_UITimerAction_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_UITimerAction_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::hap::UITimerAction);
pub type FD_PuidClassCall2_cPf30_Bool_StateRef_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::cPf30::PuidClassCall2_cPf30_Bool_StateRef,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_cPf30_Bool_StateRef_member = unsafe extern "C" fn(
    *mut crate::bindings::UI::cPF::cPf30,
    *mut crate::bindings::hap::State,
) -> bool;
pub type FD_PuidClassCall2_cPf30_Void_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::detail::puid::cPf30::PuidClassCall2_cPf30_Void,
    *mut i32,
    *mut crate::bindings::hap::Puid,
    *mut crate::bindings::lib::InputArchive,
) -> bool;
pub type FD_PuidClassCall2_cPf30_Void_member =
    unsafe extern "C" fn(*mut crate::bindings::UI::cPF::cPf30);
pub type FD_ReadUnitExternal_vOpenExternalContainer = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
    *mut crate::bindings::Hw::cFmerge,
    *mut crate::bindings::Event::DataId,
) -> bool;
pub type FD_ReadUnit_vApplyDebugTrackEdit = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
    u32,
    u32,
    u32,
) -> crate::bindings::BOOL;
pub type FD_ReadUnit_vBeginLoad = unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit);
pub type FD_ReadUnit_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
    u32,
) -> *mut crate::bindings::Event::ReadUnit;
pub type FD_ReadUnit_vGetDebugPath =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit, *mut crate::c_str, u32);
pub type FD_ReadUnit_vGetSceneData = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
)
    -> *mut crate::bindings::Event::SceneData;
pub type FD_ReadUnit_vInit = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
    *mut crate::bindings::Event::DataId,
    u32,
    i32,
) -> crate::bindings::BOOL;
pub type FD_ReadUnit_vIsBusy =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit) -> crate::bindings::BOOL;
pub type FD_ReadUnit_vIsLoading =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit) -> bool;
pub type FD_ReadUnit_vIsReady = unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit) -> bool;
pub type FD_ReadUnit_vNotifySectionFlag =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit, i32, u32) -> crate::bindings::BOOL;
pub type FD_ReadUnit_vReplaceActorAndRespawn =
    unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit, *mut ()) -> crate::bindings::BOOL;
pub type FD_ReadUnit_vSpawnActorFromData = unsafe extern "C" fn(
    *mut crate::bindings::Event::ReadUnit,
    *mut crate::bindings::Event::ActorObjEntry,
) -> crate::bindings::BOOL;
pub type FD_ReadUnit_vUnload = unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit);
pub type FD_ReadUnit_vUpdate = unsafe extern "C" fn(*mut crate::bindings::Event::ReadUnit);
pub type FD_SceneBehaviorSystem_vCleanup =
    unsafe extern "C" fn(*mut crate::bindings::Hw::SceneBehaviorSystem);
pub type FD_SceneBehaviorSystem_vInit =
    unsafe extern "C" fn(*mut crate::bindings::Hw::SceneBehaviorSystem);
pub type FD_ScriptExport_call = unsafe extern "C" fn(
    *mut crate::bindings::hap::Script_Export_Functions,
    *mut crate::bindings::hap::ScriptConvertParam,
    *mut (),
    i32,
    *mut crate::bindings::hap::ScriptConvertParam,
) -> bool;
pub type FD_ScriptExport_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::Script_Export_Functions,
        u64,
    ) -> *mut crate::bindings::hap::Script_Export_Functions;
pub type FD_SeqDataHolder_v24 =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder) -> crate::bindings::BOOL;
pub type FD_SeqDataHolder_v26 = unsafe extern "C" fn(
    *mut crate::bindings::Event::SeqDataHolder,
    *mut crate::bindings::Event::DataId,
    i32,
) -> crate::bindings::BOOL;
pub type FD_SeqDataHolder_vClampAndSortEntry =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder, i32) -> i32;
pub type FD_SeqDataHolder_vClearEntries =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder);
pub type FD_SeqDataHolder_vFormatSeqPath = unsafe extern "C" fn(
    *mut crate::bindings::Event::SeqDataHolder,
    i32,
    *mut crate::c_str,
    u32,
    *mut crate::bindings::Event::DataId,
);
pub type FD_SeqDataHolder_vGetCount =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder) -> i32;
pub type FD_SeqDataHolder_vGetEntry = unsafe extern "C" fn(
    *mut crate::bindings::Event::SeqDataHolder,
    i32,
) -> *mut crate::bindings::Event::SeqBase;
pub type FD_SeqDataHolder_vGetEntryMut =
    unsafe extern "C" fn(
        *mut crate::bindings::Event::SeqDataHolder,
        i32,
    ) -> *mut crate::bindings::Event::SeqBase;
pub type FD_SeqDataHolder_vGetKeyDuration =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder, i32, i32) -> f32;
pub type FD_SeqDataHolder_vGetKeyLeadDuration =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder, i32, i32) -> f32;
pub type FD_SeqDataHolder_vGetSeqName =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder) -> *mut crate::c_str;
pub type FD_SeqDataHolder_vHasEntryAtOrAfterCut =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder, i32) -> crate::bindings::BOOL;
pub type FD_SeqDataHolder_vHasEntryForActor = unsafe extern "C" fn(
    *mut crate::bindings::Event::SeqDataHolder,
    crate::bindings::app::Enums::eObj,
    i32,
) -> crate::bindings::BOOL;
pub type FD_SeqDataHolder_vPruneInvalidEntries =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder);
pub type FD_SeqDataHolder_vRebuildStartFramesAndSort =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder);
pub type FD_SeqDataHolder_vRemoveEntryAt =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder, i32) -> i32;
pub type FD_SeqDataHolder_vResolveLaunches =
    unsafe extern "C" fn(*mut crate::bindings::Event::SeqDataHolder);
pub type FD_SharedCoreImpl_vDestroySelf_ =
    unsafe extern "C" fn(*mut crate::bindings::cModel::BehaviorEx::SharedCoreImpl_AllocatorByHeap);
pub type FD_SharedCoreImpl_vDisposeObject =
    unsafe extern "C" fn(*mut crate::bindings::cModel::BehaviorEx::SharedCoreImpl_AllocatorByHeap);
pub type FD_SharedCoreImpl_vFree = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: BehaviorEx :: SharedCoreImpl_AllocatorByHeap , u32) -> * mut crate :: bindings :: cModel :: BehaviorEx :: SharedCoreImpl_AllocatorByHeap ;
pub type FD_StateMachineContext_vFree = unsafe extern "C" fn (* mut crate :: bindings :: cModel :: Behavior :: StateMachine :: StateMachineContext , u32) -> * mut crate :: bindings :: cModel :: Behavior :: StateMachine :: StateMachineContext ;
pub type FD_StateMachineContext_vGetDowncastList = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineContext,
) -> *mut ();
pub type FD_TbbThreadGroup_GetNumThreads =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_TbbThreadGroup) -> i32;
pub type FD_TbbThreadGroup_Initialise =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_TbbThreadGroup);
pub type FD_TbbThreadGroup_Release =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_TbbThreadGroup);
pub type FD_TbbThreadGroup_RunTasks = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_TbbThreadGroup,
    *mut (),
);
pub type FD_TbbThreadGroup_Shutdown =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_TbbThreadGroup);
pub type FD_TbbThreadGroup_dtor =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::Enlighten_TbbThreadGroup,
        u32,
    ) -> *mut crate::bindings::Effect::Enlighten::Enlighten_TbbThreadGroup;
pub type FD_Tsf_AddRef = *mut ();
pub type FD_Tsf_QueryInterface = *mut ();
pub type FD_Tsf_Release = *mut ();
pub type FD_UIExtensionFactory =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::Extend::cUIExtAllocator,
    ) -> *mut crate::bindings::UI::Extend::cUIExtendBase;
pub type FD_UIMiniMapManager_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::UIMiniMapManager,
        u64,
    ) -> *mut crate::bindings::UI::UIMiniMapManager;
pub type FD_UIPauseMapManager_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::MainMenuTabs::UIPauseMapManager,
        u64,
    ) -> *mut crate::bindings::UI::MainMenuTabs::UIPauseMapManager;
pub type FD_Unk_AddRef = unsafe extern "C" fn(*mut ()) -> u32;
pub type FD_Unk_QueryInterface = unsafe extern "C" fn(*mut (), *mut (), *mut *mut ()) -> i32;
pub type FD_Unk_Release = unsafe extern "C" fn(*mut ()) -> u32;
pub type FD_UpdateManager_AllocateCubeMap = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut (),
    *mut (),
    i32,
    *mut crate::bindings::Math::Matrix4x4f,
) -> *mut ();
pub type FD_UpdateManager_AllocateDynamicObject = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut crate::bindings::Effect::Enlighten::EnlightenDynamicObjectInput,
    i32,
) -> *mut ();
pub type FD_UpdateManager_AllocateProbeSet = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut (),
    bool,
    *mut (),
    i32,
    *mut crate::bindings::Effect::Enlighten::Geo_GeoGuid,
) -> *mut ();
pub type FD_UpdateManager_AllocateSystem =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
        *mut (),
        *mut (),
        *mut (),
        i32,
    ) -> *mut crate::bindings::Effect::Enlighten::Enlighten_BaseSystem;
pub type FD_UpdateManager_EnqueueAddCubeMap = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut (),
) -> bool;
pub type FD_UpdateManager_EnqueueAddDynamicObject = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut (),
) -> bool;
pub type FD_UpdateManager_EnqueueAddProbeSet = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut (),
) -> bool;
pub type FD_UpdateManager_EnqueueAddSystem = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut crate::bindings::Effect::Enlighten::Enlighten_BaseSystem,
) -> bool;
pub type FD_UpdateManager_EnqueueRemoveGuid = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut crate::bindings::Effect::Enlighten::Geo_GeoGuid,
);
pub type FD_UpdateManager_EnqueueRemoveSystem = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut crate::bindings::Effect::Enlighten::Geo_GeoGuid,
    u32,
);
pub type FD_UpdateManager_EnqueueSetAllUpdateCounters =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager, i32);
pub type FD_UpdateManager_EnqueueSetSystemUpdateVisitor = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut (),
) -> bool;
pub type FD_UpdateManager_EnqueueSetWorkerParams = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut crate::bindings::Effect::Enlighten::EnlightenWorkerParams,
) -> bool;
pub type FD_UpdateManager_EnqueueUpdateEmissiveEnvironment = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut crate::bindings::Effect::Enlighten::Geo_GeoGuid,
    i32,
    *mut crate::bindings::Math::cVec4,
);
pub type FD_UpdateManager_GetCubeMapTexture =
    unsafe extern "C" fn(
        *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
        *mut crate::bindings::Effect::Enlighten::Geo_GeoGuid,
    ) -> *mut crate::bindings::Effect::Enlighten::EnlightenGpuTexture;
pub type FD_UpdateManager_GetDynamicObjectShCoeff = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut crate::bindings::Effect::Enlighten::Geo_GeoGuid,
    *mut crate::bindings::Effect::Enlighten::GeoSphericalHarmonics,
    *mut crate::bindings::Effect::Enlighten::GeoSphericalHarmonics,
    *mut crate::bindings::Effect::Enlighten::GeoSphericalHarmonics,
) -> bool;
pub type FD_UpdateManager_Release =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager);
pub type FD_UpdateManager_RemoveFromDynamicObjectList = unsafe extern "C" fn(
    *mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager,
    *mut crate::bindings::Effect::Enlighten::Geo_GeoGuid,
) -> *mut ();
pub type FD_UpdateManager_ThisOnly =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager);
pub type FD_UpdateManager_Update =
    unsafe extern "C" fn(*mut crate::bindings::Effect::Enlighten::Enlighten_IUpdateManager);
pub type FD_WWiseUserCallback = unsafe extern "C" fn(i32, u32, *mut crate::c_str);
pub type FD_WaypointLinkNodeArray_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Route::WaypointLinkNodeArray,
        u32,
    ) -> *mut crate::bindings::cModel::Route::WaypointLinkNodeArray;
pub type FD_WaypointLinkNodeArray_vGetSize =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Route::WaypointLinkNodeArray) -> u64;
pub type FD_WaypointLinkNodeArray_vInsert = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Route::WaypointLinkNodeArray,
    *mut u16,
    *mut u16,
) -> *mut u16;
pub type FD_WaypointLinkNodeArray_vPushBack = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Route::WaypointLinkNodeArray,
    *mut u16,
) -> bool;
pub type FD_WaypointLinkNodeArray_vReserve =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Route::WaypointLinkNodeArray, u64);
pub type FD_WaypointNodeArray_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Route::WaypointNodeArray,
        u32,
    ) -> *mut crate::bindings::cModel::Route::WaypointNodeArray;
pub type FD_WaypointNodeArray_vGetSize =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Route::WaypointNodeArray) -> u64;
pub type FD_WaypointNodeArray_vInsert = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Route::WaypointNodeArray,
    *mut crate::bindings::cModel::Route::WaypointNode,
) -> bool;
pub type FD_WaypointNodeArray_vInsertAt =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Route::WaypointNodeArray,
        *mut crate::bindings::cModel::Route::WaypointNode,
        *mut crate::bindings::cModel::Route::WaypointNode,
    ) -> *mut crate::bindings::cModel::Route::WaypointNode;
pub type FD_WaypointNodeArray_vReserve =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Route::WaypointNodeArray, u64);
pub type FD_cDataContainer_vFree = unsafe extern "C" fn(
    *mut crate::bindings::UI::cDataContainer,
    u32,
)
    -> *mut crate::bindings::UI::cDataContainer;
pub type FD_cDataHolder_vFree = unsafe extern "C" fn(
    *mut crate::bindings::UI::cDataHolder,
    u32,
) -> *mut crate::bindings::UI::cDataHolder;
pub type FD_cMessageHolder_vFree = unsafe extern "C" fn(
    *mut crate::bindings::UI::cMessageHolder,
    u32,
)
    -> *mut crate::bindings::UI::cMessageHolder;
pub type FD_cMsgCtrl_vFree = unsafe extern "C" fn(
    *mut crate::bindings::UI::cMsgCtrl,
    u32,
) -> *mut crate::bindings::UI::cMsgCtrl;
pub type FD_cShaderMemorizePS_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::cModelWork::cShaderMemorizePS,
        u32,
    ) -> *mut crate::bindings::cModel::cModelWork::cShaderMemorizePS;
pub type FD_cShaderMemorizeVS_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::cModelWork::cShaderMemorizeVS,
        u32,
    ) -> *mut crate::bindings::cModel::cModelWork::cShaderMemorizeVS;
pub type FD_cTexHolder_vFree = unsafe extern "C" fn(
    *mut crate::bindings::UI::cTexHolder,
    u32,
) -> *mut crate::bindings::UI::cTexHolder;
pub type FD_cTextureContainer_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::cTextureContainer,
        u32,
    ) -> *mut crate::bindings::UI::cTextureContainer;
pub type FD_cTextureImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::Graphics::cTextureImpl,
        u32,
    ) -> *mut crate::bindings::Hw::Graphics::cTextureImpl;
pub type FD_cUIExtendBase_vClear =
    unsafe extern "C" fn(*mut crate::bindings::UI::Extend::cUIExtendBase);
pub type FD_cUIExtendBase_vParse = unsafe extern "C" fn(
    *mut crate::bindings::UI::Extend::cUIExtendBase,
    *mut (),
) -> crate::bindings::BOOL;
pub type FD_cXmlBinary_GetAttributeByIndex =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::cXmlBinary,
        *mut crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
        crate::bindings::Managers::Parsing::Xml::cXmlNode,
        i32,
    ) -> *mut crate::bindings::Managers::Parsing::Xml::cXmlAttribute;
pub type FD_cXmlBinary_GetAttributeByName =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::cXmlBinary,
        *mut crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
        crate::bindings::Managers::Parsing::Xml::cXmlNode,
        *mut crate::c_str,
    ) -> *mut crate::bindings::Managers::Parsing::Xml::cXmlAttribute;
pub type FD_cXmlBinary_GetAttributeName = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut crate::c_str,
    u64,
) -> u64;
pub type FD_cXmlBinary_GetAttributeNamePtr = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
) -> *mut crate::c_str;
pub type FD_cXmlBinary_GetAttributeValueF32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut f32,
);
pub type FD_cXmlBinary_GetAttributeValueF32Array = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut f32,
    u64,
);
pub type FD_cXmlBinary_GetAttributeValueF64 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut f64,
);
pub type FD_cXmlBinary_GetAttributeValueFloat16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut f32,
);
pub type FD_cXmlBinary_GetAttributeValueFloat2 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut crate::bindings::Hw::cVec2,
);
pub type FD_cXmlBinary_GetAttributeValueFloat3 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut f32,
);
pub type FD_cXmlBinary_GetAttributeValueFloat3Array = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut f32,
    u64,
);
pub type FD_cXmlBinary_GetAttributeValueFloat4 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut crate::bindings::Math::cVec4,
);
pub type FD_cXmlBinary_GetAttributeValueHexS16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i16,
);
pub type FD_cXmlBinary_GetAttributeValueHexS32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i32,
);
pub type FD_cXmlBinary_GetAttributeValueHexS8 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i8,
);
pub type FD_cXmlBinary_GetAttributeValueHexU16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u16,
);
pub type FD_cXmlBinary_GetAttributeValueHexU32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u32,
);
pub type FD_cXmlBinary_GetAttributeValueHexU64 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u64,
);
pub type FD_cXmlBinary_GetAttributeValueHexU8 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u8,
);
pub type FD_cXmlBinary_GetAttributeValuePtr = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
) -> *mut crate::c_str;
pub type FD_cXmlBinary_GetAttributeValueS16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i16,
);
pub type FD_cXmlBinary_GetAttributeValueS16Array = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i16,
    u64,
);
pub type FD_cXmlBinary_GetAttributeValueS32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i32,
);
pub type FD_cXmlBinary_GetAttributeValueS32Array = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i32,
    u64,
);
pub type FD_cXmlBinary_GetAttributeValueS8 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i8,
);
pub type FD_cXmlBinary_GetAttributeValueS8Array = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut i8,
    u64,
);
pub type FD_cXmlBinary_GetAttributeValueString = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut crate::c_str,
    u64,
) -> u64;
pub type FD_cXmlBinary_GetAttributeValueStringAnsi = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut crate::c_str,
    u64,
) -> u64;
pub type FD_cXmlBinary_GetAttributeValueU16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u16,
);
pub type FD_cXmlBinary_GetAttributeValueU32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u32,
);
pub type FD_cXmlBinary_GetAttributeValueU32Array = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u32,
    u64,
);
pub type FD_cXmlBinary_GetAttributeValueU64 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u64,
);
pub type FD_cXmlBinary_GetAttributeValueU8 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut u8,
);
pub type FD_cXmlBinary_GetChildNodeByIndex =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::cXmlBinary,
        *mut crate::bindings::Managers::Parsing::Xml::cXmlNode,
        crate::bindings::Managers::Parsing::Xml::cXmlNode,
        i32,
    ) -> *mut crate::bindings::Managers::Parsing::Xml::cXmlNode;
pub type FD_cXmlBinary_GetChildNodeByName =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::cXmlBinary,
        *mut crate::bindings::Managers::Parsing::Xml::cXmlNode,
        crate::bindings::Managers::Parsing::Xml::cXmlNode,
        *mut crate::c_str,
    ) -> *mut crate::bindings::Managers::Parsing::Xml::cXmlNode;
pub type FD_cXmlBinary_GetChildNodesByName = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut crate::c_str,
    *mut crate::bindings::Managers::Parsing::Xml::cXmlNode,
) -> i32;
pub type FD_cXmlBinary_GetNodeName = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut crate::c_str,
    u64,
) -> u64;
pub type FD_cXmlBinary_GetNodeNamePtr = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
) -> *mut crate::c_str;
pub type FD_cXmlBinary_GetNodeValueF32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut f32,
);
pub type FD_cXmlBinary_GetNodeValueF64 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut f64,
);
pub type FD_cXmlBinary_GetNodeValueFloat16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut f32,
);
pub type FD_cXmlBinary_GetNodeValueFloat2 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut crate::bindings::Hw::cVec2,
);
pub type FD_cXmlBinary_GetNodeValueFloat3 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut f32,
);
pub type FD_cXmlBinary_GetNodeValueFloat4 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut crate::bindings::Math::cVec4,
);
pub type FD_cXmlBinary_GetNodeValueHexS16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut i16,
);
pub type FD_cXmlBinary_GetNodeValueHexS32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut i32,
);
pub type FD_cXmlBinary_GetNodeValueHexS8 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut i8,
);
pub type FD_cXmlBinary_GetNodeValueHexU16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut u16,
);
pub type FD_cXmlBinary_GetNodeValueHexU32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut u32,
);
pub type FD_cXmlBinary_GetNodeValueHexU64 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut u64,
);
pub type FD_cXmlBinary_GetNodeValueHexU8 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut u8,
);
pub type FD_cXmlBinary_GetNodeValuePtr = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
) -> *mut crate::c_str;
pub type FD_cXmlBinary_GetNodeValueS16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut i16,
);
pub type FD_cXmlBinary_GetNodeValueS32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut i32,
);
pub type FD_cXmlBinary_GetNodeValueS8 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut i8,
);
pub type FD_cXmlBinary_GetNodeValueString = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut crate::c_str,
    u64,
) -> u64;
pub type FD_cXmlBinary_GetNodeValueStringAnsi = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut crate::c_str,
    u64,
) -> u64;
pub type FD_cXmlBinary_GetNodeValueU16 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut u16,
);
pub type FD_cXmlBinary_GetNodeValueU32 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut u32,
);
pub type FD_cXmlBinary_GetNodeValueU64 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut u64,
);
pub type FD_cXmlBinary_GetNodeValueU8 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut u8,
);
pub type FD_cXmlBinary_GetNumAttributes = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
) -> i32;
pub type FD_cXmlBinary_GetNumChildren = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
) -> i32;
pub type FD_cXmlBinary_GetParentNode =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::cXmlBinary,
        *mut crate::bindings::Managers::Parsing::Xml::cXmlNode,
        crate::bindings::Managers::Parsing::Xml::cXmlNode,
    ) -> *mut crate::bindings::Managers::Parsing::Xml::cXmlNode;
pub type FD_cXmlBinary_GetRootNode =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::cXmlBinary,
        *mut crate::bindings::Managers::Parsing::Xml::cXmlNode,
    ) -> *mut crate::bindings::Managers::Parsing::Xml::cXmlNode;
pub type FD_cXmlBinary_IsAttributeName = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlAttribute,
    *mut crate::c_str,
) -> crate::bindings::BOOL;
pub type FD_cXmlBinary_IsNodeName = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
    crate::bindings::Managers::Parsing::Xml::cXmlNode,
    *mut crate::c_str,
) -> crate::bindings::BOOL;
pub type FD_cXmlBinary_IsValid = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::cXmlBinary,
) -> crate::bindings::BOOL;
pub type FD_cXmlBinary_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::cXmlBinary,
        u32,
    ) -> *mut crate::bindings::cModel::Behavior::cXmlBinary;
pub type FD_vBeginQuery = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cOcclusionQueryImpl,
) -> i32;
pub type FD_vClearBufferSrv =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, i32, u32) -> i32;
pub type FD_vClearIndexBuffer =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11) -> i32;
pub type FD_vClearTargets = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cClearTargetsParams,
) -> i32;
pub type FD_vClearTextureSrv = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cGfxResourceBinding,
) -> i32;
pub type FD_vClearUavUint = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
    u32,
) -> i32;
pub type FD_vClearVertexBuffer =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, u32) -> i32;
pub type FD_vCopyAuxTargetToTexture = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceImpl,
) -> i32;
pub type FD_vCopyRenderTargetToTexture = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    i32,
) -> i32;
pub type FD_vDraw = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::cGfxDrawParams,
) -> crate::bindings::BOOL;
pub type FD_vDrawIndexed = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::cGfxDrawIndexedParams,
) -> i32;
pub type FD_vDrawIndexedInstanced = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::cGfxDrawIndexedParams,
    u32,
) -> i32;
pub type FD_vDrawIndexedInstancedIndirect = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::cGfxDrawParams,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
    u32,
) -> i32;
pub type FD_vDrawInstanced = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::cGfxDrawParams,
    u32,
) -> i32;
pub type FD_vDrawInstancedIndirect = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::cGfxDrawParams,
    *mut crate::bindings::Effect::cIndirectArgsBuffer,
    u32,
) -> i32;
pub type FD_vEndQuery = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cOcclusionQueryImpl,
) -> i32;
pub type FD_vFlush = unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11);
pub type FD_vForceCheckUpdate = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::hap::ActionUpdateContext,
);
pub type FD_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    u32,
) -> *mut crate::bindings::hap::Action;
pub type FD_vGetClassNode =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::Action,
    ) -> *mut crate::bindings::hap::hapArea::HapActionNode;
pub type FD_vGetResourceParam4 = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cGfxResourceBinding,
) -> u32;
pub type FD_vGetTargetHeight =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11) -> u32;
pub type FD_vGetTargetWidth =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11) -> u32;
pub type FD_vGetTypeId =
    unsafe extern "C" fn(*mut crate::bindings::hap::Action) -> crate::bindings::lib::TypeId;
pub type FD_vHandleCommand = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::hap::hap_action_state,
) -> bool;
pub type FD_vInitState = unsafe extern "C" fn(*mut crate::bindings::hap::Action) -> bool;
pub type FD_vIsKindOf =
    unsafe extern "C" fn(*mut crate::bindings::hap::Action, crate::bindings::lib::TypeId) -> bool;
pub type FD_vMapBufferAltWriteDiscard = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut *mut (),
    *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
) -> i32;
pub type FD_vMapBufferWriteDiscard = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut *mut (),
    *mut crate::bindings::Hw::cVertexBufferImpl,
) -> i32;
pub type FD_vMapTextureRead = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
) -> i32;
pub type FD_vMapTextureWriteDiscard = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
) -> i32;
pub type FD_vNop0 = unsafe extern "C" fn() -> i32;
pub type FD_vNop1 = unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11) -> i32;
pub type FD_vNop1b = unsafe extern "C" fn() -> i32;
pub type FD_vNop1c = unsafe extern "C" fn() -> i32;
pub type FD_vOnClear = unsafe extern "C" fn(*mut crate::bindings::hap::Action);
pub type FD_vOnDisable = unsafe extern "C" fn(*mut crate::bindings::hap::Action);
pub type FD_vOnEnable = unsafe extern "C" fn(*mut crate::bindings::hap::Action);
pub type FD_vOnExecute = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::hap::ActionUpdateContext,
);
pub type FD_vOnReset =
    unsafe extern "C" fn(*mut crate::bindings::hap::Action, *mut crate::bindings::hap::State);
pub type FD_vOnSuspend = unsafe extern "C" fn(*mut crate::bindings::hap::Action, bool);
pub type FD_vParse = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type FD_vResolveOrCopyRenderTarget = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::RenderTarget::cRenderTargetImpl,
    i32,
    *mut crate::bindings::Hw::Graphics::cResolveRect,
    u8,
) -> i32;
pub type FD_vSerializeSaveState = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type FD_vSetBlendFactor =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, u32) -> i32;
pub type FD_vSetBlendState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::BlendState::cBlendStateImpl,
) -> i32;
pub type FD_vSetBufferSrv = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    i32,
    u32,
    *mut crate::bindings::Hw::Graphics::cComputeBufferSet,
) -> i32;
pub type FD_vSetConstantBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cGfxConstantBufferBinding,
    *mut crate::bindings::cModel::cModelWork::cConstantBufferImpl,
) -> i32;
pub type FD_vSetDepthStencilState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::DepthStencilState::cDepthStencilStateImpl,
) -> i32;
pub type FD_vSetIndexBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
) -> i32;
pub type FD_vSetInputLayout = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::cVertexLayoutImpl,
) -> i32;
pub type FD_vSetPatchControlPoints =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, u32) -> i32;
pub type FD_vSetPixelShader = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cShaderObject,
) -> i32;
pub type FD_vSetRasterizerState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::RasterizeState::cRasterizeStateImpl,
) -> i32;
pub type FD_vSetRenderTargets = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cRenderTargetBinding,
    *mut crate::bindings::cModel::cModelWork::cDisplayImpl,
) -> i32;
pub type FD_vSetRenderTargetsAndUav = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    u32,
    *mut crate::bindings::Hw::Graphics::cComputeContextRecord,
    u32,
) -> i32;
pub type FD_vSetSampler = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cGfxResourceBinding,
    *mut crate::bindings::Hw::Graphics::cSamplerStateImpl,
) -> i32;
pub type FD_vSetScissorRect =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, i32, i32, i32, i32) -> i32;
pub type FD_vSetSingleRenderTarget = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::cModel::cModelWork::cDisplayImpl,
    *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceImpl,
) -> i32;
pub type FD_vSetTextureSrv = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cGfxResourceBinding,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
    i32,
) -> i32;
pub type FD_vSetTopologyOverride =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, u32) -> i32;
pub type FD_vSetUavOnly =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, u32, u32) -> i32;
pub type FD_vSetVertexBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    u32,
    *mut crate::bindings::Hw::cVertexBufferImpl,
) -> i32;
pub type FD_vSetVertexShader = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cShaderObject,
) -> i32;
pub type FD_vSetViewport = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    i32,
    i32,
    i32,
    i32,
    f32,
    f32,
) -> i32;
pub type FD_vUnmapBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::cVertexBufferImpl,
) -> i32;
pub type FD_vUnmapBufferAlt = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
) -> i32;
pub type FD_vUnmapTexture = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cTextureImpl,
) -> i32;
pub type FD_vUpdate = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::hap::ActionUpdateContext,
);
pub type FD_vUpdateBufferData = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::cModel::cModelWork::cConstantBufferImpl,
    *mut (),
    u64,
) -> i32;
pub type FD_vVisitNodeChain =
    unsafe extern "C" fn(*mut crate::bindings::hap::Action, *mut ()) -> bool;
pub type FnFileReadListenerVFree = unsafe extern "C" fn(
    *mut crate::bindings::FileRead::Listener,
    u32,
)
    -> *mut crate::bindings::FileRead::Listener;
pub type FnFileReadListenerVIsFileUseReadyEnd = unsafe extern "C" fn(
    *mut crate::bindings::FileRead::Listener,
    *mut crate::bindings::FileRead::FileLoadEvent,
) -> crate::bindings::BOOL;
pub type FnFileReadListenerVOnFileReadEnd = unsafe extern "C" fn(
    *mut crate::bindings::FileRead::Listener,
    *mut crate::bindings::FileRead::FileLoadEvent,
);
pub type FnFileReadListenerVOnFileRelease = unsafe extern "C" fn(
    *mut crate::bindings::FileRead::Listener,
    *mut crate::bindings::FileRead::FileLoadEvent,
);
pub type FnFileReadListenerVOnFileUseReadyStart = unsafe extern "C" fn(
    *mut crate::bindings::FileRead::Listener,
    *mut crate::bindings::FileRead::FileLoadEvent,
) -> crate::bindings::BOOL;
pub type FnFileReadListenerVOnWorkRelease = unsafe extern "C" fn(
    *mut crate::bindings::FileRead::Listener,
    *mut crate::bindings::FileRead::FileLoadEvent,
);
pub type FnHeapVAllocBlock = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cHeapInstanceBase,
    u64,
    u64,
    i32,
) -> *mut crate::bindings::Hw::cHeapAllocNode;
pub type FnHeapVDtor = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cHeapInstanceBase,
    u64,
) -> *mut crate::bindings::Hw::cHeapInstanceBase;
pub type FnHeapVFreeBlock = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cHeapInstanceBase,
    *mut crate::bindings::Hw::cHeapAllocNode,
);
pub type FnHeapVGetAllocSize =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cHeapInstanceBase, *mut ()) -> u64;
pub type FnHeapVGetNextRequest =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cHeapInstanceBase, *mut ()) -> *mut ();
pub type FnHeapVInitialize = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cHeapInstanceBase,
    *mut (),
    u64,
    i32,
    u32,
) -> i32;
pub type FnMemDevAllocSysMem =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cMemoryDeviceImpl, *mut *mut (), u64) -> i32;
pub type FnMemDevFreeSysMem =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cMemoryDeviceImpl, *mut *mut ());
pub type FnMemDevGetDefaultAlignment = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cMemoryDeviceImpl,
    crate::bindings::Hw::EMemDeviceType,
) -> u64;
pub type FnMemDevVDtor = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cMemoryDeviceBase,
    u64,
) -> *mut crate::bindings::Hw::cMemoryDeviceBase;
pub type HackingEnemyManager_vAlignEnemiesToSurface =
    unsafe extern "C" fn(*mut crate::bindings::EnemyHacking::HackingEnemyManager);
pub type HackingEnemyManager_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::EnemyHacking::HackingEnemyManager,
        u32,
    ) -> *mut crate::bindings::EnemyHacking::HackingEnemyManager;
pub type HackingEnemyManager_vGetAttackIntervalRange = unsafe extern "C" fn(
    *mut crate::bindings::EnemyHacking::HackingEnemyManager,
    *mut f32,
    *mut f32,
    *mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy,
);
pub type HackingEnemyManager_vGetNearestEndrollTarget =
    unsafe extern "C" fn(
        *mut crate::bindings::EnemyHacking::HackingEnemyManager,
        *mut crate::bindings::Hw::cVec3,
        f32,
    ) -> *mut crate::bindings::cModel::Behavior::Entity;
pub type HackingEnemyManager_vGetNearestTarget =
    unsafe extern "C" fn(
        *mut crate::bindings::EnemyHacking::HackingEnemyManager,
        *mut crate::bindings::Hw::cVec3,
        f32,
    ) -> *mut crate::bindings::cModel::Behavior::Entity;
pub type HackingEnemyManager_vRegister = unsafe extern "C" fn(
    *mut crate::bindings::EnemyHacking::HackingEnemyManager,
    *mut crate::bindings::cModel::Behavior::Entity,
);
pub type HackingEnemyManager_vScaleAttackIntervals =
    unsafe extern "C" fn(*mut crate::bindings::EnemyHacking::HackingEnemyManager, *mut f32);
pub type HackingEnemyManager_vStub4 =
    unsafe extern "C" fn(*mut crate::bindings::EnemyHacking::HackingEnemyManager);
pub type HackingEnemyManager_vUpdate =
    unsafe extern "C" fn(*mut crate::bindings::EnemyHacking::HackingEnemyManager);
pub type HackingEnemy_vApplyDifficultyAndInitParams =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HackingEnemy_vInitAttackParams =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HackingEnemy_vInitDamageExt =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HackingEnemy_vInitPostParams =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HackingEnemy_vProcessDamage = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy,
) -> crate::bindings::BOOL;
pub type HackingEnemy_vSetupCollisionAndAttack =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HackingEnemy_vUpdateAttack =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HackingEnemy_vUpdateContactAttack =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HackingEnemy_vUpdateMain =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HackingEnemy_vUpdateMovement =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy);
pub type HandleContent_vFree = unsafe extern "C" fn(
    *mut crate::bindings::app::HandleContent,
    u32,
) -> *mut crate::bindings::app::HandleContent;
pub type HandleContent_vGetByTypeId = unsafe extern "C" fn(
    *mut crate::bindings::app::HandleContent,
    crate::bindings::lib::TypeId,
) -> *mut ();
pub type HandleContent_vGetDefault =
    unsafe extern "C" fn(*mut crate::bindings::app::HandleContent) -> *mut ();
pub type HandleContent_vInitName =
    unsafe extern "C" fn(*mut crate::bindings::app::HandleContent, *mut ()) -> *mut ();
pub type HandleContent_vVoid = unsafe extern "C" fn(*mut crate::bindings::app::HandleContent);
pub type Hw_cConstantBufferBase_vFree =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cConstantBufferBase, u32);
pub type Hw_cConstantBufferBase_vUploadSlice = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cConstantBufferBase,
    *mut crate::bindings::cModel::cModelWork::cGraphicsSubmitInterface,
    *mut (),
    u64,
) -> i32;
pub type Hw_cGraphicContextDx11_vClearTargets =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, *mut u32) -> i32;
pub type Hw_cGraphicContextDx11_vGetTargetWidth =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11) -> u32;
pub type Hw_cGraphicContextDx11_vSetBlendState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::BlendState::cBlendStateImpl,
) -> i32;
pub type Hw_cGraphicContextDx11_vSetDepthStencilState = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::DepthStencilState::cDepthStencilStateImpl,
) -> i32;
pub type Hw_cGraphicContextDx11_vSetPixelShader = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cShaderObject,
) -> i32;
pub type Hw_cGraphicContextDx11_vSetRenderTargets = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut crate::bindings::Hw::Graphics::cRenderTargetBinding,
    *mut crate::bindings::cModel::cModelWork::cDisplayImpl,
) -> i32;
pub type Hw_cGraphicContextDx11_vSetResourceBinding =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, *mut u32, *mut ()) -> i32;
pub type Hw_cGraphicContextDx11_vSetVertexShader =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, *mut ()) -> i32;
pub type Hw_cGraphicContextDx11_vSetViewport = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    i32,
    i32,
    i32,
    i32,
    f32,
    f32,
) -> i32;
pub type Hw_cTexture_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Graphics::cTexture,
    u32,
) -> *mut crate::bindings::Hw::Graphics::cTexture;
pub type Hw_cTexture_vIsEmpty =
    unsafe extern "C" fn(*mut crate::bindings::Hw::Graphics::cTexture) -> i32;
pub type Hw_cTexture_vReset = unsafe extern "C" fn(*mut crate::bindings::Hw::Graphics::cTexture);
pub type IAkFileLocationResolver_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::IAkFileLocationResolver,
        u32,
    ) -> *mut crate::bindings::Hw::IAkFileLocationResolver;
pub type IAkFileLocationResolver_vOpenByFileID =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::IAkFileLocationResolver,
        u32,
        i32,
        *mut crate::bindings::app::wwise::AkFileSystemFlags,
        *mut bool,
        *mut crate::bindings::Hw::PgIOHookDeferredCRI_FileInfo,
    ) -> crate::bindings::app::wwise::AKRESULT;
pub type IAkFileLocationResolver_vOpenByFilePath =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::IAkFileLocationResolver,
        *mut crate::wchar_t,
        i32,
        *mut crate::bindings::app::wwise::AkFileSystemFlags,
        *mut bool,
        *mut crate::bindings::Hw::PgIOHookDeferredCRI_FileInfo,
    ) -> crate::bindings::app::wwise::AKRESULT;
pub type IAkLowLevelIOHook_vClose = unsafe extern "C" fn(
    *mut crate::bindings::Hw::IAkLowLevelIOHook,
    *mut crate::bindings::Hw::PgIOHookDeferredCRI_FileInfo,
) -> crate::bindings::app::wwise::AKRESULT;
pub type IAkLowLevelIOHook_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::IAkLowLevelIOHook,
        u32,
    ) -> *mut crate::bindings::Hw::IAkLowLevelIOHook;
pub type IAkLowLevelIOHook_vGetBlockSize = unsafe extern "C" fn(
    *mut crate::bindings::Hw::IAkLowLevelIOHook,
    *mut crate::bindings::Hw::PgIOHookDeferredCRI_FileInfo,
) -> u32;
pub type IAkLowLevelIOHook_vGetDeviceData =
    unsafe extern "C" fn(*mut crate::bindings::Hw::IAkLowLevelIOHook) -> u32;
pub type IAkLowLevelIOHook_vGetDeviceDesc =
    unsafe extern "C" fn(*mut crate::bindings::Hw::IAkLowLevelIOHook, *mut ());
pub type It0004_vStateAppear = unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::It0004);
pub type It0004_vStateGateFail =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::It0004);
pub type It0004_vStateGatePass =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::It0004);
pub type It0004_vStateTerminate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::It0004);
pub type JobFn = unsafe extern "C" fn(*mut (), *mut ());
pub type LocationMixin_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::LocationMixin,
    u32,
) -> *mut crate::bindings::hap::LocationMixin;
pub type LocationMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type LocationMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type LocationMixin_vOnUninstall = unsafe extern "C" fn();
pub type LocationMixin_vParse = unsafe extern "C" fn(
    *mut crate::bindings::hap::LocationMixin,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type LocationMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::LocationMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type MatrixGet_depends_on =
    unsafe extern "C" fn(*mut crate::bindings::app::MatrixGet, *mut (), *mut ()) -> bool;
pub type MatrixGet_get_matrix = unsafe extern "C" fn(
    *mut crate::bindings::app::MatrixGet,
    *mut crate::bindings::Math::Matrix4x4f,
    *mut (),
) -> bool;
pub type MatrixGet_get_matrix_by_nParts = unsafe extern "C" fn(
    *mut crate::bindings::app::MatrixGet,
    *mut crate::bindings::Math::Matrix4x4f,
    i32,
    *mut (),
) -> bool;
pub type MatrixGet_get_pos = unsafe extern "C" fn(
    *mut crate::bindings::app::MatrixGet,
    *mut crate::bindings::Math::cVec4,
    crate::bindings::undefined8,
    *mut (),
) -> bool;
pub type MatrixGet_get_rot = unsafe extern "C" fn(
    *mut crate::bindings::app::MatrixGet,
    *mut crate::bindings::Math::cVec4,
    crate::bindings::undefined8,
    *mut (),
) -> bool;
pub type MatrixGet_vFree = unsafe extern "C" fn(
    *mut crate::bindings::app::MatrixGet,
    u32,
) -> *mut crate::bindings::app::MatrixGet;
pub type MatrixGet_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type MatrixGet_vOnInstall = unsafe extern "C" fn() -> bool;
pub type MatrixGet_vOnUninstall = unsafe extern "C" fn();
pub type MatrixGet_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::app::MatrixGet,
    crate::bindings::lib::TypeId,
) -> bool;
pub type MetaParamMixin_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::MetaParamMixin,
    u32,
) -> *mut crate::bindings::hap::MetaParamMixin;
pub type MetaParamMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type MetaParamMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type MetaParamMixin_vOnUninstall = unsafe extern "C" fn();
pub type MetaParamMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::MetaParamMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type Mixin_Action_ValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::Mixin_Action,
    crate::bindings::lib::TypeId,
) -> bool;
pub type Mixin_Action_get__type_id = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type Mixin_Action_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::Mixin_Action,
    u32,
) -> *mut crate::bindings::hap::Mixin_Action;
pub type Mixin_Action_vOnInstall = unsafe extern "C" fn() -> bool;
pub type Mixin_Action_vOnUninstall = unsafe extern "C" fn();
pub type Mixin_ClassClass_ValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::Mixin_ClassClass,
    crate::bindings::lib::TypeId,
) -> bool;
pub type Mixin_ClassClass_get__type_id = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type Mixin_ClassClass_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::Mixin_ClassClass,
        u32,
    ) -> *mut crate::bindings::hap::Mixin_ClassClass;
pub type Mixin_ClassClass_vOnInstall = unsafe extern "C" fn() -> bool;
pub type Mixin_ClassClass_vOnUninstall = unsafe extern "C" fn();
pub type MotionNode_get_rtti =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node) -> *mut ();
pub type MotionNode_vDeallocateDependencies =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node);
pub type MotionNode_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    u32,
) -> *mut crate::bindings::Animation::Motion::Node;
pub type MotionNode_vGetDuration =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node) -> f32;
pub type MotionNode_vGetProgressInSecs =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node) -> f32;
pub type MotionNode_vGetRootMotionDelta = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    *mut crate::bindings::Animation::RootPose,
    *mut crate::bindings::cModel::ModelTransform,
) -> crate::bindings::BOOL;
pub type MotionNode_vGetRootPoses = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    *mut crate::bindings::Animation::RootPose,
    *mut crate::bindings::Animation::RootPose,
    *mut crate::bindings::cModel::ModelTransform,
) -> crate::bindings::BOOL;
pub type MotionNode_vGetSeqSpeedScale = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    *mut f32,
    f32,
) -> crate::bindings::BOOL;
pub type MotionNode_vGetTotalTime =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node) -> f32;
pub type MotionNode_vGetWeightedDuration =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node, *mut f32, *mut f32);
pub type MotionNode_vIsDone =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node) -> crate::bindings::BOOL;
pub type MotionNode_vIsFinished =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node) -> crate::bindings::BOOL;
pub type MotionNode_vJumpTo = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    f32,
    *mut crate::bindings::Animation::Motion::Node,
);
pub type MotionNode_vReleaseFade =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node, f32);
pub type MotionNode_vSampleRootBone = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    *mut crate::bindings::Animation::RootPose,
    *mut crate::bindings::cModel::ModelTransform,
) -> crate::bindings::BOOL;
pub type MotionNode_vSetBones =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node, *mut i16, u32);
pub type MotionNode_vSetFlag = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    crate::bindings::Animation::Motion::MotionNodeFlags,
    crate::bindings::BOOL,
);
pub type MotionNode_vSetSeqTrackEnabled = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    crate::bindings::Animation::Motion::SeqTrackMask,
    crate::bindings::BOOL,
);
pub type MotionNode_vStop = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    *mut crate::bindings::cModel::Behavior::Entity,
    f32,
);
pub type MotionNode_vSweepTo = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    f32,
    *mut crate::bindings::Animation::Motion::Node,
);
pub type MotionNode_vTick =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node, f32, f32);
pub type MotionNode_vUpdateSeqTracks = unsafe extern "C" fn(
    *mut crate::bindings::Animation::Motion::Node,
    *mut crate::bindings::cModel::Behavior::Entity,
);
pub type MotionNode_vUpdateSpeed =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node);
pub type MotionNode_vUpdateWeight =
    unsafe extern "C" fn(*mut crate::bindings::Animation::Motion::Node);
pub type MrbClassWrapper_vBindValue = unsafe extern "C" fn(
    *mut crate::bindings::hap::MrubyClassWrapper,
    *mut crate::c_str,
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
    *mut (),
) -> bool;
pub type MrbClassWrapper_vBindVariant = unsafe extern "C" fn(
    *mut crate::bindings::hap::MrubyClassWrapper,
    *mut crate::c_str,
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
    *mut crate::bindings::lib::variants::Variant,
) -> bool;
pub type MrbClassWrapper_vBool =
    unsafe extern "C" fn(*mut crate::bindings::hap::MrubyClassWrapper) -> bool;
pub type MrbClassWrapper_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::MrubyClassWrapper,
        u32,
    ) -> *mut crate::bindings::hap::MrubyClassWrapper;
pub type MrbClassWrapper_vRegister = unsafe extern "C" fn(
    *mut crate::bindings::hap::MrubyClassWrapper,
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
);
pub type MrbClassWrapper_vResolveMethod = unsafe extern "C" fn(
    *mut crate::bindings::hap::MrubyClassWrapper,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
    *mut crate::bindings::hap::HashedString,
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
) -> bool;
pub type MultiConditionMixin_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::ConditionMixins::MultiConditionMixin,
        u32,
    ) -> *mut crate::bindings::hap::ConditionMixins::MultiConditionMixin;
pub type MultiConditionMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type MultiConditionMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type MultiConditionMixin_vOnUninstall = unsafe extern "C" fn();
pub type MultiConditionMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::ConditionMixins::MultiConditionMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type NPC_vHideModel = unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::NPC);
pub type NPC_vShowModel = unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::NPC);
pub type NoticeAreaManager_vClearAll =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::NoticeAreaManager);
pub type NoticeAreaManager_vDebugDraw =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::NoticeAreaManager);
pub type NoticeAreaManager_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::NoticeAreaManager,
        u32,
    ) -> *mut crate::bindings::cModel::Behavior::EmBase::NoticeAreaManager;
pub type NoticeAreaManager_vQueryFlags =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::EmBase::NoticeAreaManager,
        *mut crate::bindings::Hw::cVec3,
        f32,
    ) -> crate::bindings::cModel::Behavior::EmBase::NoticeAreaFlags;
pub type NoticeAreaManager_vRegister = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::NoticeAreaManager,
    *mut crate::bindings::cModel::Behavior::cObj,
    *mut crate::bindings::Hw::cVec3,
    f32,
    crate::bindings::cModel::Behavior::EmBase::NoticeAreaFlags,
    f32,
    f32,
) -> crate::bindings::BOOL;
pub type NoticeAreaManager_vRegisterAttached = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::NoticeAreaManager,
    *mut crate::bindings::cModel::Behavior::cObj,
    *mut crate::bindings::Hw::cVec3,
    f32,
    crate::bindings::cModel::Behavior::EmBase::NoticeAreaFlags,
    f32,
    f32,
    *mut crate::bindings::cModel::Behavior::cObj,
    i32,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Hw::cVec3,
) -> crate::bindings::BOOL;
pub type NoticeAreaManager_vUpdate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::EmBase::NoticeAreaManager);
pub type OrderByCRC = unsafe extern "C" fn(
    *mut crate::bindings::hap::ObjHashBucketNode,
    *mut crate::bindings::hap::ObjHashBucketNode,
) -> i32;
pub type PhaseTaskFn = unsafe extern "C" fn(*mut (), *mut ());
pub type Pl0000_FlagEvaluation = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000,
) -> crate::bindings::BOOL;
pub type Pl0000_vApplyDamage = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000,
    i32,
    crate::bindings::BOOL,
    f32,
    crate::bindings::BOOL,
    i32,
);
pub type Pl0000_vDeactivate =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000);
pub type Pl0000_vEmitSoundWithCharacterSuffix = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000,
    *mut crate::c_str,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
    crate::bindings::cModel::Behavior::SoundEventFlags,
) -> u32;
pub type Pl0000_vIsNoAttack = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000,
) -> crate::bindings::BOOL;
pub type Pl0000_vOnDealDamage =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000, i32);
pub type Pl0000_vOnKillEnemy =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000);
pub type Pl0000_vUpdateNpcCameraFade =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000);
pub type Pl0000_vUpdateTransparency =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000);
pub type Pl0000_vmethod_106 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000) -> i32;
pub type PuidMixin_collect_ids = unsafe extern "C" fn(
    *mut crate::bindings::hap::PuidMixin,
    *mut crate::generics::Array<u32>,
) -> bool;
pub type PuidMixin_get_by_id =
    unsafe extern "C" fn(*mut crate::bindings::hap::PuidMixin, u32) -> *mut ();
pub type PuidMixin_get_by_path =
    unsafe extern "C" fn(*mut crate::bindings::hap::PuidMixin, *mut crate::c_str) -> *mut ();
pub type PuidMixin_get_id_by_path =
    unsafe extern "C" fn(*mut crate::bindings::hap::PuidMixin, *mut crate::c_str) -> u32;
pub type PuidMixin_get_name = unsafe extern "C" fn(
    *mut crate::bindings::hap::PuidMixin,
    *mut crate::bindings::hap::HashedString,
    u32,
) -> bool;
pub type PuidMixin_get_name_forward = unsafe extern "C" fn(
    *mut crate::bindings::hap::PuidMixin,
    *mut crate::bindings::hap::HashedString,
    u32,
) -> bool;
pub type PuidMixin_get_node =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::PuidMixin,
        u32,
    ) -> *mut crate::bindings::hap::hapArea::HapActionNode;
pub type PuidMixin_get__type_id = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type PuidMixin_inherits_from = unsafe extern "C" fn(
    *mut crate::bindings::hap::PuidMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type PuidMixin_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::PuidMixin,
    u32,
) -> *mut crate::bindings::hap::PuidMixin;
pub type PuidMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type PuidMixin_vOnUninstall = unsafe extern "C" fn();
pub type RenderCallback = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Graphics::cGraphicsRenderContext,
    *mut crate::bindings::Hw::Graphics::RenderCallbackInfo,
    *mut (),
);
pub type RenderFrameCallback =
    unsafe extern "C" fn(*mut crate::bindings::Hw::Graphics::cGraphicsRenderContext);
pub type ResourceGet_collect_resources =
    unsafe extern "C" fn(*mut crate::bindings::app::ResourceGet, *mut (), *mut ()) -> bool;
pub type ResourceGet_disable =
    unsafe extern "C" fn(*mut crate::bindings::app::ResourceGet, *mut ()) -> bool;
pub type ResourceGet_enable =
    unsafe extern "C" fn(*mut crate::bindings::app::ResourceGet, *mut ()) -> bool;
pub type ResourceGet_is_enabled =
    unsafe extern "C" fn(*mut crate::bindings::app::ResourceGet, *mut ()) -> bool;
pub type ResourceGet_vFree = unsafe extern "C" fn(
    *mut crate::bindings::app::ResourceGet,
    u32,
) -> *mut crate::bindings::app::ResourceGet;
pub type ResourceGet_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type ResourceGet_vOnInstall = unsafe extern "C" fn() -> bool;
pub type ResourceGet_vOnUninstall = unsafe extern "C" fn();
pub type ResourceGet_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::app::ResourceGet,
    crate::bindings::lib::TypeId,
) -> bool;
pub type RouteGet_get_nearest_index = unsafe extern "C" fn(
    *mut crate::bindings::app::RouteGet,
    *mut crate::bindings::Math::cVec4,
    *mut (),
) -> i32;
pub type RouteGet_get_nearest_point = unsafe extern "C" fn(
    *mut crate::bindings::app::RouteGet,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut (),
) -> i32;
pub type RouteGet_get_node_count =
    unsafe extern "C" fn(*mut crate::bindings::app::RouteGet, *mut ()) -> u64;
pub type RouteGet_get_node_direction = unsafe extern "C" fn(
    *mut crate::bindings::app::RouteGet,
    *mut crate::bindings::Math::cVec4,
    i32,
    *mut (),
) -> bool;
pub type RouteGet_get_node_position = unsafe extern "C" fn(
    *mut crate::bindings::app::RouteGet,
    *mut crate::bindings::Math::cVec4,
    i32,
    *mut (),
) -> bool;
pub type RouteGet_get_parent_puid = unsafe extern "C" fn(
    *mut crate::bindings::app::RouteGet,
    *mut crate::bindings::hap::Puid,
    *mut (),
) -> bool;
pub type RouteGet_has_parent =
    unsafe extern "C" fn(*mut crate::bindings::app::RouteGet, *mut ()) -> bool;
pub type RouteGet_is_bit3_set =
    unsafe extern "C" fn(*mut crate::bindings::app::RouteGet, *mut ()) -> bool;
pub type RouteGet_is_loop =
    unsafe extern "C" fn(*mut crate::bindings::app::RouteGet, *mut ()) -> bool;
pub type RouteGet_vFree = unsafe extern "C" fn(
    *mut crate::bindings::app::RouteGet,
    u32,
) -> *mut crate::bindings::app::RouteGet;
pub type RouteGet_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteGet_vOnInstall = unsafe extern "C" fn() -> bool;
pub type RouteGet_vOnUninstall = unsafe extern "C" fn();
pub type RouteGet_vValidateTypeID =
    unsafe extern "C" fn(*mut crate::bindings::app::RouteGet, crate::bindings::lib::TypeId) -> bool;
pub type RouteMixinT_AutoRun_Node_add_node_at_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixinT_AutoRun_Node,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type RouteMixinT_AutoRun_Node_get_node__type_id =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteMixinT_AutoRun_Node_insert_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixinT_AutoRun_Node,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type RouteMixinT_AutoRun_Node_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixinT_AutoRun_Node,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type RouteMixinT_AutoRun_Node_remove_node_at =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixinT_AutoRun_Node, u64) -> bool;
pub type RouteMixinT_AutoRun_Node_reverse_node_order =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixinT_AutoRun_Node);
pub type RouteMixinT_AutoRun_Node_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::RouteMixinT_AutoRun_Node,
        u32,
    ) -> *mut crate::bindings::hap::RouteMixinT_AutoRun_Node;
pub type RouteMixinT_AutoRun_Node_vGetTypeID =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteMixinT_AutoRun_Node_vOnInstall = unsafe extern "C" fn() -> bool;
pub type RouteMixinT_AutoRun_Node_vOnUninstall = unsafe extern "C" fn();
pub type RouteMixinT_AutoRun_Node_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixinT_AutoRun_Node,
    crate::bindings::lib::TypeId,
) -> bool;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_add_node_at_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_clear_all_nodes = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
);
pub type RouteMixinT_EnemyGenerator_SpawnPoint_get_node =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
        u64,
    ) -> *mut crate::bindings::hap::Generator::points::SpawnPoint;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_get_node_checked =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
        u64,
    ) -> *mut crate::bindings::hap::Generator::points::SpawnPoint;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_get_node__type_id =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_insert_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_remove_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
    u64,
) -> bool;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_reverse_node_order = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
);
pub type RouteMixinT_EnemyGenerator_SpawnPoint_vFree = unsafe extern "C" fn (* mut crate :: bindings :: hap :: Generator :: RouteMixinT_EnemyGenerator_SpawnPoint , u32) -> * mut crate :: bindings :: hap :: Generator :: RouteMixinT_EnemyGenerator_SpawnPoint ;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_vGetTypeID =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_vOnInstall = unsafe extern "C" fn() -> bool;
pub type RouteMixinT_EnemyGenerator_SpawnPoint_vOnUninstall = unsafe extern "C" fn();
pub type RouteMixinT_EnemyGenerator_SpawnPoint_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::Generator::RouteMixinT_EnemyGenerator_SpawnPoint,
    crate::bindings::lib::TypeId,
) -> bool;
pub type RouteMixinT_RouteNode_add_node_at_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixinT_RouteNode,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type RouteMixinT_RouteNode_clear_all_nodes =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixinT_RouteNode);
pub type RouteMixinT_RouteNode_get_node =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::RouteMixinT_RouteNode,
        u64,
    ) -> *mut crate::bindings::hap::impl_::RouteNode;
pub type RouteMixinT_RouteNode_get_node_checked =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::RouteMixinT_RouteNode,
        u64,
    ) -> *mut crate::bindings::hap::impl_::RouteNode;
pub type RouteMixinT_RouteNode_get_node__type_id =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteMixinT_RouteNode_insert_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixinT_RouteNode,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type RouteMixinT_RouteNode_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixinT_RouteNode,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type RouteMixinT_RouteNode_remove_node_at =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixinT_RouteNode, u64) -> bool;
pub type RouteMixinT_RouteNode_reverse_node_order =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixinT_RouteNode);
pub type RouteMixinT_RouteNode_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::RouteMixinT_RouteNode,
        u32,
    ) -> *mut crate::bindings::hap::RouteMixinT_RouteNode;
pub type RouteMixinT_RouteNode_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteMixinT_RouteNode_vOnInstall = unsafe extern "C" fn() -> bool;
pub type RouteMixinT_RouteNode_vOnUninstall = unsafe extern "C" fn();
pub type RouteMixinT_RouteNode_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixinT_RouteNode,
    crate::bindings::lib::TypeId,
) -> bool;
pub type RouteMixin_add_node_at_local_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type RouteMixin_add_node_at_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type RouteMixin_add_node_at_world_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type RouteMixin_clear_all_nodes = unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixin);
pub type RouteMixin_get_node = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    u64,
) -> *mut crate::bindings::hap::impl_::RouteNode;
pub type RouteMixin_get_node_checked =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::RouteMixin,
        u64,
    ) -> *mut crate::bindings::hap::impl_::RouteNode;
pub type RouteMixin_get_node_count =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixin) -> u64;
pub type RouteMixin_get_node__type_id = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteMixin_get_point_count =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixin) -> u64;
pub type RouteMixin_insert_node_at = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    u64,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type RouteMixin_parse = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type RouteMixin_parse_node = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    *mut crate::bindings::lib::Archive,
    u64,
) -> bool;
pub type RouteMixin_remove_node_at =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixin, u64) -> bool;
pub type RouteMixin_reverse_node_order =
    unsafe extern "C" fn(*mut crate::bindings::hap::RouteMixin);
pub type RouteMixin_set_node_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type RouteMixin_set_node_world_position = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    u64,
    *mut crate::bindings::Math::cVec4,
) -> bool;
pub type RouteMixin_set_parent = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    *mut crate::bindings::app::MatrixPuid,
);
pub type RouteMixin_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    u32,
) -> *mut crate::bindings::hap::RouteMixin;
pub type RouteMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type RouteMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type RouteMixin_vOnUninstall = unsafe extern "C" fn();
pub type RouteMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::RouteMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type RouteNode_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::impl_::RouteNode,
    u32,
) -> *mut crate::bindings::hap::impl_::RouteNode;
pub type RouteNode_vParse = unsafe extern "C" fn(
    *mut crate::bindings::hap::impl_::RouteNode,
    *mut crate::bindings::hap::detail::DocumentArchiveZ,
);
pub type SaveDataProperty_getter =
    unsafe extern "C" fn(*mut crate::bindings::lib::variants::Variant, *mut ()) -> bool;
pub type SaveDataProperty_setter =
    unsafe extern "C" fn(*mut (), *mut crate::bindings::lib::variants::Variant) -> bool;
pub type ScriptMixin_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::ScriptMixin,
    u32,
) -> *mut crate::bindings::hap::ScriptMixin;
pub type ScriptMixin_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type ScriptMixin_vOnInstall = unsafe extern "C" fn() -> bool;
pub type ScriptMixin_vOnUninstall = unsafe extern "C" fn();
pub type ScriptMixin_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::hap::ScriptMixin,
    crate::bindings::lib::TypeId,
) -> bool;
pub type ScriptProxy_vBool =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScriptProxy::Impl) -> bool;
pub type ScriptProxy_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::ScriptProxy::Impl,
    u32,
) -> *mut crate::bindings::hap::ScriptProxy::Impl;
pub type ScriptProxy_vGetExtension =
    unsafe extern "C" fn(*mut crate::bindings::hap::ScriptProxy::Impl) -> *mut crate::c_str;
pub type ScriptProxy_vGetSourceCode = unsafe extern "C" fn(
    *mut crate::bindings::hap::ScriptProxy::Impl,
    *mut crate::bindings::hap::HashedString,
) -> bool;
pub type ScriptProxy_vHasKeyError = unsafe extern "C" fn(
    *mut crate::bindings::hap::ScriptProxy::Impl,
    *mut crate::bindings::hap::HashedString,
) -> bool;
pub type ScriptProxy_vLoadScript = unsafe extern "C" fn(
    *mut crate::bindings::hap::ScriptProxy::Impl,
    *mut crate::bindings::hap::MrubyScript,
) -> bool;
pub type ScriptProxy_vParse = unsafe extern "C" fn(
    *mut crate::bindings::hap::ScriptProxy::Impl,
    *mut crate::bindings::hap::detail::DocumentArchiveZ,
    *mut crate::c_str,
) -> bool;
pub type ScrollMoveManager_AddBgObject = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::cModel::Behavior::cObj,
);
pub type ScrollMoveManager_GetBgMatrix = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::Math::Matrix4x4f,
) -> crate::bindings::BOOL;
pub type ScrollMoveManager_GetCameraPos = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::Math::cVec4,
)
    -> *mut crate::bindings::Math::cVec4;
pub type ScrollMoveManager_IsEnabled =
    unsafe extern "C" fn(*mut crate::bindings::cModel::ScrollMoveManagerImplement) -> u32;
pub type ScrollMoveManager_Reset =
    unsafe extern "C" fn(*mut crate::bindings::cModel::ScrollMoveManagerImplement);
pub type ScrollMoveManager_SetCameraEuler = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::Math::cVec4,
);
pub type ScrollMoveManager_Start = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::cModel::Behavior::Entity,
    *mut crate::bindings::cModel::Behavior::cObj,
);
pub type ScrollMoveManager_Update =
    unsafe extern "C" fn(*mut crate::bindings::cModel::ScrollMoveManagerImplement);
pub type ScrollMoveManager_vBool = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
) -> crate::bindings::BOOL;
pub type ScrollMoveManager_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::ScrollMoveManagerImplement,
        u32,
    ) -> *mut crate::bindings::cModel::ScrollMoveManagerImplement;
pub type ScrollMoveManager_vGetBgRotation = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type ScrollMoveManager_vGetFloat =
    unsafe extern "C" fn(*mut crate::bindings::cModel::ScrollMoveManagerImplement) -> f32;
pub type ScrollMoveManager_vGetVec = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::Math::cVec4,
) -> *mut crate::bindings::Math::cVec4;
pub type ScrollMoveManager_vGetVecPtr = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
) -> *mut crate::bindings::Math::cVec4;
pub type ScrollMoveManager_vRequestWarp = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    i32,
    *mut (),
);
pub type ScrollMoveManager_vSetBlend =
    unsafe extern "C" fn(*mut crate::bindings::cModel::ScrollMoveManagerImplement, f32);
pub type ScrollMoveManager_vVecIn = unsafe extern "C" fn(
    *mut crate::bindings::cModel::ScrollMoveManagerImplement,
    *mut crate::bindings::Math::cVec4,
);
pub type ScrollMoveManager_vVoid =
    unsafe extern "C" fn(*mut crate::bindings::cModel::ScrollMoveManagerImplement);
pub type SelectPred_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::SelectPred,
    u32,
) -> *mut crate::bindings::hap::SelectPred;
pub type SelectPred_vSelect =
    unsafe extern "C" fn(*mut crate::bindings::hap::SelectPred, *mut (), *mut ()) -> bool;
pub type SerializableAnyCopy =
    unsafe extern "C" fn(*mut crate::bindings::lib::sany_detail::SerializableAnyImpl, *mut ());
pub type SerializableAnyFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::sany_detail::SerializableAnyImpl,
        u32,
    ) -> *mut crate::bindings::lib::sany_detail::SerializableAnyImpl;
pub type SerializableAnyGetItem =
    unsafe extern "C" fn(*mut crate::bindings::lib::sany_detail::SerializableAnyImpl) -> *mut ();
pub type SerializableAnyParse = unsafe extern "C" fn(
    *mut crate::bindings::lib::sany_detail::SerializableAnyImpl,
    *mut crate::bindings::lib::Archive,
) -> bool;
pub type SerializableAnyReadText = unsafe extern "C" fn(
    *mut crate::bindings::lib::sany_detail::SerializableAnyImpl,
    *mut crate::c_str,
) -> bool;
pub type SerializableAnySize =
    unsafe extern "C" fn(*mut crate::bindings::lib::sany_detail::SerializableAnyImpl) -> u64;
pub type SerializableAnyWriteText = unsafe extern "C" fn(
    *mut crate::bindings::lib::sany_detail::SerializableAnyImpl,
    *mut crate::generics::Array<[crate::c_char; 1usize]>,
) -> bool;
pub type SerializeClassMixin_Area_NewByParse =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::Archive,
        *mut crate::bindings::app::area::Area,
    ) -> *mut crate::bindings::app::area::Area;
pub type SerializeClassMixin_Area_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::app::area::SerializeClassMixin_Area,
        u32,
    ) -> *mut crate::bindings::app::area::SerializeClassMixin_Area;
pub type SerializeClassMixin_Area_vGetTypeID =
    unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type SerializeClassMixin_Area_vOnInstall = unsafe extern "C" fn() -> bool;
pub type SerializeClassMixin_Area_vOnUninstall = unsafe extern "C" fn();
pub type SerializeClassMixin_Area_vValidateTypeID = unsafe extern "C" fn(
    *mut crate::bindings::app::area::SerializeClassMixin_Area,
    crate::bindings::lib::TypeId,
) -> bool;
pub type ShapeArea_update_transform =
    unsafe extern "C" fn(*mut crate::bindings::app::area::ShapeArea);
pub type SoundArea_vDestroy = unsafe extern "C" fn(*mut (), u32) -> *mut ();
pub type SoundArea_vGetBounds = unsafe extern "C" fn(*mut (), *mut ());
pub type SoundArea_vGetStructSize = unsafe extern "C" fn(*mut ()) -> i32;
pub type SoundArea_vParse = unsafe extern "C" fn(*mut (), *mut (), *mut ()) -> bool;
pub type SoundArea_vUpdate = unsafe extern "C" fn(*mut (), crate::bindings::undefined, f32);
pub type StateGet_get = unsafe extern "C" fn(
    *mut crate::bindings::hap::StateGet,
    *mut crate::bindings::hap::State,
    *mut (),
) -> bool;
pub type StateGet_get_state_name = unsafe extern "C" fn(
    *mut crate::bindings::hap::StateGet,
    *mut crate::bindings::hap::HashedString,
    *mut (),
) -> bool;
pub type StateGet_slot7 = unsafe extern "C" fn(*mut crate::bindings::hap::StateGet) -> bool;
pub type StateGet_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::StateGet,
    u32,
) -> *mut crate::bindings::hap::StateGet;
pub type StateGet_vGetTypeID = unsafe extern "C" fn() -> crate::bindings::lib::TypeId;
pub type StateGet_vOnInstall = unsafe extern "C" fn() -> bool;
pub type StateGet_vOnUninstall = unsafe extern "C" fn();
pub type StateGet_vValidateTypeID =
    unsafe extern "C" fn(*mut crate::bindings::hap::StateGet, crate::bindings::lib::TypeId) -> bool;
pub type StateMachineFactory_vCreateNode =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineFactory,
        i32,
    )
        -> *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineNode;
pub type StateMachineFactory_vFree = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineFactory,
    u32,
) -> *mut ();
pub type StateMachineNode_vContextBool = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineNode,
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineContext,
) -> crate::bindings::BOOL;
pub type StateMachineNode_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineNode,
        u32,
    )
        -> *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineNode;
pub type StateMachineNode_vGetDowncastList = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineNode,
) -> *mut ();
pub type StateMachineNode_vOnExit = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineNode,
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineContext,
);
pub type StateMachineNode_vTick = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineNode,
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineContext,
) -> i32;
pub type StateMachineNode_vUpdate = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineNode,
    *mut crate::bindings::cModel::Behavior::StateMachine::StateMachineContext,
) -> crate::bindings::BOOL;
pub type StateObject_vCreatePuid = unsafe extern "C" fn(
    *mut crate::bindings::hap::StateObject,
    *mut crate::bindings::hap::Puid,
) -> *mut crate::bindings::hap::Puid;
pub type StateObject_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::StateObject,
    u32,
) -> *mut crate::bindings::hap::StateObject;
pub type StateObject_vGetNode =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::StateObject,
    ) -> *mut crate::bindings::hap::hapArea::HapActionNode;
pub type StateObject_vVoid = unsafe extern "C" fn(*mut crate::bindings::hap::StateObject);
pub type StreamReader_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::tr::DocumentNode::StreamReader,
        u32,
    ) -> *mut crate::bindings::lib::tr::DocumentNode::StreamReader;
pub type StreamReader_vRead = unsafe extern "C" fn(
    *mut crate::bindings::lib::tr::DocumentNode::StreamReader,
    *mut crate::bindings::hap::HashedString,
    *mut crate::bindings::hap::HashedString,
    *mut u32,
) -> bool;
pub type TaskFn = unsafe extern "C" fn(*mut ());
pub type TaskKillFn = unsafe extern "C" fn(i32);
pub type TeamManager_vFree = unsafe extern "C" fn(
    *mut crate::bindings::cModel::TeamManager,
    u32,
) -> *mut crate::bindings::cModel::TeamManager;
pub type TeamManager_vUpdate = unsafe extern "C" fn(*mut crate::bindings::cModel::TeamManager);
pub type ThreadFn = unsafe extern "C" fn(*mut ());
pub type ThreadSlotFn = unsafe extern "C" fn(*mut crate::bindings::job_manager::ThreadSlot);
pub type TokenCategory_getTokenMatchStatus = unsafe extern "C" fn(
    *mut crate::bindings::hap::TokenCategory,
    *mut crate::bindings::hap::GroupImpl,
) -> i32;
pub type TokenCategory_vFormatName = unsafe extern "C" fn(
    *mut crate::bindings::hap::TokenCategory,
    *mut crate::bindings::hap::HashedString,
    u32,
) -> bool;
pub type TokenCategory_vFree = unsafe extern "C" fn(
    *mut crate::bindings::hap::TokenCategory,
    u32,
) -> *mut crate::bindings::hap::TokenCategory;
pub type TokenCategory_vParse =
    unsafe extern "C" fn(*mut crate::bindings::hap::TokenCategory, *mut (), u32) -> bool;
pub type TokenCategory_vSetFileBuffer = unsafe extern "C" fn(
    *mut crate::bindings::hap::TokenCategory,
    *mut crate::bindings::Hw::cFmerge,
    u32,
) -> bool;
pub type UIAppWorkBase_vAnimate =
    unsafe extern "C" fn(*mut crate::bindings::UI::UIAppWorkBase) -> i32;
pub type UIAppWorkBase_vSetAppearance =
    unsafe extern "C" fn(*mut crate::bindings::UI::UIAppWorkBase, i32);
pub type UIAppWorkBase_vVoid = unsafe extern "C" fn(*mut crate::bindings::UI::UIAppWorkBase);
pub type UIClassFactory = unsafe extern "C" fn(
    *mut crate::bindings::UI::UIWorkHeap,
) -> *mut crate::bindings::UI::UIAppWorkBase;
pub type VTcCollisionDataObject_CollideObjectAgainstCapsule = unsafe extern "C" fn(
    *mut crate::bindings::Fw::cCollisionDataObjectImpl,
    *mut crate::bindings::Fw::RayTraceStruct2,
    *mut crate::bindings::Fw::RaytraceParam,
    *mut crate::bindings::Fw::CapsuleOverlapQuery,
);
pub type VTcCollisionDataObject_CollideObjectAgainstSphere = unsafe extern "C" fn(
    *mut crate::bindings::Fw::cCollisionDataObjectImpl,
    *mut crate::bindings::Fw::RayTraceStruct2,
    *mut crate::bindings::Fw::RaytraceParam,
    *mut crate::bindings::Fw::SphereOverlapQuery,
);
pub type VTcCollisionDataObject_CollideObjectReportAllCapsuleHits = unsafe extern "C" fn(
    *mut crate::bindings::Fw::cCollisionDataObjectImpl,
    *mut crate::bindings::Fw::CollisionHitCallback,
    *mut crate::bindings::Fw::RaytraceParam,
    *mut crate::bindings::Fw::CapsuleOverlapQuery,
);
pub type VTcCollisionDataObject_CollideObjectReportAllRayHits = unsafe extern "C" fn(
    *mut crate::bindings::Fw::cCollisionDataObjectImpl,
    *mut crate::bindings::Fw::CollisionHitCallback,
    *mut crate::bindings::Fw::RaytraceParam,
    *mut crate::bindings::Fw::RayTraceQuery,
);
pub type VTcCollisionDataObject_CollideObjectReportAllSphereHits = unsafe extern "C" fn(
    *mut crate::bindings::Fw::cCollisionDataObjectImpl,
    *mut crate::bindings::Fw::CollisionHitCallback,
    *mut crate::bindings::Fw::RaytraceParam,
    *mut crate::bindings::Fw::SphereOverlapQuery,
);
pub type VTcCollisionDataObject_RefreshObjectBounds =
    unsafe extern "C" fn(*mut crate::bindings::Fw::cCollisionDataObjectImpl);
pub type VTcCollisionDataObject_dtor =
    unsafe extern "C" fn(*mut crate::bindings::Fw::cCollisionDataObjectImpl);
pub type VTcCollisionDataObject_raytrace = unsafe extern "C" fn(
    *mut crate::bindings::Fw::cCollisionDataObjectImpl,
    *mut crate::bindings::Fw::RayTraceStruct2,
    *mut crate::bindings::Fw::RaytraceParam,
    *mut crate::bindings::Fw::RayTraceQuery,
);
pub type VTcCollisionDataObject_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Fw::cCollisionDataObjectImpl,
        u32,
    ) -> *mut crate::bindings::Fw::cCollisionDataObjectImpl;
pub type VTcCollisionSegment_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Fw::cCollisionSegmentBase,
        u32,
    ) -> *mut crate::bindings::Fw::cCollisionSegmentBase;
pub type VTcCollisionSegment_vUpdate =
    unsafe extern "C" fn(*mut crate::bindings::Fw::cCollisionDataSegment);
pub type VariantCore_vAssign = unsafe extern "C" fn(
    *mut crate::bindings::lib::variants::VariantCore,
    *mut (),
    *mut (),
    *mut crate::bindings::lib::variants::AllocateType,
) -> bool;
pub type VariantCore_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::variants::VariantCore,
        u32,
    ) -> *mut crate::bindings::lib::variants::VariantCore;
pub type VariantCore_vGetByID =
    unsafe extern "C" fn(*mut crate::bindings::lib::variants::VariantCore, *mut ()) -> *mut ();
pub type VariantCore_vInheritsFrom = unsafe extern "C" fn(
    *mut crate::bindings::lib::variants::VariantCore,
    crate::bindings::lib::TypeId,
    *mut (),
) -> bool;
pub type VariantCore_vParse = unsafe extern "C" fn(
    *mut crate::bindings::lib::variants::VariantCore,
    *mut crate::bindings::lib::Archive,
    *mut crate::c_str,
    *mut (),
) -> bool;
pub type VariantCore_vRelease = unsafe extern "C" fn(
    *mut crate::bindings::lib::variants::VariantCore,
    *mut (),
    *mut crate::bindings::lib::variants::AllocateType,
);
pub type VariantCore_vUnbox = unsafe extern "C" fn(
    *mut crate::bindings::lib::variants::VariantCore,
    crate::bindings::lib::TypeId,
    *mut (),
    *mut (),
) -> bool;
pub type Writer_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::tr::DocumentNode::StreamWriter,
        u32,
    ) -> *mut crate::bindings::lib::tr::DocumentNode::StreamWriter;
pub type Writer_write = unsafe extern "C" fn(
    *mut crate::bindings::lib::tr::DocumentNode::StreamWriter,
    i32,
    *mut crate::bindings::hap::HashedString,
    *mut crate::bindings::hap::HashedString,
) -> bool;
pub type alloc_func = unsafe extern "C" fn(*mut (), u32, u32) -> *mut ();
pub type app_area_SphereArea_vFree =
    unsafe extern "C" fn(
        crate::bindings::app::area::SphereArea,
        crate::bindings::undefined8,
    ) -> *mut crate::bindings::app::area::SphereArea;
pub type b_check_anim_done = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
) -> crate::bindings::BOOL;
pub type cBlendStateImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::BlendState::cBlendStateImpl,
        u32,
    ) -> *mut crate::bindings::Hw::BlendState::cBlendStateImpl;
pub type cBoneMatrixTable_vOnFrameFlush =
    unsafe extern "C" fn(*mut crate::bindings::Hw::Graphics::cBoneMatrixTable);
pub type cCameraShake_computeShakeOffset = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModelWork::Camera::cCameraShake,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
);
pub type cCameraShake_vClear =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cModelWork::Camera::cCameraShake);
pub type cCameraShake_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::cModelWork::Camera::cCameraShake,
        u64,
    ) -> *mut crate::bindings::cModel::cModelWork::Camera::cCameraShake;
pub type cCameraShake_vTick =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cModelWork::Camera::cCameraShake);
pub type cDepthStencilStateImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::DepthStencilState::cDepthStencilStateImpl,
        u32,
    )
        -> *mut crate::bindings::Hw::DepthStencilState::cDepthStencilStateImpl;
pub type cDepthSurfaceBase_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceBase,
        u32,
    ) -> *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceBase;
pub type cDepthSurfaceImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceImpl,
        u32,
    ) -> *mut crate::bindings::Hw::DepthSurface::cDepthSurfaceImpl;
pub type cDisplayBase_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::Display::cDisplayBase,
        u32,
    ) -> *mut crate::bindings::Hw::Display::cDisplayBase;
pub type cDisplayImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::cModelWork::cDisplayImpl,
        u32,
    ) -> *mut crate::bindings::cModel::cModelWork::cDisplayImpl;
pub type cEspBase_vBool =
    unsafe extern "C" fn(*mut crate::bindings::Effect::cEspBase) -> crate::bindings::BOOL;
pub type cEspBase_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Effect::cEspBase,
    u32,
) -> *mut crate::bindings::Effect::cEspBase;
pub type cEspBase_vStart = unsafe extern "C" fn(
    *mut crate::bindings::Effect::cEspBase,
    *mut crate::bindings::Effect::Est::EstRecord,
    *mut crate::bindings::Math::Matrix4x4f,
    i32,
) -> i32;
pub type cEspBase_vUpdateRelease = unsafe extern "C" fn(
    *mut crate::bindings::Effect::cEspBase,
    *mut crate::bindings::Effect::EspUpdateContext,
);
pub type cEspBase_vUsesResource =
    unsafe extern "C" fn(*mut crate::bindings::Effect::cEspBase, *mut ()) -> crate::bindings::BOOL;
pub type cEspBase_vVoid = unsafe extern "C" fn(*mut crate::bindings::Effect::cEspBase);
pub type cFilter_vDestroy = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Texture::cFilter,
    u32,
) -> *mut crate::bindings::Hw::Texture::cFilter;
pub type cFilter_vRenderBloom = unsafe extern "C" fn(
    *mut crate::bindings::Hw::Texture::cFilter,
    *mut crate::bindings::Hw::Graphics::cGraphicsRenderContext,
);
pub type cHitPrim_vClosestPointToCapsule = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    f32,
);
pub type cHitPrim_vClosestPointToPlane = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
);
pub type cHitPrim_vClosestPointToPoint = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
);
pub type cHitPrim_vClosestPointToSegment = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
);
pub type cHitPrim_vClosestPointToSphere = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    f32,
);
pub type cHitPrim_vClosestPointToTriangle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
);
pub type cHitPrim_vCopyVecAndReturn0 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vDebugDraw =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vFree = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    u32,
) -> *mut crate::bindings::cModel::cHitPrim;
pub type cHitPrim_vIntersectPlane = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vIntersectPoint = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vIntersectSegment = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vIntersectSphere = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    f32,
) -> crate::bindings::BOOL;
pub type cHitPrim_vIntersectTriangle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vIntersectTriangleVec3WithNormal = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Hw::cVec3,
    *mut f32,
    *mut f32,
    *mut f32,
) -> crate::bindings::BOOL;
pub type cHitPrim_vIntersectTriangleWithNormal = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Hw::cVec3,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot01_Always1 = unsafe extern "C" fn() -> i32;
pub type cHitPrim_vSlot08_Stub0 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot10_Stub0 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot12_Stub0 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot14_Stub0 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot17_Stub0 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot19_Stub0 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot21_Stub0 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot23_Stub0 =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cHitPrim) -> crate::bindings::BOOL;
pub type cHitPrim_vSlot33_Always0 = unsafe extern "C" fn() -> i32;
pub type cHitPrim_vSweepCapsule = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    f32,
) -> crate::bindings::BOOL;
pub type cHitPrim_vTestAABB = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vTestCapsule = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    f32,
) -> crate::bindings::BOOL;
pub type cHitPrim_vTestPlane = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vTestPoint = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vTestSegment = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cHitPrim_vTestSphere = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    f32,
) -> crate::bindings::BOOL;
pub type cHitPrim_vTestSphereVec3 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Hw::cVec3,
    f32,
) -> crate::bindings::BOOL;
pub type cHitPrim_vTestTriangle = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cHitPrim,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
    *mut crate::bindings::Math::cVec4,
) -> crate::bindings::BOOL;
pub type cIndexBufferImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::Graphics::cIndexBufferImpl,
        u32,
    ) -> *mut crate::bindings::Hw::Graphics::cIndexBufferImpl;
pub type cModelAnalyzer_vCreateShaderModule_t =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::cModelWork::cModelAnalyzer,
        *mut crate::bindings::cModel::cModelWork::cMaterialBinding,
        *mut crate::bindings::cModel::cModelWork::cModelExtendedWork,
        *mut crate::bindings::Hw::cHeapInfo,
    ) -> *mut crate::bindings::cModel::cModelWork::cModelShaderModule;
pub type cModelAnalyzer_vFree_t =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::cModelWork::cModelAnalyzer,
        u64,
    ) -> *mut crate::bindings::cModel::cModelWork::cModelAnalyzer;
pub type cModelAnalyzer_vGetLodIndex_t = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModelWork::cModelAnalyzer,
    *mut crate::c_str,
) -> i32;
pub type cModelAnalyzer_vGetTextureSlotIndex_t = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModelWork::cModelAnalyzer,
    *mut crate::c_str,
) -> u32;
pub type cModelAnalyzer_vQuery_t =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cModelWork::cModelAnalyzer) -> i32;
pub type cModelDataCallback =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cModelWork::cModelData);
pub type cModelShaderModule_vFree_t =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::cModelWork::cModelShaderModule,
        u64,
    ) -> *mut crate::bindings::cModel::cModelWork::cModelShaderModule;
pub type cModelShaderModule_vOnSetup_t = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModelWork::cModelShaderModule,
    *mut crate::bindings::cModel::cModelWork::cMaterialDrawRecord,
    *mut (),
    u64,
);
pub type cModelShaderModule_vRender_t = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModelWork::cModelShaderModule,
    *mut crate::bindings::cModel::cModelWork::cMeshDrawSource,
);
pub type cModelShaderModule_vUpdate_t = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModelWork::cModelShaderModule,
    *mut crate::bindings::cModel::cModelWork::cMaterialDrawRecord,
    *mut crate::bindings::cModel::cModelWork::cModelExtendedWork,
);
pub type cModel_vFree_t = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModel,
    u32,
) -> *mut crate::bindings::cModel::cModel;
pub type cModel_vUnload = unsafe extern "C" fn(*mut crate::bindings::cModel::cModel);
pub type cObj_vGetPtr =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::cObj) -> *mut ();
pub type cObj_vGetTimeScale =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::cObj) -> f32;
pub type cObject_vFree = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cObject,
    u32,
) -> *mut crate::bindings::Hw::cObject;
pub type cObject_vGetClassMeta =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::cObject,
    ) -> *mut crate::bindings::Managers::Parsing::Xml::XmlClassMetadata;
pub type cOsSystemDeviceWinBase_vDetectCoreLanguage = unsafe extern "C" fn(
    *mut crate::bindings::steam::cOsSystemDeviceWinBase,
    *mut i32,
)
    -> crate::bindings::BOOL;
pub type cOsSystemDeviceWinBase_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::steam::cOsSystemDeviceWinBase,
        u32,
    ) -> *mut crate::bindings::steam::cOsSystemDeviceWinBase;
pub type cOsSystemDeviceWinBase_vOverlayActive = unsafe extern "C" fn(
    *mut crate::bindings::steam::cOsSystemDeviceWinBase,
) -> crate::bindings::BOOL;
pub type cOsSystemDeviceWinBase_vRunCallbacks =
    unsafe extern "C" fn(*mut crate::bindings::steam::cOsSystemDeviceWinBase);
pub type cPhaseAbstract_v16 =
    unsafe extern "C" fn(*mut crate::bindings::UI::cPF::cPhaseAbstract, u32);
pub type cPhaseAbstract_vBool =
    unsafe extern "C" fn(*mut crate::bindings::UI::cPF::cPhaseAbstract) -> crate::bindings::BOOL;
pub type cPhaseAbstract_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::cPF::cPhaseAbstract,
        u32,
    ) -> *mut crate::bindings::UI::cPF::cPhaseAbstract;
pub type cPhaseAbstract_vGetNode =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::cPF::cPhaseAbstract,
    ) -> *mut crate::bindings::hap::hapArea::HapActionNode;
pub type cPhaseAbstract_vGlobalPhase = unsafe extern "C" fn(
    *mut crate::bindings::UI::cPF::cPhaseAbstract,
    *mut crate::bindings::sys::GlobalPhase,
);
pub type cPhaseAbstract_vStatus =
    unsafe extern "C" fn(*mut crate::bindings::UI::cPF::cPhaseAbstract, *mut i32);
pub type cPhaseAbstract_vUpdate = unsafe extern "C" fn(
    *mut crate::bindings::UI::cPF::cPhaseAbstract,
    *mut crate::bindings::hap::SubPhaseInfo,
);
pub type cPhaseAbstract_vVoid = unsafe extern "C" fn(*mut crate::bindings::UI::cPF::cPhaseAbstract);
pub type cRasterizeStateImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::RasterizeState::cRasterizeStateImpl,
        u32,
    ) -> *mut crate::bindings::Hw::RasterizeState::cRasterizeStateImpl;
pub type cRenderTargetImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::RenderTarget::cRenderTargetImpl,
        u32,
    ) -> *mut crate::bindings::Hw::RenderTarget::cRenderTargetImpl;
pub type cSamplerStateImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::Graphics::cSamplerStateImpl,
        u32,
    ) -> *mut crate::bindings::Hw::Graphics::cSamplerStateImpl;
pub type cUILayerBase_vApplyTransform = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
    *mut crate::bindings::UI::cUITransformUnit,
    f32,
);
pub type cUILayerBase_vCreateImpl = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
    *mut crate::bindings::UI::UIDHeader,
    i32,
) -> crate::bindings::BOOL;
pub type cUILayerBase_vFree_fn =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::Layer::cUILayerBase,
        u32,
    ) -> *mut crate::bindings::UI::Layer::cUILayerBase;
pub type cUILayerBase_vGetBounds = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
    *mut crate::bindings::UI::Layer::cUIRect,
    f32,
    f32,
);
pub type cUILayerBase_vGetEventID =
    unsafe extern "C" fn(*mut crate::bindings::UI::Layer::cUILayerBase, i32) -> u32;
pub type cUILayerBase_vGetInt =
    unsafe extern "C" fn(*mut crate::bindings::UI::Layer::cUILayerBase) -> i32;
pub type cUILayerBase_vGetLayoutInfo = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
    *mut crate::bindings::UI::Layer::UILayoutInfo,
    f32,
    f32,
);
pub type cUILayerBase_vGetMcdName =
    unsafe extern "C" fn(*mut crate::bindings::UI::Layer::cUILayerBase) -> *mut crate::c_str;
pub type cUILayerBase_vGetTexture =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::Layer::cUILayerBase,
    ) -> *mut crate::bindings::Hw::Graphics::cTexture;
pub type cUILayerBase_vGetUint =
    unsafe extern "C" fn(*mut crate::bindings::UI::Layer::cUILayerBase) -> u32;
pub type cUILayerBase_vParse = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
    *mut (),
) -> crate::bindings::BOOL;
pub type cUILayerBase_vRender = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
    *mut crate::bindings::UI::cUITransParam,
);
pub type cUILayerBase_vSetCustomTexture = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
    *mut crate::bindings::Hw::Graphics::cTexture,
    *mut f32,
    *mut f32,
) -> i32;
pub type cUILayerBase_vSetMsgCtrl = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
    *mut crate::bindings::UI::cMsgCtrl,
) -> crate::bindings::BOOL;
pub type cUILayerBase_vVoid = unsafe extern "C" fn(*mut crate::bindings::UI::Layer::cUILayerBase);
pub type cUIPrimWorkBase_vAllocateBuffers =
    unsafe extern "C" fn(*mut crate::bindings::UI::cUIPrimWorkBase, u32) -> i32;
pub type cUIPrimWorkBase_vFree = unsafe extern "C" fn(
    *mut crate::bindings::UI::cUIPrimWorkBase,
    u32,
) -> *mut crate::bindings::UI::cUIPrimWorkBase;
pub type cUIPrimWorkBase_vGetIndexCount =
    unsafe extern "C" fn(*mut crate::bindings::UI::cUIPrimWorkBase) -> i32;
pub type cUIPrimWorkBase_vGetPrimCount =
    unsafe extern "C" fn(*mut crate::bindings::UI::cUIPrimWorkBase) -> i32;
pub type cUIPrimWorkBase_vGetPrimType =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::cUIPrimWorkBase,
    ) -> crate::bindings::Hw::Graphics::eGfxPrimitiveType;
pub type cUIPrimWorkBase_vUnknown5 =
    unsafe extern "C" fn(*mut crate::bindings::UI::cUIPrimWorkBase) -> i32;
pub type cUIPrimWorkChroAber_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::cUIPrimWorkChroAber,
        u32,
    ) -> *mut crate::bindings::UI::cUIPrimWorkChroAber;
pub type cUIPrimWorkChromat_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::cUIPrimWorkChromat,
        u32,
    ) -> *mut crate::bindings::UI::cUIPrimWorkChromat;
pub type cUIPrimWorkColorNoise_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::cUIPrimWorkColorNoise,
        u32,
    ) -> *mut crate::bindings::UI::cUIPrimWorkColorNoise;
pub type cUIPrimWorkMask_vFree = unsafe extern "C" fn(
    *mut crate::bindings::UI::cUIPrimWorkMask,
    u32,
) -> *mut crate::bindings::UI::cUIPrimWorkMask;
pub type cUIPrimWorkNostalgic_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::UI::cUIPrimWorkNostalgic,
        u32,
    ) -> *mut crate::bindings::UI::cUIPrimWorkNostalgic;
pub type cUIWork_vFree = unsafe extern "C" fn(
    *mut crate::bindings::UI::cUIWork,
    u32,
) -> *mut crate::bindings::UI::cUIWork;
pub type cUIWork_vOnCleanup = unsafe extern "C" fn(*mut crate::bindings::UI::cUIWork);
pub type cUIWork_vOnDestroy = unsafe extern "C" fn(*mut crate::bindings::UI::cUIWork);
pub type cUIWork_vOnLoad = unsafe extern "C" fn(*mut crate::bindings::UI::cUIWork) -> i32;
pub type cUIWork_vParse = unsafe extern "C" fn(
    *mut crate::bindings::UI::cUIWork,
    *mut crate::bindings::Hw::cHeapInfo,
    *mut crate::bindings::UI::UIDHeader,
) -> i32;
pub type cUIWork_vRender = unsafe extern "C" fn(*mut crate::bindings::UI::cUIWork);
pub type cUIWork_vTick = unsafe extern "C" fn(*mut crate::bindings::UI::cUIWork);
pub type cUIWork_vUpdateTransform = unsafe extern "C" fn(*mut crate::bindings::UI::cUIWork);
pub type cVertexBufferImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::cVertexBufferImpl,
        u32,
    ) -> *mut crate::bindings::Hw::cVertexBufferImpl;
pub type cVertexLayoutBase_vFree = unsafe extern "C" fn(*mut (), u32) -> *mut ();
pub type cVertexLayoutImpl_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::Hw::cVertexLayoutImpl,
        u32,
    ) -> *mut crate::bindings::Hw::cVertexLayoutImpl;
pub type dfree = unsafe extern "C" fn(crate::bindings::hap::mruby::value_h::mrb_state, *mut ());
pub type free_func = unsafe extern "C" fn(*mut (), *mut ());
pub type get_enemy_staticarr_256 = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::EmBase::EmBaseManagerImplement,
) -> *mut crate::generics::StaticArray<
    crate::bindings::cModel::Entity::EntityHandle,
    256,
>;
pub type get_layer__type_fp = unsafe extern "C" fn(
    *mut crate::bindings::UI::Layer::cUILayerBase,
) -> crate::bindings::UI::LayerType;
pub type insert = *mut ();
pub type lib_detail_CallPackBase_vCall =
    unsafe extern "C" fn(*mut crate::bindings::lib::detail::CallPackBase);
pub type lib_detail_CallPackBase_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::detail::CallPackBase,
        u32,
    ) -> *mut crate::bindings::lib::detail::CallPackBase;
pub type lib_message_slot_HandlerBase_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::message_slot::HandlerBase,
        u32,
    ) -> *mut crate::bindings::lib::message_slot::HandlerBase;
pub type lib_message_slot_SlotAllocFn = unsafe extern "C" fn(*mut (), u64) -> *mut ();
pub type lib_message_slot_SlotFreeFn = unsafe extern "C" fn(*mut (), *mut ());
pub type lib_message_slot_Slot_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::message_slot::Slot,
        u32,
    ) -> *mut crate::bindings::lib::message_slot::Slot;
pub type lib_message_slot_StaticRequest_vConnect = unsafe extern "C" fn(
    *mut crate::bindings::lib::message_slot::StaticRequest,
    *mut crate::bindings::lib::message_slot::SlotOwner,
) -> bool;
pub type lib_message_slot_StaticRequest_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::message_slot::StaticRequest,
        u32,
    ) -> *mut crate::bindings::lib::message_slot::StaticRequest;
pub type lib_tr_FunctionBaseT_Core_vCloneInto = unsafe extern "C" fn(
    *mut crate::bindings::lib::tr::Core,
    *mut crate::bindings::lib::tr::Core,
) -> bool;
pub type lib_tr_FunctionBaseT_Core_vFree =
    unsafe extern "C" fn(
        *mut crate::bindings::lib::tr::Core,
        u32,
    ) -> *mut crate::bindings::lib::tr::Core;
pub type maybe_play_event = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    *mut crate::c_str,
    crate::bindings::undefined4,
    f32,
    u32,
    f32,
    f32,
    f32,
) -> crate::bindings::undefined8;
pub type mrb_Float = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_Integer = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_alloca =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state, u64) -> *mut ();
pub type mrb_allocf = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut (),
    u64,
    *mut (),
) -> *mut ();
pub type mrb_any_to_s = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_atexit_func =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state);
pub type mrb_attr_get = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    u32,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_bool_value =
    unsafe extern "C" fn(u8) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_bug =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state, *mut crate::c_str);
pub type mrb_calloc =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state, u64, u64) -> *mut ();
pub type mrb_check_convert__type =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
        crate::bindings::hap::mruby::value_h::mrb_vtype,
        *mut crate::c_str,
        *mut crate::c_str,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_check_intern = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
    u64,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_check_intern_cstr =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::c_str,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_check_intern_str =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_check_to_integer =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
        *mut crate::c_str,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_check__type = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    crate::bindings::hap::mruby::value_h::mrb_vtype,
);
pub type mrb_class_defined = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
) -> u8;
pub type mrb_class_get =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::c_str,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_class_get_under =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
        *mut crate::c_str,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_class_name = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
) -> *mut crate::c_str;
pub type mrb_class_new =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_class_path = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_close = unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state);
pub type mrb_code_fetch_hook = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::mrb_irep,
    *mut u32,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
);
pub type mrb_context_run = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::RProc,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    u32,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_convert_to_integer =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
        i32,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_convert__type = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    crate::bindings::hap::mruby::value_h::mrb_vtype,
    *mut crate::c_str,
    *mut crate::c_str,
)
    -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_cptr_value = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut (),
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_default_allocf = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut (),
    u64,
    *mut (),
) -> *mut ();
pub type mrb_define_alias = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
    *mut crate::c_str,
);
pub type mrb_define_class =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::c_str,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_define_class_method = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
    crate::bindings::func_ptr::mrb_func_t,
    u32,
);
pub type mrb_define_class_under =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
        *mut crate::c_str,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_define_const = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
    crate::bindings::mruby::boxing_no_h::mrb_value,
);
pub type mrb_define_global_const = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
    crate::bindings::mruby::boxing_no_h::mrb_value,
);
pub type mrb_define_method = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
    crate::bindings::func_ptr::mrb_func_t,
    u32,
);
pub type mrb_define_module =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::c_str,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_define_module_function = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
    crate::bindings::func_ptr::mrb_func_t,
    u32,
);
pub type mrb_define_module_under =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
        *mut crate::c_str,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_define_singleton_method = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RObject,
    *mut crate::c_str,
    crate::bindings::func_ptr::mrb_func_t,
    u32,
);
pub type mrb_eql = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> u8;
pub type mrb_equal = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> u8;
pub type mrb_exc_new = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
    i32,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_exc_raise = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
);
pub type mrb_false_value = unsafe extern "C" fn() -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_fiber_yield = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    i32,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_field_write_barrier = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RBasic,
    *mut crate::bindings::mruby::mruby_h::object_h::RBasic,
);
pub type mrb_fixnum_value =
    unsafe extern "C" fn(i32) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_float_value = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    f64,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_format = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_free =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state, *mut ());
pub type mrb_full_gc = unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state);
pub type mrb_func_t = unsafe extern "C" fn(
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
) -> *mut crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_funcall = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    *mut crate::c_str,
    i32,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_funcall_argv = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    u32,
    i32,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_funcall_with_block =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
        u32,
        i32,
        *mut crate::bindings::mruby::boxing_no_h::mrb_value,
        crate::bindings::mruby::boxing_no_h::mrb_value,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_garbage_collect =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state);
pub type mrb_gc_arena_restore =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state, i32);
pub type mrb_gc_arena_save =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state) -> i32;
pub type mrb_gc_mark = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RBasic,
);
pub type mrb_gc_protect = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
);
pub type mrb_get_args = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
) -> i32;
pub type mrb_include_module = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
);
pub type mrb_incremental_gc =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state);
pub type mrb_inspect = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_instance_new = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_intern = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
    u64,
) -> u32;
pub type mrb_intern_cstr = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
) -> u32;
pub type mrb_intern_static = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
    u64,
) -> u32;
pub type mrb_intern_str = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> u32;
pub type mrb_malloc =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state, u64) -> *mut ();
pub type mrb_malloc_simple =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state, u64) -> *mut ();
pub type mrb_module_get =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::c_str,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_module_get_under =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
        *mut crate::c_str,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_module_new =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_name_error = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    u32,
    *mut crate::c_str,
);
pub type mrb_nil_value = unsafe extern "C" fn() -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_notimplement_m =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_obj_alloc =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::hap::mruby::value_h::mrb_vtype,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RBasic;
pub type mrb_obj_class =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
    ) -> *mut crate::bindings::mruby::mruby_h::object_h::RClass;
pub type mrb_obj_classname = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> *mut crate::c_str;
pub type mrb_obj_clone = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_obj_dup = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_obj_eq = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> u8;
pub type mrb_obj_equal = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> u8;
pub type mrb_obj_id = unsafe extern "C" fn(crate::bindings::mruby::boxing_no_h::mrb_value) -> i32;
pub type mrb_obj_inspect = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_obj_is_instance_of = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
) -> u8;
pub type mrb_obj_is_kind_of = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
) -> u8;
pub type mrb_obj_new = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    i32,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_obj_respond_to = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    u32,
) -> u8;
pub type mrb_obj_to_sym = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> u32;
pub type mrb_obj_value =
    unsafe extern "C" fn(*mut ()) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_open = unsafe extern "C" fn() -> *mut crate::bindings::hap::mruby::value_h::mrb_state;
pub type mrb_open_allocf =
    unsafe extern "C" fn(
        crate::bindings::func_ptr::mrb_allocf,
        *mut (),
    ) -> *mut crate::bindings::hap::mruby::value_h::mrb_state;
pub type mrb_open_core =
    unsafe extern "C" fn(
        crate::bindings::func_ptr::mrb_allocf,
        *mut (),
    ) -> *mut crate::bindings::hap::mruby::value_h::mrb_state;
pub type mrb_p = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
);
pub type mrb_pool_alloc =
    unsafe extern "C" fn(*mut crate::bindings::mruby::mruby_h::mrb_pool, u64) -> *mut ();
pub type mrb_pool_can_realloc =
    unsafe extern "C" fn(*mut crate::bindings::mruby::mruby_h::mrb_pool, *mut (), u64) -> u8;
pub type mrb_pool_close = unsafe extern "C" fn(*mut crate::bindings::mruby::mruby_h::mrb_pool);
pub type mrb_pool_open = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
) -> *mut crate::bindings::mruby::mruby_h::mrb_pool;
pub type mrb_pool_realloc = unsafe extern "C" fn(
    *mut crate::bindings::mruby::mruby_h::mrb_pool,
    *mut (),
    u64,
    u64,
) -> *mut ();
pub type mrb_print_backtrace =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state);
pub type mrb_print_error =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state);
pub type mrb_raise = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
);
pub type mrb_raisef = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
);
pub type mrb_realloc = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut (),
    u64,
) -> *mut ();
pub type mrb_realloc_simple = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut (),
    u64,
) -> *mut ();
pub type mrb_regexp_p = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> u8;
pub type mrb_respond_to = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    u32,
) -> u8;
pub type mrb_run = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::RProc,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_singleton_class =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_state_atexit = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::func_ptr::mrb_atexit_func,
);
pub type mrb_str_new = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
    u64,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_str_new_cstr = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::c_str,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_str_new_static =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        *mut crate::c_str,
        u64,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_sym2name = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    u32,
) -> *mut crate::c_str;
pub type mrb_sym2name_len = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    u32,
    *mut i32,
) -> *mut crate::c_str;
pub type mrb_sym2str = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    u32,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_symbol_value =
    unsafe extern "C" fn(u32) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_to_int = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_top_self = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_toplevel_run = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::RProc,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_true_value = unsafe extern "C" fn() -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_undef_class_method = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
);
pub type mrb_undef_method = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    *mut crate::c_str,
);
pub type mrb_undef_value = unsafe extern "C" fn() -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_warn =
    unsafe extern "C" fn(*mut crate::bindings::hap::mruby::value_h::mrb_state, *mut crate::c_str);
pub type mrb_write_barrier = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    *mut crate::bindings::mruby::mruby_h::object_h::RBasic,
);
pub type mrb_yield = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_yield_argv = unsafe extern "C" fn(
    *mut crate::bindings::hap::mruby::value_h::mrb_state,
    crate::bindings::mruby::boxing_no_h::mrb_value,
    i32,
    *mut crate::bindings::mruby::boxing_no_h::mrb_value,
) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrb_yield_with_class =
    unsafe extern "C" fn(
        *mut crate::bindings::hap::mruby::value_h::mrb_state,
        crate::bindings::mruby::boxing_no_h::mrb_value,
        i32,
        *mut crate::bindings::mruby::boxing_no_h::mrb_value,
        crate::bindings::mruby::boxing_no_h::mrb_value,
        *mut crate::bindings::mruby::mruby_h::object_h::RClass,
    ) -> crate::bindings::mruby::boxing_no_h::mrb_value;
pub type mrbc_partial_hook =
    unsafe extern "C" fn(*mut crate::bindings::mruby::compile_h::mrb_parser_state) -> i32;
pub type play_anim_old = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::c_str,
    i32,
    f32,
    i32,
    f32,
    f32,
    f32,
);
pub type v77_anim_rel =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u32) -> f32;
pub type v83_Rotate_Towards_Maybe = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    *mut crate::bindings::Hw::cVec3,
    f32,
    f32,
);
pub type vAddBlendChild =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
        *mut crate::c_str,
        u32,
        i32,
        i32,
        i32,
        f32,
        crate::bindings::Animation::Motion::MotionNodeFlags,
        u32,
    ) -> crate::bindings::Animation::Motion::HandledWorkAnimHandle;
pub type vAwake = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    crate::bindings::undefined8,
    *mut i64,
    crate::bindings::undefined8,
);
pub type vAwake_conflict = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::Behavior,
    crate::bindings::undefined8,
    *mut i64,
    crate::bindings::undefined8,
);
pub type vBeginQuery = unsafe extern "C" fn();
pub type vBindShaderResources_t = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModelWork::cShaderSetting,
    *mut crate::bindings::Hw::Graphics::cGraphicsRenderContext,
    *mut crate::bindings::cModel::cModelWork::cMeshDrawSource,
    *mut crate::bindings::cModel::cModelWork::cMaterialDrawParams,
);
pub type vClearBufferSrv = unsafe extern "C" fn();
pub type vClearIndexBuffer = unsafe extern "C" fn();
pub type vClearTextureSrv = unsafe extern "C" fn();
pub type vClearUavUint = unsafe extern "C" fn();
pub type vClearVertexBuffer = unsafe extern "C" fn();
pub type vCopyAuxTargetToTexture = unsafe extern "C" fn();
pub type vCopyRenderTargetToTexture = unsafe extern "C" fn();
pub type vCreateChoiceUI = unsafe extern "C" fn(*mut ());
pub type vCreateUI = unsafe extern "C" fn(*mut ());
pub type vDeclareTextureSlots_t =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cModelWork::cShaderSettingModel);
pub type vDestroyChoiceUI = unsafe extern "C" fn(*mut ());
pub type vDestroyUI = unsafe extern "C" fn(*mut ());
pub type vDraw = unsafe extern "C" fn();
pub type vDrawIndexed = unsafe extern "C" fn();
pub type vDrawIndexedInstanced = unsafe extern "C" fn();
pub type vDrawIndexedInstancedIndirect = unsafe extern "C" fn();
pub type vDrawInstanced = unsafe extern "C" fn();
pub type vDrawInstancedIndirect = unsafe extern "C" fn();
pub type vEndQuery = unsafe extern "C" fn();
pub type vFlush = unsafe extern "C" fn();
pub type vFree = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
);
pub type vFree_t = unsafe extern "C" fn(
    *mut crate::bindings::cModel::cModelWork::cShaderSetting,
    u64,
)
    -> *mut crate::bindings::cModel::cModelWork::cShaderSetting;
pub type vGetChoiceIndexOnScreen = unsafe extern "C" fn(*mut ()) -> i32;
pub type vGetMode = unsafe extern "C" fn(*mut ()) -> i32;
pub type vGetResourceParam4 = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
);
pub type vGetSelectedChoice = unsafe extern "C" fn(*mut ()) -> i32;
pub type vGetState = unsafe extern "C" fn(*mut ()) -> i32;
pub type vGetTargetHeight =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11) -> u32;
pub type vHasAnimationPlaying = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    i32,
) -> crate::bindings::BOOL;
pub type vIsAnyChoiceOnScreen = unsafe extern "C" fn(*mut ()) -> crate::bindings::BOOL;
pub type vIsBusy = unsafe extern "C" fn(*mut ()) -> crate::bindings::BOOL;
pub type vIsChoiceVisible = unsafe extern "C" fn(*mut ()) -> crate::bindings::BOOL;
pub type vIsFadeBlocking = unsafe extern "C" fn(*mut ()) -> crate::bindings::BOOL;
pub type vIsUICreated = unsafe extern "C" fn(*mut ()) -> crate::bindings::BOOL;
pub type vIsVisible = unsafe extern "C" fn(*mut ()) -> crate::bindings::BOOL;
pub type vMakeNodeGridBlend =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
        *mut crate::c_str,
        u32,
        f32,
        crate::bindings::Animation::Motion::MotionNodeFlags,
        i32,
    ) -> crate::bindings::Animation::Motion::HandledWorkAnimHandle;
pub type vMapBufferAltWriteDiscard = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
    crate::bindings::undefined8,
);
pub type vMapBufferWriteDiscard = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
    crate::bindings::undefined8,
);
pub type vMapTextureRead = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
) -> crate::bindings::BOOL;
pub type vMapTextureWriteDiscard = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
);
pub type vOnAttach_t =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cModelWork::cShaderSetting);
pub type vQueryFlag_t =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cModelWork::cShaderSetting) -> i32;
pub type vReleaseHashedStringA = unsafe extern "C" fn(*mut (), *mut ());
pub type vReleaseHashedStringB = unsafe extern "C" fn(*mut (), *mut ());
pub type vRelease_t =
    unsafe extern "C" fn(*mut crate::bindings::cModel::cModelWork::cShaderSetting);
pub type vRequestMotionCamera =
    unsafe extern "C" fn(*mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase, u32);
pub type vResolveOrCopyRenderTarget = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    *mut (),
    i32,
    *mut crate::bindings::Hw::Graphics::cResolveRect,
    u8,
) -> i32;
pub type vSelectShaderPair_t =
    unsafe extern "C" fn(
        *mut crate::bindings::cModel::cModelWork::cShaderSettingModel,
        *mut crate::bindings::cModel::cModelWork::cMeshDrawSource,
        u32,
    ) -> *mut crate::bindings::cModel::cModelWork::ShaderStruct2;
pub type vSetBlendFactor = unsafe extern "C" fn();
pub type vSetBlendPoint = unsafe extern "C" fn(
    *mut crate::bindings::cModel::Behavior::BAB::BehaviorAppBase,
    u32,
    f32,
    f32,
    f32,
) -> i32;
pub type vSetBufferSrv = unsafe extern "C" fn();
pub type vSetChoiceCount = unsafe extern "C" fn(*mut (), i32);
pub type vSetChoiceEnabled = unsafe extern "C" fn(*mut (), crate::bindings::BOOL);
pub type vSetChoiceText = unsafe extern "C" fn(*mut (), i32, *mut crate::c_wstr);
pub type vSetChoiceVisible = unsafe extern "C" fn(*mut (), crate::bindings::BOOL);
pub type vSetConstantBuffer =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, *mut u32, *mut ()) -> i32;
pub type vSetIndexBuffer = unsafe extern "C" fn();
pub type vSetInputLayout = unsafe extern "C" fn();
pub type vSetMode = unsafe extern "C" fn(*mut (), i32);
pub type vSetNameByHash = unsafe extern "C" fn(*mut (), u32);
pub type vSetNameVisible = unsafe extern "C" fn(*mut (), crate::bindings::BOOL);
pub type vSetRasterizerState = unsafe extern "C" fn();
pub type vSetRenderTargetsAndUav =
    unsafe extern "C" fn(*mut crate::bindings::Hw::cGraphicContextDx11, u32, *mut (), u32) -> i32;
pub type vSetSampler = unsafe extern "C" fn();
pub type vSetScissorRect = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined4,
    crate::bindings::undefined4,
    crate::bindings::undefined4,
    crate::bindings::undefined4,
);
pub type vSetSelectedChoice = unsafe extern "C" fn(*mut (), i32);
pub type vSetSelectedChoiceIndex = unsafe extern "C" fn(*mut (), i32);
pub type vSetSingleRenderTarget = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
    crate::bindings::undefined8,
);
pub type vSetStateUpdate = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::hap::ActionUpdateContext,
);
pub type vSetText = unsafe extern "C" fn(*mut (), *mut crate::c_wstr, i32);
pub type vSetTextByHash = unsafe extern "C" fn(*mut (), u32);
pub type vSetTextPart0xB = unsafe extern "C" fn(*mut (), *mut crate::c_wstr);
pub type vSetTextureSrv = unsafe extern "C" fn();
pub type vSetTopologyOverride = unsafe extern "C" fn();
pub type vSetUavOnly = unsafe extern "C" fn();
pub type vSetUpdate = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::hap::ActionUpdateContext,
);
pub type vSetVertexBuffer = unsafe extern "C" fn();
pub type vSetVisible = unsafe extern "C" fn(*mut (), crate::bindings::BOOL);
pub type vSlot05 = unsafe extern "C" fn(*mut ());
pub type vSlot08 = unsafe extern "C" fn(*mut ());
pub type vSlot11 = unsafe extern "C" fn(*mut ());
pub type vSlot15 = unsafe extern "C" fn(*mut ());
pub type vSlot16 = unsafe extern "C" fn(*mut ());
pub type vSlot17 = unsafe extern "C" fn(*mut ());
pub type vSlot20 = unsafe extern "C" fn(*mut ());
pub type vSlot22 = unsafe extern "C" fn(*mut ());
pub type vSlot32 = unsafe extern "C" fn(*mut ());
pub type vSlot33 = unsafe extern "C" fn(*mut ());
pub type vSlot34 = unsafe extern "C" fn(*mut ());
pub type vSlot35 = unsafe extern "C" fn(*mut ());
pub type vSlot36 = unsafe extern "C" fn(*mut ());
pub type vSlot37 = unsafe extern "C" fn(*mut ());
pub type vSlot38 = unsafe extern "C" fn(*mut ());
pub type vSlot39 = unsafe extern "C" fn(*mut ());
pub type vSlot40 = unsafe extern "C" fn(*mut ());
pub type vSlot41 = unsafe extern "C" fn(*mut ());
pub type vSlot42 = unsafe extern "C" fn(*mut ());
pub type vSlot43 = unsafe extern "C" fn(*mut ());
pub type vSlot44 = unsafe extern "C" fn(*mut ());
pub type vSlot45 = unsafe extern "C" fn(*mut ());
pub type vSlot46 = unsafe extern "C" fn(*mut ());
pub type vSlot47 = unsafe extern "C" fn(*mut ());
pub type vSlot48 = unsafe extern "C" fn(*mut ());
pub type vSlot49 = unsafe extern "C" fn(*mut ());
pub type vSlot50 = unsafe extern "C" fn(*mut ());
pub type vSlot51 = unsafe extern "C" fn(*mut ());
pub type vSlot52 = unsafe extern "C" fn(*mut ());
pub type vSlot53 = unsafe extern "C" fn(*mut ());
pub type vSlot54 = unsafe extern "C" fn(*mut ());
pub type vSlot55 = unsafe extern "C" fn(*mut ());
pub type vSlot56 = unsafe extern "C" fn(*mut ());
pub type vSlot57 = unsafe extern "C" fn(*mut ());
pub type vSlot58 = unsafe extern "C" fn(*mut ());
pub type vSlot59 = unsafe extern "C" fn(*mut ());
pub type vSlot62 = unsafe extern "C" fn(*mut ());
pub type vSlot63 = unsafe extern "C" fn(*mut ());
pub type vSlot64 = unsafe extern "C" fn(*mut ());
pub type vSlot65 = unsafe extern "C" fn(*mut ());
pub type vSlot66 = unsafe extern "C" fn(*mut ());
pub type vSlot67 = unsafe extern "C" fn(*mut ());
pub type vSlot70 = unsafe extern "C" fn(*mut ());
pub type vSlot71 = unsafe extern "C" fn(*mut ());
pub type vSlot72 = unsafe extern "C" fn(*mut ());
pub type vSlot73 = unsafe extern "C" fn(*mut ());
pub type vSlot74 = unsafe extern "C" fn(*mut ());
pub type vSlot76 = unsafe extern "C" fn(*mut ());
pub type vTick = unsafe extern "C" fn(*mut ());
pub type vUnmapBuffer = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
);
pub type vUnmapBufferAlt = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
);
pub type vUnmapTexture = unsafe extern "C" fn(
    *mut crate::bindings::Hw::cGraphicContextDx11,
    crate::bindings::undefined8,
);
pub type vUpdate = unsafe extern "C" fn(
    *mut crate::bindings::hap::Action,
    *mut crate::bindings::hap::ActionUpdateContext,
);
pub type vUpdateBufferData = unsafe extern "C" fn();
