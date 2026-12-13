use crate::bindings::Animation::Motion::AnimationPlaybackProgress;
use crate::bindings::Animation::Motion::HandledWorkAnimHandle;
use crate::bindings::Animation::Motion::MotionFade;
use crate::bindings::Effect::Enlighten::Geo_GeoGuid;
use crate::bindings::Effect::Enlighten::Manager::EnlightenCubeMapSlot;
use crate::bindings::FileRead::FileHandle;
use crate::bindings::Fw::Matrix4x4Ext;
use crate::bindings::Hw::GamePadDevice::GamePadDeviceImplData;
use crate::bindings::Hw::GlobalFlagSet1;
use crate::bindings::Hw::GlobalFlagSet2;
use crate::bindings::Hw::GraphicsDeviceStruct;
use crate::bindings::Hw::InitialzeFunc1Struct;
use crate::bindings::Hw::PlayerStruct20Bytes;
use crate::bindings::Hw::SaveData::BodyData;
use crate::bindings::Hw::SaveData::ColosseumRecord;
use crate::bindings::Hw::SaveData::ControllerKeybinds;
use crate::bindings::Hw::SaveData::LastPlayedAt;
use crate::bindings::Hw::SaveData::PluginChip;
use crate::bindings::Hw::SaveData::PodProgram;
use crate::bindings::Hw::SaveData::SaveDataUnkwn_0x80;
use crate::bindings::Hw::SaveData::Settings;
use crate::bindings::Hw::SaveData::SettingsExt;
use crate::bindings::Hw::SaveData::UnknSettingStruct1;
use crate::bindings::Hw::SaveData::UnkwnSaveData1;
use crate::bindings::Hw::SaveData::Weapon;
use crate::bindings::Hw::SaveData::WeaponSet;
use crate::bindings::Hw::SomeInnerPlayerData18;
use crate::bindings::Hw::cVec3;
use crate::bindings::Hw::cVec3Unaligned;
use crate::bindings::Managers::Parsing::Xml::cVec2;
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::Math::cVec4;
use crate::bindings::UI::DialogReward_sRewardVal;
use crate::bindings::cModel::Behavior::BAB::Player::InventoryItem;
use crate::bindings::cModel::CharaterController::KeyboardMousePhysical;
use crate::bindings::cModel::CharaterController::MappedControllerInputs;
use crate::bindings::cModel::CharaterController::MenuInputState;
use crate::bindings::cModel::CharaterController::PadVibration;
use crate::bindings::cModel::CharaterController::PhysicalControllerInputs;
use crate::bindings::cModel::CharaterController::PadDeviceState;
use crate::bindings::Hw::KeyBank;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::OBBFaceData;
use crate::bindings::cModel::cAtHit;
use crate::bindings::cModel::cDmgHitWk;
use crate::bindings::cModel::cDmgWk;
use crate::bindings::cModel::cModelWork::Camera::CamMovementDelta;
use crate::bindings::cModel::cModelWork::Camera::CamPTUGroup;
use crate::bindings::cModel::cModelWork::Camera::CameraInterpConfig;
use crate::bindings::cModel::cModelWork::Camera::CameraShakeGlobalState;
use crate::bindings::cModel::cModelWork::Camera::NormalCameraFloatOffset;
use crate::bindings::cModel::cModelWork::Camera::ScreenDimensions;
use crate::bindings::cModel::cModelWork::Camera::UsedInCharacterController;
use crate::bindings::cModel::cModelWork::Camera::cCameraShakeAxis;
use crate::zeroed_unchecked;
use std::{
    cmp::Ordering,
    ffi::CStr,
    fmt::{self, Debug, Display, Formatter},
    hash::{Hash, Hasher},
    mem::transmute_copy,
    ptr::addr_of,
};

