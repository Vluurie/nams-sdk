#![deny(
    unsafe_op_in_unsafe_fn,
    static_mut_refs,
    invalid_reference_casting,
    invalid_value,
    invalid_nan_comparisons,
    dangling_pointers_from_temporaries,
    unconditional_panic,
    invalid_null_arguments,
    integer_to_ptr_transmutes,
    useless_ptr_null_checks,
    clippy::not_unsafe_ptr_arg_deref,
    clippy::cast_ptr_alignment,
    clippy::transmute_ptr_to_ref,
    clippy::as_ptr_cast_mut,
    clippy::mem_forget,
    clippy::mut_from_ref,
    clippy::uninit_assumed_init,
    clippy::crosspointer_transmute,
    clippy::missing_safety_doc,
    clippy::wrong_transmute,
    clippy::uninit_vec,
    clippy::zst_offset,
    clippy::size_of_in_element_count,
    clippy::ptr_offset_with_cast,
    clippy::transmute_int_to_non_zero,
    unnecessary_transmutes,
    clippy::todo,
    clippy::unimplemented
)]
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

#[macro_export]
macro_rules! impl_pod {
    ($t:ident) => {
        impl core::cmp::PartialOrd for $t {
            fn partial_cmp(&self, other: &$t) -> Option<core::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        impl core::cmp::Ord for $t {
            fn cmp(&self, other: &$t) -> core::cmp::Ordering {
                unsafe {
                    (&std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(self) as &[u8]).cmp(
                        &std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(other) as &[u8],
                    )
                }
            }
        }
        unsafe impl bytemuck::Pod for $t {}

        unsafe impl bytemuck::Zeroable for $t {
            fn zeroed() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }

        impl Copy for $t {}
        #[allow(clippy::expl_impl_clone_on_copy)]
        impl Clone for $t {
            fn clone(&self) -> Self {
                *self
            }
        }
        impl PartialEq for $t {
            fn eq(&self, other: &$t) -> bool {
                unsafe {
                    &std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(self) as &[u8]
                        == &std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(other) as &[u8]
                }
            }
        }
        impl serde::Serialize for $t {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                unsafe { std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(self) }
                    .to_vec()
                    .serialize(serializer)
            }
        }

        impl<'de> serde::Deserialize<'de> for $t {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let bytes = <Vec<u8> as serde::Deserialize>::deserialize(deserializer)?;
                let t: [u8; std::mem::size_of::<Self>()] =
                    bytes.try_into().map_err(|v: Vec<u8>| {
                        <D::Error as serde::de::Error>::invalid_length(
                            v.len(),
                            &"the size of the type",
                        )
                    })?;
                unsafe { Ok(std::mem::transmute_copy(&t)) }
            }
        }
        impl Eq for $t {}

        impl std::hash::Hash for $t {
            fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
                unsafe { std::mem::transmute_copy::<_, [u8; size_of::<Self>()]>(self) }.hash(state);
            }
        }

        impl $t {
            pub const fn zeroed() -> Self {
                unsafe { std::mem::transmute([0u8; std::mem::size_of::<$t>()]) }
            }
        }
    };
}
#[macro_export]
macro_rules! enum_impls {
    ($t:ty, $repr:ty) => {
        impl $t {
            /// Constructs a value from a raw integer representation without validation.
            ///
            /// # Safety
            /// `val` cast to the underlying representation must be a valid bit pattern for this type.
            pub unsafe fn new_unchecked(val: impl Into<i64>) -> Self {
                unsafe { std::mem::transmute(val.into() as $repr) }
            }
            /// `new_unchecked` for const contexts: takes the repr type directly.
            ///
            /// # Safety
            /// `val` must be a valid bit pattern for this type.
            pub const unsafe fn from_repr(val: $repr) -> Self {
                unsafe { std::mem::transmute(val) }
            }
            /// The raw repr value; `u32::from` for const contexts.
            pub const fn to_repr(self) -> $repr {
                unsafe { std::mem::transmute(self) }
            }
            /// WARNING: only safe for flag types where any bit pattern is defined behavior.
            pub const fn set_bitn(&mut self, n: u8, val: bool) {
                unsafe {
                    *std::mem::transmute::<_, &mut $repr>(self) =
                        std::mem::transmute::<_, $repr>(*self) & !(1 << n) | ((val as $repr) << n);
                }
            }

            pub const fn set_flag(&mut self, flag: $t, val: bool) {
                let bits: $repr = unsafe { std::mem::transmute(flag) };
                let this = unsafe { std::mem::transmute::<_, &mut $repr>(self) };
                if val {
                    *this |= bits;
                } else {
                    *this &= !bits;
                }
            }

            /// Check if the given flag bit(s) are set in this value.
            /// Returns true if ALL bits in `flag` are set.
            pub const fn contains(self, flag: $t) -> bool {
                let self_val: $repr = unsafe { std::mem::transmute(self) };
                let flag_val: $repr = unsafe { std::mem::transmute(flag) };
                (self_val & flag_val) == flag_val
            }

            /// Check if any bits are set (non-zero).
            pub const fn any(self) -> bool {
                let val: $repr = unsafe { std::mem::transmute(self) };
                val != 0
            }

            /// Check if no bits are set (zero).
            pub const fn is_empty(self) -> bool {
                let val: $repr = unsafe { std::mem::transmute(self) };
                val == 0
            }
        }
        impl core::cmp::PartialOrd<$repr> for $t {
            fn partial_cmp(&self, other: &$repr) -> Option<std::cmp::Ordering> {
                (u32::from(*self) as $repr).partial_cmp(other)
            }
        }
        impl core::cmp::PartialEq<$repr> for $t {
            fn eq(&self, other: &$repr) -> bool {
                (u32::from(*self) as $repr).eq(other)
            }
        }
        impl From<$t> for u32 {
            fn from(value: $t) -> u32 {
                unsafe { std::mem::transmute::<_, $repr>(value) as u32 }
            }
        }
        impl From<$t> for usize {
            fn from(value: $t) -> usize {
                unsafe { std::mem::transmute::<_, $repr>(value) as usize }
            }
        }
        impl From<$t> for i32 {
            fn from(value: $t) -> i32 {
                unsafe { std::mem::transmute::<_, $repr>(value) as i32 }
            }
        }
        impl std::ops::BitAndAssign for $t {
            // rhs is the "right-hand side" of the expression `a &= b`
            fn bitand_assign(&mut self, rhs: Self) {
                *unsafe { std::mem::transmute::<_, &mut $repr>(self) } &=
                    unsafe { std::mem::transmute::<_, $repr>(rhs) };
            }
        }
        impl std::ops::BitOr for $t {
            type Output = Self;
            // rhs is the "right-hand side" of the expression `a &= b`
            fn bitor(self, rhs: Self) -> Self::Output {
                unsafe {
                    std::mem::transmute(
                        (std::mem::transmute::<_, $repr>(self)
                            | std::mem::transmute::<_, $repr>(rhs)),
                    )
                }
            }
        }
        impl std::ops::BitAnd for $t {
            type Output = Self;
            // rhs is the "right-hand side" of the expression `a &= b`
            fn bitand(self, rhs: Self) -> Self::Output {
                unsafe {
                    std::mem::transmute(
                        (std::mem::transmute::<_, $repr>(self)
                            & std::mem::transmute::<_, $repr>(rhs)),
                    )
                }
            }
        }

        impl std::ops::BitAnd<$repr> for $t {
            type Output = Self;
            // rhs is the "right-hand side" of the expression `a &= b`
            fn bitand(self, rhs: $repr) -> Self::Output {
                unsafe { std::mem::transmute((std::mem::transmute::<_, $repr>(self) & rhs)) }
            }
        }
        impl std::ops::BitOr<$repr> for $t {
            type Output = Self;
            // rhs is the "right-hand side" of the expression `a &= b`
            fn bitor(self, rhs: $repr) -> Self::Output {
                unsafe { std::mem::transmute((std::mem::transmute::<_, $repr>(self) | rhs)) }
            }
        }
        impl std::ops::BitOrAssign for $t {
            // rhs is the "right-hand side" of the expression `a &= b`
            fn bitor_assign(&mut self, rhs: Self) {
                *unsafe { std::mem::transmute::<_, &mut $repr>(self) } |=
                    unsafe { std::mem::transmute::<_, $repr>(rhs) };
            }
        }
        impl std::ops::Not for $t {
            type Output = Self;

            fn not(self) -> Self::Output {
                unsafe { std::mem::transmute(!std::mem::transmute::<_, $repr>(self)) }
            }
        }
        impl std::ops::Sub<$repr> for $t {
            type Output = Self;

            fn sub(self, rhs: $repr) -> Self::Output {
                unsafe {
                    std::mem::transmute(std::mem::transmute::<_, $repr>(self).wrapping_sub(rhs))
                }
            }
        }
        impl std::ops::Add<$repr> for $t {
            type Output = Self;

            fn add(self, rhs: $repr) -> Self::Output {
                unsafe {
                    std::mem::transmute(std::mem::transmute::<_, $repr>(self).wrapping_add(rhs))
                }
            }
        }
    };
}

