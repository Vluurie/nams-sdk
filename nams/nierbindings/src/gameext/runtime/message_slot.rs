#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::mem::{offset_of, transmute};
use std::ptr::{null_mut, with_exposed_provenance};
use std::sync::Arc;
use std::sync::atomic::{AtomicPtr, Ordering};

use crate::bindings::Event::DataId;
use crate::bindings::GameGlobals;
use crate::bindings::Hw::SlotHub;
use crate::bindings::func_ptr::{
    lib_tr_FunctionBaseT_Core_vCloneInto, lib_tr_FunctionBaseT_Core_vFree,
};
use crate::bindings::funcgen::Funcs::{
    lib_detail_ReclaimableNodeHead_GetNextLive, lib_message_slot_MessageSlot_Emit_Void,
    lib_message_slot_MessageSlot_Emit_VoidBool, lib_message_slot_MessageSlot_Emit_VoidFloatInt,
    lib_message_slot_MessageSlot_Emit_VoidRef, lib_message_slot_Slot_AddListener_Void,
    lib_message_slot_Slot_AddListener_VoidBool, lib_message_slot_Slot_AddListener_VoidFloatInt,
    lib_message_slot_Slot_AddListener_VoidRoomReadInfo, lib_message_slot_Slot_ReleaseConnections,
    lib_message_slot_SlotRegistryList_DisconnectOwner, lib_message_slot_SlotRegistryList_Get,
};
use crate::bindings::hap::cRoomReadInfo;
use crate::bindings::lib::ReclaimablePriorityNode;
use crate::bindings::lib::message_slot::{
    Connection, HandlerBase, MessageSlotImpl, Slot, SlotConnections,
};
use crate::bindings::lib::tr::{Core, CoreVT, Function};
use crate::gameext::threads::Scene;
use crate::generics::MessageSlot;
use crate::zeroed_unchecked;

/// The global slot hub, which owns the core game event slots.
pub fn slot_hub() -> &'static SlotHub {
    // SAFETY: the hub is a global for the whole run; the engine changes it under its own locks,
    // which the `EngineOwned` marker of its slots allows behind a shared reference.
    unsafe { &(*GameGlobals::ptr()).g_SlotHub }
}

/// A callback connected with `listen`. Dropping it disconnects the callback; `keep` keeps it
/// connected for good.
///
/// ```ignore
/// use nierbindings::gameext::message_slot::slot_hub;
///
/// // `scene` is the `&Scene` token of a scene callback.
/// let listener = slot_hub().m_GridRoomBuiltSlot.listen(scene, 0, |rri| {
///     // runs every time a grid room has been built
///     let grid_nr = rri.grid_nr_2;
/// });
/// if let Some(listener) = listener {
///     listener.keep();
/// }
/// ```
///
/// It can only be dropped on the thread that connected it.
pub struct SlotListener {
    /// Shared with the connection copies so the owner address stays unique until every copy is freed; `None` after `keep`.
    listener: Option<Arc<dyn Send + Sync>>,
    /// Keeps the handle on the thread that connected it and out of callbacks.
    _thread: PhantomData<*const ()>,
}

impl SlotListener {
    /// Keeps the callback connected for the rest of the run.
    pub fn keep(mut self) {
        self.listener = None;
    }
}

impl Drop for SlotListener {
    #[allow(deprecated)]
    fn drop(&mut self) {
        let Some(listener) = self.listener.take() else {
            return;
        };
        let mut owner = Arc::as_ptr(&listener).cast::<()>().cast_mut();
        // SAFETY: the registry only compares the owner, and this thread is never inside the
        // registry sweep, which holds the registry list lock (see `_thread`).
        unsafe {
            lib_message_slot_SlotRegistryList_DisconnectOwner(
                lib_message_slot_SlotRegistryList_Get(),
                &mut owner,
            );
        }
    }
}

