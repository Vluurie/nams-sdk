//! Effect resource entries: where the engine keeps loaded effect files.
//!
//! Each container has one entry. It is found by kind and number. Inside, the effects hang in a tree
//! of nodes, one per effect number, each with the bytes of its file behind it. `effects` describes
//! how an emit uses the entries.
//!
//! NAMS puts effects of its own into this store. The bytes are copied into the effect heap and a
//! node from the engine's own pool is hung into the tree. An entry that does not exist yet is
//! created in the ready state. A registered effect is then emitted exactly like a shipped one.
//!
//! `EffectSocket` is a socket of NAMS's own, with the controller that emitted effects chain onto.
//! When it is dropped it stops its effects and frees the controller.

use std::mem::zeroed;
use std::ptr::null_mut;

use crate::bindings::Effect::cEspBase;
use crate::bindings::Hw::{EffectNode, EffectResource, cHeapInfo};
use crate::bindings::Effect::{EffectContainerId, EffectContainerKind, ParticleSocket};
use crate::bindings::app::Enums::eObj;
use crate::bindings::funcgen::Funcs::{
    EffectContainerId_FindEffectEntry, EffectResourceId_HasSstRemapped, Effect_NodeFree,
    Effect_NodeTreeInsert, EffectHandle_SetParticleSocket, EffectResourceEntry_Allocate,
    EffectResourceEntry_InsertIntoBTree, ParticleSocket_DestroyMaybe,
    ParticleTargetType_FindEffectEntry,
};
use crate::bindings::hap::EffectResourceState;
use crate::game_globals;

/// Room effects are addressed as `sst_no + 1000`.
pub const SST_ID_BASE: i32 = 1000;

const EST_MAGIC: &[u8; 4] = b"EFF\0";

/// Bytes in the effect heap, freed when dropped.
pub struct EffectBytes {
    ptr: *mut u8,
    len: usize,
}

impl EffectBytes {
    /// Copies `bytes` into a block of the effect heap that is freed when the value is dropped; panics when the heap has no room.
    pub fn copy_from(bytes: &[u8]) -> Self {
        let dst: &'static mut u8 =
            unsafe { game_globals().g_EffectGlobalHeap.allocate(bytes.len()) };
        let ptr = dst as *mut u8;
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
        Self {
            ptr,
            len: bytes.len(),
        }
    }

    /// Where the copy starts in the effect heap.
    pub fn as_ptr(&self) -> *mut () {
        self.ptr as *mut ()
    }

    /// The size of the copy in bytes.
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when the copy holds no bytes.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Drop for EffectBytes {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe { cHeapInfo::free(self.ptr) };
            self.ptr = null_mut();
        }
    }
}

unsafe impl Send for EffectBytes {}
unsafe impl Sync for EffectBytes {}

/// A registered effect. Unregisters and frees its bytes when dropped.
pub struct RegisteredEffect {
    entry: *mut EffectResource,
    effect_id: i32,
    bytes: EffectBytes,
}

impl RegisteredEffect {
    /// The number the effect is registered under in its entry.
    pub fn effect_id(&self) -> i32 {
        self.effect_id
    }

    /// The size of the registered effect file in bytes.
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// True when the registered file has no bytes, which never happens for one made by [`EffectResource::insert_sst`].
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

impl Drop for RegisteredEffect {
    fn drop(&mut self) {
        if let Some(entry) = unsafe { self.entry.as_mut() } {
            let _ = entry.remove_sst(self.effect_id);
        }
    }
}

unsafe impl Send for RegisteredEffect {}
unsafe impl Sync for RegisteredEffect {}

impl EffectNode {
    fn unlink(&mut self) {
        self.parent = null_mut();
        self.left = null_mut();
        self.right = null_mut();
        self.rb_color = 0;
    }
}

impl EffectResource {
    /// The entry registered for container `target`, `None` when there is none; the three global banks answer from their fixed table, and an object container of the core-effects object answers `Some` with no valid entry behind it, so pass the core bank for that.
    pub fn find(mut target: EffectContainerId) -> Option<&'static mut Self> {
        unsafe { ParticleTargetType_FindEffectEntry(&mut target).as_mut() }
    }

