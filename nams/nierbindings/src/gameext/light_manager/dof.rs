//! Depth-of-field parameter views.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::Hw::Texture::{cDofManager, cDofWork};
use crate::game_globals;
use crate::gameext::threads::{Frame, Scene};

/// Owned copy of depth-of-field stage parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DofSnapshot {
    /// Source file index this DoF record came from.
    pub gad_file_index: i32,
    /// Filter number identifying this DoF record.
    pub filter_no: i32,
    /// Foreground near focus distances for the three animation stages.
    pub front_near_z: [f32; 3],
    /// Foreground far focus distances for the three animation stages.
    pub front_far_z: [f32; 3],
    /// Background near focus distances for the three animation stages.
    pub back_near_z: [f32; 3],
    /// Background far focus distances for the three animation stages.
    pub back_far_z: [f32; 3],
    /// Start frames for each animation stage.
    pub start_frame: [f32; 3],
    /// End frames for each animation stage.
    pub end_frame: [f32; 3],
    /// Bokeh blur strengths for the three animation stages.
    pub bokeh_strength: [f32; 3],
    /// Alpha blend strengths for the three animation stages.
    pub alpha_strength: [f32; 3],
}

impl From<&cDofWork> for DofSnapshot {
    fn from(work: &cDofWork) -> Self {
        Self {
            gad_file_index: work.gadFileIndex,
            filter_no: work.filterNo,
            front_near_z: work.m_FrontNearZ,
            front_far_z: work.m_FrontFarZ,
            back_near_z: work.m_BackNearZ,
            back_far_z: work.m_BackFarZ,
            start_frame: work.m_StartFrame,
            end_frame: work.m_EndFrame,
            bokeh_strength: work.m_BokeStrength,
            alpha_strength: work.m_AlphaStrength,
        }
    }
}

/// Read view of depth-of-field state.
#[derive(Clone, Copy)]
pub struct DofRef<'t> {
    ptr: NonNull<cDofManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> DofRef<'t> {
    /// Borrows depth-of-field state for reading on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_DofManager),
            _token: PhantomData,
        }
    }

    /// Borrows depth-of-field state for reading after update and draw finish.
    pub fn of_frame(_frame: &'t Frame<'_>) -> Self {
        Self {
            ptr: NonNull::from(&*game_globals().g_DofManager),
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t cDofManager {
        // SAFETY: `cDofManager` state is only stepped on the frame tick and never mutated by the draw worker.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether a room or cutscene depth-of-field entry is currently active.
    pub fn has_active_entry(self) -> bool {
        !self.mgr().m_pActiveEntry.is_null()
    }

    /// Owned snapshot of all three stages of the active depth-of-field record.
    pub fn current(self) -> DofSnapshot {
        DofSnapshot::from(&self.mgr().current)
    }

    /// Primary foreground near focus distance in world units.
    pub fn front_near_z(self) -> f32 {
        self.mgr().current.m_FrontNearZ[0]
    }

    /// Primary foreground far focus distance in world units.
    pub fn front_far_z(self) -> f32 {
        self.mgr().current.m_FrontFarZ[0]
    }

    /// Primary background near focus distance in world units.
    pub fn back_near_z(self) -> f32 {
        self.mgr().current.m_BackNearZ[0]
    }

    /// Primary background far focus distance in world units.
    pub fn back_far_z(self) -> f32 {
        self.mgr().current.m_BackFarZ[0]
    }

    /// Primary bokeh blur strength.
    pub fn bokeh_strength(self) -> f32 {
        self.mgr().current.m_BokeStrength[0]
    }

    /// Primary depth-of-field alpha blend strength.
    pub fn alpha_strength(self) -> f32 {
        self.mgr().current.m_AlphaStrength[0]
    }
}

/// Write view of depth-of-field parameters uploaded on the next frame tick.
pub struct DofMut<'t> {
    ptr: NonNull<cDofManager>,
    _token: PhantomData<&'t mut ()>,
}

impl<'t> DofMut<'t> {
    /// Borrows depth-of-field parameters for changes on the scene thread.
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            ptr: NonNull::from(&mut *game_globals().g_DofManager),
            _token: PhantomData,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> DofRef<'_> {
        DofRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    fn current_mut(&mut self) -> &mut cDofWork {
        // SAFETY: `&mut Scene` excludes other scene writers and `current` is only consumed on the frame tick, never by the draw worker.
        unsafe { &mut self.ptr.as_mut().current }
    }

    /// Sets the primary foreground near and far focus distances.
    pub fn set_front_range(&mut self, near_z: f32, far_z: f32) {
        let current = self.current_mut();
        current.m_FrontNearZ[0] = near_z;
        current.m_FrontFarZ[0] = far_z;
    }

    /// Sets the primary background near and far focus distances.
    pub fn set_back_range(&mut self, near_z: f32, far_z: f32) {
        let current = self.current_mut();
        current.m_BackNearZ[0] = near_z;
        current.m_BackFarZ[0] = far_z;
    }

    /// Sets the primary bokeh blur strength, clamped at zero.
    pub fn set_bokeh_strength(&mut self, strength: f32) {
        self.current_mut().m_BokeStrength[0] = strength.max(0.0);
    }

    /// Sets the primary depth-of-field alpha strength, clamped at zero.
    pub fn set_alpha_strength(&mut self, strength: f32) {
        self.current_mut().m_AlphaStrength[0] = strength.max(0.0);
    }

    /// Writes all stage parameters from `snapshot` into the active depth-of-field record.
    pub fn apply(&mut self, snapshot: DofSnapshot) {
        let current = self.current_mut();
        current.m_FrontNearZ = snapshot.front_near_z;
        current.m_FrontFarZ = snapshot.front_far_z;
        current.m_BackNearZ = snapshot.back_near_z;
        current.m_BackFarZ = snapshot.back_far_z;
        current.m_StartFrame = snapshot.start_frame;
        current.m_EndFrame = snapshot.end_frame;
        current.m_BokeStrength = snapshot.bokeh_strength;
        current.m_AlphaStrength = snapshot.alpha_strength;
    }
}
