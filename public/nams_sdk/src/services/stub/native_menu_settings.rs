use std::mem::size_of;

use super::super::{NativeMenuSettingsApi, SettingsPageDesc, SettingsRowDesc};

extern "C" fn create_settings_page(_: *const u8, _: usize, _: *const SettingsPageDesc) -> u32 {
    0
}
extern "C" fn add_settings_row(
    _: *const u8,
    _: usize,
    _: u32,
    _: *const SettingsRowDesc,
) -> bool {
    false
}
extern "C" fn show_settings_page(_: *const u8, _: usize, _: u32, _: u32) -> bool {
    false
}

pub(in crate::services) static NATIVE_MENU_SETTINGS: NativeMenuSettingsApi =
    NativeMenuSettingsApi {
        size: size_of::<NativeMenuSettingsApi>() as u32,
        create_page: create_settings_page,
        add_row: add_settings_row,
        show_page: show_settings_page,
    };
