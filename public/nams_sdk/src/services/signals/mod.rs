#![deny(unsafe_op_in_unsafe_fn)]

pub mod payloads;
pub mod topics;

use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::{MaybeUninit, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, read_unaligned};
use std::slice::from_raw_parts;
use std::str::from_utf8;

use nierbindings::abi::Abi;

use crate::plugin::try_registration;

pub use payloads::*;
pub use topics::*;

/// Flag set on [`SignalEnvelope::flags`] when dispatched on the scene task.
pub const SIGNAL_FLAG_SCENE_THREAD: u32 = 1 << 0;

/// Flag set on [`SignalEnvelope::flags`] when deferred from another thread to the scene task.
pub const SIGNAL_FLAG_DEFERRED: u32 = 1 << 1;

/// Prefix for native HAP signal topics (`"hap.signal.<NAME>"`).
pub const HAP_SIGNAL_PREFIX: &str = "hap.signal.";

/// Wildcard topic receiving every native HAP signal.
pub const HAP_SIGNAL_WILDCARD: &str = "hap.signal.*";

/// Opaque handle returned by [`SignalsApi`] subscription methods (`0` means invalid).
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Abi)]
pub struct SignalHandle(pub u64);

impl SignalHandle {
    pub const INVALID: Self = Self(0);

    pub const fn is_valid(self) -> bool {
        self.0 != 0
    }
}

/// FNV-1a 64-bit hash used to key signal topics and payload schemas across DLLs.
pub const fn signal_hash(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    hash
}

/// Header delivered to every raw signal subscriber.
#[repr(C)]
#[non_exhaustive]
#[derive(Abi)]
pub struct SignalEnvelope {
    pub size: u32,
    pub flags: u32,
    pub topic_hash: u64,
    pub(crate) topic: *const u8,
    pub(crate) topic_len: usize,
    pub schema_hash: u64,
    pub(crate) payload: *const u8,
    pub(crate) payload_len: usize,
}

impl SignalEnvelope {
    /// Builds an envelope referencing borrowed `topic` and `payload` buffers.
    ///
    /// # Safety
    /// Non-null `topic`/`payload` pointers must stay readable for `topic_len`/`payload_len` bytes
    /// for the entire lifetime of this envelope.
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const unsafe fn new(
        flags: u32,
        topic_hash: u64,
        topic: *const u8,
        topic_len: usize,
        schema_hash: u64,
        payload: *const u8,
        payload_len: usize,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            flags,
            topic_hash,
            topic,
            topic_len,
            schema_hash,
            payload,
            payload_len,
        }
    }

    /// UTF-8 topic name of this signal, or empty string if missing.
    pub fn topic(&self) -> &str {
        // SAFETY: `SignalEnvelope::new` / host guarantees `topic..topic+topic_len` is valid during the callback.
        unsafe { borrowed_str(self.topic, self.topic_len) }
    }

    /// Raw payload bytes attached to this signal.
    pub fn payload_bytes(&self) -> &[u8] {
        if self.payload.is_null() || self.payload_len == 0 || self.payload_len > isize::MAX as usize
        {
            return &[];
        }
        // SAFETY: host guarantees `payload..payload+payload_len` is valid during the callback.
        unsafe { from_raw_parts(self.payload, self.payload_len) }
    }

    /// Decodes the attached payload as `T` when its schema hash matches.
    pub fn decode<T: SignalPayload>(&self) -> Option<T> {
        if self.schema_hash != T::SCHEMA_HASH {
            return None;
        }
        decode_payload::<T>(self.payload, self.payload_len)
    }

    /// Whether this callback is executing on the scene task.
    pub fn on_scene_thread(&self) -> bool {
        (self.flags & SIGNAL_FLAG_SCENE_THREAD) != 0
    }
}

pub type SignalFn = extern "C" fn(envelope: *const SignalEnvelope, user: *mut c_void);

/// Marker trait for `#[repr(C)]` signal payload structs starting with `size: u32`.
///
/// # Safety
/// Implementors must be `#[repr(C)]`, begin with `pub size: u32`, have no implicit uninitialized
/// padding bytes, and allow all-zero bytes as a valid value for every field.
pub unsafe trait SignalPayload: Sized {
    const SCHEMA_HASH: u64;

