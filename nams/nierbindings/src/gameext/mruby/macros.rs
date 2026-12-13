use std::any::Any;
use std::ffi::{CStr, c_char};

use super::mrb_value;

/// Writes `value` into `ret` and returns `ret`.
///
/// # Safety
/// `ret` must be a valid, aligned, writable pointer to an `mrb_value`.
#[doc(hidden)]
pub unsafe fn ruby_return(ret: *mut mrb_value, value: mrb_value) -> *mut mrb_value {
    // SAFETY: caller guarantees `ret` is valid and writable.
    unsafe { ret.write(value) };
    ret
}

/// Copies the NUL-terminated string at `raw` into an owned `String`, empty when `raw` is null or not UTF-8.
///
/// # Safety
/// `raw` must be null or point to a valid NUL-terminated C string for the duration of the call.
#[doc(hidden)]
pub unsafe fn ruby_str_owned(raw: *const c_char) -> String {
    if raw.is_null() {
        return String::new();
    }
    // SAFETY: caller guarantees `raw` is non-null and points to a NUL-terminated C string.
    unsafe { CStr::from_ptr(raw) }
        .to_str()
        .unwrap_or("")
        .to_owned()
}

/// Logs a panic caught in the Ruby method `name` as an error.
#[doc(hidden)]
pub fn ruby_panic(name: &str, e: Box<dyn Any + Send>) {
    tracing::error!("Panic in ruby_fn {}: {:?}", name, e);
}

