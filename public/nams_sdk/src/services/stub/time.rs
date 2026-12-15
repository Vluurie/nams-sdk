use std::mem::size_of;

use super::super::{FpsApi, TimeApi};

extern "C" fn set_timescale(_: f32) {}
extern "C" fn get_timescale() -> f32 {
    1.0
}
extern "C" fn is_deterministic() -> bool {
    false
}

pub(in crate::services) static TIME: TimeApi = TimeApi {
    size: size_of::<TimeApi>() as u32,
    set_timescale,
    get_timescale,
    is_deterministic,
};

extern "C" fn set_target_fps(_: f32) {}
extern "C" fn get_target_fps() -> f32 {
    60.0
}
extern "C" fn is_uncapped() -> bool {
    false
}

pub(in crate::services) static FPS: FpsApi = FpsApi {
    size: size_of::<FpsApi>() as u32,
    set_target_fps,
    get_target_fps,
    is_uncapped,
};
