use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::{MaybeUninit, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, null, read_unaligned, write_bytes};
use std::slice::from_raw_parts;
use std::str::from_utf8;

use nierbindings::abi::Abi;

use crate::plugin::plugin_name;

/// The kind of a [`ScriptValue`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub struct ScriptValueKind(pub u32);

#[allow(non_upper_case_globals)]
impl ScriptValueKind {
    pub const Nil: Self = Self(0);
    pub const Bool: Self = Self(1);
    pub const Int: Self = Self(2);
    pub const Float: Self = Self(3);
    pub const Text: Self = Self(4);
}

/// A Ruby value crossing between a script and a plugin: nil, a boolean, an integer, a float or a
/// string. Integers are 32-bit in the game's Ruby; a text pointer is valid only during the call it
/// was passed to.
#[repr(C)]
#[non_exhaustive]
#[derive(Debug, Abi)]
pub struct ScriptValue {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    pub kind: ScriptValueKind,
    pub int: i64,
    pub float: f64,
    text: *const u8,
    text_len: usize,
}

impl ScriptValue {
    /// cbindgen:ignore
    pub const NIL: ScriptValue = ScriptValue {
        size: size_of::<ScriptValue>() as u32,
        kind: ScriptValueKind::Nil,
        int: 0,
        float: 0.0,
        text: null(),
        text_len: 0,
    };

    /// A boolean value (`int` 1 or 0); a script receives it as Ruby `true` or `false`.
    pub fn bool(value: bool) -> Self {
        ScriptValue {
            kind: ScriptValueKind::Bool,
            int: value as i64,
            ..Self::NIL
        }
    }

    /// An integer value; a script receives it as a Ruby integer cut to its low 32 bits, so values
    /// outside the `i32` range wrap.
    pub fn int(value: i64) -> Self {
        ScriptValue {
            kind: ScriptValueKind::Int,
            int: value,
            ..Self::NIL
        }
    }

    /// A float value; a script receives it as a Ruby float.
    pub fn float(value: f64) -> Self {
        ScriptValue {
            kind: ScriptValueKind::Float,
            float: value,
            ..Self::NIL
        }
    }

    /// Builds a `Text` value from a raw byte pointer and length.
    ///
    /// # Safety
    /// When `len > 0`, `ptr` must be valid for reads of `len` bytes for the lifetime of the
    /// returned `ScriptValue`.
    #[doc(hidden)]
    pub const unsafe fn raw_text(ptr: *const u8, len: usize) -> Self {
        ScriptValue {
            kind: ScriptValueKind::Text,
            text: ptr,
            text_len: len,
            ..Self::NIL
        }
    }

    /// True for a nil value: a script's `nil`, and also any script argument other than a boolean,
    /// integer, float, string or symbol (an array or a hash, for example).
    pub fn is_nil(&self) -> bool {
        self.kind == ScriptValueKind::Nil
    }

    /// The boolean of a `Bool` value, `None` for every other kind; a script's `nil` is not `false` here.
    pub fn as_bool(&self) -> Option<bool> {
        (self.kind == ScriptValueKind::Bool).then_some(self.int != 0)
    }

    /// The integer of an `Int` value, `None` for every other kind; a float is not converted.
    pub fn as_int(&self) -> Option<i64> {
        (self.kind == ScriptValueKind::Int).then_some(self.int)
    }

    /// The float, or the integer converted when the script passed one.
    pub fn as_float(&self) -> Option<f64> {
        match self.kind {
            ScriptValueKind::Float => Some(self.float),
            ScriptValueKind::Int => Some(self.int as f64),
            _ => None,
        }
    }

    /// The raw bytes of a `Text` value, `&[]` when it is empty; `None` for every other kind or a
    /// null text pointer.
    pub fn as_bytes(&self) -> Option<&[u8]> {
        if self.kind != ScriptValueKind::Text {
            return None;
        }
        if self.text_len == 0 {
            return Some(&[]);
        }
        if self.text.is_null() || self.text_len > isize::MAX as usize {
            return None;
        }
        // SAFETY: `text` is valid for `text_len` readable bytes during the script call.
        Some(unsafe { from_raw_parts(self.text, self.text_len) })
    }

    /// The text of a `Text` value (script strings and symbols arrive as text), `""` when it is empty;
    /// `None` for every other kind, a null text pointer, or text that is not UTF-8.
    pub fn as_str(&self) -> Option<&str> {
        self.as_bytes().and_then(|bytes| from_utf8(bytes).ok())
    }
}

/// What a plugin's Ruby method returns to the script.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum ScriptReturn {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
}

/// A native Ruby method implemented by a plugin.
pub type ScriptFn = extern "C" fn(
    args: *const ScriptValue,
    argc: usize,
    arg_stride: usize,
    out: *mut ScriptValue,
    user: *mut c_void,
);

/// Ruby methods a plugin adds to the scripting runtime.
///
/// HAP scripts run in mruby. A plugin registers a module function once, NAMS defines it
/// in the running interpreter and again after every script compile, and the script calls it as
/// `Module.name(args)`. The method runs on the main thread while the script runs. A plugin owns
/// the names it registered; a second plugin cannot take them over. The module `Nams` is the one
/// NAMS fills with its own methods; a plugin may add to it or define a module of its own.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct ScriptApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub register_module_function: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        module: *const u8,
        module_len: usize,
        name: *const u8,
        name_len: usize,
        argc: u32,
        callback: ScriptFn,
        release: extern "C" fn(user: *mut c_void),
        user: *mut c_void,
    ) -> bool,
    #[doc(hidden)]
    pub unregister_module_function: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        module: *const u8,
        module_len: usize,
        name: *const u8,
        name_len: usize,
    ) -> bool,
}

