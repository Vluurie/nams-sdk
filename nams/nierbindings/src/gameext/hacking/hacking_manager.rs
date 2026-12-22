//! Safe hacking manager views and camera parameter construction.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::f32::consts::PI;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::cVec3;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::cModelWork::Camera::HackingCamParams;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::HackingCamParams_ctor;
use crate::bindings::hap::{CameraAction, HackingManager, HapLocationAction, Puid};
use crate::bindings::{BOOL, GameGlobals};
use crate::gameext::HashedStr;
use crate::gameext::hap::group::GroupRef;
use crate::gameext::hap::system::HapSystem;
use crate::gameext::threads::{CanReadHap, Scene};
use crate::zeroed_unchecked;

const GROUP_WALK_LIMIT: usize = 0x500;
const RAD_PER_DEG: f32 = PI / 180.0;

impl Default for HackingCamParams {
    fn default() -> Self {
        Self::new()
    }
}

impl From<&CameraAction> for HackingCamParams {
    fn from(action: &CameraAction) -> Self {
        let mut params = Self::new();
        params.load_from_camera_action(action);
        params
    }
}

impl HackingCamParams {
    /// Default hacking camera parameters, initialized via the constructor.
    pub fn new() -> Self {
        // SAFETY: `reset` initializes every field via `HackingCamParams_ctor`.
        let mut params: Self = unsafe { zeroed_unchecked() };
        params.reset();
        params
    }

    /// Resets these parameters in place to their default values.
    #[allow(deprecated)]
    pub fn reset(&mut self) {
        // SAFETY: `self` is a valid aligned `HackingCamParams` reference.
        unsafe { HackingCamParams_ctor(self) };
    }

    /// Populates these parameters from a `CameraAction`, converting degree fields to radians.
    pub fn load_from_camera_action(&mut self, action: &CameraAction) {
        self.distance = action.Distance;
        self.upVector = action.offset;
        self.rotationRad = action.Rotate_X_Y;
        self.targetPosition = action.tar.location.position;
        self.rotationRad.x *= RAD_PER_DEG;
        self.rotationRad.y *= RAD_PER_DEG;
        self.rotationRad.z *= RAD_PER_DEG;
        self.fieldOfViewY_rad = action.Fovy * RAD_PER_DEG;
        self.useTargetFlag = BOOL::from(action.useTarget);
    }
}

/// Read view of `HackingManager`, valid while borrowed.
#[derive(Clone, Copy)]
pub struct HackingManagerRef<'t> {
    ptr: NonNull<HackingManager>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> From<&'t HackingManager> for HackingManagerRef<'t> {
    fn from(manager: &'t HackingManager) -> Self {
        Self {
            ptr: NonNull::from(manager),
            _token: PhantomData,
        }
    }
}

impl<'t> HackingManagerRef<'t> {
    /// Read view of the global `HackingManager` for as long as the scene token is borrowed.
    pub fn get(_scene: &'t Scene<'_>) -> Self {
        // SAFETY: `g_HackingManager` is a static global and `&Scene` excludes concurrent mutation.
        let manager = unsafe { &*(*GameGlobals::ptr()).g_HackingManager.as_ptr() };
        Self::from(manager)
    }

    /// Current hacking manager state value.
    pub fn state(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `HackingManager` for `'t`.
        unsafe { (*self.ptr.as_ptr()).state }
    }

    /// Active hacking quest id.
    pub fn quest_id(self) -> u32 {
        // SAFETY: `self.ptr` points to a live `HackingManager` for `'t`.
        unsafe { (*self.ptr.as_ptr()).questID }
    }

    /// Object id of the hacked target.
    pub fn obj_id(self) -> eObj {
        // SAFETY: `self.ptr` points to a live `HackingManager` for `'t`.
        unsafe { (*self.ptr.as_ptr()).objID }
    }