/// Condensed enum-newtype definition. Expands to the `#[repr(C)]` newtype, its `pub const`
/// variants, a `MEMBERS` array, a `Debug` impl that names known values, and the full
/// `enum_impls!` operator/bitfield surface. Values are written as hex literals.
#[macro_export]
macro_rules! c_enum {
    (
        $(#[$emeta:meta])*
        $name:ident : $repr:ty {
            $(
                $(#[$vmeta:meta])*
                $variant:ident = $value:literal
            ),* $(,)?
        }
    ) => {
        #[repr(C)]
        $(#[$emeta])*
        #[derive(
            Eq,
            PartialEq,
            Clone,
            PartialOrd,
            Ord,
            Copy,
            serde::Serialize,
            serde::Deserialize,
            Hash
        )]
        pub struct $name($repr);

        impl $name {
            $(
                $(#[$vmeta])*
                pub const $variant: $name = unsafe { ::std::mem::transmute($value as $repr) };
            )*

            // Non-recursive count: one `()` per variant, then the slice length.
            pub const MEMBERS: [$name; <[()]>::len(&[$( $crate::c_enum!(@unit $variant) ),*])] =
                [ $( $name::$variant , )* ];
        }

        impl ::std::fmt::Debug for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
                let raw = unsafe { ::std::mem::transmute_copy::<_, $repr>(self) };
                $(
                    if raw == ($value as $repr) {
                        return write!(
                            f, "{}::{} (0x{:x?})", stringify!($name), stringify!($variant), raw
                        );
                    }
                )*
                write!(f, "{} (0x{:x?})", stringify!($name), raw)
            }
        }

        $crate::enum_impls!($name, $repr);
    };

    // internal: map a variant ident to `()` so `MEMBERS` can size itself without recursion.
    (@unit $v:ident) => { () };
}

pub mod impls;

#[macro_export]
macro_rules! static_assert {
    ($cond:expr) => {
        const _: () = assert!($cond);
    };

    ($cond:expr, $sec:expr) => {
        const _: () = assert_eq!($cond, $sec);
    };
}

/// Per-struct impl boilerplate of the generated structs. Generates the `Debug` impl (over
/// the given non-padding, non-`vt` fields), the `Is<Name>ChildClass` marker trait + its blanket
/// impls, and `Sync`/`Send`. The `deref` form additionally emits `Deref`/`DerefMut` to the first
/// field, for a struct that embeds its base class. The child-trait ident is passed in (rather than
/// built with `paste`) to keep this dependency-free.
#[macro_export]
macro_rules! struct_impls {
    ($name:ident, $childtrait:ident, deref $dfield:ident : $dtype:ty, debug [ $($d:ident),* $(,)? ]) => {
        $crate::struct_impls!($name, $childtrait, debug [ $($d),* ]);
        impl std::ops::Deref for $name {
            type Target = $dtype;
            fn deref(&self) -> &Self::Target { &self.$dfield }
        }
        impl std::ops::DerefMut for $name {
            fn deref_mut(&mut self) -> &mut Self::Target { &mut self.$dfield }
        }
    };
    ($name:ident, $childtrait:ident, debug [ $($d:ident),* $(,)? ]) => {
        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
                let mut ss = f.debug_struct(stringify!($name));
                let s = &mut ss;
                $( s.field(stringify!($d), &self.$d); )*
                s.finish()
            }
        }
        pub trait $childtrait {}
        impl $childtrait for $name {}
        impl<T: ?Sized> $childtrait for T
        where
            T: std::ops::Deref,
            T::Target: $childtrait,
        {
        }
        unsafe impl Sync for $name {}
        unsafe impl Send for $name {}
    };
}

/// Zero-sized marker at the end of every generated struct that is an engine object: one that
/// holds a pointer or vtable, directly or in a member. It holds an `UnsafeCell`, so a `&` to the
/// struct no longer promises the compiler that the memory stays unchanged across a call: the
/// engine writes its objects behind our backs, and without the marker a release build may keep
/// a field read from before an engine call. Its `PhantomPinned` keeps a write through a `&mut`
/// that a later write replaces, when a call lies between them. Plain data structs are `Copy` and
/// carry none.
#[repr(transparent)]
pub struct EngineOwned(core::cell::UnsafeCell<()>, core::marker::PhantomPinned);

impl EngineOwned {
    pub const fn new() -> Self {
        Self(core::cell::UnsafeCell::new(()), core::marker::PhantomPinned)
    }
}

impl Default for EngineOwned {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for EngineOwned {
    fn clone(&self) -> Self {
        Self::new()
    }
}

impl core::fmt::Debug for EngineOwned {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("EngineOwned")
    }
}

