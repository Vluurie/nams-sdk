//! Example NAMS plugin showing small to advanced mod features in one buildable crate.
//!
//! Browse by difficulty:
//! - [`basic`]: starter plugin setup, player/inventory helpers, combat tweaks, options menu & save data.
//! - [`world`]: non-blocking entity spawning, camera raycasting, freecam, runtime lights, and particles.
//! - [`advanced`]: custom behavior classes, custom HAP actions, custom player states, custom UI
//!   from `.uid.xml`, act events, HAP commands, typed/HAP signals, lock-free shared state with
//!   Ruby script functions, and cross-plugin messaging.
//! - Entity aliases: `nams_sdk::entities` maps everyday names (`Player`, `Pod`, `Enemy`, `Npc`,
//!   `EmilShop`, `Animal`, `Weapon`, `Bullet`, `WorldItem`, `Camera`, ...) to `nierbindings` classes.
//!
//! Plugin rules (required for stability):
//! - Never use `Mutex`, `RwLock`, `OnceLock`, or `LazyLock` for shared plugin state; callbacks
//!   run across threads and can re-enter, so a held lock can stall or deadlock the process. Use
//!   atomics for scalars and `nams_sdk::arc_swap::{ArcSwap, ArcSwapOption}` with `.rcu(...)` for
//!   multi-field structs.
//! - Never block, sleep, or do slow I/O inside frame, render, audio, input, or worker callbacks.
//! - Never use `ReadProcessMemory`, byte/signature scanning, hardcoded offsets, or raw hooks when
//!   an `InitOptions` callback or `nierbindings::gameext` API exists.
//! - Store `EntityHandle` across frames (never `&mut` references) and never panic unless for debugging purposes.
//!
//! Only the [`advanced`] items are wired into `plugin_config!` below by default so the plugin
//! stays non-intrusive out of the box. Copy any callback from [`basic`] or [`world`] into
//! `plugin_config!` (or into your own plugin crate) to try it live.

#![allow(linker_messages)]

use nams_sdk::plugin_config;
use nams_sdk::tracing::info;
use nierbindings::gameext::threads::PluginLoad;

use crate::advanced::{act_event, custom_action, custom_dash, ruby_and_hap, signals, text_input};

pub mod advanced;
#[allow(dead_code)]
pub mod basic;
#[allow(dead_code)]
pub mod world;

// Every NAMS plugin declares its unique name and registers lifecycle/event callbacks here.
// NAMS resolves this entry point automatically when the DLL loads.
plugin_config!("example_plugin", |options| {
    options.set_on_init(init);
    options.set_pre_update(text_input::on_pre_update);
    options.set_on_message(text_input::on_message);
    options.set_on_input(text_input::on_input);
    options.set_on_character_input(text_input::on_character_input);
    options.set_on_animation_state(custom_dash::on_animation_state);
    options.set_on_entity_spawned(act_event::on_entity_spawned);
    options.set_on_after_behavior_post_update(ruby_and_hap::on_after_behavior_post_update);
    options.set_on_scene_cleanup(|_| ruby_and_hap::clear_snapshot());
    options.set_on_shutdown(|| {
        text_input::close();
        ruby_and_hap::clear_snapshot();
    });

    // Example: try a beginner module by uncommenting its callbacks here (note: each option slot
    // takes one handler per plugin, so combine logic inside your own handler if you need both):
    // options.set_pre_update(basic::hello_world::on_pre_update);
    // options.set_on_player_damage(basic::combat_tweaks::on_player_damage);
    // options.set_on_enemy_damage(basic::combat_tweaks::on_enemy_damage);
    // options.set_on_death(basic::combat_tweaks::on_death);
});

fn init(load: &mut PluginLoad) {
    ruby_and_hap::register();
    custom_action::register(load);
    custom_dash::register();
    signals::register();
    text_input::register();
    info!("example_plugin ready");
}
