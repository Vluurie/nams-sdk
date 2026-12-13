//! Custom HAP action class parsed from HAP packages and executed in the HAP graph.
//!
//! How to use it:
//! - Declare a `#[repr(C)]` struct with `#[derive(CustomAction)]` and `#[action(name = "...")]`.
//!   The action name's CRC matches the `<code>` field of actions loaded from HAP packages (or
//!   `[[hap_overlay]]` / `[[hap_patch]]` blocks).
//! - Put a built-in action base (such as `EntityLayoutAction` or `Action`) first with `#[base]`.
//! - Tag custom action properties with `#[field("prop_name", default = ...)]` so they are parsed
//!   automatically when a HAP package loads.
//! - Register the class once inside `set_on_init` using `custom_action::register::<T>(load)`.

use nams_sdk::tracing::info;
use nierbindings::bindings::hap::EntityLayoutAction;
use nierbindings::gameext::custom_action::{self, CustomAction, Tick};
use nierbindings::gameext::threads::PluginLoad;

/// Custom HAP action extending `EntityLayoutAction` with one integer property (`count`).
#[derive(CustomAction)]
#[action(name = "ExampleAction")]
#[repr(C)]
pub struct ExampleAction {
    /// Embedded base action layout; must always be the first field in a `#[repr(C)]` struct.
    #[base]
    base: EntityLayoutAction,
    /// Parsed from the `count` property when the HAP package loads; defaults to `1` if absent.
    #[field("count", default = 1)]
    count: i32,
}

impl CustomAction for ExampleAction {
    /// Called by the HAP runtime when this action activates.
    fn on_execute(&mut self, _tick: &mut Tick<'_, '_>) {
        info!("ExampleAction: count = {}", self.count);
    }
}

/// Registers `ExampleAction` in the HAP action class table during plugin initialization.
pub fn register(load: &mut PluginLoad) {
    custom_action::register::<ExampleAction>(load);
}