#[macro_export]
macro_rules! ghidra_struct {
    (
        $name:ident, $repr:meta, $doc:literal, $size:expr, [
            $(
                $( pad $pn:ident : $pty:ty ; )?
                $( #[doc = $fdoc:literal] )*
                pub $fname:ident : $fty:ty = $foff:literal
            ),* $(,)?
        ]
        $(, padend $endname:ident : $endty:ty )?
        , impls( $childtrait:ident $(, deref $dfield:ident : $dtype:ty )? )
        $(, owner $owner:ident )?
    ) => {
        #[$repr]
        #[doc = $doc]
        pub struct $name {
            $(
                $( $pn : $pty , )?
                #[doc = concat!("Offset: ", stringify!($foff))]
                $( #[doc = $fdoc] )*
                pub $fname : $fty ,
            )*
            $( $endname : $endty , )?
            $( $owner : $crate::EngineOwned , )?
        }
        const _: () = assert!(
            core::mem::size_of::<$name>()
                == ($size).next_multiple_of(core::mem::align_of::<$name>())
        );
        $( const _: () = assert!(core::mem::offset_of!($name, $fname) == $foff); )*
        // The Debug field list is derived from this struct's own `$fname`s rather than passed in —
        // the macro already has them.
        $crate::struct_impls!(
            $name, $childtrait,
            $( deref $dfield : $dtype, )?
            debug [ $( $fname ),* ]
        );
    };
}

/// One union: every member at offset 0, plus a private byte array of its declared size so the
/// union is never empty and never smaller than declared. Which member holds a valid value is
/// decided by the struct that embeds the union, so a member read is `unsafe` and `Debug` prints
/// only the name. Codegen passes `copy` when no member embeds a struct by value.
#[macro_export]
macro_rules! ghidra_union {
    (@emit [$($derive:meta)?] $name:ident, $doc:literal, $size:expr, [
        $( pub $fname:ident : $fty:ty ),* $(,)?
    ]) => {
        #[repr(C)]
        #[doc = $doc]
        $( #[$derive] )?
        pub union $name {
            $( pub $fname : $fty , )*
            _storage: [u8; $size],
        }
        const _: () = assert!(
            core::mem::size_of::<$name>()
                == ($size).next_multiple_of(core::mem::align_of::<$name>())
        );
        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
                f.write_str(stringify!($name))
            }
        }
        unsafe impl Sync for $name {}
        unsafe impl Send for $name {}
    };
    ($name:ident, $doc:literal, $size:expr, copy, [ $($members:tt)* ]) => {
        $crate::ghidra_union!(@emit [derive(Clone, Copy)] $name, $doc, $size, [ $($members)* ]);
    };
    ($name:ident, $doc:literal, $size:expr, [ $($members:tt)* ]) => {
        $crate::ghidra_union!(@emit [] $name, $doc, $size, [ $($members)* ]);
    };
}

#[allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]
pub mod bindings {
    pub type CRITICAL_SECTION = windows::Win32::System::Threading::CRITICAL_SECTION;

    pub type LPCRITICAL_SECTION = *mut CRITICAL_SECTION;

    pub type HANDLE = windows::Win32::Foundation::HANDLE;

    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default)]
    pub struct OVERLAPPED {
        pub Internal: usize,
        pub InternalHigh: usize,
        pub Offset: u32,
        pub OffsetHigh: u32,
        pub hEvent: HANDLE,
    }
    const _: () = assert!(size_of::<OVERLAPPED>() == 0x20);

    #[repr(transparent)]
    #[derive(Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
    pub struct BOOL(pub i32);
    const _: () = assert!(size_of::<BOOL>() == 4);

    impl BOOL {
        pub const FALSE: Self = Self(0);
        pub const TRUE: Self = Self(1);

        #[inline(always)]
        pub const fn get(self) -> bool {
            self.0 != 0
        }
    }

    impl From<bool> for BOOL {
        #[inline(always)]
        fn from(value: bool) -> Self {
            Self(i32::from(value))
        }
    }

    impl From<BOOL> for bool {
        #[inline(always)]
        fn from(value: BOOL) -> Self {
            value.get()
        }
    }

    impl PartialEq<bool> for BOOL {
        #[inline(always)]
        fn eq(&self, other: &bool) -> bool {
            self.get() == *other
        }
    }

    impl Not for BOOL {
        type Output = bool;

        #[inline(always)]
        fn not(self) -> bool {
            !self.get()
        }
    }

    impl Debug for BOOL {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self.0 {
                0 => f.write_str("FALSE"),
                1 => f.write_str("TRUE"),
                raw => write!(f, "BOOL({raw:#x})"),
            }
        }
    }

    use crate::bindings::cModel::Entity::EntityHandle;
    use crate::bindings::cModel::{Behavior::Behavior, Entity::EntityManagerEntry};
    use core::fmt::Debug;
    use core::ops::Not;
    use std::ffi::CString;
    use std::mem::transmute_copy;
    use std::{
        collections::HashMap,
        fmt,
        ptr::null,
        sync::{Arc, Mutex},
    };

    trait GetBehavior {
        fn get_behavior(&self) -> Option<&Behavior>;
        fn get_behavior_mut(&mut self) -> Option<&mut Behavior>;
    }

    pub type c_char = std::ffi::c_char;

    pub type void = ();
    pub type b32 = crate::types::b32;
    pub type unknown = u8;

    pub type undefined8 = u64;
    pub type undefined4 = u32;
    pub type undefined2 = u16;
    pub type undefined1 = u8;
    pub type undefined = u8;

    pub mod datagen;
    pub mod funcgen;

    mod basemodel;
    pub use basemodel::*;
    mod structs;
    pub use structs::*;
    pub mod func_ptr;
}

pub trait ToPtr<T, Ret> {
    fn to_ptr(&self) -> Ret;
}
impl<T> ToPtr<Option<&T>, *const T> for Option<&T> {
    fn to_ptr(&self) -> *const T {
        unsafe { transmute_copy(self) }
    }
}
impl<T> ToPtr<Option<&mut T>, *mut T> for Option<&mut T> {
    fn to_ptr(&self) -> *mut T {
        unsafe { transmute_copy(self) }
    }
}

pub trait AddOnce: Iterator + Sized {
    fn add_once(self, new: Self::Item) -> std::iter::Chain<Self, std::iter::Once<Self::Item>>;
}

impl<E> AddOnce for E
where
    E: Iterator,
{
    fn add_once(self, new: Self::Item) -> std::iter::Chain<Self, std::iter::Once<Self::Item>> {
        self.chain(std::iter::once(new))
    }
}

impl Debug for HapGroupRootEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HapGroupRootEntry").finish_non_exhaustive()
    }
}

impl Debug for HandleContentTableEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HandleContentTableEntry")
            .finish_non_exhaustive()
    }
}

