//! HAP fast travel points and jumps.
#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::{CStr, CString};
use std::ptr::{from_ref, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::bindings::Fw::MainSceneState;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    IsFastTravelLocationUnlocked, SetSomeSaveFlagConditionally,
    hap_FastTravel_ResolveTravelPointTransform, hap_FastTravel_transporterIsEnabled,
    hap_FastTravel_travel,
};
use crate::bindings::hap::{HashedString, hap_action_state};
use crate::bindings::lib::Game::STA_FLAGS_BITS_0;
use crate::gameext::HashedStr;
use crate::gameext::threads::{CanReadHap, Scene};
use crate::{CStrPtr, c_str, game_globals};

use super::action::ActionHandle;
use super::system::HapSystem;

const SENTINEL_PTR: usize = usize::MAX;
const READY_ALT_STATE: u32 = 0x2b17_fe28;
const MAX_POINTS: usize = 1024;

/// A loaded access-point travel action.
#[derive(Clone, Debug)]
pub struct TravelPointInfo {
    pub id: u32,
    pub name: String,
    pub codename: String,
    pub position: cVec3,
    pub unlocked: bool,
    pub on: bool,
}

/// All loaded travel points currently registered in the fast-travel state object.
#[allow(deprecated)]
pub fn travel_points(hap: &impl CanReadHap) -> Vec<TravelPointInfo> {
    let system = HapSystem::get(hap);
    let mut result = Vec::new();
    let mut ptr = game_globals().g_StateObject_FastTravel.travel_point_action;
    let mut count = 0usize;
    while !ptr.is_null() && ptr as usize != SENTINEL_PTR && count < MAX_POINTS {
        count += 1;
        // SAFETY: `hap` guarantees the travel-point list is not mutated during traversal.
        let action = unsafe { &*ptr };
        let id = action.id;
        let name = action.name.to_string();
        let codename = action.codeName.to_string();
        let mut pos = action.location.location.position;
        let unlocked = if codename.is_empty() {
            false
        } else if let Some(mut key) = HashedStr::new(&codename).map(HashedStr::into_handle) {
            // SAFETY: `g_StateObject_FastTravel` is static and `key` is a valid `HashedString`.
            unsafe {
                hap_FastTravel_transporterIsEnabled(
                    game_globals().g_StateObject_FastTravel.as_ptr(),
                    &mut key,
                )
            }
        } else {
            false
        };
        let on = system
            .action(ActionHandle::new(id))
            .is_some_and(|a| a.is_on());
        if on
            && !codename.is_empty()
            && !action.location.location.parent.puid.mixin.is_null()
            && let Some(mut key) = HashedStr::new(&codename).map(HashedStr::into_handle)
        {
            let mut world_pos = cVec4::new(0.0, 0.0, 0.0, 0.0);
            let mut world_rot = cVec4::new(0.0, 0.0, 0.0, 0.0);
            // SAFETY: `hap` guarantees read access to the fast-travel state object and its actions.
            let resolved = unsafe {
                hap_FastTravel_ResolveTravelPointTransform(
                    game_globals().g_StateObject_FastTravel.as_ptr(),
                    &mut world_pos,
                    &mut world_rot,
                    &mut key,
                )
            };
            if resolved {
                pos = world_pos;
            }
        }
        result.push(TravelPointInfo {
            id,
            name,
            codename,
            position: cVec3::new(pos.x, pos.y, pos.z),
            unlocked,
            on,
        });
        ptr = action.next;
    }
    result
}

/// Whether a fast-travel jump is currently queued or in progress.
pub fn is_fast_traveling() -> bool {
    let globals = game_globals();
    if globals.SCENE_MANAGER.scene_state != MainSceneState::STATE_PLAY {
        return true;
    }
    if globals
        .g_GameFlagSets
        .STA_FLAGS_0
        .contains(STA_FLAGS_BITS_0::STA_FAST_TRAVEL)
    {
        return true;
    }
    let ft = &globals.g_StateObject_FastTravel;
    let state = ft.state_crc;
    (0..=5).contains(&ft.state)
        || (state != hap_action_state::WAIT && u32::from(state) != READY_ALT_STATE)
}