pub struct RTTIInfo {
    pub len: Option<usize>,
}
pub struct GhidraStruct {}
impl Display for UnknownArray<char> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // SAFETY: `first_marker` starts a NUL-terminated C string.
        let s = unsafe { CStr::from_ptr(addr_of!(self.first_marker).cast()) }
            .to_str()
            .unwrap_or("utf8error");
        f.write_str(s)
    }
}
impl PartialEq<&str> for UnknownArray<char> {
    fn eq(&self, other: &&str) -> bool {
        // SAFETY: `first_marker` starts a NUL-terminated C string.
        let s = unsafe { CStr::from_ptr(addr_of!(self.first_marker).cast()) }
            .to_str()
            .unwrap_or("utf8error");
        *other == s
    }
}
pub trait NierCPPClass {}
pub trait NierCPPVClass: NierCPPClass {}

#[repr(C)]
pub struct VOID;
#[allow(non_camel_case_types)]
impl Debug for VOID {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("VOID")
    }
}

pub use i32 as b32;

pub struct UnknownArray<T> {
    pub first_marker: T,
}
impl Debug for UnknownArray<char> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.first_marker != '\0' {
            // SAFETY: `first_marker` starts a NUL-terminated C string.
            let cstr = unsafe { CStr::from_ptr(addr_of!(self.first_marker).cast()) };
            write!(f, "{cstr:?}")
        } else {
            f.write_str("\"\"")
        }
    }
}
pub struct VTableRef<T: 'static> {
    pub v_table: &'static mut T,
}

impl<T: 'static> std::fmt::Debug for VTableRef<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(&format!(
            "vtable @ {:X?}",
            crate::rtti::try_static_addr_of(self.v_table as *const T)
        ))
        .finish()
    }
}

impl Default for Matrix4x4Ext {
    fn default() -> Self {
        unsafe { zeroed_unchecked() }
    }
}
impl PartialOrd for cAtHit {
    fn partial_cmp(&self, other: &cAtHit) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for cAtHit {
    fn cmp(&self, other: &cAtHit) -> Ordering {
        // SAFETY: `cAtHit` is compared bitwise across its byte representation.
        unsafe {
            let a = transmute_copy::<Self, [u8; size_of::<Self>()]>(self);
            let b = transmute_copy::<Self, [u8; size_of::<Self>()]>(other);
            a.cmp(&b)
        }
    }
}

unsafe impl bytemuck::Zeroable for cAtHit {
    fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }
}

#[allow(clippy::expl_impl_clone_on_copy)]
impl Clone for cAtHit {
    fn clone(&self) -> Self {
        unsafe { std::mem::transmute_copy(self) }
    }
}

impl PartialEq for cAtHit {
    fn eq(&self, other: &cAtHit) -> bool {
        unsafe {
            &std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(self) as &[u8]
                == &std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(other) as &[u8]
        }
    }
}
impl serde::Serialize for cAtHit {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        unsafe { std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(self) }
            .to_vec()
            .serialize(serializer)
    }
}
impl<'de> serde::Deserialize<'de> for cAtHit {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let bytes = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
        let t: [u8; std::mem::size_of::<Self>()] = bytes.try_into().map_err(|v: Vec<u8>| {
            <D::Error as serde::de::Error>::invalid_length(v.len(), &"the size of the type")
        })?;
        unsafe { Ok(std::mem::transmute_copy(&t)) }
    }
}
impl Eq for cAtHit {}

impl std::hash::Hash for cAtHit {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        unsafe { std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(self) }.hash(state);
    }
}

impl cAtHit {
    pub const fn zeroed() -> Self {
        unsafe { std::mem::transmute([0u8; std::mem::size_of::<cAtHit>()]) }
    }
}
impl cDmgWk {
    pub const fn zeroed() -> Self {
        unsafe { std::mem::transmute([0u8; std::mem::size_of::<cDmgWk>()]) }
    }
}
impl cDmgHitWk {
    pub const fn zeroed() -> Self {
        unsafe { std::mem::transmute([0u8; std::mem::size_of::<cDmgHitWk>()]) }
    }
}

impl Default for OBBFaceData {
    fn default() -> Self {
        Self::zeroed()
    }
}
impl Clone for cCameraShakeAxis {
    fn clone(&self) -> Self {
        // has no non static pointers so should be safe to clone like this
        unsafe { transmute_copy(self) }
    }
}

