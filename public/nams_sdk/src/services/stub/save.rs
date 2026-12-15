use std::mem::size_of;

use super::super::{SaveApi, SaveProfileError};

extern "C" fn save_write(_: i32, _: *const u8, _: usize, _: u16, _: *const u8, _: usize) -> bool {
    false
}
extern "C" fn save_read(_: i32, _: *const u8, _: usize, _: u16, _: *mut u8, _: usize) -> usize {
    usize::MAX
}
extern "C" fn save_delete(_: i32, _: *const u8, _: usize) -> bool {
    false
}
extern "C" fn save_set_profile(_: *const u8, _: usize) -> u32 {
    SaveProfileError::Unsupported as u32
}
extern "C" fn save_current_profile(_: *mut u8, _: usize) -> usize {
    usize::MAX
}

pub(in crate::services) static SAVE: SaveApi = SaveApi {
    size: size_of::<SaveApi>() as u32,
    write: save_write,
    read: save_read,
    delete: save_delete,
    set_profile: save_set_profile,
    current_profile: save_current_profile,
};