impl Debug for RankingWorkRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RankingWorkRequest").finish_non_exhaustive()
    }
}

static mut MOD_HEAP: cHeapInfo = cHeapInfo::new();
static mut INITED: bool = false;

pub fn check_init() {
    unsafe {
        if INITED {
            return;
        }
        INITED = true;
    }
    debug!("gameext init");

    mod_heap().init(0x67320000, EMemDeviceType::MEM_DEVICE_WORK);
}

/// Per-DLL mod heap instance initialized by [`check_init`].
///
/// # Safety notes
/// Returns a `&'static mut cHeapInfo` backed by a per-DLL static. Do not create overlapping
/// `&mut` borrows across threads or re-entrant calls, and do not retain the reference across
/// frames; call [`check_init`] first on the active tick.
pub fn mod_heap() -> &'static mut cHeapInfo {
    let ptr = &raw mut MOD_HEAP;
    // SAFETY: per-DLL mod heap is initialized via `check_init` and borrowed on the active tick.
    unsafe { &mut *ptr }
}

use bindings::datagen::BEGINTHREADEX;
use bindings::funcgen::Funcs::{
    memfree as memfree_binding, strcat_s as strcat_s_binding, strcpy_s as strcpy_s_binding,
};
use bindings::{
    GAME_GLOBALS,
    Hw::{EMemDeviceType, cHeapInfo},
    cModel::Entity::EntityList,
    hap::{HandleContentTableEntry, HapGroupRootEntry},
    online::RankingWorkRequest,
};
use bytemuck::cast_slice;
use encoding_rs::SHIFT_JIS;
use std::ptr::null_mut;
use std::{
    ffi::{CStr, CString, OsStr, c_void},
    fmt::{self, Debug, Display},
    mem::{MaybeUninit, transmute, transmute_copy},
    ops::{Deref, DerefMut, Not},
    os::windows::ffi::OsStrExt,
    slice::from_raw_parts,
    str::Utf8Error,
    sync::{
        LazyLock,
        atomic::{AtomicPtr, Ordering},
    },
};
use tracing::debug;
use types::VOID;
use windows::Win32::Globalization::{
    CP_ACP, MultiByteToWideChar, WC_NO_BEST_FIT_CHARS, WideCharToMultiByte,
};
use windows::core::{BOOL, PCSTR};

mod nierbindings {
    pub use crate::*;
}

pub mod abi;
pub mod hooks;
pub mod lcg;
pub mod paths;
pub mod rtti;
pub mod types;

#[allow(deprecated)]
pub mod gameext;
pub use inventory;
pub mod shared_state;

pub mod generics;

pub type wchar_t = c_wchar;
pub type c_str = cstr;

pub type c_char = i8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cstr(c_char);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct c_wstr(c_wchar);

/// Owned null-terminated UTF-16 buffer that can be passed as `*mut c_wstr`.
pub struct OwnedWstr(Vec<u16>);

impl OwnedWstr {
    pub fn as_mut_ptr(&mut self) -> *mut c_wstr {
        self.0.as_mut_ptr() as *mut c_wstr
    }

    /// Build from `s` but reserve at least `min_units` UTF-16 code units of
    /// zero-filled capacity, so a C function can write a longer result in place.
    pub fn with_capacity(s: &str, min_units: usize) -> Self {
        let mut buf: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
        if buf.len() < min_units {
            buf.resize(min_units, 0);
        }
        Self(buf)
    }
}

impl Display for OwnedWstr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let end = self.0.iter().position(|&u| u == 0).unwrap_or(self.0.len());
        f.write_str(&String::from_utf16_lossy(&self.0[..end]))
    }
}

impl From<&str> for OwnedWstr {
    fn from(s: &str) -> Self {
        Self(s.encode_utf16().chain(std::iter::once(0)).collect())
    }
}

