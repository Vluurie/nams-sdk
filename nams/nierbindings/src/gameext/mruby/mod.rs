//! Embedded mruby VM values, evaluation, and Ruby bindings.

pub mod diagnostics;
mod eval;
mod fibers;
mod game_wrappers;
mod macros;
mod object;

use std::ffi::c_int;
use std::mem::zeroed;

use crate::bindings::mruby::RData;
use crate::bindings::mruby::mruby_h::mrb_jmpbuf;
use crate::game_globals;

pub use crate::bindings::func_ptr::mrb_func_t;
pub use crate::bindings::hap::mruby::value_h::{mrb_state, mrb_vtype};
pub use crate::bindings::mruby::boxing_no_h::mrb_value;
pub use crate::bindings::mruby::mruby_h::object_h::{RBasic, RClass, RObject, RString};
pub use eval::{
    MrbError, NAMS_SCRIPT_ID, as_script, call_method, eval, eval_as_script, funcall,
    nams_script_proxy, ruby_single_quoted,
};
pub use fibers::{parse_hap_state_value, parse_trigger_priority, trigger_channel};
pub use game_wrappers::*;
pub use macros::{ruby_panic, ruby_return, ruby_str_owned};
pub use object::{
    MrbGetArgs, ary_ref, c_literal, class_defined, class_get, const_get, define_method,
    define_module_function, define_ruby_module, for_each_object, get_args, intern_string,
    new_string, script_language, singleton_class, string_bytes, symbol_name,
};

/// A `jmp_buf` with the 16-byte alignment `_setjmp` needs.
#[repr(C, align(16))]
pub struct JmpBuf(pub mrb_jmpbuf);

unsafe extern "C" {
    pub fn _setjmp(buf: *mut mrb_jmpbuf, frame: *const u8) -> c_int;
}

fn value_of(tt: mrb_vtype, fill: impl FnOnce(&mut mrb_value)) -> mrb_value {
    let mut value: mrb_value = unsafe { zeroed() };
    value.tt = tt;
    fill(&mut value);
    value
}

/// Ruby `nil`: a false-typed value holding 0.
pub fn make_nil_value() -> mrb_value {
    value_of(mrb_vtype::MRB_TT_FALSE, |_| {})
}

/// A Ruby Integer holding `i`.
pub fn make_int_value(i: i32) -> mrb_value {
    value_of(mrb_vtype::MRB_TT_FIXNUM, |v| v.value.i = i)
}

/// A Ruby Float holding `f`.
pub fn make_float_value(f: f64) -> mrb_value {
    value_of(mrb_vtype::MRB_TT_FLOAT, |v| v.value.f = f)
}

/// Ruby `true` or `false`; both hold 1, which keeps `false` apart from `nil`.
pub fn make_bool_value(b: bool) -> mrb_value {
    let tt = if b {
        mrb_vtype::MRB_TT_TRUE
    } else {
        mrb_vtype::MRB_TT_FALSE
    };
    value_of(tt, |v| v.value.i = 1)
}

/// A Ruby Symbol with the symbol id `sym`.
pub fn make_symbol_value(sym: u32) -> mrb_value {
    value_of(mrb_vtype::MRB_TT_SYMBOL, |v| v.value.sym = sym)
}

/// The value of a heap object, tagged with the object's own type.
///
/// # Safety
/// `object` must point at a live mruby object.
pub unsafe fn make_obj_value(object: *mut RBasic) -> mrb_value {
    let tt = unsafe { (*object).tt() };
    value_of(tt, |v| v.value.p = object.cast())
}

/// The value of a data object.
///
/// # Safety
/// `data` must point at a live mruby data object.
pub unsafe fn make_data_value(data: *mut RData) -> mrb_value {
    unsafe { make_obj_value(data.cast()) }
}

/// A new Ruby String holding a copy of `text`, made in the script Ruby state; `None` before that state exists.
pub fn make_str_value(text: &str) -> Option<mrb_value> {
    let state = get_mrb_state()?;
    Some(unsafe { new_string(state, text.as_bytes()) })
}

/// The Ruby state the HAP scripts are loaded into and run in, `None` before it exists.
pub fn get_mrb_state() -> Option<*mut mrb_state> {
    let state = game_globals().G_MRUBY.mrb_state;
    if state.is_null() { None } else { Some(state) }
}

/// The name of the Ruby global of the script running right now, `$script` plus its hex id, `None` while none runs.
pub fn get_current_script_id() -> Option<String> {
    let script = unsafe { game_globals().CURRENT_SCRIPT.as_ref() }?;
    let id = script.id_class_base.script_id;
    Some(format!("$script{:x}", id))
}