/// Argument list of a slot signature callbacks can listen to.
trait Signature: 'static {
    type Callback: ?Sized + Send + Sync;

    /// The function the engine calls with the slot's arguments and the connection's function.
    fn invoker() -> *mut ();

    /// Connects `function` to `slot` and destroys `function` on every path.
    ///
    /// # Safety
    /// `slot` is a live engine slot of this signature and `function` a valid function.
    #[allow(deprecated)]
    unsafe fn add(
        slot: *mut Slot,
        function: *mut Function,
        owner: *mut *mut (),
        priority: i32,
    ) -> bool;
}

/// Layout of the `lib::tr::FunctionBaseT::Core` vtable: every `lib::tr` delegate vtable has
/// exactly these two slots.
#[repr(C)]
struct ListenerVTable {
    free: lib_tr_FunctionBaseT_Core_vFree,
    clone_into: lib_tr_FunctionBaseT_Core_vCloneInto,
}

const _: () = {
    assert!(size_of::<ListenerVTable>() == size_of::<CoreVT>());
    assert!(offset_of!(ListenerVTable, free) == offset_of!(CoreVT, vFree));
    assert!(offset_of!(ListenerVTable, clone_into) == offset_of!(CoreVT, vCloneInto));
};

/// One connection's callback. Every copy of the connection's function points its vtable into
/// this allocation and owns one reference to it.
struct Listener<S: Signature> {
    vtable: ListenerVTable,
    callback: Box<S::Callback>,
}

/// The listener a function carries, or null once it was freed.
///
/// # Safety
/// `function` is a valid function carrying a `Listener<S>` vtable.
unsafe fn stored<S: Signature>(function: *const Function) -> *const Listener<S> {
    // SAFETY: the caller's contract.
    with_exposed_provenance(unsafe { (*function).m_Storage[0] } as usize)
}

/// Deleting destructor of the function. The delete bit of `_flags` is ignored: these functions
/// only ever live inside a connection node or on the stack, never in their own allocation.
unsafe extern "C" fn free_listener<S: Signature>(core: *mut Core, _flags: u32) -> *mut Core {
    let function = core.cast::<Function>();
    // SAFETY: the engine calls this through the vtable installed on `function`, whose storage
    // holds one reference to the listener, or 0 once it was freed.
    unsafe {
        let listener = stored::<S>(function);
        if !listener.is_null() {
            (*function).m_Storage[0] = 0;
            drop(Arc::from_raw(listener));
        }
    }
    core
}

/// Copies the function into `destination`, which then owns its own reference.
unsafe extern "C" fn clone_listener<S: Signature>(
    source: *mut Core,
    destination: *mut Core,
) -> bool {
    // SAFETY: the engine calls this through the vtable installed on `source`, which holds one
    // reference, and passes a writable function as `destination`.
    unsafe {
        let source = source.cast::<Function>();
        let listener = stored::<S>(source);
        if listener.is_null() {
            return false;
        }
        Arc::increment_strong_count(listener);
        let destination = destination.cast::<Function>();
        (*destination).m_Core.vt = (*source).m_Core.vt;
        (*destination).m_Storage[0] = (*source).m_Storage[0];
        (*destination).m_pfnInvoke = (*source).m_pfnInvoke;
    }
    true
}

/// The callback behind a function the engine invokes.
///
/// # Safety
/// `function` is a function carrying a `Listener<S>` vtable, alive for `'a`.
unsafe fn callback_of<'a, S: Signature>(function: *mut Function) -> Option<&'a S::Callback> {
    // SAFETY: the caller's contract; the function's reference keeps the listener alive.
    unsafe {
        stored::<S>(function)
            .as_ref()
            .map(|listener| &*listener.callback)
    }
}

unsafe extern "C" fn invoke_void(function: *mut Function) {
    // SAFETY: the engine invokes only the function this invoker was installed on.
    if let Some(callback) = unsafe { callback_of::<()>(function) } {
        callback();
    }
}

unsafe extern "C" fn invoke_bool(value: u32, function: *mut Function) {
    // SAFETY: the engine invokes only the function this invoker was installed on.
    if let Some(callback) = unsafe { callback_of::<(bool,)>(function) } {
        callback(value != 0);
    }
}

