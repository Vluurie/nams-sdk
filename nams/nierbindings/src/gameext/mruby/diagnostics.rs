use encoding_rs::SHIFT_JIS;
use std::ffi::{CStr, c_char};
use std::mem::MaybeUninit;
use std::ptr::{copy_nonoverlapping, null, read};
use std::str::from_utf8;

use crate::bindings::funcgen::Funcs::{mrb_class_name, mrb_obj_classname};
use crate::bindings::mruby::mruby_h::{mrb_callinfo, mrb_irep};
use crate::bindings::mruby::mruby_h::object_h::RClass;

use super::{
    call_method, make_obj_value, mrb_state, mrb_value, mrb_vtype, string_bytes, symbol_name,
};

const MRB_PROC_CFUNC: u32 = 128;

/// `bytes` as text: as UTF-8 when they are valid UTF-8, else decoded as Shift-JIS.
pub fn bytes_to_utf8(bytes: &[u8]) -> String {
    match from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => {
            let (cow, _, _) = SHIFT_JIS.decode(bytes);
            cow.into_owned()
        }
    }
}

/// The NUL-terminated string at `ptr` as text, UTF-8 or else Shift-JIS; empty for a null pointer.
///
/// # Safety
/// `ptr` must be null or point to a valid NUL-terminated C string.
pub unsafe fn cstr_to_utf8(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: caller guarantees `ptr` points to a valid NUL-terminated string.
    bytes_to_utf8(unsafe { CStr::from_ptr(ptr) }.to_bytes())
}

unsafe fn exception_value(mrb: *mut mrb_state) -> Option<mrb_value> {
    let exc = unsafe { (*mrb).exc };
    if exc.is_null() {
        return None;
    }
    Some(unsafe { make_obj_value(exc.cast()) })
}

unsafe fn message_of(mrb: *mut mrb_state, value: &mut mrb_value) -> Option<String> {
    let message = unsafe { call_method(mrb, value, c"message", &mut []) };
    unsafe { string_bytes(&message) }.map(bytes_to_utf8)
}

unsafe fn classname_of(mrb: *mut mrb_state, value: &mut mrb_value) -> Option<String> {
    let name = unsafe { mrb_obj_classname(mrb, value) };
    if name.is_null() {
        return None;
    }
    Some(unsafe { cstr_to_utf8(name.cast()) })
}

/// The `message` of the exception pending in `mrb`; `(unknown)` when none is pending or the message is not a readable string.
///
/// # Safety
/// `mrb` must be a valid, live `mrb_state` pointer on the owning thread.
pub unsafe fn get_exc_message(mrb: *mut mrb_state) -> String {
    let Some(mut exc) = (unsafe { exception_value(mrb) }) else {
        return "(unknown)".into();
    };
    unsafe { message_of(mrb, &mut exc) }.unwrap_or_else(|| "(unknown)".into())
}

/// The `message` of the exception pending in `mrb`, not a method name; `(unknown)` when none is pending or the message is not a readable string.
///
/// # Safety
/// `mrb` must be a valid, live `mrb_state` pointer on the owning thread.
#[deprecated(note = "this returns the message: use get_exc_message(mrb)")]
pub unsafe fn get_exc_method_name(mrb: *mut mrb_state) -> String {
    unsafe { get_exc_message(mrb) }
}

/// The class name of the exception pending in `mrb`, `(unknown)` when none is pending or it has no class name.
///
/// # Safety
/// `mrb` must be a valid, live `mrb_state` pointer on the owning thread.
pub unsafe fn get_exc_class_name(mrb: *mut mrb_state) -> String {
    let Some(mut exc) = (unsafe { exception_value(mrb) }) else {
        return "(unknown)".into();
    };
    unsafe { classname_of(mrb, &mut exc) }.unwrap_or_else(|| "(unknown)".into())
}

/// The class name of `obj`, `(unknown)` when it has none.
///
/// # Safety
/// `mrb` must be a valid, live `mrb_state` pointer on the owning thread and `obj` must belong to it.
pub unsafe fn get_obj_class_name(mrb: *mut mrb_state, obj: &mrb_value) -> String {
    let mut obj = unsafe { read(obj) };
    unsafe { classname_of(mrb, &mut obj) }.unwrap_or_else(|| "(unknown)".into())
}

unsafe fn resolve_class_name(mrb: *mut mrb_state, cls: *mut RClass) -> String {
    let mut current = cls;
    for _ in 0..10 {
        let Some(class) = (unsafe { current.as_ref() }) else {
            break;
        };
        let cstr = unsafe { mrb_class_name(mrb, current) };
        if !cstr.is_null() {
            let s = unsafe { cstr_to_utf8(cstr.cast()) };
            if !s.is_empty() {
                return s;
            }
        }
        current = class.super_;
    }
    String::new()
}

unsafe fn read_unaligned_at<T: Copy>(base: *const u8, offset: usize) -> T {
    let mut out = MaybeUninit::<T>::uninit();
    // SAFETY: caller guarantees `base.add(offset)` is valid to read `size_of::<T>()` bytes.
    unsafe {
        copy_nonoverlapping(base.add(offset), out.as_mut_ptr().cast::<u8>(), size_of::<T>());
        out.assume_init()
    }
}

unsafe fn get_file(info: *const u8, pc: u32) -> *const u8 {
    unsafe {
        let pc_count: u32 = read_unaligned_at(info, 0x00);
        if pc >= pc_count {
            return null();
        }
        let files: *const *const u8 = read_unaligned_at(info, 0x08);
        let flen = i32::from(read_unaligned_at::<u16>(info, 0x04));
        if files.is_null() || flen <= 0 {
            return null();
        }
        let mut ret = files;
        let mut count = flen;
        while count > 0 {
            let step = count / 2;
            let it = ret.add(step as usize);
            let it_start: u32 = read_unaligned_at(*it, 0x00);
            if pc >= it_start {
                ret = it.add(1);
                count -= step + 1;
            } else {
                count = step;
            }
        }
        ret = ret.sub(1);
        *ret
    }
}

