use std::ffi::{CStr, c_char};
use std::mem::transmute;
use std::ptr::read;
use std::slice::from_raw_parts;

use crate::bindings::func_ptr::mrb_func_t;
use crate::bindings::funcgen::Funcs::{
    define_module, kh_get_iv, mrb_class_get, mrb_define_class_method, mrb_intern_cstr,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetLanguage, lib_HashedString_InsertStringToHashMap, mrb_ary_ref, mrb_const_get,
    mrb_define_method, mrb_get_args, mrb_singleton_class, mrb_str_new,
};
use crate::bindings::hap::HashedString;
use crate::bindings::hap::mruby::value_h::{mrb_state, mrb_vtype};
use crate::bindings::mruby::boxing_no_h::mrb_value;
use crate::bindings::mruby::mruby_h::object_h::{RBasic, RClass, RString};
use crate::c_str;

use super::make_nil_value;

const STR_EMBED: u32 = 0x8;
const STR_EMBED_LEN_SHIFT: u32 = 4;
const STR_EMBED_LEN_MASK: u32 = 0x1f;

/// `mrb_get_args` with its variadic tail, which the bindings cannot express.
pub type MrbGetArgs = unsafe extern "C" fn(*mut mrb_state, *const c_char, ...) -> i32;

impl RBasic {
    fn header_word(&self) -> u32 {
        unsafe { (self as *const Self).cast::<u32>().read() }
    }

    /// The object's type tag (the `tt:8` bitfield).
    pub fn tt(&self) -> mrb_vtype {
        unsafe { mrb_vtype::new_unchecked(self.header_word() & 0xff) }
    }

    /// The object's flag bits (the `flags:21` bitfield).
    pub fn flags(&self) -> u32 {
        self.header_word() >> 11
    }
}

fn c_name(name: &CStr) -> *mut c_str {
    name.as_ptr().cast_mut().cast()
}

/// The game's `mrb_get_args`, typed with its variadic tail.
#[allow(deprecated)]
pub fn get_args() -> MrbGetArgs {
    unsafe { transmute::<_, MrbGetArgs>(*mrb_get_args) }
}

/// The bytes of a Ruby string value, embedded or on the heap; `None` for any other value.
///
/// # Safety
/// `value` must be a value of `state`'s VM; the bytes stay valid while the string is alive.
pub unsafe fn string_bytes(value: &mrb_value) -> Option<&[u8]> {
    if value.tt != mrb_vtype::MRB_TT_STRING {
        return None;
    }
    let string = unsafe { value.value.p.cast::<RString>().as_ref() }?;
    let flags = string.flags();
    if flags & STR_EMBED != 0 {
        let len = ((flags >> STR_EMBED_LEN_SHIFT) & STR_EMBED_LEN_MASK) as usize;
        let ary = unsafe { &string.as_.ary };
        return Some(unsafe { from_raw_parts(ary.as_ptr().cast::<u8>(), len) });
    }
    let heap = unsafe { &string.as_.heap };
    let len = usize::try_from(heap.len).ok()?;
    if len == 0 {
        return Some(&[]);
    }
    let ptr = heap.ptr.cast::<u8>().cast_const();
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { from_raw_parts(ptr, len) })
}

/// The name of symbol `sym` in `state`'s symbol table.
///
/// # Safety
/// `state` must be a live mruby state.
pub unsafe fn symbol_name<'a>(state: *mut mrb_state, sym: u32) -> Option<&'a [u8]> {
    let state = unsafe { state.as_ref() }?;
    if sym == 0 || sym > state.symidx {
        return None;
    }
    let entry = unsafe { state.symtbl.add(sym as usize).as_ref() }?;
    let name = entry.name.cast::<u8>().cast_const();
    if name.is_null() {
        return None;
    }
    Some(unsafe { from_raw_parts(name, usize::from(entry.len)) })
}

/// A new Ruby string holding a copy of `bytes`.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it.
#[allow(deprecated)]
pub unsafe fn new_string(state: *mut mrb_state, bytes: &[u8]) -> mrb_value {
    let mut out = make_nil_value();
    unsafe {
        mrb_str_new(
            &mut out,
            state,
            bytes.as_ptr().cast_mut().cast(),
            bytes.len() as u64,
        )
    };
    out
}

/// Whether `Object` or one of its ancestors defines the constant `name`.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it.
pub unsafe fn class_defined(state: *mut mrb_state, name: &CStr) -> bool {
    let Some(vm) = (unsafe { state.as_ref() }) else {
        return false;
    };
    let sym = unsafe { mrb_intern_cstr(state, c_name(name)) };
    let mut class = vm.object_class;
    while let Some(current) = unsafe { class.as_ref() } {
        if let Some(table) = unsafe { current.iv.as_ref() }
            && unsafe { kh_get_iv(state, current.iv, sym) } != table.n_buckets
        {
            return true;
        }
        class = current.super_;
    }
    false
}