unsafe extern "C" fn invoke_float_int(value: f32, frame: i32, function: *mut Function) {
    // SAFETY: the engine invokes only the function this invoker was installed on.
    if let Some(callback) = unsafe { callback_of::<(f32, i32)>(function) } {
        callback(value, frame);
    }
}

unsafe extern "C" fn invoke_room_read_info(rri: *const cRoomReadInfo, function: *mut Function) {
    // SAFETY: the engine invokes only the function this invoker was installed on, and passes the
    // room it is emitting for the duration of the call.
    let (callback, rri) = unsafe { (callback_of::<(*mut cRoomReadInfo,)>(function), rri.as_ref()) };
    if let (Some(callback), Some(rri)) = (callback, rri) {
        callback(rri);
    }
}

impl Signature for () {
    type Callback = dyn Fn() + Send + Sync;

    fn invoker() -> *mut () {
        invoke_void as *mut ()
    }

    #[allow(deprecated)]
    unsafe fn add(
        slot: *mut Slot,
        function: *mut Function,
        owner: *mut *mut (),
        priority: i32,
    ) -> bool {
        // SAFETY: the caller's contract.
        unsafe { lib_message_slot_Slot_AddListener_Void(slot, function, owner, priority) }
    }
}

impl Signature for (bool,) {
    type Callback = dyn Fn(bool) + Send + Sync;

    fn invoker() -> *mut () {
        invoke_bool as *mut ()
    }

    #[allow(deprecated)]
    unsafe fn add(
        slot: *mut Slot,
        function: *mut Function,
        owner: *mut *mut (),
        priority: i32,
    ) -> bool {
        // SAFETY: the caller's contract.
        unsafe { lib_message_slot_Slot_AddListener_VoidBool(slot, function, owner, priority) }
    }
}

impl Signature for (f32, i32) {
    type Callback = dyn Fn(f32, i32) + Send + Sync;

    fn invoker() -> *mut () {
        invoke_float_int as *mut ()
    }

    #[allow(deprecated)]
    unsafe fn add(
        slot: *mut Slot,
        function: *mut Function,
        owner: *mut *mut (),
        priority: i32,
    ) -> bool {
        // SAFETY: the caller's contract.
        unsafe { lib_message_slot_Slot_AddListener_VoidFloatInt(slot, function, owner, priority) }
    }
}

impl Signature for (*mut cRoomReadInfo,) {
    type Callback = dyn Fn(&cRoomReadInfo) + Send + Sync;

    fn invoker() -> *mut () {
        invoke_room_read_info as *mut ()
    }

    #[allow(deprecated)]
    unsafe fn add(
        slot: *mut Slot,
        function: *mut Function,
        owner: *mut *mut (),
        priority: i32,
    ) -> bool {
        // SAFETY: the caller's contract.
        unsafe {
            lib_message_slot_Slot_AddListener_VoidRoomReadInfo(slot, function, owner, priority)
        }
    }
}

fn connect<S: Signature>(
    slot: &Slot,
    priority: i32,
    callback: Box<S::Callback>,
) -> Option<SlotListener> {
    let listener = Arc::new(Listener::<S> {
        vtable: ListenerVTable {
            free: free_listener::<S>,
            clone_into: clone_listener::<S>,
        },
        callback,
    });
    let mut owner = Arc::as_ptr(&listener).cast::<()>().cast_mut();
    // SAFETY: an all-zero function is a valid value; every field the engine reads is set below.
    let mut function: Function = unsafe { zeroed_unchecked() };
    function.m_Core.vt = (&raw const listener.vtable).cast_mut().cast();
    function.m_Storage[0] = Arc::into_raw(Arc::clone(&listener)).expose_provenance() as u64;
    function.m_pfnInvoke = S::invoker();
    // SAFETY: `slot` is a live slot of this signature (the caller's type), and `function` holds
    // one reference that `add` consumes on every path; on success the connection keeps a copy.
    let connected = unsafe {
        S::add(
            (&raw const *slot).cast_mut(),
            &mut function,
            &mut owner,
            priority,
        )
    };
    connected.then(|| SlotListener {
        listener: Some(listener),
        _thread: PhantomData,
    })
}

