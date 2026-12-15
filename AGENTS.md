# Working in this repository as an AI agent

This repository is what a NieR:Automata mod for NAMS is built against. The person you work for
may not write code. Ask what they want to see happen in the game, then pick the smallest kind of
mod that does it.

## 1. Pick the kind of mod first

| They want | Kind | Read |
| --- | --- | --- |
| data/asset additions or overrides (items, weapons, outfits, quests, audio, camera, lighting, UI) | data only: TOML + files (hot-reloads on save) | `public/docs/content/README.md` |
| quick gameplay/UI scripts without compiling Rust | standalone mruby script (`nams/scripts/*.rb` or `[[mod_script]]`) | `public/docs/content/49_mruby_scripts.md` |
| quest logic, spawns, areas, cutscenes | HAP package | `public/docs/hap/README.md` |
| custom rendering/overlays, behaviors, player states, custom HAP actions, persistent saves, or low-level gameplay hooks | Rust plugin (`cdylib`) | `README.md`, then section 3 below |

Prefer data or a standalone mruby script over a Rust plugin when they cover the goal.

## 2. Where everything is

**Start in `public/docs/reference/README.md` and `nams/nierbindings/src/gameext/`:** most gameplay APIs live in `gameext` rather than `nams_sdk`.

| Path | What |
| --- | --- |
| `README.md` | concepts, tutorials, runtime rules, and troubleshooting |
| `public/docs/reference/README.md` | generated index of public functions, types, and macros across `nams_sdk` and `nierbindings::gameext` |
| `public/docs/content/` | content-mod guides; `resources/` holds ID lists and `entity_classes.md` |
| `public/docs/hap/` | HAP system, actions, conditions, areas, and scripts |
| `public/nams_sdk/src/plugin/options/` | every `InitOptions` callback with its doc comment |
| `public/nams_sdk/src/services/` | versioned host services exposed through `host_services()` |
| `public/nams_sdk/src/entities/` | plain-English type aliases mapping concepts to `nierbindings` classes |
| `public/nams_sdk/src/events/` | event types passed to callbacks |
| `nams/nierbindings/src/gameext/` | high-level Rust gameplay APIs grouped by subject |
| `nams/nierbindings/src/bindings/` | generated structs, enums, and function bindings underneath `gameext`; search it, never read it whole |
| `mods/example_plugin/` | working example plugin |

Where a function has a doc comment, rely on it; otherwise read its body instead of guessing from the name. Search `gameext` by subject before writing code by hand.

## 3. Making a plugin

`Cargo.toml` of a plugin next to a clone of this repository:

```toml
[package]
name = "my_plugin"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
nams_sdk = { path = "../nams-sdk/public/nams_sdk" }
nierbindings = { path = "../nams-sdk/nams/nierbindings" }
```

`src/lib.rs`:

```rust
use nams_sdk::plugin_config;
use nams_sdk::tracing::info;
use nierbindings::gameext::threads::PluginLoad;

plugin_config!("my_plugin", |options| {
    options.set_on_init(on_init);
});

fn on_init(_load: &mut PluginLoad) {
    info!("my_plugin loaded");
}
```

Build and install:

1. `cargo build --release` gives `target/release/my_plugin.dll`. The first build is slow.
2. Copy the DLL into `<game folder>/nams/mods/my_mod/` next to a `mod.toml`:

   ```toml
   id = "my_mod"
   display_name = "My Mod"
   version = "1.0.0"
   plugin = "my_plugin.dll"
   ```

3. The game must be closed while the DLL is copied; it is locked while the game runs.
4. Launch through NAMS (with `nams.dll` via Steam/YP Launcher, or `NAMS.exe`). `logs/nams.log` (under `<install folder>/nams/` with `nams.dll`, or next to `NAMS.exe`) shows `[NAMS] Mod 'my_mod' 1.0.0: loaded plugin 'my_plugin' 0.1.0`, and
   `logs/my_plugin.log` holds the plugin's own lines. Read both after every run before you
   tell the person it works.

## 4. Which API for which wish