    fn payload_size(&self) -> u32;
}

/// Compile-time typed signal topic pairing a UTF-8 topic name with its payload struct `T`.
pub struct SignalTopic<T: SignalPayload> {
    pub name: &'static str,
    _marker: PhantomData<fn(&T)>,
}

impl<T: SignalPayload> Clone for SignalTopic<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: SignalPayload> Copy for SignalTopic<T> {}

impl<T: SignalPayload> SignalTopic<T> {
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            _marker: PhantomData,
        }
    }

    pub const fn hash(self) -> u64 {
        signal_hash(self.name.as_bytes())
    }
}

/// Unified, lock-free signal bus for NAMS events, native HAP signals, and custom mod topics.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct SignalsApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub subscribe: extern "C" fn(
        plugin: *const u8,
        plugin_len: usize,
        topic: *const u8,
        topic_len: usize,
        callback: SignalFn,
        release: extern "C" fn(*mut c_void),
        user: *mut c_void,
    ) -> u64,
    #[doc(hidden)]
    pub unsubscribe: extern "C" fn(handle: u64) -> bool,
    #[doc(hidden)]
    pub emit: extern "C" fn(
        topic: *const u8,
        topic_len: usize,
        schema_hash: u64,
        payload: *const u8,
        payload_len: usize,
        flags: u32,
    ) -> u32,
    #[doc(hidden)]
    pub subscriber_count: extern "C" fn(topic: *const u8, topic_len: usize) -> u32,
}

impl SignalsApi {
    /// Subscribes to a typed built-in or shared signal topic.
    pub fn on<T, F>(&self, topic: SignalTopic<T>, callback: F) -> SignalHandle
    where
        T: SignalPayload,
        F: Fn(&T) + Send + Sync + 'static,
    {
        self.subscribe_typed(topic.name, callback)
    }

    /// Subscribes to a specific native HAP signal by name (for example `"ON_HACKING_CLEAR"`).
    pub fn on_hap_signal<F>(&self, signal_name: &str, callback: F) -> SignalHandle
    where
        F: Fn(&HapSignalEvent) + Send + Sync + 'static,
    {
        let full = format!("{HAP_SIGNAL_PREFIX}{signal_name}");
        self.subscribe_typed(&full, callback)
    }

    /// Subscribes to any string topic and receives the raw [`SignalEnvelope`].
    pub fn on_topic<F>(&self, topic: &str, callback: F) -> SignalHandle
    where
        F: Fn(&SignalEnvelope) + Send + Sync + 'static,
    {
        self.subscribe_boxed(topic, callback)
    }

    /// Removes a previously registered subscription.
    pub fn unsubscribe(&self, handle: SignalHandle) -> bool {
        if !handle.is_valid() {
            return false;
        }
        (self.unsubscribe)(handle.0)
    }

    /// Emits a typed payload on `topic`. Returns the number of subscribers notified.
    pub fn emit_typed<T: SignalPayload>(&self, topic: SignalTopic<T>, payload: &T) -> u32 {
        (self.emit)(
            topic.name.as_ptr(),
            topic.name.len(),
            T::SCHEMA_HASH,
            (payload as *const T).cast::<u8>(),
            (payload.payload_size() as usize).min(size_of::<T>()),
            0,
        )
    }

    /// Emits raw bytes on a custom string topic. Returns the number of subscribers notified.
    pub fn emit_topic(&self, topic: &str, payload: &[u8]) -> u32 {
        (self.emit)(
            topic.as_ptr(),
            topic.len(),
            0,
            payload.as_ptr(),
            payload.len(),
            0,
        )
    }

    /// Number of active subscribers on `topic`.
    pub fn subscriber_count(&self, topic: &str) -> u32 {
        (self.subscriber_count)(topic.as_ptr(), topic.len())
    }