unsafe fn debug_get_line(irep: &mrb_irep, pc: u32) -> i32 {
    unsafe {
        if u64::from(pc) >= irep.ilen {
            return -1;
        }
        let debug_info = irep.debug_info as *const u8;
        if debug_info.is_null() {
            if irep.lines.is_null() {
                return -1;
            }
            return *irep.lines.add(pc as usize) as i32;
        }
        let file = get_file(debug_info, pc);
        if file.is_null() {
            return -1;
        }
        let line_type: u32 = read_unaligned_at(file, 0x18);
        let start_pos: u32 = read_unaligned_at(file, 0x00);
        let lines_union: *const u8 = read_unaligned_at(file, 0x20);
        if lines_union.is_null() {
            return -1;
        }
        if line_type == 0 {
            let offset = (pc - start_pos) as usize * size_of::<u16>();
            i32::from(read_unaligned_at::<u16>(lines_union, offset))
        } else {
            let entry_count: u32 = read_unaligned_at(file, 0x14);
            let flat = lines_union;
            let mut ret = flat;
            let mut count = entry_count as i64;
            while count > 0 {
                let step = count / 2;
                let it = ret.add(step as usize * 8);
                let it_start: u32 = read_unaligned_at(it, 0x00);
                if pc >= it_start {
                    ret = it.add(8);
                    count -= step + 1;
                } else {
                    count = step;
                }
            }
            ret = ret.sub(8);
            i32::from(read_unaligned_at::<u16>(ret, 0x04))
        }
    }
}

unsafe fn get_source_location(ci: *const mrb_callinfo, pc: *const u32) -> Option<String> {
    let proc_ = unsafe { (*ci).proc.as_ref() }?;
    if proc_.flags() & MRB_PROC_CFUNC != 0 {
        return None;
    }
    let irep = unsafe { proc_.body.irep.as_ref() }?;
    if irep.filename.is_null() {
        return None;
    }
    let filename = unsafe { cstr_to_utf8(irep.filename.cast()) };

    let iseq = irep.iseq.cast_const();
    if pc.is_null() || iseq.is_null() || pc < iseq {
        return Some(filename);
    }

    let pc_index = unsafe { pc.offset_from(iseq) };
    if pc_index <= 0 {
        return Some(filename);
    }

    let line = unsafe { debug_get_line(irep, (pc_index - 1) as u32) };
    if line > 0 {
        return Some(format!("{}:{}", filename, line));
    }

    Some(filename)
}

/// The Ruby call stack of `mrb`, innermost first, as up to 10 numbered `Class.method (file:line)` lines under a `Callstack:` heading; empty when no frame has a method name.
///
/// # Safety
/// `mrb` must be a valid, live `mrb_state` pointer on the owning thread.
pub unsafe fn get_mruby_callstack(mrb: *mut mrb_state) -> String {
    let Some(ctx) = (unsafe { (*mrb).c.as_ref() }) else {
        return String::new();
    };
    let ci = ctx.ci;
    let cibase = ctx.cibase;
    if ci.is_null() || cibase.is_null() {
        return String::new();
    }

    let mut frames = Vec::new();
    let mut current = ci;
    while current >= cibase && frames.len() < 10 {
        let frame = unsafe { &*current };
        if frame.mid != 0 {
            let method_name = unsafe { symbol_name(mrb, frame.mid) };
            let class_str = if !frame.target_class.is_null() {
                unsafe { resolve_class_name(mrb, frame.target_class) }
            } else {
                String::new()
            };

            if let Some(method_name) = method_name {
                let method = bytes_to_utf8(method_name);
                let frame_pc = if current == ci {
                    frame.pc
                } else {
                    unsafe { (*current.add(1)).pc }
                };
                let location = unsafe { get_source_location(current, frame_pc) };

                let qualified = if class_str.is_empty() || class_str.starts_with("#<") {
                    method
                } else {
                    format!("{}.{}", class_str, method)
                };

                match location {
                    Some(loc) => frames.push(format!("{} ({})", qualified, loc)),
                    None => frames.push(qualified),
                }
            }
        }
        current = unsafe { current.sub(1) };
    }
    if frames.is_empty() {
        return String::new();
    }
    format!(
        "\n\nCallstack:\n{}",
        frames
            .iter()
            .enumerate()
            .map(|(i, f)| format!("  {}. {}", i + 1, f))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

/// `Class: message` of the exception pending in `mrb`; `(no exception)` when none is pending, and the message reads `(null)` when it is a string whose bytes cannot be read and `(no message)` when it is no string.
///
/// # Safety
/// `mrb` must be a valid, live `mrb_state` pointer on the owning thread.
pub unsafe fn get_exception_message(mrb: *mut mrb_state) -> String {
    let Some(mut exc) = (unsafe { exception_value(mrb) }) else {
        return "(no exception)".into();
    };
    let class_name = unsafe { classname_of(mrb, &mut exc) }.unwrap_or_else(|| "(unknown)".into());
    let message = unsafe { call_method(mrb, &mut exc, c"message", &mut []) };
    let message = match unsafe { string_bytes(&message) } {
        Some(bytes) => bytes_to_utf8(bytes),
        None if message.tt == mrb_vtype::MRB_TT_STRING => "(null)".into(),
        None => "(no message)".into(),
    };
    format!("{}: {}", class_name, message)
}
