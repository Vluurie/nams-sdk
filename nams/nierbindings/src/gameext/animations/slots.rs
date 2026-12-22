//! Slots: the labels callers put on the clips an animation manager plays.
//!
//! A manager holds 16 slots, each naming 1 node of its tree or none, so a caller can reach "the
//! clip I play here" again to replace, time, speed up or stop it. A node played on no slot is
//! reached by its handle instead, an entry in 1 table that every manager shares; the entry is
//! valid while its node exists and is reused once the node is freed.

use std::ptr::{from_ref, null_mut};

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AnimationManagerNodes_IsSlotFinished, AnimationManager_IsSlotFinishedOrEmpty,
};
use crate::{
    bindings::Animation::{AnimationManager, AnimationManagerNodes, Motion::Node},
    game_globals,
};

/// Number of slots of an animation manager.
pub const ANIM_SLOT_COUNT: i32 = 16;

/// One clip or blend node of an animation manager: one of its [`ANIM_SLOT_COUNT`] slots, or the
/// node handle a play call returns for a node it put in no slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnimSlot(u32);

impl AnimSlot {
    /// Slot 0, the primary clip.
    pub const PRIMARY: AnimSlot = AnimSlot(0);

    /// Every slot, slot 0 first.
    pub fn all() -> impl Iterator<Item = AnimSlot> {
        (0..ANIM_SLOT_COUNT as u32).map(AnimSlot)
    }

    /// Slot `index`, or `None` when it is not below [`ANIM_SLOT_COUNT`].
    pub const fn index(index: u32) -> Option<AnimSlot> {
        if index < ANIM_SLOT_COUNT as u32 {
            Some(AnimSlot(index))
        } else {
            None
        }
    }

    /// The value a play call returns: a slot, a node handle, or -1 when nothing was played.
    pub const fn from_raw(raw: i32) -> Option<AnimSlot> {
        if raw == -1 {
            None
        } else {
            Some(AnimSlot(raw as u32))
        }
    }

    /// The value the game takes as a `slot` argument.
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// The slot index, or `None` for a node handle.
    pub const fn slot_index(self) -> Option<u32> {
        if self.0 < ANIM_SLOT_COUNT as u32 {
            Some(self.0)
        } else {
            None
        }
    }
}

impl AnimationManager {
    /// The root of the node tree; `None` before the tree exists.
    pub fn try_root_node(&self) -> Option<&Node> {
        unsafe { (self.nodes.root_node as *mut Node).as_ref() }
    }

    /// Mutable [`Self::try_root_node`].
    pub fn try_root_node_mut(&mut self) -> Option<&mut Node> {
        unsafe { (self.nodes.root_node as *mut Node).as_mut() }
    }

    /// The node behind `slot`: a slot index reads that slot, a node handle reads the handle table every actor shares and is rejected
    /// once its node was freed and the entry reused.
    pub fn node(&self, slot: AnimSlot) -> Option<&Node> {
        unsafe { self.node_ptr(slot).as_ref() }
    }

    /// Mutable [`Self::node`].
    pub fn node_mut(&mut self, slot: AnimSlot) -> Option<&mut Node> {
        unsafe { self.node_ptr(slot).as_mut() }
    }

    /// The address [`Self::node`] reads, not checked: for a reader that must look at it before
    /// treating it as a node.
    pub fn node_ptr(&self, slot: AnimSlot) -> *mut Node {
        if let Some(index) = slot.slot_index() {
            return self.nodes.slots[index as usize].node;
        }
        let raw = slot.raw();
        let table = &game_globals().g_MotionNodeHandles;
        let index = (raw >> 8) & 0xffff;
        if index >= table.capacity {
            return null_mut();
        }
        let entry = unsafe { &*table.entries.add(index as usize) };
        if (entry.handle ^ raw) & 0xffffff00 != 0 {
            return null_mut();
        }
        entry.node
    }

    /// Whether `slot` has finished playing or has no active motion node.
    #[allow(deprecated)]
    pub fn is_slot_finished(&self, slot: AnimSlot) -> bool {
        // SAFETY: `self` is a live `AnimationManager` and the callee only reads its motion lists and node state.
        unsafe { AnimationManager_IsSlotFinishedOrEmpty(from_ref(self).cast_mut(), slot.raw()) }
            .get()
    }
}

impl AnimationManagerNodes {
    /// Whether `slot` in this animation node table has finished playing or is empty.
    #[allow(deprecated)]
    pub fn is_slot_finished(&self, slot: AnimSlot) -> bool {
        // SAFETY: `self` is a live `AnimationManagerNodes` and the callee only reads its node table.
        unsafe { AnimationManagerNodes_IsSlotFinished(from_ref(self).cast_mut(), slot.raw()) }.get()
    }
}
