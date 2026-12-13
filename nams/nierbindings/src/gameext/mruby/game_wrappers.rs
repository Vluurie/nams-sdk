use std::mem::transmute;

use crate::bindings::hap::PromptType;

use super::eval::{MrbError, eval, eval_as_script};
use super::mrb_vtype;

fn escape_ruby_string(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('#', "\\#")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\0', "")
}

/// Runs the script command `sysmess_ex("text")` on the proxy of the built-in NAMS script, with backslashes, quotes and line breaks in `text` escaped and NUL bytes dropped; fails as `eval` does.
pub fn sysmess_ex(text: &str) -> Result<(), MrbError> {
    eval_as_script(&format!("sysmess_ex(\"{}\")", escape_ruby_string(text))).map(|_| ())
}

/// Runs the script command `fadein(time)` on the top-level Ruby object; fails as `eval` does.
pub fn fadein(time: i32) -> Result<(), MrbError> {
    eval(&format!("fadein({})", time)).map(|_| ())
}

/// Runs the script command `fadeout(time)` on the top-level Ruby object; fails as `eval` does.
pub fn fadeout(time: i32) -> Result<(), MrbError> {
    eval(&format!("fadeout({})", time)).map(|_| ())
}

/// Runs the script command `whitein(time)` on the top-level Ruby object; fails as `eval` does.
pub fn whitein(time: i32) -> Result<(), MrbError> {
    eval(&format!("whitein({})", time)).map(|_| ())
}

/// Runs the script command `whiteout(time)` on the top-level Ruby object; fails as `eval` does.
pub fn whiteout(time: i32) -> Result<(), MrbError> {
    eval(&format!("whiteout({})", time)).map(|_| ())
}

/// Runs the script command `window_puts(typ, "text")` with `typ` as its number on the top-level Ruby object, with backslashes, quotes and line breaks in `text` escaped and NUL bytes dropped; fails as `eval` does.
pub fn window_puts(typ: PromptType, text: &str) -> Result<(), MrbError> {
    let typ: i32 = unsafe { transmute(typ) };
    eval(&format!(
        "window_puts({}, \"{}\")",
        typ,
        escape_ruby_string(text)
    ))
    .map(|_| ())
}

/// Runs the script command `window_cls(typ)` with `typ` as its number on the top-level Ruby object; fails as `eval` does.
pub fn window_cls(typ: PromptType) -> Result<(), MrbError> {
    let typ: i32 = unsafe { transmute(typ) };
    eval(&format!("window_cls({})", typ)).map(|_| ())
}

/// Runs the script command `window_close(typ)` with `typ` as its number on the top-level Ruby object; fails as `eval` does.
pub fn window_close(typ: PromptType) -> Result<(), MrbError> {
    let typ: i32 = unsafe { transmute(typ) };
    eval(&format!("window_close({})", typ)).map(|_| ())
}

/// Runs the script command `end_talk()` on the top-level Ruby object; fails as `eval` does.
pub fn end_talk() -> Result<(), MrbError> {
    eval("end_talk()").map(|_| ())
}

/// Runs the script command `shop("shop_name")` on the top-level Ruby object, with backslashes, quotes and line breaks escaped and NUL bytes dropped; fails as `eval` does.
pub fn open_shop(shop_name: &str) -> Result<(), MrbError> {
    eval(&format!("shop(\"{}\")", escape_ruby_string(shop_name))).map(|_| ())
}

/// Runs the script command `call_bgm("bgm_name")` on the top-level Ruby object, with backslashes, quotes and line breaks escaped and NUL bytes dropped; fails as `eval` does.
pub fn call_bgm(bgm_name: &str) -> Result<(), MrbError> {
    eval(&format!("call_bgm(\"{}\")", escape_ruby_string(bgm_name))).map(|_| ())
}

/// Runs the script command `clear_scene_state()` on the top-level Ruby object, clearing all active scene states; fails as `eval` does.
pub fn clear_scene_state() -> Result<(), MrbError> {
    eval("clear_scene_state()").map(|_| ())
}

/// Runs the script command `reset_scene_state("scene_state")` on the top-level Ruby object, with backslashes, quotes and line breaks escaped and NUL bytes dropped; fails as `eval` does.
pub fn reset_scene_state(scene_state: &str) -> Result<(), MrbError> {
    eval(&format!(
        "reset_scene_state(\"{}\")",
        escape_ruby_string(scene_state)
    ))
    .map(|_| ())
}

/// Runs the script command `buy(price)` on the proxy of the built-in NAMS script; fails as `eval` does.
pub fn buy(price: i32) -> Result<(), MrbError> {
    eval_as_script(&format!("buy({price})")).map(|_| ())
}

/// Runs the script command `call_se("se_name")` on the top-level Ruby object, with backslashes, quotes and line breaks escaped and NUL bytes dropped; fails as `eval` does.
pub fn call_se(se_name: &str) -> Result<(), MrbError> {
    eval(&format!("call_se(\"{}\")", escape_ruby_string(se_name))).map(|_| ())
}

/// Checks whether `scene_state` is active through `scene_state?("scene_state")` on the top-level Ruby object; returns `InvalidString` if empty or containing characters outside ASCII alphanumeric, `_`, `/`, or `-`, and otherwise fails as `eval` does.
pub fn scene_state_active(scene_state: &str) -> Result<bool, MrbError> {
    if scene_state.is_empty()
        || !scene_state
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'/' | b'-'))
    {
        return Err(MrbError::InvalidString);
    }
    let result = eval(&format!(
        "scene_state?(\"{}\")",
        escape_ruby_string(scene_state)
    ))?;
    Ok(result.tt == mrb_vtype::MRB_TT_TRUE)
}