impl From<String> for OwnedWstr {
    fn from(s: String) -> Self {
        Self::from(s.as_str())
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct c_wchar(u16);

impl c_wchar {
    pub const TERMINATOR: Self = Self(0);
}

impl Not for wchar_t {
    type Output = bool;

    fn not(self) -> Self::Output {
        self == wchar_t::TERMINATOR
    }
}

pub trait NAMSToString {
    fn to_string(self) -> String;
}

/// Returns a zero-initialized `T`.
///
/// # Safety
/// An all-zero bit pattern must be a valid representation of `T`.
#[inline(always)]
pub const unsafe fn zeroed_unchecked<T: Sized>() -> T {
    unsafe { MaybeUninit::zeroed().assume_init() }
}

/// Returns a zero-initialized `T` for FFI out-parameters.
///
/// # Safety
/// An all-zero bit pattern must be a valid representation of `T`.
#[inline(always)]
pub const unsafe fn uninit_unchecked<T: Sized>() -> T {
    unsafe { MaybeUninit::zeroed().assume_init() }
}

/// Copies an `Option<&'static mut T>` without moving the source.
///
/// # Safety
/// The caller must not use the returned reference simultaneously with `a` or another mutable reference to the same `T`.
pub const unsafe fn copy_option<T>(a: &Option<&'static mut T>) -> Option<&'static mut T> {
    unsafe { transmute_copy(a) }
}

pub type ID3D11DeviceContext = Option<windows::Win32::Graphics::Direct3D11::ID3D11DeviceContext>;

pub type ID3D11DepthStencilView =
    Option<windows::Win32::Graphics::Direct3D11::ID3D11DepthStencilView>;

pub type ID3D11Buffer = Option<windows::Win32::Graphics::Direct3D11::ID3D11Buffer>;

pub type ID3D11View = Option<windows::Win32::Graphics::Direct3D11::ID3D11View>;

pub type ID3D11ShaderResourceView =
    Option<windows::Win32::Graphics::Direct3D11::ID3D11ShaderResourceView>;

pub type IDXGIOutput6 = Option<windows::Win32::Graphics::Dxgi::IDXGIOutput6>;

pub type IDXGISwapChain1 = Option<windows::Win32::Graphics::Dxgi::IDXGISwapChain1>;

pub type DXGI_COLOR_SPACE_TYPE = windows::Win32::Graphics::Dxgi::Common::DXGI_COLOR_SPACE_TYPE;

pub type DXGI_SAMPLE_DESC = windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;

pub type DXGI_RATIONAL = windows::Win32::Graphics::Dxgi::Common::DXGI_RATIONAL;

pub type DXGI_FORMAT = windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;

pub type ID3D11RenderTargetView =
    Option<windows::Win32::Graphics::Direct3D11::ID3D11RenderTargetView>;

pub type ID3D11UnorderedAccessView =
    Option<windows::Win32::Graphics::Direct3D11::ID3D11UnorderedAccessView>;

pub type ID3D11ComputeShader = Option<windows::Win32::Graphics::Direct3D11::ID3D11ComputeShader>;

pub type D3D11_BUFFER_DESC = windows::Win32::Graphics::Direct3D11::D3D11_BUFFER_DESC;

pub type D3D11_SUBRESOURCE_DATA = windows::Win32::Graphics::Direct3D11::D3D11_SUBRESOURCE_DATA;

pub type ID3D11Resource = Option<windows::Win32::Graphics::Direct3D11::ID3D11Resource>;

pub type D3D11_RENDER_TARGET_VIEW_DESC =
    windows::Win32::Graphics::Direct3D11::D3D11_RENDER_TARGET_VIEW_DESC;

pub type D3D11_SHADER_RESOURCE_VIEW_DESC =
    windows::Win32::Graphics::Direct3D11::D3D11_SHADER_RESOURCE_VIEW_DESC;

pub type D3D11_UNORDERED_ACCESS_VIEW_DESC =
    windows::Win32::Graphics::Direct3D11::D3D11_UNORDERED_ACCESS_VIEW_DESC;

pub type D3D11_TEXTURE2D_DESC = windows::Win32::Graphics::Direct3D11::D3D11_TEXTURE2D_DESC;

pub type D3D11_TEXTURE3D_DESC = windows::Win32::Graphics::Direct3D11::D3D11_TEXTURE3D_DESC;

pub type ID3D11InputLayout = Option<windows::Win32::Graphics::Direct3D11::ID3D11InputLayout>;

pub type ID3D11Texture2D = Option<windows::Win32::Graphics::Direct3D11::ID3D11Texture2D>;

pub type DISPLAYCONFIG_MODE_INFO = windows::Win32::Devices::Display::DISPLAYCONFIG_MODE_INFO;

pub type DISPLAYCONFIG_PATH_INFO = windows::Win32::Devices::Display::DISPLAYCONFIG_PATH_INFO;

pub type ID3D11Device = Option<windows::Win32::Graphics::Direct3D11::ID3D11Device>;

pub type ID3D11RasterizerState =
    Option<windows::Win32::Graphics::Direct3D11::ID3D11RasterizerState>;

pub type ID3D11DepthStencilState =
    Option<windows::Win32::Graphics::Direct3D11::ID3D11DepthStencilState>;

pub type ID3D11BlendState = Option<windows::Win32::Graphics::Direct3D11::ID3D11BlendState>;

pub type ID3D11Query = Option<windows::Win32::Graphics::Direct3D11::ID3D11Query>;

pub type DXGI_MODE_DESC = windows::Win32::Graphics::Dxgi::Common::DXGI_MODE_DESC;

pub type IDXGIOutput = Option<windows::Win32::Graphics::Dxgi::IDXGIOutput>;

pub type RECT = windows::Win32::Foundation::RECT;

pub type IDXGIAdapter = Option<windows::Win32::Graphics::Dxgi::IDXGIAdapter>;

pub type IDXGIFactory2 = Option<windows::Win32::Graphics::Dxgi::IDXGIFactory2>;

#[derive(Debug)]
pub enum StringDecodeError {
    Utf8(Utf8Error),
    InvalidShiftJis,
}

impl fmt::Display for StringDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StringDecodeError::Utf8(e) => write!(f, "String is not valid UTF-8: {}", e),
            StringDecodeError::InvalidShiftJis => write!(f, "String is not valid Shift JIS"),
        }
    }
}

impl std::error::Error for StringDecodeError {}

impl cstr {
    pub fn to_string(&self) -> Result<String, StringDecodeError> {
        let ptr = self as *const cstr as *const std::ffi::c_char;

        let bytes = unsafe { CStr::from_ptr(ptr).to_bytes() };

        if bytes.is_empty() {
            return Ok(String::new());
        }

        match std::str::from_utf8(bytes) {
            Ok(s) => Ok(s.to_string()),
            Err(e) => {
                let (cow_str, _encoding, has_errors) = SHIFT_JIS.decode(bytes);
                if has_errors {
                    Err(StringDecodeError::Utf8(e))
                } else {
                    Ok(cow_str.into_owned())
                }
            }
        }
    }

    /// Decode this C string as ANSI-codepage (ACP) bytes — the encoding the game's
    /// `FindFirstFileA`/`CreateFileA` loader stores dir/file names in.
    pub fn to_string_acp(&self) -> String {
        let ptr = self as *const cstr as *const std::ffi::c_char;
        let bytes = unsafe { CStr::from_ptr(ptr).to_bytes() };
        string_from_acp(bytes)
    }
}

pub static _beginthreadex: LazyLock<
    extern "C" fn(
        _Security: *const c_void,
        _StackSize: u32,
        _StartAddress: unsafe extern "system" fn(Option<&mut VOID>) -> u32,
        _ArgList: *const u8,
        _InitFlag: u32,
        _ThrdAddr: *mut u32,
    ) -> bindings::HANDLE,
> = LazyLock::new(|| unsafe { transmute(BEGINTHREADEX.address()) });

pub static strcpy_s: LazyLock<extern "C" fn(dest: &mut cstr, size: usize, src: &cstr) -> i32> =
    LazyLock::new(|| unsafe { transmute(strcpy_s_binding.address()) });

/// Frees an allocation at `addr` of `size` bytes via the C allocator binding.
///
/// # Safety
/// `addr` must point to a valid allocation of `size` bytes owned by the caller and not used after freeing.
pub unsafe fn memfree<T>(addr: &mut T, size: usize) {
    unsafe { memfree_binding(addr as *mut T as *mut (), size as u64) }
}

pub static strcat_s: LazyLock<extern "C" fn(dest: &mut cstr, size: usize, src: &cstr) -> i32> =
    LazyLock::new(|| unsafe { transmute(strcat_s_binding.address()) });

pub type HWND = windows::Win32::Foundation::HWND;
pub type HINSTANCE = windows::Win32::Foundation::HINSTANCE;

#[allow(clippy::upper_case_acronyms)]
type GUID = windows::core::GUID;

#[deprecated = "MEMORY LEAK — use `let c = s.as_cstring(); ... c.as_cptr()` instead"]
pub trait AsCStrSafe {
    #[allow(clippy::wrong_self_convention)]
    fn as_cstr(self) -> *const i8;
}

#[allow(deprecated)]
impl AsCStrSafe for &CStr {
    fn as_cstr(self) -> *const i8 {
        self.as_ptr()
    }
}
#[allow(deprecated)]
impl AsCStrSafe for &CString {
    fn as_cstr(self) -> *const i8 {
        self.as_ptr()
    }
}
#[allow(deprecated)]
impl AsCStrSafe for *const i8 {
    fn as_cstr(self) -> *const i8 {
        self
    }
}
#[allow(deprecated)]
impl AsCStrSafe for *const u8 {
    fn as_cstr(self) -> *const i8 {
        self as _
    }
}
#[allow(deprecated)]
impl<const N: usize> AsCStrSafe for &[u8; N] {
    fn as_cstr(self) -> *const i8 {
        debug_assert!(self[N - 1] == 0);
        self.as_ptr() as _
    }
}
#[allow(deprecated)]
impl AsCStrSafe for &[u8] {
    fn as_cstr(self) -> *const i8 {
        debug_assert!(self[self.len() - 1] == 0);
        self.as_ptr() as _
    }
}