    fn subscribe_typed<T, F>(&self, topic: &str, callback: F) -> SignalHandle
    where
        T: SignalPayload,
        F: Fn(&T) + Send + Sync + 'static,
    {
        self.subscribe_boxed(topic, move |envelope: &SignalEnvelope| {
            if let Some(decoded) = envelope.decode::<T>() {
                callback(&decoded);
            }
        })
    }

    fn subscribe_boxed<F>(&self, topic: &str, callback: F) -> SignalHandle
    where
        F: Fn(&SignalEnvelope) + Send + Sync + 'static,
    {
        let plugin = try_registration().map_or("", |reg| reg.name);
        let boxed: Box<F> = Box::new(callback);
        let user = Box::into_raw(boxed).cast::<c_void>();
        let raw = (self.subscribe)(
            plugin.as_ptr(),
            plugin.len(),
            topic.as_ptr(),
            topic.len(),
            run_subscriber::<F>,
            drop_subscriber::<F>,
            user,
        );
        if raw == 0 {
            drop_subscriber::<F>(user);
            return SignalHandle::INVALID;
        }
        SignalHandle(raw)
    }
}

/// # Safety
/// When `ptr` is non-null and `len > 0`, `ptr..ptr+len` must be readable for `'a`.
pub(crate) unsafe fn borrowed_str<'a>(ptr: *const u8, len: usize) -> &'a str {
    if ptr.is_null() || len == 0 || len > isize::MAX as usize {
        return "";
    }
    // SAFETY: caller guarantees `ptr..ptr+len` is valid readable bytes for `'a`.
    from_utf8(unsafe { from_raw_parts(ptr, len) }).unwrap_or("")
}

fn decode_envelope(raw: *const SignalEnvelope) -> Option<SignalEnvelope> {
    if raw.is_null() {
        return None;
    }
    // SAFETY: host passes a readable `SignalEnvelope` whose leading `size` field is initialized.
    let reported = unsafe { read_unaligned(raw.cast::<u32>()) } as usize;
    if reported < size_of::<u32>() {
        return None;
    }
    let mut local = MaybeUninit::<SignalEnvelope>::zeroed();
    let copy_len = reported.min(size_of::<SignalEnvelope>());
    // SAFETY: `raw` is readable for at least `reported >= copy_len` bytes and `local` holds `SignalEnvelope`.
    unsafe {
        copy_nonoverlapping(raw.cast::<u8>(), local.as_mut_ptr().cast::<u8>(), copy_len);
        Some(local.assume_init())
    }
}

fn decode_payload<T: SignalPayload>(ptr: *const u8, len: usize) -> Option<T> {
    if ptr.is_null() || len < size_of::<u32>() {
        return None;
    }
    // SAFETY: `len >= 4` guarantees the leading `size: u32` field is readable.
    let reported = (unsafe { read_unaligned(ptr.cast::<u32>()) } as usize).min(len);
    if reported < size_of::<u32>() {
        return None;
    }
    let mut local = MaybeUninit::<T>::zeroed();
    let copy_len = reported.min(size_of::<T>());
    // SAFETY: `T: SignalPayload` allows all-zero bytes for any trailing fields beyond `copy_len`.
    unsafe {
        copy_nonoverlapping(ptr, local.as_mut_ptr().cast::<u8>(), copy_len);
        Some(local.assume_init())
    }
}

extern "C" fn run_subscriber<F: Fn(&SignalEnvelope) + Send + Sync + 'static>(
    raw: *const SignalEnvelope,
    user: *mut c_void,
) {
    if user.is_null() {
        return;
    }
    let Some(envelope) = decode_envelope(raw) else {
        return;
    };
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `user` came from `Box::into_raw` in `subscribe_boxed` and stays alive until `drop_subscriber`.
        let callback = unsafe { &*user.cast::<F>() };
        callback(&envelope);
    }));
}

extern "C" fn drop_subscriber<F: Fn(&SignalEnvelope) + Send + Sync + 'static>(user: *mut c_void) {
    if user.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `user` came from `Box::into_raw` in `subscribe_boxed` and is released once.
        drop(unsafe { Box::from_raw(user.cast::<F>()) });
    }));
}