/// Reason a fast-travel request was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FastTravelError {
    UnknownPoint,
    Busy,
}

/// Starts a fast-travel jump to the named access point `codename`.
#[with_unchecked]
#[allow(deprecated)]
pub fn fast_travel(_scene: &mut Scene<'_>, codename: &str) -> Result<(), FastTravelError> {
    if codename.is_empty() {
        return Err(FastTravelError::UnknownPoint);
    }
    let ft = game_globals().g_StateObject_FastTravel.as_ptr();
    let Some(mut key) = HashedStr::new(codename).map(HashedStr::into_handle) else {
        return Err(FastTravelError::UnknownPoint);
    };
    let mut world_pos = cVec4::new(0.0, 0.0, 0.0, 0.0);
    let mut world_rot = cVec4::new(0.0, 0.0, 0.0, 0.0);
    // SAFETY: `&mut Scene` guarantees exclusive access to the fast-travel state object.
    let resolvable = unsafe {
        hap_FastTravel_ResolveTravelPointTransform(ft, &mut world_pos, &mut world_rot, &mut key)
    };
    if !resolvable {
        return Err(FastTravelError::UnknownPoint);
    }
    if is_fast_traveling() {
        return Err(FastTravelError::Busy);
    }
    // SAFETY: `&mut Scene` guarantees exclusive access to the fast-travel state object.
    let ok = unsafe { hap_FastTravel_travel(ft, &mut key) };
    if ok {
        Ok(())
    } else {
        Err(FastTravelError::Busy)
    }
}

/// Whether the access point `codename` is marked unlocked in the current save.
#[allow(deprecated)]
pub fn is_fast_travel_unlocked(codename: &str) -> bool {
    let Ok(name) = CString::new(codename) else {
        return false;
    };
    // SAFETY: `name` is NUL-terminated and the callee ignores its first argument while reading save flags.
    unsafe { IsFastTravelLocationUnlocked(null_mut(), name.as_ptr().cast::<c_str>().cast_mut()) }
        .get()
}

/// Marks the access point `codename` as unlocked in the current save when known.
#[with_unchecked]
#[allow(deprecated)]
pub fn unlock_fast_travel(_scene: &mut Scene<'_>, codename: &str) {
    let Ok(name) = CString::new(codename) else {
        return;
    };
    // SAFETY: `&mut Scene` serializes save-flag writes and `name` is NUL-terminated.
    unsafe { SetSomeSaveFlagConditionally(null_mut(), name.as_ptr().cast::<c_str>().cast_mut()) };
}

/// Starts a fast-travel jump directly to the access point identified by `key`.
#[with_unchecked]
#[allow(deprecated)]
pub fn travel_to_hashed_key(_scene: &mut Scene<'_>, key: &HashedString) -> bool {
    let ft = game_globals().g_StateObject_FastTravel.as_ptr();
    // SAFETY: `&mut Scene` or caller guarantees exclusive access to the fast-travel state object, and `key` is a valid `HashedString`.
    unsafe { hap_FastTravel_travel(ft, from_ref(key).cast_mut()) }
}

/// Sets the save flag named by `flag_name` conditionally on the scene thread.
#[with_unchecked]
#[allow(deprecated)]
pub fn set_save_flag_conditionally(_scene: &mut Scene<'_>, flag_name: &CStr) {
    // SAFETY: `&mut Scene` or caller serializes save-flag writes and `flag_name` is NUL-terminated.
    unsafe {
        SetSomeSaveFlagConditionally(
            game_globals().g_PauseMapManager.as_ptr(),
            flag_name.as_cptr(),
        )
    };
}
