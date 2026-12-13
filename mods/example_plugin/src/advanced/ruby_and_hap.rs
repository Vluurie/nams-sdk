//! Exposing custom Rust functions to HAP commands and embedded mruby scripts, with lock-free
//! multi-field state shared across callbacks via `ArcSwapOption`.
//!
//! How to use it:
//! - Declare a HAP command with `hap_command!(ReceiverType, CommandName, fn ...(target) { ... })`
//!   and register it inside `set_on_init` via `host_services().hap_commands.register(...)`.
//! - Expose Rust functions to Ruby scripts with `host_services().script.register_module_function`,
//!   specifying the Ruby module name, method name, fixed argument count, and closure returning a
//!   `ScriptReturn` value.
//! - Share multi-field state between scene callbacks and Ruby/worker callbacks with
//!   `nams_sdk::arc_swap::ArcSwapOption` + `.rcu(...)`, never `Mutex` / `RwLock` / `OnceLock`.

use std::sync::Arc;

use nams_sdk::abi::mod_info;
use nams_sdk::arc_swap::ArcSwapOption;
use nams_sdk::services::{ScriptReturn, host_services};
use nams_sdk::tracing::info;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::gameext::ControlledBehaviorRef;
use nierbindings::gameext::threads::Scene;
use nierbindings::hap_command;

#[derive(Clone, Copy)]
struct SharedSnapshot {
    pos: [f32; 3],
    frames: u64,
}

static SNAPSHOT: ArcSwapOption<SharedSnapshot> = ArcSwapOption::const_empty();

// Defines the HAP command `exampleHello` on `Pl0000` receivers.
// Once registered below, HAP scripts and command actions can invoke it on the player.
hap_command!(Pl0000, exampleHello, fn example_hello(player: &mut Pl0000) {
    info!("exampleHello at {:?}", player.get_pos());
});

/// Samples the controlled actor after `vPostUpdate` without holding any lock.
pub fn on_after_behavior_post_update(scene: &mut Scene) {
    let Some(actor) = ControlledBehaviorRef::get(scene) else {
        SNAPSHOT.store(None);
        return;
    };
    let pos = actor.position();
    let xyz = [pos.x, pos.y, pos.z];
    if !xyz.iter().all(|v| v.is_finite()) {
        return;
    }
    SNAPSHOT.rcu(|prev| {
        let frames = prev.as_deref().map_or(1, |s| s.frames.saturating_add(1));
        Some(Arc::new(SharedSnapshot { pos: xyz, frames }))
    });
}

/// Clears shared snapshot state on scene cleanup or shutdown.
pub fn clear_snapshot() {
    SNAPSHOT.store(None);
}

/// Registers the custom HAP command and mruby module functions during `set_on_init`.
pub fn register() {
    // Make `exampleHello` callable from HAP command actions and scripts targeting `Pl0000`.
    host_services().hap_commands.register(exampleHello);

    // Expose `Nams.example_ice_cream(flavour)` (1 argument) to embedded mruby scripts.
    host_services()
        .script
        .register_module_function("Nams", "example_ice_cream", 1, |args| {
            let flavour = args.first().and_then(|v| v.as_str()).unwrap_or("classic");
            ScriptReturn::Text(format!("{flavour} ice cream from example_plugin"))
        });

    // Expose `Nams.example_snapshot()` (0 arguments) reading the lock-free `ArcSwapOption` state.
    host_services()
        .script
        .register_module_function("Nams", "example_snapshot", 0, |_| {
            let Some(snap) = SNAPSHOT.load_full() else {
                return ScriptReturn::Nil;
            };
            let [x, y, z] = snap.pos;
            ScriptReturn::Text(format!("{x:.1},{y:.1},{z:.1} (frame {})", snap.frames))
        });

    // Expose `Nams.example_mod_dirs()` (0 arguments) returning `"<mod_dir>|<config_dir>"` to Ruby.
    host_services()
        .script
        .register_module_function("Nams", "example_mod_dirs", 0, |_| {
            let text = mod_info()
                .map(|info| {
                    format!(
                        "{}|{}",
                        info.mod_dir()
                            .map(|p| p.to_string_lossy())
                            .unwrap_or_default(),
                        info.config_dir()
                            .map(|p| p.to_string_lossy())
                            .unwrap_or_default()
                    )
                })
                .unwrap_or_default();
            ScriptReturn::Text(text)
        });
}