/// `text` up to its first NUL as a C string; empty when `text` holds no NUL.
#[doc(hidden)]
pub fn c_literal(text: &'static str) -> &'static CStr {
    CStr::from_bytes_until_nul(text.as_bytes()).unwrap_or(c"")
}

/// The class `name` under `Object`; raises a Ruby `NameError` when it does not exist.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it.
pub unsafe fn class_get(state: *mut mrb_state, name: &CStr) -> *mut RClass {
    unsafe { mrb_class_get(state, c_name(name)) }
}

/// The top-level module `name`, created when it does not exist yet.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it.
pub unsafe fn define_ruby_module(state: *mut mrb_state, name: &CStr) -> *mut RClass {
    unsafe {
        let sym = mrb_intern_cstr(state, c_name(name));
        define_module(state, sym, (*state).object_class)
    }
}

/// Defines the instance method `name` of `class`.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it, and `class` one of its
/// classes or modules.
#[allow(deprecated)]
pub unsafe fn define_method(
    state: *mut mrb_state,
    class: *mut RClass,
    name: &CStr,
    func: mrb_func_t,
) {
    unsafe { mrb_define_method(state, class, c_name(name), func) };
}

/// Defines `name` both as a method of `module` itself and as an instance method.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it, and `module` one of its
/// modules.
#[allow(deprecated)]
pub unsafe fn define_module_function(
    state: *mut mrb_state,
    module: *mut RClass,
    name: &CStr,
    func: mrb_func_t,
) {
    unsafe {
        mrb_define_class_method(state, module, c_name(name), func);
        mrb_define_method(state, module, c_name(name), func);
    }
}

/// Calls `visit` with every object slot of the GC heap, free slots included.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it.
pub unsafe fn for_each_object(state: *mut mrb_state, mut visit: impl FnMut(*mut RBasic)) {
    let Some(vm) = (unsafe { state.as_mut() }) else {
        return;
    };
    let mut page = vm.gc.heaps;
    while let Some(current) = unsafe { page.as_mut() } {
        for slot in current.objects.iter_mut() {
            visit((&raw mut slot.basic).cast::<RBasic>());
        }
        page = current.next;
    }
}

/// The singleton class of `value`.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it. Raises a Ruby `TypeError`
/// for a fixnum, symbol or float.
#[allow(deprecated)]
pub unsafe fn singleton_class(state: *mut mrb_state, value: &mrb_value) -> mrb_value {
    let mut out = make_nil_value();
    let mut value = unsafe { read(value) };
    unsafe { mrb_singleton_class(&mut out, state, &mut value) };
    out
}

/// The constant `sym` of `module` or of one of its ancestors; calls `const_missing` when none
/// defines it.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it. Raises a Ruby `TypeError`
/// when `module` is no class or module.
#[allow(deprecated)]
pub unsafe fn const_get(state: *mut mrb_state, module: &mrb_value, sym: u32) -> mrb_value {
    let mut out = make_nil_value();
    let mut module = unsafe { read(module) };
    unsafe { mrb_const_get(&mut out, state, &mut module, sym) };
    out
}

/// Element `index` of the array `ary`, counted from the end when negative; nil when out of range.
///
/// # Safety
/// `ary` must be an array value of `state`.
#[allow(deprecated)]
pub unsafe fn ary_ref(state: *mut mrb_state, ary: &mrb_value, index: i32) -> mrb_value {
    let mut out = make_nil_value();
    let mut ary = unsafe { read(ary) };
    unsafe { mrb_ary_ref(&mut out, state, &mut ary, index) };
    out
}

/// Sets `out` to the Ruby string `value` and releases the string `out` held; false when `value`
/// is no string.
///
/// # Safety
/// `value` must be a live value of an mruby state.
#[allow(deprecated)]
pub unsafe fn intern_string(out: &mut HashedString, value: &mrb_value) -> bool {
    if value.tt != mrb_vtype::MRB_TT_STRING {
        return false;
    }
    let Some(string) = (unsafe { value.value.p.cast::<RString>().as_ref() }) else {
        return false;
    };
    let text: *mut c_str = if string.flags() & STR_EMBED != 0 {
        unsafe { string.as_.ary.as_ptr() }.cast_mut().cast()
    } else {
        unsafe { string.as_.heap.ptr }.cast()
    };
    unsafe { lib_HashedString_InsertStringToHashMap(out, text) };
    true
}

/// The index scripts read from a message array: 0 Japanese, 1 English, 2 French, 3 Italian,
/// 4 German, 5 Spanish; the 2026 build adds 6 Korean, 7 Traditional Chinese, 8 Simplified Chinese.
#[allow(deprecated)]
pub fn script_language() -> i32 {
    unsafe { GetLanguage() }
}
