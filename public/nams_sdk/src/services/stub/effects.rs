use std::mem::size_of;

use super::super::EffectsApi;

extern "C" fn flag(_: *const u8, _: usize) -> bool {
    false
}
extern "C" fn number(_: *const u8, _: usize, base: f32) -> f32 {
    base
}
extern "C" fn resource(_: *const u8, _: usize, _: *mut i32) -> bool {
    false
}
extern "C" fn resource_max(_: *const u8, _: usize, _: *mut i64) -> bool {
    false
}
extern "C" fn add_resource(_: *const u8, _: usize, _: f64) -> bool {
    false
}
extern "C" fn set_resource(_: *const u8, _: usize, _: f64) -> bool {
    false
}

pub(in crate::services) static EFFECTS: EffectsApi = EffectsApi {
    size: size_of::<EffectsApi>() as u32,
    flag,
    number,
    resource,
    resource_max,
    add_resource,
    set_resource,
};
