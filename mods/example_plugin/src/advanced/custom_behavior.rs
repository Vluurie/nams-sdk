//! Custom entity behavior class defined in Rust.
//!
//! How to use it:
//! - Declare a `#[repr(C)]` struct with `#[derive(CustomBehavior)]` and place a built-in base
//!   class (`BehaviorBa`, `EmBase`, `Behavior`, etc.) as the first field tagged with `#[base]`.
//! - Any fields after `#[base]` store per-instance Rust state initialized automatically on spawn.
//! - `#[derive(CustomBehavior)]` registers the class automatically when the plugin loads; no
//!   manual call inside `on_init` is required.
//! - Bind an entity definition file (for example `entities/entity_baXXXX.toml`) to this class
//!   with `class = "example_crate"` matching the `key` attribute below.
//! - From an `EntityHandle`, downcast back to this struct via
//!   `handle.get_behavior_mut::<Behavior>().and_then(ExampleCrate::instance)`.

use nierbindings::bindings::cModel::Behavior::BehaviorBa::BehaviorBa;
use nierbindings::gameext::custom_behavior::{BehaviorHooks, CustomBehavior};

/// Custom behavior extending `BehaviorBa` with a per-instance tick counter.
#[derive(CustomBehavior)]
#[behavior(key = "example_crate", class = "ExampleCrate")]
#[repr(C)]
pub struct ExampleCrate {
    /// Embedded base class layout; must always be the first field in a `#[repr(C)]` struct.
    #[base]
    base: BehaviorBa,
    /// Per-instance custom state preserved across frames until the entity is destroyed.
    ticks: u32,
}

/// Lifecycle hooks invoked on every live `ExampleCrate` instance.
///
/// Use `EmBaseHooks` or `SetItemHooks` in addition to `BehaviorHooks` when extending `EmBase`
/// or `BehaviorSetItem`.
impl BehaviorHooks for ExampleCrate {
    fn update(&mut self) {
        self.ticks += 1;
    }
}