impl MessageSlot<(), ()> {
    /// Delivers the message to every listener and the first handler, or to the default function
    /// when no handler is connected.
    #[allow(deprecated)]
    pub fn signal(&self) {
        // SAFETY: `self` is a live engine slot of this signature; the engine walks its
        // connections lock-free.
        unsafe { lib_message_slot_MessageSlot_Emit_Void((&raw const *self).cast_mut()) };
    }

    /// Calls `callback` every time this slot fires; listeners with a lower `priority` run first.
    /// Returns `None` while the slot's owner is not initialized yet.
    pub fn listen(
        &self,
        _scene: &Scene<'_>,
        priority: i32,
        callback: impl Fn() + Send + Sync + 'static,
    ) -> Option<SlotListener> {
        connect::<()>(self, priority, Box::new(callback))
    }
}

impl MessageSlot<(), (bool,)> {
    /// Delivers `value` to every listener and the first handler, or to the default function when
    /// no handler is connected.
    #[allow(deprecated)]
    pub fn signal(&self, value: bool) {
        // SAFETY: `self` is a live engine slot of this signature; the engine walks its
        // connections lock-free.
        unsafe { lib_message_slot_MessageSlot_Emit_VoidBool((&raw const *self).cast_mut(), value) };
    }

    /// Calls `callback` with the slot's value every time this slot fires; listeners with a lower
    /// `priority` run first. Returns `None` while the slot's owner is not initialized yet.
    pub fn listen(
        &self,
        _scene: &Scene<'_>,
        priority: i32,
        callback: impl Fn(bool) + Send + Sync + 'static,
    ) -> Option<SlotListener> {
        connect::<(bool,)>(self, priority, Box::new(callback))
    }
}

impl MessageSlot<(), (f32, i32)> {
    /// Delivers `value` and `frame` to every listener and the first handler, or to the default
    /// function when no handler is connected.
    #[allow(deprecated)]
    pub fn signal(&self, value: f32, frame: i32) {
        // SAFETY: `self` is a live engine slot of this signature; the engine walks its
        // connections lock-free.
        unsafe {
            lib_message_slot_MessageSlot_Emit_VoidFloatInt(
                (&raw const *self).cast_mut(),
                value,
                frame,
            )
        };
    }

    /// Calls `callback` with the slot's value and frame every time this slot fires; listeners
    /// with a lower `priority` run first. Returns `None` while the slot's owner is not initialized
    /// yet.
    pub fn listen(
        &self,
        _scene: &Scene<'_>,
        priority: i32,
        callback: impl Fn(f32, i32) + Send + Sync + 'static,
    ) -> Option<SlotListener> {
        connect::<(f32, i32)>(self, priority, Box::new(callback))
    }
}

impl MessageSlot<(), (*mut cRoomReadInfo,)> {
    /// Delivers `rri` to every listener of this slot.
    #[allow(deprecated)]
    pub fn signal(&self, rri: &mut cRoomReadInfo) {
        // SAFETY: slot address and `rri` remain valid for the synchronous dispatch.
        unsafe { lib_message_slot_MessageSlot_Emit_VoidRef((&raw const *self).cast_mut(), rri) };
    }

    /// Calls `callback` with the room every time this slot fires; listeners with a lower
    /// `priority` run first. Returns `None` while the slot's owner is not initialized yet.
    pub fn listen(
        &self,
        _scene: &Scene<'_>,
        priority: i32,
        callback: impl Fn(&cRoomReadInfo) + Send + Sync + 'static,
    ) -> Option<SlotListener> {
        connect::<(*mut cRoomReadInfo,)>(self, priority, Box::new(callback))
    }
}

type EventStoppedListenerFn = unsafe extern "C" fn(*mut DataId, i32, *mut Function);
type EventStoppedHandlerFn =
    unsafe extern "C" fn(*mut DataId, i32, *mut *mut Connection, *mut Function);

const CONNECTION_NODE_OFFSET: usize = offset_of!(Connection, base) + offset_of!(HandlerBase, m_Node);

