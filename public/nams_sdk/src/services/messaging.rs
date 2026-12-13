use std::ffi::c_void;
use std::mem::{MaybeUninit, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, read_unaligned};
use std::slice::from_raw_parts;
use std::str::from_utf8;

use nierbindings::abi::Abi;

use crate::plugin::plugin_name;

/// Native message listener callback.
pub type MessageFn = extern "C" fn(message: *const Message, user: *mut c_void);

/// A message another plugin dispatched.
///
/// `message_type` and the payload layout are a contract between the two plugins; NAMS carries
/// the bytes unchanged. The payload is only valid inside the listener callback.
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct Message {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    sender: *const u8,
    sender_len: usize,
    /// The number the sender gave this kind of message.
    pub message_type: u32,
    payload: *const u8,
    payload_len: usize,
}

impl Message {
    /// Builds a `Message` from raw sender and payload slices.
    ///
    /// # Safety
    /// `sender` and `payload` must be valid for reads of `sender_len` and `payload_len` bytes for
    /// the duration of the message borrow, or have length `0`.
    #[doc(hidden)]
    pub const unsafe fn new(
        sender: *const u8,
        sender_len: usize,
        message_type: u32,
        payload: *const u8,
        payload_len: usize,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            sender,
            sender_len,
            message_type,
            payload,
            payload_len,
        }
    }

    /// The `plugin_config!` name of the plugin that dispatched the message.
    pub fn sender(&self) -> &str {
        if self.sender.is_null() || self.sender_len == 0 || self.sender_len > isize::MAX as usize {
            return "";
        }
        // SAFETY: `sender` is valid for `sender_len` readable bytes for this borrow.
        from_utf8(unsafe { from_raw_parts(self.sender, self.sender_len) }).unwrap_or("")
    }

    /// The bytes the sender passed to `dispatch`.
    pub fn payload(&self) -> &[u8] {
        if self.payload.is_null() || self.payload_len == 0 || self.payload_len > isize::MAX as usize
        {
            return &[];
        }
        // SAFETY: `payload` is valid for `payload_len` readable bytes for this borrow.
        unsafe { from_raw_parts(self.payload, self.payload_len) }
    }
}

/// Messages between plugins.
///
/// A plugin registers a listener for the messages of one sender, named by its `plugin_config!`
/// name, and dispatches its own messages to every listener registered for it, or to one receiver.
/// Delivery is synchronous on the dispatching thread and nothing is queued: a listener registered
/// after a dispatch never sees that message.
///
/// ```no_run
/// use nams_sdk::services::{Message, host_services};
///
/// const CLARITY_CHANGED: u32 = 1;
///
/// fn on_dream_message(message: &Message) {
///     if message.message_type == CLARITY_CHANGED {
///         if let Ok(bytes) = <[u8; 4]>::try_from(message.payload()) {
///             let _clarity = u32::from_le_bytes(bytes);
///         }
///     }
/// }
///
/// fn init() {
///     host_services().messaging.register_listener("dream_plugin", on_dream_message);
/// }
///
/// fn clarity_changed(clarity: u32) {
///     host_services().messaging.dispatch(CLARITY_CHANGED, &clarity.to_le_bytes(), None);
/// }
/// ```
#[repr(C)]
#[derive(Clone, Abi)]
pub struct MessagingApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub register_listener: extern "C" fn(
        listener: *const u8,
        listener_len: usize,
        sender: *const u8,
        sender_len: usize,
        callback: MessageFn,
        release: extern "C" fn(user: *mut c_void),
        user: *mut c_void,
    ) -> bool,
    #[doc(hidden)]
    pub dispatch: extern "C" fn(
        sender: *const u8,
        sender_len: usize,
        message_type: u32,
        payload: *const u8,
        payload_len: usize,
        receiver: *const u8,
        receiver_len: usize,
    ) -> u32,
    #[doc(hidden)]
    pub unregister_listener: extern "C" fn(
        listener: *const u8,
        listener_len: usize,
        sender: *const u8,
        sender_len: usize,
    ) -> bool,
}

extern "C" fn run_listener<F: Fn(&Message)>(message: *const Message, user: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if message.is_null() || user.is_null() {
            return;
        }
        let reported = unsafe { read_unaligned(message.cast::<u32>()) } as usize;
        if reported < size_of::<u32>() {
            return;
        }
        let mut copy = MaybeUninit::<Message>::zeroed();
        let copy_len = reported.min(size_of::<Message>());
        let msg = unsafe {
            copy_nonoverlapping(message.cast::<u8>(), copy.as_mut_ptr().cast::<u8>(), copy_len);
            copy.assume_init()
        };
        let callback = unsafe { &*user.cast::<F>() };
        callback(&msg);
    }));
}

extern "C" fn release_listener<F>(user: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user.is_null() {
            return;
        }
        drop(unsafe { Box::from_raw(user.cast::<F>()) });
    }));
}

impl MessagingApi {
    /// Calls `callback` for every message `sender` dispatches from now on. A plugin has one
    /// listener per sender; `false` when this plugin already listens to `sender`.
    pub fn register_listener<F: Fn(&Message) + Send + Sync + 'static>(
        &self,
        sender: &str,
        callback: F,
    ) -> bool {
        let listener = plugin_name();
        let user = Box::into_raw(Box::new(callback)).cast::<c_void>();
        let added = (self.register_listener)(
            listener.as_ptr(),
            listener.len(),
            sender.as_ptr(),
            sender.len(),
            run_listener::<F>,
            release_listener::<F>,
            user,
        );
        if !added {
            release_listener::<F>(user);
        }
        added
    }

    /// Removes this plugin's listener for `sender`. Returns `false` when none was registered.
    pub fn unregister_listener(&self, sender: &str) -> bool {
        let listener = plugin_name();
        (self.unregister_listener)(
            listener.as_ptr(),
            listener.len(),
            sender.as_ptr(),
            sender.len(),
        )
    }

    /// Delivers `payload` under `message_type` to the listeners of this plugin, or only to
    /// `receiver` when given. Returns how many listeners were called.
    pub fn dispatch(&self, message_type: u32, payload: &[u8], receiver: Option<&str>) -> u32 {
        let sender = plugin_name();
        let receiver = receiver.unwrap_or("");
        (self.dispatch)(
            sender.as_ptr(),
            sender.len(),
            message_type,
            payload.as_ptr(),
            payload.len(),
            receiver.as_ptr(),
            receiver.len(),
        )
    }
}