#[deprecated = "MEMORY LEAK, migrate to AsCStrSafe!"]
pub trait Ascstr<'a> {
    #[allow(clippy::wrong_self_convention)]
    fn as_cstr(self) -> &'a mut cstr;
}

#[allow(deprecated)]
impl<'a> Ascstr<'a> for &str {
    fn as_cstr(self) -> &'a mut cstr {
        let text = self.split('\0').next().unwrap_or_default();
        let cstring = Box::leak(Box::new(c_string(CString::new(text).unwrap_or_default())));
        &mut *cstring
    }
}
#[allow(deprecated)]
impl<'a> Ascstr<'a> for &'a mut cstr {
    fn as_cstr(self) -> &'a mut cstr {
        self
    }
}

/// Owns a C string for the duration of a call. Build one with
/// [`AsCString::as_cstring`], keep it in a local binding, and pass
/// [`CStrPtr::as_cptr`] to the game function — no leak.
pub trait AsCString {
    fn as_cstring(&self) -> CString;
}

impl AsCString for str {
    fn as_cstring(&self) -> CString {
        CString::new(self.as_bytes()).unwrap_or_default()
    }
}

/// Raw `*mut cstr` view of an owned C string, valid while the owner lives.
pub trait CStrPtr {
    fn as_cptr(&self) -> *mut cstr;
}

impl CStrPtr for CString {
    fn as_cptr(&self) -> *mut cstr {
        self.as_ptr().cast::<cstr>().cast_mut()
    }
}

/// Lets `c"literal"` be passed straight to a `*mut c_str` parameter without a
/// cast at every call site. Static literals live for the whole program, so the
/// pointer is always valid.
impl CStrPtr for CStr {
    fn as_cptr(&self) -> *mut cstr {
        self.as_ptr().cast::<cstr>().cast_mut()
    }
}

/// Fixed-size, zero-initialised C-string buffer on the stack, for game functions that write a
/// name into a caller-provided `*mut c_str` (the 4-character animation names and the like).
#[repr(C)]
pub struct CStrBuf<const N: usize>([c_char; N]);

impl<const N: usize> CStrBuf<N> {
    pub const fn new() -> Self {
        Self([0; N])
    }

    pub fn as_mut_cptr(&mut self) -> *mut cstr {
        self.0.as_mut_ptr() as *mut cstr
    }

    /// Copies `src` into the buffer as a NUL-terminated string, truncating to fit and zeroing any trailing bytes.
    pub fn set_from_str(&mut self, src: &str) {
        self.0.set_from_str(src);
    }

    /// Borrows the NUL-terminated C string stored in the buffer, or an empty string if no NUL terminator is present.
    pub fn as_c_str(&self) -> &CStr {
        CStr::from_bytes_until_nul(cast_slice(self.0.as_slice())).unwrap_or(c"")
    }

    /// Decodes the NUL-terminated prefix of the buffer as UTF-8.
    pub fn to_str(&self) -> Result<&str, Utf8Error> {
        self.0.to_str()
    }
}

impl<const N: usize> Default for CStrBuf<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> CStrPtr for CStrBuf<N> {
    fn as_cptr(&self) -> *mut cstr {
        self.0.as_ptr().cast::<cstr>().cast_mut()
    }
}

/// Passes a `&str`, `&CStr`, `&CString`, or `&CStrBuf<N>` to an FFI call expecting a NUL-terminated C string.
pub trait CStrArg {
    fn with_cptr<R>(self, f: impl FnOnce(*mut cstr) -> R) -> Option<R>;
}

impl CStrArg for &CStr {
    fn with_cptr<R>(self, f: impl FnOnce(*mut cstr) -> R) -> Option<R> {
        Some(f(self.as_cptr()))
    }
}

impl CStrArg for &CString {
    fn with_cptr<R>(self, f: impl FnOnce(*mut cstr) -> R) -> Option<R> {
        Some(f(self.as_cptr()))
    }
}

impl<const N: usize> CStrArg for &CStrBuf<N> {
    fn with_cptr<R>(self, f: impl FnOnce(*mut cstr) -> R) -> Option<R> {
        Some(f(self.as_cptr()))
    }
}

impl CStrArg for &str {
    fn with_cptr<R>(self, f: impl FnOnce(*mut cstr) -> R) -> Option<R> {
        if self.contains('\0') {
            return None;
        }
        if self.len() < 128 {
            let mut buf = CStrBuf::<128>::new();
            buf.set_from_str(self);
            return Some(f(buf.as_cptr()));
        }
        let c = CString::new(self).ok()?;
        Some(f(c.as_cptr()))
    }
}

/// Convert an OS path/string into a null-terminated C string encoded in the
/// process **ANSI codepage (ACP)** — the encoding the `CreateFileA`-based file loader opens
/// files with.
///
/// Goes `OsStr` -> UTF-16 (`encode_wide`, lossless on Windows) -> ACP bytes via
/// `WideCharToMultiByte(CP_ACP, WC_NO_BEST_FIT_CHARS, ...)`. Returns `None` if the
/// conversion fails **or** any character had no exact ACP representation (Windows
/// would otherwise substitute a `?`, and no file of that name opens).
pub fn acp_cstring_from_os(s: &OsStr) -> Option<CString> {
    let wide: Vec<u16> = s.encode_wide().collect();
    if wide.is_empty() {
        return CString::new(Vec::new()).ok();
    }

    // First pass: required byte length (no output buffer).
    let needed = unsafe {
        WideCharToMultiByte(
            CP_ACP,
            WC_NO_BEST_FIT_CHARS,
            &wide,
            None,
            PCSTR::null(),
            None,
        )
    };
    if needed <= 0 {
        return None;
    }

    let mut buf = vec![0u8; needed as usize];
    let mut used_default = BOOL(0);
    let written = unsafe {
        WideCharToMultiByte(
            CP_ACP,
            WC_NO_BEST_FIT_CHARS,
            &wide,
            Some(&mut buf),
            PCSTR::null(),
            Some(&mut used_default),
        )
    };
    if written <= 0 || used_default.as_bool() {
        return None;
    }

    buf.truncate(written as usize);
    CString::new(buf).ok()
}

/// `&str` convenience wrapper over [`acp_cstring_from_os`].
pub fn acp_cstring_from_str(s: &str) -> Option<CString> {
    acp_cstring_from_os(OsStr::new(s))
}

