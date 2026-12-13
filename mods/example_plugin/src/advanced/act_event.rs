//! Custom act events, entity spawn notifications, and plugin-to-plugin messaging.
//!
//! How to use it:
//! - Act events are prioritized requests from a world object asking the player to react (such as
//!   a grab or interaction). Each frame the act-event manager selects at most one queued request
//!   (lowest type number wins, ties go to the nearest entity) and runs its handler on the main
//!   thread.
//! - Publish a `CustomActEvent` via `inventory::submit!` with an unused numeric type id.
//! - Wire `options.set_on_entity_spawned(advanced::act_event::on_entity_spawned)` in
//!   `plugin_config!` to observe every entity spawn.
//! - Use `host_services().messaging.dispatch(...)` to send custom binary messages to a specific
//!   plugin by name (`Some("plugin_name")`) or broadcast to every plugin (`None`).

use nams_sdk::services::host_services;
use nierbindings::bindings::app::Enums::eObj;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::gameext::act_event::CustomActEvent;
use nierbindings::inventory;

/// Application-defined message ids shared between sender and receiver plugins.
const ICE_CREAM: u32 = 0x1CE;
const ACT_EVENT_STARTED: u32 = 0xAC7;

/// Custom act event registered under type id `9` (an unused slot outside built-in act events).
pub const EXAMPLE_ACT_EVENT: CustomActEvent = CustomActEvent::new(9, act_event_started);

// Auto-registers `EXAMPLE_ACT_EVENT` into the shared act-event table when this DLL loads.
inventory::submit! { EXAMPLE_ACT_EVENT }

/// Runs on the main thread when the act-event manager picks `EXAMPLE_ACT_EVENT` for `source`.
fn act_event_started(source: EntityHandle) {
    // Forward the triggering entity handle to another plugin listening with `host_services().messaging.register_listener`.
    host_services().messaging.dispatch(
        ACT_EVENT_STARTED,
        &source.handle.to_le_bytes(),
        Some("yorha_protocol"),
    );
}

/// Runs whenever an entity spawns (wired via `options.set_on_entity_spawned(...)`).
pub fn on_entity_spawned(_entity: EntityHandle, _object: eObj) {
    // Example of dispatching a short binary payload to a named plugin.
    host_services()
        .messaging
        .dispatch(ICE_CREAM, b"ice cream", Some("yorha_protocol"));
}
