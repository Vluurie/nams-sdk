use std::mem::size_of;

use super::super::TextApi;

extern "C" fn register_tmd(_: *const u8, _: usize, _: *const u8, _: usize) {}
extern "C" fn show_log(_: *const u8, _: usize, _: f32, _: u32) {}
extern "C" fn register_mcd_text(_: *const u8, _: usize, _: *const u8, _: usize, _: u32) {}

pub(in crate::services) static TEXT: TextApi = TextApi {
    size: size_of::<TextApi>() as u32,
    register_tmd,
    show_log,
    register_mcd_text,
};
