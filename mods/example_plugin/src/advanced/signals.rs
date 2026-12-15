//! Real-world examples for `host_services().signals`: reacting to a specific quest completing,
//! main-menu pauses, unlocked endings, native HAP hacking signals, and custom cross-plugin topics.
//!
//! How to use it:
//! - `bus.on(TOPIC, |ev| ...)` subscribes to any built-in topic from `nams_sdk::signals`.
//! - `bus.on_hap_signal("NAME", |ev| ...)` subscribes to a native HAP signal (`HAP_SIGNAL` for all).
//! - `bus.on_topic` / `bus.emit_topic` send lightweight custom events between plugins.
//! - Keep the returned `SignalHandle` and call `bus.unsubscribe(handle)` if you want to stop listening.

use std::str::from_utf8;

use nams_sdk::entities::Enemy;
use nams_sdk::services::host_services;
use nams_sdk::signals::{
    ENDING_UNLOCKED, PAUSE_CHANGED, PAUSE_KIND_MAIN_MENU, QUEST_STATE_CHANGED,
};
use nams_sdk::tracing::info;
use nierbindings::bindings::app::QuestManager::{QuestID, QuestStateValue};
use nierbindings::bindings::hap::Puid;

/// Registers signal listeners during `set_on_init`.
pub fn register() {
    let bus = host_services().signals;

    // React when the Resistance Camp side quest "Camp Development" finishes.
    bus.on(QUEST_STATE_CHANGED, |ev| {
        if ev.changed()
            && ev.quest_id == u32::from(QuestID::Camp_Development)
            && ev.state == u32::from(QuestStateValue::QUEST_STATE_DONE)
        {
            info!("Camp Development completed ({})", ev.raw_state());
            bus.emit_topic("example_plugin.quest_done", b"Camp_Development");
        }
    });

    // React when the player opens or closes the main pause menu.
    bus.on(PAUSE_CHANGED, |ev| {
        if ev.kind == PAUSE_KIND_MAIN_MENU {
            info!("main menu paused={}", ev.paused());
        }
    });

    // React when any ending (A-Z) is unlocked on the current save.
    bus.on(ENDING_UNLOCKED, |ev| {
        info!("Ending {} unlocked (new={})", ev.letter(), ev.is_new());
    });

    // React to a native HAP signal whenever a hacking target is cleared, and resolve it via Puid.
    bus.on_hap_signal("ON_HACKING_CLEAR", |ev| {
        let Some(puid) = Puid::layout(ev.puid_id) else {
            return;
        };
        if let Some(beh) = puid.behavior() {
            let pos = beh.get_pos();
            if let Some(enemy) = beh.downcast::<Enemy>() {
                info!(
                    "hacked enemy {:?} at ({:.1}, {:.1}, {:.1}), hp={}/{}",
                    beh.objID,
                    pos.x,
                    pos.y,
                    pos.z,
                    enemy.health(),
                    enemy.max_health()
                );
            } else {
                info!(
                    "hacked {:?} at ({:.1}, {:.1}, {:.1}) (puid=0x{:x})",
                    beh.objID, pos.x, pos.y, pos.z, ev.puid_id
                );
            }
        }
        // You can also run any HAP command directly on the resolved Puid:
        // puid.call_command("Behavior.clearHackingStageLabel", "");
    });

    // Listen for custom topics emitted by this or another plugin.
    bus.on_topic("example_plugin.quest_done", |envelope| {
        let quest = from_utf8(envelope.payload_bytes()).unwrap_or("");
        info!("received custom signal {}: {}", envelope.topic(), quest);
    });
}
