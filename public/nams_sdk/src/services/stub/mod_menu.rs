use std::mem::size_of;

use super::super::{ModMenuApi, ModMenuCardDesc};

extern "C" fn add_card(_: *const u8, _: usize, _: *const ModMenuCardDesc) -> bool {
    false
}

pub(in crate::services) static MOD_MENU: ModMenuApi = ModMenuApi {
    size: size_of::<ModMenuApi>() as u32,
    add: add_card,
};
