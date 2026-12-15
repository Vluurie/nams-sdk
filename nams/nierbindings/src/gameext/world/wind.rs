//! Scene-wide wind parameters.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::Player::SceneWindMode;
use crate::bindings::cModel::Behavior::SceneManager;
use crate::game_globals;
use crate::gameext::threads::{Frame, Scene};

/// Owned copy of the scene wind settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindSnapshot {
    /// Wind direction computation mode.
    pub mode: SceneWindMode,
    /// Wind strength multiplier.
    pub strength: f32,
    /// World-space wind direction vector.
    pub direction: cVec3,
}

/// Read view of scene wind settings.
#[derive(Clone, Copy)]
pub struct WindRef<'t> {
    ptr: NonNull<SceneManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> WindRef<'t> {
    /// Borrows scene wind settings for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().SCENE_MANAGER),
            _token: PhantomData,
        }
    }

    /// Borrows scene wind settings for reading after update and draw finish.
    pub fn of_frame(_frame: &'t Frame<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().SCENE_MANAGER),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t SceneManager {
        // SAFETY: `&Scene` or `&Frame` prevents concurrent mutation of scene wind fields for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Active scene wind mode.
    pub fn mode(self) -> SceneWindMode {
        self.mgr().windMode
    }

    /// Active scene wind strength multiplier.
    pub fn strength(self) -> f32 {
        self.mgr().windStrength
    }

    /// World-space wind direction vector.
    pub fn direction(self) -> cVec3 {
        self.mgr().windDir
    }

    /// Copies the current wind settings into an owned snapshot.
    pub fn snapshot(self) -> WindSnapshot {
        WindSnapshot {
            mode: self.mode(),
            strength: self.strength(),
            direction: self.direction(),
        }
    }
}

/// Write view of scene wind settings, valid while the scene token is borrowed exclusively.
pub struct WindMut<'t> {
    ptr: NonNull<SceneManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> WindMut<'t> {
    /// Borrows scene wind settings for changes on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().SCENE_MANAGER),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> WindRef<'_> {
        WindRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn mgr_mut(&mut self) -> &mut SceneManager {
        // SAFETY: `&mut Scene` guarantees exclusive access to scene wind fields for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// Sets the active scene wind mode.
    pub fn set_mode(&mut self, mode: SceneWindMode) {
        self.mgr_mut().windMode = mode;
    }

    /// Sets the scene wind strength multiplier when finite.
    pub fn set_strength(&mut self, strength: f32) {
        if strength.is_finite() {
            self.mgr_mut().windStrength = strength;
        }
    }

    /// Sets the world-space wind direction vector when all components are finite.
    pub fn set_direction(&mut self, direction: cVec3) {
        if direction.is_finite() {
            self.mgr_mut().windDir = direction;
        }
    }

    /// Applies every field of `snapshot` to the scene wind settings.
    pub fn apply(&mut self, snapshot: WindSnapshot) {
        self.set_mode(snapshot.mode);
        self.set_strength(snapshot.strength);
        self.set_direction(snapshot.direction);
    }
}