thread_local! {
    static RETURNED_TEXT: RefCell<String> = const { RefCell::new(String::new()) };
}

extern "C" fn run<F: Fn(&[ScriptValue]) -> ScriptReturn>(
    args: *const ScriptValue,
    argc: usize,
    arg_stride: usize,
    out: *mut ScriptValue,
    user: *mut c_void,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user.is_null() || out.is_null() {
            return;
        }
        let out_size = unsafe { read_unaligned(out.cast::<u32>()) } as usize;
        if out_size < size_of::<u32>() {
            return;
        }
        let callback = unsafe { &*user.cast::<F>() };
        let decoded: Vec<ScriptValue> = if args.is_null()
            || argc == 0
            || arg_stride < size_of::<u32>()
            || argc
                .checked_mul(arg_stride)
                .is_none_or(|bytes| bytes > isize::MAX as usize)
        {
            Vec::new()
        } else {
            let mut list = Vec::with_capacity(argc);
            for index in 0..argc {
                let elem = unsafe { args.cast::<u8>().add(index * arg_stride) };
                let reported = unsafe { read_unaligned(elem.cast::<u32>()) } as usize;
                if reported < size_of::<u32>() {
                    list.push(ScriptValue::NIL);
                    continue;
                }
                let copy_len = reported.min(arg_stride).min(size_of::<ScriptValue>());
                let mut value = MaybeUninit::<ScriptValue>::zeroed();
                let value = unsafe {
                    copy_nonoverlapping(elem, value.as_mut_ptr().cast::<u8>(), copy_len);
                    value.assume_init()
                };
                list.push(value);
            }
            list
        };
        let mut result = match callback(&decoded) {
            ScriptReturn::Nil => ScriptValue::NIL,
            ScriptReturn::Bool(value) => ScriptValue::bool(value),
            ScriptReturn::Int(value) => ScriptValue::int(value),
            ScriptReturn::Float(value) => ScriptValue::float(value),
            ScriptReturn::Text(text) => RETURNED_TEXT.with(|kept| {
                *kept.borrow_mut() = text;
                let kept = kept.borrow();
                ScriptValue {
                    kind: ScriptValueKind::Text,
                    text: kept.as_ptr(),
                    text_len: kept.len(),
                    ..ScriptValue::NIL
                }
            }),
        };
        let own_size = size_of::<ScriptValue>();
        if out_size >= own_size {
            result.size = out_size as u32;
            unsafe {
                copy_nonoverlapping((&raw const result).cast::<u8>(), out.cast::<u8>(), own_size);
                if out_size > own_size {
                    write_bytes(out.cast::<u8>().add(own_size), 0, out_size - own_size);
                }
            }
        } else {
            result.size = out_size as u32;
            unsafe {
                copy_nonoverlapping((&raw const result).cast::<u8>(), out.cast::<u8>(), out_size);
            }
        }
    }));
}

extern "C" fn release<F>(user: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user.is_null() {
            return;
        }
        drop(unsafe { Box::from_raw(user.cast::<F>()) });
    }));
}

impl ScriptApi {
    /// Defines `Module.name` with `argc` required arguments, implemented by `callback`. Returns
    /// `false` when another plugin owns that name or the name is invalid. Registering a name this
    /// plugin already owns replaces the implementation.
    ///
    /// ```no_run
    /// use nams_sdk::services::{ScriptReturn, host_services};
    ///
    /// fn init() {
    ///     host_services().script.register_module_function("Nams", "double", 1, |args| {
    ///         ScriptReturn::Int(args[0].as_int().unwrap_or(0) * 2)
    ///     });
    /// }
    /// // Ruby: Nams.double(21)  # => 42
    /// ```
    pub fn register_module_function<F: Fn(&[ScriptValue]) -> ScriptReturn + Send + Sync + 'static>(
        &self,
        module: &str,
        name: &str,
        argc: u32,
        callback: F,
    ) -> bool {
        let owner = plugin_name();
        let user = Box::into_raw(Box::new(callback)).cast::<c_void>();
        let registered = (self.register_module_function)(
            owner.as_ptr(),
            owner.len(),
            module.as_ptr(),
            module.len(),
            name.as_ptr(),
            name.len(),
            argc,
            run::<F>,
            release::<F>,
            user,
        );
        if !registered {
            release::<F>(user);
        }
        registered
    }

    /// Unregisters `Module.name` previously registered by this plugin: the closure is detached,
    /// and the method stays defined in the running mruby and returns `nil` from then on. Returns
    /// `false` if this plugin does not own a registered method with that name.
    pub fn unregister_module_function(&self, module: &str, name: &str) -> bool {
        let owner = plugin_name();
        (self.unregister_module_function)(
            owner.as_ptr(),
            owner.len(),
            module.as_ptr(),
            module.len(),
            name.as_ptr(),
            name.len(),
        )
    }
}
