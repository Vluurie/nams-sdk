#![allow(warnings)]

#[macro_export]
macro_rules! enum_impls {
    ($t:ty, $repr:ty) => {
        impl $t {
            #[inline(always)]
            pub unsafe fn new_unchecked(val: impl Into<i64>) -> Self {
                unsafe { std::mem::transmute(val.into() as $repr) }
            }
            /// `new_unchecked` for const contexts: takes the repr type directly.
            #[inline(always)]
            pub const unsafe fn from_repr(val: $repr) -> Self {
                unsafe { std::mem::transmute(val) }
            }
            /// The raw repr value; `u32::from` for const contexts.
            #[inline(always)]
            pub const fn to_repr(self) -> $repr {
                unsafe { std::mem::transmute(self) }
            }
            ///WARNING! Only safe for values where any bit pattern is defined behavior! (flags)
            #[inline(always)]
            pub const fn set_bitn(&mut self, n: u8, val: bool) {
                unsafe {
                    *std::mem::transmute::<_, &mut $repr>(self) =
                        std::mem::transmute::<_, $repr>(*self) & !(1 << n)
                            | ((val as $repr) << n);
                }
            }

            #[inline(always)]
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
            #[inline(always)]
            pub const fn contains(self, flag: $t) -> bool {
                let self_val: $repr = unsafe { std::mem::transmute(self) };
                let flag_val: $repr = unsafe { std::mem::transmute(flag) };
                (self_val & flag_val) == flag_val
            }

            /// Check if any bits are set (non-zero).
            #[inline(always)]
            pub const fn any(self) -> bool {
                let val: $repr = unsafe { std::mem::transmute(self) };
                val != 0
            }

            /// Check if no bits are set (zero).
            #[inline(always)]
            pub const fn is_empty(self) -> bool {
                let val: $repr = unsafe { std::mem::transmute(self) };
                val == 0
            }

            #[inline(always)]
            pub const fn union(self, other: $t) -> $t {
                let a: $repr = unsafe { std::mem::transmute(self) };
                let b: $repr = unsafe { std::mem::transmute(other) };
                unsafe { std::mem::transmute(a | b) }
            }

            #[inline(always)]
            pub const fn intersects(self, other: $t) -> bool {
                let a: $repr = unsafe { std::mem::transmute(self) };
                let b: $repr = unsafe { std::mem::transmute(other) };
                (a & b) != 0
            }
        }
        impl Default for $t {
            #[inline(always)]
            fn default() -> Self {
                unsafe { Self::from_repr(0) }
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
/// `enum_impls!` operator/bitfield surface — i.e. everything the struct codegen used to emit
/// as ~40 lines of boilerplate per generated enum. Values are written as hex literals.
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

        #[cfg(feature = "named_debug")]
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

        // Without `named_debug` the variant/type names are not embedded: every
        // stringify! would land in .rdata, which is several MB across all enums.
        #[cfg(not(feature = "named_debug"))]
        impl ::std::fmt::Debug for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
                let raw = unsafe { ::std::mem::transmute_copy::<_, $repr>(self) };
                write!(f, "0x{:x?}", raw)
            }
        }

        $crate::enum_impls!($name, $repr);
    };

    // internal: map a variant ident to `()` so `MEMBERS` can size itself without recursion.
    (@unit $v:ident) => { () };
}

pub mod enums;
