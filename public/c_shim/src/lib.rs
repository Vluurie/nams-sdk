#![deny(unsafe_op_in_unsafe_fn)]

mod bridge;
mod callbacks;
mod constants;
mod loader;
mod sdk_api;

use loader::init_module;
use nams_sdk::plugin_config;

pub use bridge::{NamsBridge, NamsFileEvent};
pub use callbacks::NamsModuleCallbacks;
pub use constants::*;
pub use loader::NamsModuleInitFn;
pub use sdk_api::*;

plugin_config!("nams_c_shim", |options| {
    init_module(options);
});