    /// The entry registered for the bank of room `room_id`, `None` when there is none.
    pub fn find_room(room_id: u32) -> Option<&'static mut Self> {
        Self::find(EffectContainerId::room(room_id))
    }

    /// The node of effect `effect_id` in this entry's tree, `None` when the entry holds no effect under that number.
    pub fn find_sst(&self, effect_id: i32) -> Option<&'static mut EffectNode> {
        let mut node = self.node_tree;
        while !node.is_null() {
            let current = unsafe { &mut *node };
            if current.id == effect_id {
                return Some(current);
            }
            node = if current.id < effect_id {
                current.left
            } else {
                current.right
            };
        }
        None
    }

    /// The number of every effect the entry holds, in the order of its list; empty when it holds none.
    pub fn sst_ids(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut node = self.node_list;
        while !node.is_null() {
            let current = unsafe { &*node };
            out.push(current.id);
            node = current.next;
        }
        out
    }

    /// Takes a node from the game's pool, the same way its own parser does.
    fn take_node() -> Option<&'static mut EffectNode> {
        let gg = game_globals();
        let top = *gg.g_iEffectNodeFreeTop;
        if top < 0 {
            return None;
        }
        let stack = *gg.g_ppEffectNodeFreeStack;
        if stack.is_null() {
            return None;
        }
        let node = unsafe { *stack.add(top as usize) };
        unsafe { *stack.add(top as usize) = null_mut() };
        *gg.g_iEffectNodeFreeTop = top - 1;
        unsafe { node.as_mut() }
    }

    /// Registers `bytes` as `effect_id`. The returned handle owns the bytes and
    /// unregisters them when dropped.
    pub fn insert_sst(
        &mut self,
        effect_id: i32,
        bytes: &[u8],
    ) -> Result<RegisteredEffect, String> {
        if bytes.len() < 28 || &bytes[0..4] != EST_MAGIC {
            return Err("not an effect file (missing EFF magic)".to_string());
        }
        if self.find_sst(effect_id).is_some() {
            return Err(format!("effect {effect_id} is already registered here"));
        }

        let stored = EffectBytes::copy_from(bytes);
        let node = Self::take_node().ok_or("the sst node pool is exhausted")?;
        node.rb_color = 0;
        node.parent = null_mut();
        node.left = null_mut();
        node.right = null_mut();
        node.easpd_vector = null_mut();
        node.id = effect_id;
        node.data = stored.as_ptr();
        node.flag = 0;

        unsafe { Effect_NodeTreeInsert(&mut self.node_tree, node) };
        node.next = self.node_list;
        self.node_list = node;
        Ok(RegisteredEffect {
            entry: self,
            effect_id,
            bytes: stored,
        })
    }

    /// Takes effect `effect_id` out of this entry and hands its node back to the pool, leaving the effect's bytes where they are and running effects untouched; `Err` when the entry holds no effect under that number.
    pub fn remove_sst(&mut self, effect_id: i32) -> Result<(), String> {
        if self.find_sst(effect_id).is_none() {
            return Err(format!("no effect {effect_id} registered here"));
        }

        let mut kept: Vec<&'static mut EffectNode> = Vec::new();
        let mut dropped: Option<&'static mut EffectNode> = None;
        let mut cursor = self.node_list;
        while !cursor.is_null() {
            let node = unsafe { &mut *cursor };
            cursor = node.next;
            if node.id == effect_id {
                dropped = Some(node);
            } else {
                kept.push(node);
            }
        }

        self.node_tree = null_mut();
        self.node_list = null_mut();
        for node in kept.into_iter().rev() {
            node.unlink();
            unsafe { Effect_NodeTreeInsert(&mut self.node_tree, node) };
            node.next = self.node_list;
            self.node_list = node;
        }

        if let Some(node) = dropped {
            unsafe { Effect_NodeFree(0, node) };
        }
        Ok(())
    }

    /// The entry for `target`, registering an empty one when none exists.
    ///
    /// The state skips the loading ones: those make the game look for an
    /// `effect/<name>.eff` on disk that an entry created here does not have.
    /// `ref_count` starts at 1 because an entry that drops to zero is released
    /// five frames later.
    pub fn get_or_register(target: EffectContainerId) -> Result<&'static mut Self, String> {
        if let Some(entry) = Self::find(EffectContainerId::new(target.kind, target.id)) {
            return Ok(entry);
        }
        let entry = unsafe { EffectResourceEntry_Allocate().as_mut() }
            .ok_or("the effect resource pool is exhausted")?;
        entry.container = target;
        entry.state = EffectResourceState::STATE_READY;
        entry.node_tree = null_mut();
        entry.node_list = null_mut();
        entry.ref_count = 1;
        unsafe { EffectResourceEntry_InsertIntoBTree(null_mut(), entry) };
        Ok(&mut entry.base)
    }

    /// Hands the entry back. The engine releases its nodes and pool slot.
    pub fn unregister(&mut self) {
        self.ref_count = 0;
    }
}