impl_pod!(CameraShakeGlobalState);
impl_pod!(CameraInterpConfig);
impl_pod!(NormalCameraFloatOffset);
impl_pod!(CamPTUGroup);
impl_pod!(ScreenDimensions);
impl_pod!(OBBFaceData);
impl_pod!(HandledWorkAnimHandle);
impl_pod!(AnimationPlaybackProgress);
impl_pod!(MotionFade);
impl_pod!(FileHandle);
impl_pod!(Matrix4x4Ext);
impl_pod!(MappedControllerInputs);
impl_pod!(PhysicalControllerInputs);
impl_pod!(CamMovementDelta);
impl_pod!(PadVibration);
impl_pod!(PadDeviceState);
impl_pod!(KeyBank);
impl_pod!(KeyboardMousePhysical);
impl_pod!(GamePadDeviceImplData);
impl_pod!(MenuInputState);
impl_pod!(LastPlayedAt);
impl_pod!(InitialzeFunc1Struct);
impl_pod!(GlobalFlagSet1);
impl_pod!(GlobalFlagSet2);
impl_pod!(BodyData);
impl_pod!(ColosseumRecord);
impl_pod!(SaveDataUnkwn_0x80);
impl_pod!(UnkwnSaveData1);

impl_pod!(PlayerStruct20Bytes);
impl_pod!(SomeInnerPlayerData18);
impl_pod!(DialogReward_sRewardVal);

impl_pod!(SettingsExt);
impl_pod!(Settings);
impl_pod!(PluginChip);
impl_pod!(WeaponSet);
impl_pod!(UnknSettingStruct1);
impl_pod!(PodProgram);
impl_pod!(Weapon);
impl_pod!(InventoryItem);
impl_pod!(ControllerKeybinds);
impl_pod!(UsedInCharacterController);
impl_pod!(GraphicsDeviceStruct);
unsafe impl bytemuck::Pod for cVec3 {}

unsafe impl bytemuck::Zeroable for cVec3 {
    fn zeroed() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
impl Copy for cVec3 {}

impl Clone for cVec3 {
    fn clone(&self) -> Self {
        *self
    }
}

#[inline]
pub(crate) fn canonical_f32(v: f32) -> f32 {
    if v == 0.0 {
        0.0
    } else if v.is_nan() {
        f32::NAN
    } else {
        v
    }
}

impl PartialEq for cVec3 {
    fn eq(&self, other: &cVec3) -> bool {
        canonical_f32(self.x).to_bits() == canonical_f32(other.x).to_bits()
            && canonical_f32(self.y).to_bits() == canonical_f32(other.y).to_bits()
            && canonical_f32(self.z).to_bits() == canonical_f32(other.z).to_bits()
    }
}
impl serde::Serialize for cVec3 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        unsafe { std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(self) }
            .to_vec()
            .serialize(serializer)
    }
}
impl<'de> serde::Deserialize<'de> for cVec3 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let bytes = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
        let t: [u8; std::mem::size_of::<Self>()] = bytes.try_into().map_err(|v: Vec<u8>| {
            <D::Error as serde::de::Error>::invalid_length(v.len(), &"the size of the type")
        })?;
        unsafe { Ok(std::mem::transmute_copy(&t)) }
    }
}
impl Eq for cVec3 {}

impl Hash for cVec3 {
    fn hash<H: Hasher>(&self, state: &mut H) {
        canonical_f32(self.x).to_bits().hash(state);
        canonical_f32(self.y).to_bits().hash(state);
        canonical_f32(self.z).to_bits().hash(state);
    }
}
impl_pod!(cVec3Unaligned);
impl_pod!(cVec2);
impl_pod!(cVec4);
impl_pod!(Matrix4x4f);
impl_pod!(EntityHandle);
impl_pod!(EnlightenCubeMapSlot);
impl_pod!(Geo_GeoGuid);
