use std::mem::size_of;

use super::super::HapCommandsApi;

extern "C" fn register_hap_command(
    _: *const u8,
    _: usize,
    _: *const u8,
    _: usize,
    _: *const (),
) -> bool {
    false
}

pub(in crate::services) static HAP_COMMANDS: HapCommandsApi = HapCommandsApi {
    size: size_of::<HapCommandsApi>() as u32,
    register_fn: register_hap_command,
};