| Wish                                                                      | Use                                                                                                                                                                                                                                                            |
| ------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| run once at start                                                         | `set_on_init`                                                                                                                                                                                                                                                  |
| run every frame                                                           | `set_pre_update`, `set_on_post_behavior_update`, or `set_on_after_behavior_post_update` (all take `&mut Scene`)                                                                                                                                                |
| react to an object appearing or going away                                | `set_on_entity_spawned`, `set_on_before_terminate`                                                                                                                                                                                                             |
| react to hits, applied damage, or death                                   | `set_on_hit_received`, `set_on_damage_dealt`, `set_on_death`                                                                                                                                                                                                   |
| change the damage a player or an enemy takes before HP drops              | `set_on_player_damage`, `set_on_enemy_damage`                                                                                                                                                                                                                  |
| react to steps and the floor they land on                                 | `set_on_footstep`                                                                                                                                                                                                                                              |
| react to items, experience, equipment                                     | `set_on_item_used`, `set_on_item_drop_gotten`, `set_on_player_exp`, `set_on_weapon_equipped`, `set_on_accessory_equipped`                                                                                                                                      |
| bind hotkeys, intercept window messages, or read/change input             | `set_on_message` (`WndprocEvent`), `set_on_input`, `set_on_character_input`, `nierbindings::gameext::input`                                                                                                                                                    |
| change the camera or add freecam                                          | `set_on_camera_tick`, `set_on_camera_tick_after`, `nierbindings::gameext::camera` (or `[player_camera_settings]` TOML)                                                                                                                                         |
| draw inside the frame                                                     | `host_services().render.add_pass(...)`                                                                                                                                                                                                                         |
| draw an in-game overlay                                                   | `set_on_after_present_draw` plus `set_on_message` for input                                                                                                                                                                                                    |
| inspect or replace a shader                                               | `set_on_shader_create`                                                                                                                                                                                                                                         |
| keep data in a save slot or isolate save profiles                         | `set_on_save_write`, `set_on_save_loaded`, `host_services().save`                                                                                                                                                                                              |
| intercept shop, item, currency, experience, or hit registration           | `set_on_shop_transaction`, `set_on_shop_can_transact`, `set_on_item_acquire`, `set_on_money_change`, `set_on_exp_modify`, `set_on_can_damage`                                                                                                                 |
| subscribe to progression, lifecycle, or native HAP signals                | `host_services().signals`                                                                                                                                                                                                                                      |
| show text on the HUD or build native UI widgets                           | `host_services().text`, `host_services().ui`                                                                                                                                                                                                                   |
| live-adjustable settings in Options or Mod Menu                           | `host_services().native_menu_settings.add(...)`, `host_services().mod_menu.add(...)`                                                                                                                                                                           |
| talk to another plugin                                                    | `host_services().messaging`                                                                                                                                                                                                                                    |
| give HAP scripts a new Ruby method                                        | `host_services().script.register_module_function`                                                                                                                                                                                                              |
| give HAP a new command on an object                                       | `hap_command!`                                                                                                                                                                                                                                                 |
| a new kind of HAP action                                                  | `CustomAction`                                                                                                                                                                                                                                                 |
| an enemy or object with its own logic                                     | `#[derive(CustomBehavior)]` plus an entity file                                                                                                                                                                                                                |
| a player state of your own                                                | `PlayerState`                                                                                                                                                                                                                                                  |
| hook a raw bound function when nothing above fits                         | `.proxy(..)` on a resolved binding (deprecated and unsupported: breaks on NAMS updates and collides with NAMS or other plugins; request a host callback instead)                                                                                               |

See `public/nams_sdk/src/plugin/options/` for all callbacks, `public/nams_sdk/src/services/` for all
host services, `public/nams_sdk/src/entities/` and
`public/docs/content/resources/entity_classes.md` for entity aliases, and
`public/docs/reference/README.md` for `nierbindings::gameext`.

## 5. Rules that are easy to get wrong

- **Tokens and `thread_local!`.** Pass the callback's token down; do not construct one yourself.
  `Scene` runs one task at a time across multiple OS worker threads, so never store cross-callback
  or re-entrancy state in `thread_local!` — use atomics or `ArcSwap`, and queue work from
  background threads with `host_services().tasks.add_task(...)`.
- **Handles, not references.** Keep an `EntityHandle` across frames and resolve it each time
  (`get_behavior` / `get_behavior_mut`). References to live objects and borrowed callback payloads
  are valid only during the callback; never create overlapping `&mut` borrows.
- **Casts.** Use `get_behavior::<T>()`, `get_behavior_mut::<T>()`, or `downcast::<T>()`. Never cast
  pointers by hand.
- **`BOOL` and enums.** `BOOL` is 4 bytes (`.get()`, `BOOL::TRUE`/`FALSE`/`from`). Enums are
  newtypes (`u32::from(e)`, `unsafe { E::new_unchecked(raw) }`).
- **Wrappers before raw calls.** Follow deprecation warnings to their `gameext` wrapper.
- **No locks (`Mutex`, `RwLock`, `OnceLock`, `LazyLock`).** Callbacks run across threads and can
  re-enter a plugin; locks stall frames or deadlock. Use atomics and `nams_sdk::arc_swap`. Never
  block or do slow I/O inside callbacks.
- **No memory scanning or forged hooks.** Never scan memory or hardcode offsets. Direct `.proxy(..)`
  hooks are unsupported in public plugins; use `InitOptions` callbacks and `gameext` APIs.
- **Post-update pod overrides.** Apply pod position changes in `set_on_after_behavior_post_update`
  via `pod.move_to(pos)` (or `set_pos` + `update_physics`).
- **No panics.** A panic in plugin code ends the process. No `unwrap()`, `expect()`, or unchecked
  indexing on runtime data.
- **Saves.** Store plugin data via `host_services().save`, never directly in game save structs.
- **Generated files.** Never edit anything under `nams/nierbindings/src/bindings/`.

## 6. When you are stuck

- A name does not exist: search `gameext` for the subject, then `bindings/` for the game's own
  name. Do not invent a function, field or offset.
- The plugin does not load or nothing happens: `README.md`, "Troubleshooting", lists the log
  lines for each case.
- You are not sure what a game function does: say so to the person instead of guessing. A wrong
  call into the game corrupts play without an error message.