/// Decode bytes that are in the process ANSI codepage (ACP) — e.g. the `cFileName`
/// returned by `FindFirstFileA`/`FindNextFileA` — into a Rust `String`. Uses
/// `MultiByteToWideChar(CP_ACP, ...)` then lossy UTF-16 decode, so it round-trips
/// CJK names correctly instead of the UTF-8/Shift-JIS guessing in `cstr::to_string`.
pub fn string_from_acp(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }

    let needed = unsafe { MultiByteToWideChar(CP_ACP, Default::default(), bytes, None) };
    if needed <= 0 {
        return String::from_utf8_lossy(bytes).into_owned();
    }

    let mut wide = vec![0u16; needed as usize];
    let written =
        unsafe { MultiByteToWideChar(CP_ACP, Default::default(), bytes, Some(&mut wide)) };
    if written <= 0 {
        return String::from_utf8_lossy(bytes).into_owned();
    }

    wide.truncate(written as usize);
    String::from_utf16_lossy(&wide)
}

impl cstr {
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.into_iter().count()
    }

    #[inline(always)]
    pub fn first_char(&self) -> &c_char {
        &self.0
    }
}

impl<'a> IntoIterator for &'a cstr {
    type Item = &'a c_char;

    type IntoIter = CStrCharIterator<'a>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        CStrCharIterator { ptr: &self.0 }
    }
}
pub struct CStrCharIterator<'a> {
    ptr: &'a c_char,
}
impl<'a> Iterator for CStrCharIterator<'a> {
    type Item = &'a c_char;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        let current = self.ptr;
        if *current == 0 {
            return None;
        }
        self.ptr = unsafe { &*(current as *const c_char).byte_add(1) };
        Some(current)
    }
}

impl c_wstr {
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.into_iter().count()
    }

    #[inline(always)]
    pub fn first_char(&self) -> &c_wchar {
        &self.0
    }
}

impl<'a> IntoIterator for &'a c_wstr {
    type Item = &'a c_wchar;

    type IntoIter = CWStrCharIterator<'a>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        CWStrCharIterator { ptr: &self.0 }
    }
}
pub struct CWStrCharIterator<'a> {
    ptr: &'a c_wchar,
}
impl<'a> Iterator for CWStrCharIterator<'a> {
    type Item = &'a c_wchar;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        let current = self.ptr;
        if current.is_terminator() {
            return None;
        }
        // SAFETY: `current` points into a NUL-terminated UTF-16 string and is not the terminator.
        self.ptr = unsafe { &*(current as *const c_wchar).byte_add(2) };
        Some(current)
    }
}

impl c_wchar {
    #[inline(always)]
    pub fn is_terminator(&self) -> bool {
        self.0 == 0
    }
    #[inline(always)]
    pub fn next_char(&self) -> Option<&Self> {
        // SAFETY: caller holds a reference within a NUL-terminated UTF-16 buffer.
        let ret = unsafe { &*(self as *const Self).add(1) };
        if ret.is_terminator() { None } else { Some(ret) }
    }
}

pub struct c_string(CString);

pub trait CCharArrayExt {
    fn to_str(&self) -> Result<&str, Utf8Error>;
    fn to_string_acp(&self) -> String;
    fn set_from_str(&mut self, src: &str);
}

impl CCharArrayExt for [c_char] {
    fn to_str(&self) -> Result<&str, Utf8Error> {
        let len_in_elements = self.iter().position(|c| *c == 0).unwrap_or(self.len());

        let data_slice = &self[..len_in_elements];

        let bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(
                data_slice.as_ptr() as *const u8,
                len_in_elements * std::mem::size_of::<c_char>(),
            )
        };

        str::from_utf8(bytes)
    }

    /// Decode this fixed C-char buffer (up to the NUL terminator) as ANSI-codepage
    /// (ACP) bytes. Non-panicking companion to the strict-UTF-8 `NAMSToString` impl,
    /// for buffers such as `game_data_dir` that may hold ACP bytes for CJK paths.
    fn to_string_acp(&self) -> String {
        let len_in_elements = self.iter().position(|c| *c == 0).unwrap_or(self.len());

        let bytes: &[u8] =
            unsafe { std::slice::from_raw_parts(self.as_ptr() as *const u8, len_in_elements) };

        string_from_acp(bytes)
    }

    fn set_from_str(&mut self, src: &str) {
        let len = src.len().min(self.len().saturating_sub(1));
        unsafe {
            std::ptr::write_bytes(self.as_mut_ptr(), 0, self.len());
            std::ptr::copy_nonoverlapping(src.as_ptr(), self.as_mut_ptr().cast(), len);
        }
    }
}

impl Deref for c_string {
    type Target = cstr;

    fn deref(&self) -> &Self::Target {
        unsafe { &*self.0.as_ptr().cast::<cstr>() }
    }
}
impl DerefMut for c_string {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.0.as_ptr().cast::<cstr>().cast_mut() }
    }
}

impl Debug for c_wstr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
impl Debug for cstr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.to_string() {
            Ok(s) => write!(f, "\"{}\"", s),

            Err(e) => write!(f, "{:?}", e),
        }
    }
}

impl Display for cstr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.to_string() {
            Ok(s) => write!(f, "{}", s),

            Err(_) => write!(f, "[Invalid Text Encoding]"),
        }
    }
}
impl Display for c_wstr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // SAFETY: `self` is a non-null NUL-terminated UTF-16 string of `len` code units.
        let s = unsafe {
            let len = self.len();
            let ptr = (self as *const Self).cast::<u16>();

            let slice = from_raw_parts(ptr, len);
            String::from_utf16(slice).unwrap_or_else(|_| "Utf8Error".to_owned())
        };
        write!(f, "{s}")
    }
}

impl<const N: usize> NAMSToString for &[c_char; N] {
    fn to_string(self) -> String {
        let len = self.iter().position(|c| *c == 0).unwrap_or(N);
        let bytes = unsafe { std::slice::from_raw_parts(self.as_ptr().cast::<u8>(), len) };
        String::from_utf8_lossy(bytes).into_owned()
    }
}

impl<const N: usize> NAMSToString for &[c_wchar; N] {
    fn to_string(self) -> String {
        // SAFETY: `c_wstr` is `#[repr(C)]` around `c_wchar` at the start of a NUL-terminated buffer.
        unsafe { transmute::<&c_wchar, &c_wstr>(&self[0]) }.to_string()
    }
}

/// A class with a vtable of its own in the game image.
pub trait VTClass {
    /// The slot holding the address of the class's vtable: 0 until the host resolves the image,
    /// the address after.
    fn vt_slot() -> &'static std::sync::atomic::AtomicUsize;

    /// The class's name in the game image, namespaces included (`Animation::Motion::NodePlay`).
    const CLASS_NAME: &'static str;