    /// Hacking session target PUID.
    pub fn puid(self) -> &'t Puid {
        // SAFETY: `self.ptr` points to a live `HackingManager` for `'t`.
        unsafe { &(*self.ptr.as_ptr()).puid }
    }

    /// Name reported by the manager's PUID mixin, if set.
    pub fn puid_name(self) -> Option<HashedStr> {
        self.puid().name()
    }

    /// Active hacking camera parameters.
    pub fn cam_params(self) -> &'t HackingCamParams {
        // SAFETY: `self.ptr` points to a live `HackingManager` for `'t`.
        unsafe { &(*self.ptr.as_ptr()).camParams }
    }

    /// Finds the immediate child group under a parent named `quest_name` in active HAP lists.
    pub fn find_quest_group<'h>(hap: &'h impl CanReadHap, quest_name: &str) -> Option<GroupRef<'h>> {
        HapSystem::get(hap).lists().find_map(|list| {
            let mut child = list.group()?;
            if !child.full_name().contains(quest_name) {
                return None;
            }
            for _ in 0..GROUP_WALK_LIMIT {
                let parent = child.parent()?;
                let name = parent.name();
                if name.is_empty() {
                    break;
                }
                if name == quest_name {
                    return Some(child);
                }
                child = parent;
            }
            None
        })
    }

    /// Finds the first `CameraAction` in active HAP lists matching this manager's PUID name.
    pub fn load_camera_action_params(self, hap: &impl CanReadHap) -> Option<HackingCamParams> {
        if self.puid().mixin.is_null() {
            return None;
        }
        let needle = self
            .puid_name()
            .map_or_else(String::new, |name| name.as_handle().to_string());
        let cam = HapSystem::get(hap).lists().find_map(|list| {
            let path = list.group().map_or_else(String::new, |group| group.full_name());
            if !path.contains(needle.as_str()) {
                return None;
            }
            list.actions()
                .find_map(|action| action.downcast::<CameraAction>())
        })?;
        Some(HackingCamParams::from(cam))
    }

    /// Finds the first enabled `HapLocationAction` matching this manager's PUID name and returns its world position and rotation.
    pub fn lookup_camera_target(self, hap: &impl CanReadHap) -> Option<(cVec3, cVec3)> {
        if self.puid().mixin.is_null() {
            return None;
        }
        let needle = self
            .puid_name()
            .map_or_else(String::new, |name| name.as_handle().to_string());
        HapSystem::get(hap).lists().find_map(|list| {
            let path = list.group().map_or_else(String::new, |group| group.full_name());
            if !path.contains(needle.as_str()) {
                return None;
            }
            list.actions().find_map(|action| {
                let loc = action.downcast::<HapLocationAction>()?;
                if !action.is_on() {
                    return None;
                }
                let location = &loc.location.location;
                Some((
                    location.world_position().into(),
                    location.world_rotation().into(),
                ))
            })
        })
    }
}

/// Write view of `HackingManager`, valid while exclusively borrowed.
pub struct HackingManagerMut<'t> {
    inner: HackingManagerRef<'t>,
}

impl<'t> From<&'t mut HackingManager> for HackingManagerMut<'t> {
    fn from(manager: &'t mut HackingManager) -> Self {
        Self {
            inner: HackingManagerRef::from(&*manager),
        }
    }
}

impl<'t> HackingManagerMut<'t> {
    /// Write view of the global `HackingManager` for as long as the scene token is borrowed exclusively.
    pub fn get(scene: &'t mut Scene<'_>) -> Self {
        Self {
            inner: HackingManagerRef::get(&*scene),
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> HackingManagerRef<'_> {
        self.inner
    }

    /// Mutable access to the active hacking camera parameters.
    pub fn cam_params_mut(&mut self) -> &mut HackingCamParams {
        // SAFETY: `self` holds exclusive access to the live `HackingManager`.
        unsafe { &mut (*self.inner.ptr.as_ptr()).camParams }
    }
}