impl EffectContainerId {
    /// Global effect container (`EffectContainerKind::GLOBAL`, id 0).
    pub const GLOBAL: Self = Self::new(EffectContainerKind::GLOBAL, 0);

    /// The container of kind `kind` and number `id`, the key banks are looked up by.
    pub const fn new(kind: EffectContainerKind, id: i32) -> Self {
        Self { kind, id }
    }

    /// The container of the bank of room `room_id`.
    pub const fn room(room_id: u32) -> Self {
        Self::new(EffectContainerKind::ROOM, room_id as i32)
    }

    /// Container for `obj_id`, mapping core effects to the global bank with id 0.
    pub const fn from_obj_id(obj_id: eObj) -> Self {
        if obj_id.to_repr() == eObj::OBJ_CORE_EFFECTS.to_repr() {
            Self::GLOBAL
        } else {
            Self::new(EffectContainerKind::OBJECT, obj_id.to_repr() as i32)
        }
    }

    /// Looks up the registered effect resource entry for this container id.
    #[allow(deprecated)]
    pub fn find_entry(&mut self) -> Option<&'static mut EffectResource> {
        // SAFETY: `self` is a valid mutable container id for the lookup.
        unsafe { EffectContainerId_FindEffectEntry(self).as_mut() }
    }

    /// Returns whether this container has an SST entry for `sst_id` (remapping core effects to global).
    pub fn has_sst(&mut self, sst_id: i32) -> bool {
        unsafe { EffectResourceId_HasSstRemapped(self, sst_id) != 0 }
    }
}

/// Owns a socket and the controller every emitted effect gets chained onto.
///
/// Boxed because the controller stores the address the socket was created at.
pub struct EffectSocket {
    socket: Box<ParticleSocket>,
}

impl EffectSocket {
    /// A new socket with an effect controller of its own from the controller pool; `None` when the pool is not set up yet or gives no controller.
    pub fn create() -> Option<Self> {
        let mut socket: Box<ParticleSocket> = Box::new(unsafe { zeroed() });
        if unsafe { EffectHandle_SetParticleSocket(socket.as_mut()) }.get() {
            Some(Self { socket })
        } else {
            None
        }
    }

    /// Every effect on the list of the socket's controller, newest first; empty when the socket has no controller.
    pub fn running(&self) -> Vec<&'static mut cEspBase> {
        let mut out = Vec::new();
        let Some(controller) = (unsafe { self.socket.controller.as_ref() }) else {
            return out;
        };
        let mut esp = controller.effects;
        while !esp.is_null() {
            let current = unsafe { &mut *esp };
            esp = current.next_effect;
            out.push(current);
        }
        out
    }

    /// Starts the fade that retires everything on this socket. They end a
    /// frame or more later, once the tick has counted the fade down.
    pub fn fade_out(&mut self, duration: f32) -> usize {
        let count = self.running().len();
        self.socket.fade_out_effects(duration, 0.0);
        count
    }

    /// Starts a fade of length 0 on the socket's effects, which end on a later tick, and returns how many were on it; an effect whose `MOVE` entry sets vanish times of its own fades by those instead.
    pub fn stop(&mut self) -> usize {
        self.fade_out(0.0)
    }
}

impl AsMut<ParticleSocket> for EffectSocket {
    /// The socket itself, to emit effects into so they chain onto its controller.
    fn as_mut(&mut self) -> &mut ParticleSocket {
        self.socket.as_mut()
    }
}

impl Drop for EffectSocket {
    fn drop(&mut self) {
        self.stop();
        let controller = self.socket.controller;
        if !controller.is_null() {
            unsafe { ParticleSocket_DestroyMaybe(self.socket.as_mut(), controller) };
            self.socket.controller = null_mut();
        }
    }
}

unsafe impl Send for EffectSocket {}
unsafe impl Sync for EffectSocket {}