impl MessageSlotImpl {
    /// Emits an event-stopped notification to connected listeners and the first handler.
    ///
    /// # Safety
    /// `self` must be a live event-stopped slot carrying callbacks matching `(DataId*, i32)`.
    #[allow(deprecated)]
    pub unsafe fn emit_event_stopped(&mut self, id: &mut DataId, stop_reason: i32) {
        let id_ptr = &raw mut *id;
        let conn_ptr = (&raw const self.base.m_pConnections).cast::<AtomicPtr<SlotConnections>>();
        // SAFETY: `m_pConnections` is an atomic pointer updated under slot ownership rules.
        let connections = unsafe { (*conn_ptr).load(Ordering::SeqCst) };
        if let Some(conns) = unsafe { connections.as_mut() } {
            let mut listener = {
                // SAFETY: `conns.m_Listeners` is a live reclaimable list head.
                let node =
                    unsafe { lib_detail_ReclaimableNodeHead_GetNextLive(&raw mut conns.m_Listeners) };
                if node.is_null() {
                    null_mut()
                } else {
                    // SAFETY: `node` embeds `m_Node` inside a live `Connection`.
                    unsafe { node.byte_sub(CONNECTION_NODE_OFFSET).cast::<Connection>() }
                }
            };
            let first_listener = listener;
            while let Some(conn) = unsafe { listener.as_mut() } {
                // SAFETY: caller guarantees connected callbacks match `EventStoppedListenerFn`.
                let invoke: EventStoppedListenerFn =
                    unsafe { transmute(conn.m_Function.m_pfnInvoke) };
                unsafe { invoke(id_ptr, stop_reason, &raw mut conn.m_Function) };
                // SAFETY: `conn.base.m_Node.base` is a live reclaimable list link.
                let next_node = unsafe {
                    lib_detail_ReclaimableNodeHead_GetNextLive(&mut **conn.m_Node)
                };
                listener = if next_node.is_null() {
                    null_mut()
                } else {
                    // SAFETY: `next_node` embeds `m_Node` inside a live `Connection`.
                    unsafe { next_node.byte_sub(CONNECTION_NODE_OFFSET).cast::<Connection>() }
                };
            }

            // SAFETY: `conns.m_Handlers` is a live reclaimable list head.
            let handler_node: *mut ReclaimablePriorityNode =
                unsafe { lib_detail_ReclaimableNodeHead_GetNextLive(&raw mut conns.m_Handlers) };
            let handler = if handler_node.is_null() {
                null_mut()
            } else {
                // SAFETY: `handler_node` embeds `m_Node` inside a live `Connection`.
                unsafe { handler_node.byte_sub(CONNECTION_NODE_OFFSET).cast::<Connection>() }
            };
            if let Some(conn) = unsafe { handler.as_mut() } {
                // SAFETY: `conn.base.m_Node.base` is a live reclaimable list link.
                let next_node = unsafe {
                    lib_detail_ReclaimableNodeHead_GetNextLive(&mut **conn.m_Node)
                };
                let mut next_conn = if next_node.is_null() {
                    null_mut()
                } else {
                    // SAFETY: `next_node` embeds `m_Node` inside a live `Connection`.
                    unsafe { next_node.byte_sub(CONNECTION_NODE_OFFSET).cast::<Connection>() }
                };
                // SAFETY: caller guarantees connected handler matches `EventStoppedHandlerFn`.
                let invoke: EventStoppedHandlerFn =
                    unsafe { transmute(conn.m_Function.m_pfnInvoke) };
                unsafe { invoke(id_ptr, stop_reason, &raw mut next_conn, &raw mut conn.m_Function) };
                return;
            }

            if first_listener.is_null() {
                // SAFETY: `self.base` is live and has no remaining listeners or handlers.
                unsafe { lib_message_slot_Slot_ReleaseConnections(&raw mut self.base) };
            }
        }
        // SAFETY: caller guarantees default callback matches `EventStoppedListenerFn`.
        let default_invoke: EventStoppedListenerFn =
            unsafe { transmute(self.m_DefaultFunction.m_pfnInvoke) };
        unsafe { default_invoke(id_ptr, stop_reason, &raw mut self.m_DefaultFunction) };
    }
}
