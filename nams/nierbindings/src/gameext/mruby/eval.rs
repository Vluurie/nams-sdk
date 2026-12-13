use std::ffi::{CStr, CString};
use std::ptr::{null_mut, read};

use crate::bindings::funcgen::Funcs::{
    mrb_funcall_with_block, mrb_intern_cstr, mrb_str_new_cstr, mrb_top_self,
};
use crate::gameext::scenestate::crc32;

use super::diagnostics::get_exception_message;
use super::{get_mrb_state, make_nil_value, mrb_state, mrb_value};

pub const NAMS_SCRIPT_ID: u32 = crc32("nams/script/proxy") & 0xefff_ffff;

#[derive(Debug)]
pub enum MrbError {
    VmNotReady,
    InvalidString,
    RubyException(String),
}

impl std::fmt::Display for MrbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MrbError::VmNotReady => write!(f, "mruby VM not ready"),
            MrbError::InvalidString => write!(f, "Invalid string (contains null bytes)"),
            MrbError::RubyException(msg) => write!(f, "Ruby exception: {}", msg),
        }
    }
}

/// Calls `method` on `receiver` with `args` and no block, as `mrb_funcall` does.
///
/// # Safety
/// `state` must be a live mruby state, used on the thread that runs it.
pub unsafe fn call_method(
    state: *mut mrb_state,
    receiver: &mut mrb_value,
    method: &CStr,
    args: &mut [mrb_value],
) -> mrb_value {
    let mut block = make_nil_value();
    let mut out = make_nil_value();
    unsafe {
        let mid = mrb_intern_cstr(state, method.as_ptr().cast_mut().cast());
        mrb_funcall_with_block(
            &mut out,
            state,
            receiver,
            mid,
            args.len() as i32,
            args.as_mut_ptr(),
            &mut block,
        );
    }
    out
}

/// Runs `cmd` as Ruby source through `eval` on the top-level object of the script Ruby state and returns the result; `VmNotReady` before that state exists, `InvalidString` when `cmd` holds a NUL, `RubyException` with `Class: message` when it raises (the exception is cleared).
///
/// # Safety notes
/// Must only be called on the thread that runs the mruby VM (the scene update thread); the VM is not thread-safe.
pub fn eval(cmd: &str) -> Result<mrb_value, MrbError> {
    let state = get_mrb_state().ok_or(MrbError::VmNotReady)?;
    let as_cstring = CString::new(cmd).map_err(|_| MrbError::InvalidString)?;

    // SAFETY: `state` is the active mruby VM and `as_cstring` is NUL-terminated.
    unsafe {
        let mut source = make_nil_value();
        mrb_str_new_cstr(&mut source, state, as_cstring.as_ptr().cast_mut().cast());
        let mut top = make_nil_value();
        mrb_top_self(&mut top, state);
        let val = call_method(state, &mut top, c"eval", &mut [source]);
        if !(*state).exc.is_null() {
            let exc_msg = get_exception_message(state);
            (*state).exc = null_mut();
            return Err(MrbError::RubyException(exc_msg));
        }
        Ok(val)
    }
}

/// `code` as a single-quoted Ruby string literal, with backslashes and single quotes escaped.
pub fn ruby_single_quoted(code: &str) -> String {
    format!("'{}'", code.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// The proxy of the built-in NAMS script, as a Ruby expression.
///
/// The game clears `$script<id>` in `MrubyImpl::dtor` for whatever script is current at that
/// moment, not for the one being destroyed, so another script reloading while ours is current
/// wipes our global although our script still runs. `ScriptProxy.new(id)` finds the live script
/// by its id and sets the global again; it raises "no ScriptMixin" when the script is really gone.
pub fn nams_script_proxy() -> String {
    format!("($script{NAMS_SCRIPT_ID:x} || ScriptProxy.new({NAMS_SCRIPT_ID}))")
}

/// Ruby source that runs `cmd` with `instance_eval` on the proxy of the built-in NAMS script, reported as file `nams`, line 1.
pub fn as_script(cmd: &str) -> String {
    format!(
        "{}.instance_eval({}, \"nams\", 1)",
        nams_script_proxy(),
        ruby_single_quoted(cmd)
    )
}

/// Runs `cmd` with `instance_eval` on the proxy of the built-in NAMS script and returns the result; fails as `eval` does.
///
/// # Safety notes
/// Must only be called on the thread that runs the mruby VM (the scene update thread); the VM is not thread-safe.
pub fn eval_as_script(cmd: &str) -> Result<mrb_value, MrbError> {
    eval(&as_script(cmd))
}

/// Calls `method` on `obj` with `args` and no block in the script Ruby state and returns the result; `VmNotReady` before that state exists, `RubyException` with `Class: message` when it raises (the exception is cleared).
pub fn funcall(obj: &mrb_value, method: &CStr, args: &[mrb_value]) -> Result<mrb_value, MrbError> {
    let state = get_mrb_state().ok_or(MrbError::VmNotReady)?;

    // SAFETY: `state` is the active mruby VM and `obj` / `args` are valid `mrb_value`s.
    unsafe {
        let mut receiver = read(obj);
        let mut argv: Vec<mrb_value> = args.iter().map(|arg| read(arg)).collect();
        let val = call_method(state, &mut receiver, method, &mut argv);
        if !(*state).exc.is_null() {
            let exc_msg = get_exception_message(state);
            (*state).exc = null_mut();
            return Err(MrbError::RubyException(exc_msg));
        }
        Ok(val)
    }
}