    /// The class's place in a depth-first walk of the inheritance tree: the number of the class
    /// and the number of the last class below it. A class `X` derives from `T` exactly when
    /// `X.first` lies in `T`'s range, which is what `cObj::is_a` tests. `None` when the class is
    /// not in the tree the bindings were generated from.
    const CLASS_ORDER: Option<(u32, u32)> = None;

    /// The address of the class's vtable in the running game.
    fn vtable_address() -> usize {
        Self::vt_slot().load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// Typed access to the object's own vtable; the vptr is the first qword of the object.
pub trait HasVTable {
    type VTable;

    fn vt(&self) -> &Self::VTable {
        unsafe { &**(self as *const Self as *const *const Self::VTable) }
    }
}

/// Sets the base of the game globals, as the host hands it to a plugin.
pub fn init_game_at(base: usize) {
    unsafe {
        if GAME != 0 {
            panic!("game already inited!");
        }
        GAME = base;
    }
}
impl crate::bindings::GameGlobals {
    /// The globals table as a raw pointer; a field is a `GlobalRef`, and `(*ptr).field.as_ptr()`
    /// is the address of that global in the running build.
    #[inline(always)]
    pub fn ptr() -> *mut Self {
        &raw mut crate::bindings::GAME_GLOBALS
    }
}

/// Global state table: each field reaches its address in the running build through its binding ID.
///
/// # Safety notes
/// Returns a `&'static mut GameGlobals` on every call; callers must not hold overlapping mutable
/// references to the same field. Access fields on the owning thread during a single active tick
/// after `hooks::resolve_bindings` has run, and do not retain references across frames.
#[inline(always)]
pub fn game_globals() -> &'static mut crate::bindings::GameGlobals {
    let ptr = &raw mut GAME_GLOBALS;
    // SAFETY: global table has static storage; callers uphold non-overlapping field borrows.
    unsafe { &mut *ptr }
}

/// The base address of the loaded game image, as `init_game` / `init_game_at` set it.
#[inline(always)]
pub fn game_base() -> usize {
    let base = unsafe { GAME };
    #[cfg(debug_assertions)]
    assert!(base != 0, "init game not called");
    base
}
static mut GAME: usize = 0;

static ENTITY_LIST: AtomicPtr<EntityList> = AtomicPtr::new(null_mut());

/// The entity manager's table. The engine allocates it once at startup and frees it only at
/// process exit, so the pointer is cached on first use and read without going through the
/// globals afterwards. `None` until the engine has allocated it.
#[inline(always)]
pub fn entity_list() -> Option<&'static EntityList> {
    unsafe { entity_list_ptr().as_ref() }
}

/// The table as [`entity_list`] caches it, as the raw pointer whose reach covers every slot of
/// its handle map, which a reference to the struct does not.
#[inline(always)]
pub(crate) fn entity_list_ptr() -> *mut EntityList {
    let mut list = ENTITY_LIST.load(Ordering::Relaxed);
    if list.is_null() {
        list = *game_globals().pEntityList;
        ENTITY_LIST.store(list, Ordering::Relaxed);
    }
    list
}

pub use bindings::UI::DialogResult;

/// Handle to an active in-game system dialog. Use [`DialogHandle::result`] to poll the user's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogHandle(i32);

impl DialogHandle {
    /// An invalid/empty handle (no dialog).
    pub const INVALID: Self = Self(-1);

    /// Returns `true` if this handle refers to a valid dialog.
    pub fn is_valid(self) -> bool {
        self.0 != -1
    }

    /// Polls the dialog result. Returns [`DialogResult::DIALOG_RESULT_NONE`] while the user
    /// hasn't answered yet.
    pub fn result(self) -> DialogResult {
        if !self.is_valid() {
            return DialogResult::DIALOG_RESULT_NONE;
        }
        unsafe { bindings::funcgen::Funcs::DialogUI_GetDialogResult(self.0) }
    }

    /// Hides/dismisses the dialog.
    pub fn hide(self) {
        if self.is_valid() {
            unsafe { bindings::funcgen::Funcs::DialogUI_WorkWhite_Hide(self.0) };
        }
    }

    /// Returns the raw dialog id.
    pub fn raw(self) -> i32 {
        self.0
    }

    /// Wraps a raw dialog id into a handle.
    pub fn from_raw(id: i32) -> Self {
        Self(id)
    }

    /// Polls the dialog each frame via `queue_main` and calls `callback` once the user responds.
    /// The callback receives the final [`DialogResult`] (never `DIALOG_RESULT_NONE`).
    pub fn on_result(self, callback: impl FnOnce(DialogResult) + Send + 'static) {
        gameext::queue_main(move || self.poll_until_done(callback));
    }

    fn poll_until_done(self, callback: impl FnOnce(DialogResult) + Send + 'static) {
        let r = self.result();
        if r == DialogResult::DIALOG_RESULT_NONE {
            gameext::queue_main(move || self.poll_until_done(callback));
        } else {
            callback(r);
        }
    }
}

/// Shows a NieR:Automata in-game system dialog.
/// `title` is center-aligned, `body` is left-aligned.
/// If `delay_secs` is provided, the dialog is spawned on a background thread after the delay
/// (returns [`DialogHandle::INVALID`] since the handle isn't available yet).
pub fn show_system_dialog(
    title: impl Into<String>,
    body: impl Into<String>,
    delay_secs: Option<u64>,
    dialog_type: DialogType,
) -> DialogHandle {
    let title = title.into();
    let body = body.into();
    let dt = dialog_type as i32;
    let auto_dismiss = dialog_type == DialogType::Notification;
    if let Some(secs) = delay_secs {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(secs));
            let handle = spawn_dialog(&title, &body, dt);
            if auto_dismiss {
                schedule_auto_dismiss(handle);
            }
        });
        DialogHandle::INVALID
    } else {
        let handle = spawn_dialog(&title, &body, dt);
        if auto_dismiss {
            schedule_auto_dismiss(handle);
        }
        handle
    }
}

const NOTIFICATION_AUTO_DISMISS_SECS: u64 = 5;

fn schedule_auto_dismiss(handle: DialogHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(
            NOTIFICATION_AUTO_DISMISS_SECS,
        ));
        handle.hide();
    });
}

/// Dialog visual style.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogType {
    /// Simple OK dialog (white background).
    Ok = 1,
    /// Yes/No dialog (white background).
    YesNo = 2,
    /// Notification-style dialog (black overlay, auto-dismiss).
    Notification = 3,
}

fn spawn_dialog(title: &str, body: &str, dialog_type: i32) -> DialogHandle {
    let title_w = Box::leak(Box::new(OwnedWstr::from(title)));
    let body_w = Box::leak(Box::new(OwnedWstr::from(body)));
    DialogHandle(unsafe {
        bindings::funcgen::Funcs::SpawnSystemDialog(
            -1,
            0,
            title_w.as_mut_ptr(),
            body_w.as_mut_ptr(),
            dialog_type,
        )
    })
}
