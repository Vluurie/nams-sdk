use std::mem::size_of;

use super::super::CustomFstApi;

extern "C" fn fst_register(_: *const u8, _: usize) -> u64 {
    0
}
extern "C" fn fst_unregister(_: u64) -> bool {
    false
}
extern "C" fn fst_create_slot() -> u64 {
    0
}
extern "C" fn fst_set_slot_path(_: u64, _: *const u8, _: usize) -> u64 {
    0
}
extern "C" fn fst_clear_slot(_: u64) -> bool {
    false
}

pub(in crate::services) static CUSTOM_FST: CustomFstApi = CustomFstApi {
    size: size_of::<CustomFstApi>() as u32,
    register: fst_register,
    unregister: fst_unregister,
    create_slot: fst_create_slot,
    set_slot_path: fst_set_slot_path,
    clear_slot: fst_clear_slot,
};