#[macro_export]
macro_rules! ruby_fn {
    (@unit $name:ident, $ret:ident, $result:expr) => {{
        if let Err(e) = $result {
            $crate::gameext::mruby::ruby_panic(stringify!($name), e);
        }
        unsafe { $crate::gameext::mruby::ruby_return($ret, $crate::gameext::mruby::make_nil_value()) }
    }};

    (@value $name:ident, $ret:ident, $result:expr) => {{
        let value: Option<$crate::gameext::mruby::mrb_value> = match $result {
            Ok(value) => value,
            Err(e) => {
                $crate::gameext::mruby::ruby_panic(stringify!($name), e);
                None
            }
        };
        let value = value.unwrap_or_else($crate::gameext::mruby::make_nil_value);
        unsafe { $crate::gameext::mruby::ruby_return($ret, value) }
    }};

    ($name:ident, || -> value $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            _mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            $crate::ruby_fn!(@value $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, || $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            _mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |i: $arg:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut $arg: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(mrb, c"i".as_ptr(), &mut $arg as *mut i32);
            }
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |ii: $a:ident, $b:ident| -> value $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut $a: i32 = 0;
            let mut $b: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"ii".as_ptr(),
                    &mut $a as *mut i32,
                    &mut $b as *mut i32,
                );
            }
            $crate::ruby_fn!(@value $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |ii: $a:ident, $b:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut $a: i32 = 0;
            let mut $b: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"ii".as_ptr(),
                    &mut $a as *mut i32,
                    &mut $b as *mut i32,
                );
            }
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |iii: $a:ident, $b:ident, $c:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut $a: i32 = 0;
            let mut $b: i32 = 0;
            let mut $c: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"iii".as_ptr(),
                    &mut $a as *mut i32,
                    &mut $b as *mut i32,
                    &mut $c as *mut i32,
                );
            }
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |f: $arg:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut $arg: f64 = 0.0;
            unsafe {
                $crate::gameext::mruby::get_args()(mrb, c"f".as_ptr(), &mut $arg as *mut f64);
            }
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |fff: $a:ident, $b:ident, $c:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut $a: f64 = 0.0;
            let mut $b: f64 = 0.0;
            let mut $c: f64 = 0.0;
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"fff".as_ptr(),
                    &mut $a as *mut f64,
                    &mut $b as *mut f64,
                    &mut $c as *mut f64,
                );
            }
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |s: $arg:ident| -> value $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut _raw: *const std::ffi::c_char = std::ptr::null();
            unsafe {
                $crate::gameext::mruby::get_args()(mrb, c"z".as_ptr(), &mut _raw as *mut _);
            }
            let _owned = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw) };
            let $arg: &str = _owned.as_str();
            $crate::ruby_fn!(@value $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |s: $arg:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut _raw: *const std::ffi::c_char = std::ptr::null();
            unsafe {
                $crate::gameext::mruby::get_args()(mrb, c"z".as_ptr(), &mut _raw as *mut _);
            }
            let _owned = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw) };
            let $arg: &str = _owned.as_str();
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |si: $s:ident, $i:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut _raw: *const std::ffi::c_char = std::ptr::null();
            let mut $i: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"zi".as_ptr(),
                    &mut _raw as *mut _,
                    &mut $i as *mut i32,
                );
            }
            let _owned = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw) };
            let $s: &str = _owned.as_str();
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |sii: $s:ident, $i1:ident, $i2:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            _slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let mut _raw: *const std::ffi::c_char = std::ptr::null();
            let mut $i1: i32 = 0;
            let mut $i2: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"zii".as_ptr(),
                    &mut _raw as *mut _,
                    &mut $i1 as *mut i32,
                    &mut $i2 as *mut i32,
                );
            }
            let _owned = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw) };
            let $s: &str = _owned.as_str();
            $crate::ruby_fn!(@unit $name, ret, std::panic::catch_unwind(|| { $body }))
        }
    };

    ($name:ident, |this: $this:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            _mrb: *mut $crate::gameext::mruby::mrb_state,
            slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let $this = unsafe { std::ptr::read(slf) };
            $crate::ruby_fn!(
                @unit $name,
                ret,
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { $body }))
            )
        }
    };

    ($name:ident, |this: $this:ident, s: $s:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let $this = unsafe { std::ptr::read(slf) };
            let mut _raw: *const std::ffi::c_char = std::ptr::null();
            unsafe {
                $crate::gameext::mruby::get_args()(mrb, c"z".as_ptr(), &mut _raw as *mut _);
            }
            let _owned = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw) };
            let $s: &str = _owned.as_str();
            $crate::ruby_fn!(
                @unit $name,
                ret,
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { $body }))
            )
        }
    };

    ($name:ident, |this: $this:ident, ss: $a:ident, $b:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let $this = unsafe { std::ptr::read(slf) };
            let mut _raw_a: *const std::ffi::c_char = std::ptr::null();
            let mut _raw_b: *const std::ffi::c_char = std::ptr::null();
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"zz".as_ptr(),
                    &mut _raw_a as *mut _,
                    &mut _raw_b as *mut _,
                );
            }
            let _owned_a = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw_a) };
            let _owned_b = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw_b) };
            let $a: &str = _owned_a.as_str();
            let $b: &str = _owned_b.as_str();
            $crate::ruby_fn!(
                @unit $name,
                ret,
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { $body }))
            )
        }
    };

    ($name:ident, |this: $this:ident, s: $s:ident, opt_fffi: $a:ident, $b:ident, $c:ident, $i:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let $this = unsafe { std::ptr::read(slf) };
            let mut _raw: *const std::ffi::c_char = std::ptr::null();
            let mut _a: f64 = 0.0;
            let mut _b: f64 = 0.0;
            let mut _c: f64 = 0.0;
            let mut _i: i32 = 0;
            let _n = unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"z|fffi".as_ptr(),
                    &mut _raw as *mut _,
                    &mut _a as *mut f64,
                    &mut _b as *mut f64,
                    &mut _c as *mut f64,
                    &mut _i as *mut i32,
                )
            };
            let _owned = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw) };
            let $s: &str = _owned.as_str();
            let $a = (_n > 1).then_some(_a);
            let $b = (_n > 2).then_some(_b);
            let $c = (_n > 3).then_some(_c);
            let $i = (_n > 4).then_some(_i);
            $crate::ruby_fn!(
                @unit $name,
                ret,
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { $body }))
            )
        }
    };

    ($name:ident, |this: $this:ident, si: $s:ident, $i:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let $this = unsafe { std::ptr::read(slf) };
            let mut _raw: *const std::ffi::c_char = std::ptr::null();
            let mut $i: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"zi".as_ptr(),
                    &mut _raw as *mut _,
                    &mut $i as *mut i32,
                );
            }
            let _owned = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw) };
            let $s: &str = _owned.as_str();
            $crate::ruby_fn!(
                @unit $name,
                ret,
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { $body }))
            )
        }
    };

    ($name:ident, |this: $this:ident, sii: $s:ident, $i1:ident, $i2:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let $this = unsafe { std::ptr::read(slf) };
            let mut _raw: *const std::ffi::c_char = std::ptr::null();
            let mut $i1: i32 = 0;
            let mut $i2: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(
                    mrb,
                    c"zii".as_ptr(),
                    &mut _raw as *mut _,
                    &mut $i1 as *mut i32,
                    &mut $i2 as *mut i32,
                );
            }
            let _owned = unsafe { $crate::gameext::mruby::ruby_str_owned(_raw) };
            let $s: &str = _owned.as_str();
            $crate::ruby_fn!(
                @unit $name,
                ret,
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { $body }))
            )
        }
    };

    ($name:ident, |this: $this:ident, i: $i:ident| $body:expr) => {
        unsafe extern "C" fn $name(
            ret: *mut $crate::gameext::mruby::mrb_value,
            mrb: *mut $crate::gameext::mruby::mrb_state,
            slf: *mut $crate::gameext::mruby::mrb_value,
        ) -> *mut $crate::gameext::mruby::mrb_value {
            let $this = unsafe { std::ptr::read(slf) };
            let mut $i: i32 = 0;
            unsafe {
                $crate::gameext::mruby::get_args()(mrb, c"i".as_ptr(), &mut $i as *mut i32);
            }
            $crate::ruby_fn!(
                @unit $name,
                ret,
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { $body }))
            )
        }
    };
}

#[macro_export]
macro_rules! ruby_module {
    ($state:expr, $mod_name:literal, {
        $( fn $rb_name:literal => $rust_fn:ident ( $argc:expr ) ),* $(,)?
    }) => {
        unsafe {
            let module = $crate::gameext::mruby::define_ruby_module(
                $state,
                $crate::gameext::mruby::c_literal(concat!($mod_name, "\0")),
            );
            $(
                $crate::gameext::mruby::define_module_function(
                    $state,
                    module,
                    $crate::gameext::mruby::c_literal(concat!($rb_name, "\0")),
                    $rust_fn,
                );
            )*
        }
    };
}

#[macro_export]
macro_rules! ruby_class_methods {
    ($state:expr, $class_name:literal, {
        $( fn $rb_name:literal => $rust_fn:ident ( $argc:expr $(, opt $optc:expr)? ) ),* $(,)?
    }) => {
        unsafe {
            let cls = $crate::gameext::mruby::class_get(
                $state,
                $crate::gameext::mruby::c_literal(concat!($class_name, "\0")),
            );
            $(
                $crate::gameext::mruby::define_method(
                    $state,
                    cls,
                    $crate::gameext::mruby::c_literal(concat!($rb_name, "\0")),
                    $rust_fn,
                );
            )*
        }
    };
}
