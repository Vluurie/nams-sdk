# Working in this repository as an AI agent

This repository is what a NieR:Automata mod for NAMS is built against. The person you work for
may not write code. Ask what they want to see happen in the game, then pick the smallest kind of
mod that does it.

## 1. Pick the kind of mod first

| They want                                                                                                                                                                                                                                                                                                                                                                        | Kind                                                                                                                                                                              | Read                                                            |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| a new item, weapon, outfit, accessory, quest, mail, music track, phase; camera offsets/FOV/pitch; model & texture swaps; changed lighting, sounds, menus, UI or effects; Ruby script patches; objects placed or removed                                                                                                                                                          | data only: TOML files and game files, no code (most kinds hot-reload live on save)                                                                                                | `public/docs/content/README.md`           |
| quick tweaks, native in-game Mod Menu UI (localized switches, sliders, steppers, choices, buttons), gameplay button press/hold/block, camera/FOV/time-scale/enemy-inspector tools, gameplay hooks (frame update, damage/death, items, weapons), `ON_*` event signals, hotkeys, damage scaling, player/inventory/spawning/HUD/outfit/effect/light triggers without compiling Rust | standalone mruby script: drop a single `.rb` into `nams/scripts/` (zero TOML) or package `entities/scripting/*.toml` + `scripts/*.rb` (live hot-reload on save, no Rust compiler) | `public/docs/content/49_mruby_scripts.md` |
| quest logic, enemy spawns, areas, cutscene logic                                                                                                                                                                                                                                                                                                                                 | a HAP package (actions and Ruby scripts)                                                                                                                                          | `public/docs/hap/README.md`                                     |
| custom D3D11/D3D12 overlays, custom shaders/render passes, custom behaviors, player states, custom HAP actions/commands, persistent save data, or direct function hooks                                                                                                                                                                                                          | a plugin: a Rust DLL (versioned ABI + runtime multi-build address resolution)                                                                                                     | `README.md`, then section 3 below                               |

Prefer data or a standalone mruby script (`nams/scripts/*.rb` or `entities/scripting/*.toml`) over a
plugin when they cover the goal. The **YoRHa Protocol Launcher** (a Mod Organizer 2–style mod
manager with NAMS as the VFS) also ships with the optional **YoRHa Protocol** in-game Devkit plugin
(`F1` overlay or external editor window: entity/player/flag/map/file/audio inspectors, 3D gizmo &
raycast placement, collision/hitbox/bone/light/GAD/effect visualizers, Script/Quest/HAP & live mruby
editor, visual UI, motion/animation, particle effect, lighting/shadow/DoF/camera, and texture/render
tools, plus a built-in MCP server), alongside NAMS's automatic elastic memory heaps
(`gameext::hw`: large model/texture mods do not need manual pool-size tuning), versioned ABI
services with runtime multi-build address resolution (2021 + 2026 patches), and live hot-reload for
standalone mruby scripts, most content TOMLs, and texture packs. A plugin is for what data and mruby
scripts cannot express: custom D3D11/D3D12 overlays, shader/render passes, custom behaviors, enemy
AI, player states, custom HAP actions/commands, persistent save data, or direct function hooks.

## 2. Where everything is

**Do not skip `nams/nierbindings/src/gameext/`:** `nierbindings` is not just raw FFI bindings.
Over 95% of the SDK's gameplay API (5,400+ Rust functions across 37 subject modules: player
movement/combat/pod, hit records, enemy AI, spawning, raycasting, camera/frame capture, effects,
lighting, live HAP/quest editing and reload, UI, inventory, progress/saves, mruby) lives in
`nams/nierbindings/src/gameext/` and is indexed by subject in `public/docs/reference/README.md`.
Always check `public/docs/reference/README.md` or `nams/nierbindings/src/gameext/` when looking up
what NAMS can control.

| Path                                         | What                                                                                                                                                                                                                                                                 |
| -------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `README.md`                                  | concepts, capability overview, tutorials, plugin reference, troubleshooting                                                                                                                                                                                          |
| `public/docs/reference/README.md`            | generated index of every public function, type and macro across `nams_sdk` and `nierbindings::gameext`, one page per subject; search here first                                                                                                                      |
| `public/docs/content/` | one page per kind of content; `resources/` holds the id lists                                                                                                                                                                                                        |
| `public/docs/hap/`                           | the HAP system and its most used actions (about 30 of them), plus conditions, areas, scripts                                                                                                                                                                         |
| `public/nams_sdk/src/plugin/options/`        | every callback a plugin can register, with its doc comment                                                                                                                                                                                                           |
| `public/nams_sdk/src/services/`              | the host services: `text`, `custom_fst`, `effects`, `save`, `messaging`, `tasks`, `render`, `script`, `ui`, `time`, `fps`, `hap_commands`, `native_menu_settings`, `mod_menu`                                                                                        |
| `public/nams_sdk/src/entities/`              | plain-English type aliases (`Player`, `Pod`, `Enemy`, `Npc`, `EmilShop`, `Animal`, `Weapon`, `Bullet`, `WorldItem`, `Camera`, ...) mapping concepts to `nierbindings` classes and lookup helpers |
| `public/nams_sdk/src/events/`                | the event types the callbacks receive                                                                                                                                                                                                                                |
| `nams/nierbindings/src/gameext/`             | high-level Rust gameplay APIs across 37 subjects: `player`, `damagesys`, `enemy`, `entity`, `object`, `world`, `camera`, `audio`, `input`, `inventory`, `ui`, `effects`, `light_manager`, `animations`, `physics`, `progress`, `quest`, `hap`, `mruby`, `runtime`, … |
| `nams/nierbindings/src/bindings/`            | generated structs, enums and 1,300+ function bindings underneath `gameext`; huge, search it, never read it whole                                                                                                                                                     |
| `mods/example_plugin/`                       | a plugin that builds in this workspace, split into `src/basic/`, `src/world/`, and `src/advanced/`                                                                                                                                                                   |

Where a function in `gameext` or `nams_sdk` has a doc comment, it states what the function does,
its units and when it does nothing. Some functions have none: read their body, never guess from
the name. Search with the subject as the keyword (`footstep`, `shop`, `vibration`, `ride`) before
writing anything by hand.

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
| run every frame                                                           | `set_pre_update` (before objects update), `set_on_post_behavior_update` (after `vUpdate`, before `vPostUpdate`) or `set_on_after_behavior_post_update` (after `vPostUpdate` including pod follow, before animation managers and camera; all take `&mut Scene`) |
| react to an object appearing or going away                                | `set_on_entity_spawned`, `set_on_before_terminate`                                                                                                                                                                                                             |
| react to hits, final applied damage, death (damage meters, kill counters) | `set_on_hit_received`, `set_on_damage_dealt` (reports final `applied` HP lost, `health_before`, `health_after`, `KILLING_BLOW`), `set_on_death`                                                                                                                |
| change the damage a player or an enemy takes before HP drops              | `set_on_player_damage`, `set_on_enemy_damage` (return the new damage)                                                                                                                                                                                          |
| react to steps and the floor they land on                                 | `set_on_footstep`                                                                                                                                                                                                                                              |
| react to items, experience, equipment                                     | `set_on_item_used`, `set_on_item_drop_gotten`, `set_on_player_exp`, `set_on_weapon_equipped`, `set_on_accessory_equipped`                                                                                                                                      |
| bind hotkeys, intercept window messages, or read/change input             | `set_on_message` (`WndprocEvent` with `prevent_default`), `set_on_input`, `set_on_character_input`, `nierbindings::gameext::input`                                                                                                                             |
| change the camera or add freecam                                          | `set_on_camera_tick`, `set_on_camera_tick_after`, `nierbindings::gameext::camera` (or data-only live-reloading `[player_camera_settings]` TOML)                                                                                                                |
| draw inside the frame                                                     | `host_services().render.add_pass(PassAt::After(FrameStage::…), …)`                                                                                                                                                                                             |
| draw an in-game overlay (ImGui/egui/custom D3D11 or D3D12)                | `set_on_after_present_draw` (`&Present, &BackBufferView`) plus `set_on_message` for input                                                                                                                                                                      |
| inspect or replace a shader                                               | `set_on_shader_create`                                                                                                                                                                                                                                         |
| keep data in the save                                                     | `set_on_save_write`, `set_on_save_loaded`, `host_services().save`                                                                                                                                                                                              |
| show text on the HUD or build native UI widgets                           | `host_services().text`, `host_services().ui`                                                                                                                                                                                                                   |
| live-adjustable settings in Options or Mod Menu                           | `host_services().native_menu_settings.add(...)`, `host_services().mod_menu.add(...)`                                                                                                                                                                           |
| talk to another plugin                                                    | `host_services().messaging`                                                                                                                                                                                                                                    |
| give HAP scripts a new Ruby method                                        | `host_services().script.register_module_function`                                                                                                                                                                                                              |
| give HAP a new command on an object                                       | `hap_command!`                                                                                                                                                                                                                                                 |
| a new kind of HAP action                                                  | `CustomAction`                                                                                                                                                                                                                                                 |
| an enemy or object with its own logic                                     | `#[derive(CustomBehavior)]` plus an entity file                                                                                                                                                                                                                |
| a player state of your own                                                | `PlayerState`                                                                                                                                                                                                                                                  |
| hook a raw bound function when nothing above fits                         | `.proxy(..)` on a resolved binding (deprecated and unsupported: breaks on NAMS updates and collides with NAMS or other plugins; request a host callback instead)                                                                                               |

The full list of callbacks is in `README.md` under "Plugin callbacks", the services under "Host
services", and every gameplay API you call from inside a callback (`player_movement`, `pod_fire`,
`hit_record`, `enemy_ai`, `spawn`, `raycast`, `runtime_lights`, `hap::layouts`, `quest::loader`,
`frame_capture`, `ui`, …) is in `nams/nierbindings/src/gameext/` (indexed in
`public/docs/reference/README.md`).

### Common objects (plain name -> class, `eObj`, and entry point)

Use `nams_sdk::entities` directly (covers `Player`, `Pod`, `PodLaser`, `FlightUnit`, `Enemy` + boss/machine subclasses like `Beauvoir`, `Grun`, `Eve`, `Engels`, `Stubby`, `Npc`, `EmilShop`, `Animal` / `Boar` / `Moose` / `Bird`, `HackableTarget`, `HackingEnemy`, `Weapon`, `Bullet`, `WorldItem`, `DroppedItem`, `Door`, `AutoDoor`, `Ladder`, `MovableBlock`, `Chest`, `AccessPoint`, `Camera`, and `AttackExt`/`DamageExt`/`CollisionExt`/`LockOnExt`/`CatchExt`/`CommandExt`), or see the full table in `public/docs/content/resources/entity_classes.md`.

| Concept | `nams_sdk::entities` | Underlying class | `eObj` ID(s) | How to reach it |
| --- | --- | --- | --- | --- |
| Player (2B, 9S, A2) & AI buddy | `Player` (`FaceAccessory`) | `Pl0000` (`PlFaceMask`) | `pl0000` (2B), `pl0100` (A2), `pl0200` (9S) | `get_player()`, `ControlledBehaviorRef::get(scene)`, `player.buddy()` / `player.buddy_mut()` |
| Companion Pod (042 / 153 / C) & laser | `Pod`, `PodLaser` | `BehaviorFunnel`, `BehaviorPodLaser` | `wp3000`, `wp3001`, `wp3002` | `player.get_pod()` / `player.get_pod_mut()`; call `pod.move_to(pos)` in `set_on_after_behavior_post_update` |
| Flight Unit | `FlightUnit` | `BehaviorFlightUnit` | `pl0010` | `get_all_behaviors_mut::<FlightUnit>()` |
| Enemies & bosses | `Enemy` (`Marx`, `Engels`, `Beauvoir`, `Grun`, `Eve`, `RedGirl`, `KoshiRoshi`, `SphereBoss`, `Stubby`, ...) | `EmBase` (`Em1000`, `Em1100`, `Em3000`, `Em4000`, ...) | `em0000`.., `em1010`, `em1030`, `em1100`..`em8802` | `get_all_behaviors_mut::<Enemy>()` (downcast or filter by `enemy.objID`) |
| Story NPCs & Emil shop | `Npc`, `EmilShop` | `NPC`, `Pl1010` | `pl1000`..`pl2030`, `pl1010` | `get_all_behaviors_mut::<Npc>()` / `get_all_behaviors_mut::<EmilShop>()` |
| Hacking targets & enemies | `HackableTarget`, `SubTowerShield`, `HackingEnemy`, `CreditsEnemy` | `BehaviorHacking`, `Bg6001`, `HackingEnemy`, `EndRollEnemy` | `bg6000`/`bg6001`, `ba2017`/`ba2018` | `get_all_behaviors_mut::<T>()`, `nierbindings::gameext::hacking` |
| Wildlife | `Animal`, `Boar`, `Moose`, `Bird` | `BaAnimal`, `Baa000`, `Baa010`, `Baa020` | `ema000`..`ema020` | `get_all_behaviors_mut::<Animal>()` |
| Pickups, drops, doors, ladders, blocks, chests, camera | `WorldItem`, `DroppedItem`, `Door`, `AutoDoor`, `Ladder`, `MovableBlock`, `Chest`, `AccessPoint`, `Camera` | `BehaviorSetItem`, `BehaviorDropItem`, `BehaviorDoor`, `BehaviorAutoDoor`, `BehaviorLadder`, `BehaviorMovableBlock`, `Ba2014`, `BaAccess`, `cCameraGame` | `ba2014`..`ba2016` | `get_all_behaviors_mut::<T>()`, `world::ladders::LaddersRef`, `camera` |
| Attached behavior extensions | `AttackExt`, `DamageExt`, `CollisionExt`, `LockOnExt`, `CatchExt`, `CommandExt` | `ExAttack`, `ExDamage`, `ExCollision`, `ExLockOn`, `ExCatch`, `ExSendCommand` | - | `behavior.behav_ext_info.get_mut::<LockOnExt>()` |

## 5. Rules that are easy to get wrong

- **Tokens.** Many functions take a token such as `&Scene`, `&mut Scene` or `&Update`. A token
  says which thread and which moment of the frame the call is allowed in. Use the token the
  callback hands you and pass it down. Do not make one yourself.
- **Handles, not references.** Keep an `EntityHandle` across frames and resolve it each time
  (`handle.get_behavior::<T>()` or `handle.get_behavior_mut::<T>()`). A reference to an object is only valid inside the callback
  that gave it to you; the object can be gone a frame later.
- **Memory and lifetime contract.** `nierbindings::gameext` wraps live process memory directly.
  References returned by `game_globals()`, `EntityHandle::get_behavior()`, or
  `get_all_behaviors()` borrow live state on the active tick: do not store them across frames, do
  not create overlapping `&mut` references to the same object, and keep an `EntityHandle` across
  frames instead. Borrowed callback events and views (`PlayerDamageEvent`, `EnemyDamageEvent`,
  `ScriptValue`, `Message`) are valid only during their callback; `ModInfo` stays valid for the
  process lifetime.
- **Casts.** Get from one object type to another with `get_behavior::<T>()`, `get_behavior_mut::<T>()`, or
  `downcast::<T>()`. Never cast pointers by hand.
- **`BOOL`.** The game's `BOOL` is 4 bytes: `nierbindings::bindings::BOOL`. Read it with
  `.get()`, write `BOOL::TRUE`, `BOOL::FALSE` or `BOOL::from(b)`. Never use a Rust `bool` in
  its place in a game struct or a game function's signature.
- **Enums.** Game enums are structs around an integer. To an integer: `u32::from(e)`. From a raw
  integer: `unsafe { E::new_unchecked(raw) }`. `e as u32` does not compile.
- **A wrapper before a raw call.** When the compiler warns that a function is deprecated, the
  warning text is the wrapper to call instead. Use it.
- **No locks (`Mutex`, `RwLock`, `OnceLock`, `LazyLock`).** Callbacks run across multiple threads
  and can re-enter a plugin (scene tick, Ruby methods, cleanup, shutdown). A held lock stalls
  frames or deadlocks the process. Use atomics (`AtomicBool`, `AtomicU32`, `AtomicU64`) for
  scalars and `nams_sdk::arc_swap::{ArcSwap, ArcSwapOption}` with `.load()` / `.rcu(...)` for
  multi-field structs (see `mods/example_plugin/src/advanced/ruby_and_hap.rs`). Never block,
  sleep, or perform slow I/O inside frame, render, audio, input, or worker callbacks.
- **No memory scanning or forged hooks.** Never call `ReadProcessMemory`, scan x86 bytes or
  prologues, or hardcode binary offsets. Hardcoded offsets break between 2021 and 2026 builds and
  collide with NAMS hooks. Use `InitOptions` callbacks and `nierbindings::gameext` APIs.
- **Post-update timing.** `BehaviorFunnel` (pods) runs follow movement in `vPostUpdate`. Apply
  overrides after `vPostUpdate` inside `set_on_after_behavior_post_update(&mut Scene)` and call
  `pod.move_to(pos)` (or `set_pos(pos)` followed by `update_physics()`) so bones and collision
  refresh before rendering and camera updates.
- **A callback before a hook.** Direct `.proxy(..)` hooks are deprecated and unsupported in public
  plugins: they can break on new NAMS updates and collide with NAMS's own hooks or any other
  plugin hooking the same function. Look for an `InitOptions` callback or `gameext` API first, or
  request a host callback.
- **No panics.** A panic in plugin code ends the game. No `unwrap()`, `expect()` or unchecked
  indexing on anything read from the game.
- **Threads.** Some callbacks run on several worker threads at once; their doc comment says so
  (`set_on_character_input`, `set_on_shader_create`). Shared state there is atomics only.
- **Saves.** A plugin's own data goes through `host_services().save`, never into the game's save
  structures.
- **Generated files.** Never edit anything under `nams/nierbindings/src/bindings/`.

## 6. When you are stuck

- A name does not exist: search `gameext` for the subject, then `bindings/` for the game's own
  name. Do not invent a function, field or offset.
- The plugin does not load or nothing happens: `README.md`, "Troubleshooting", lists the log
  lines for each case.
- You are not sure what a game function does: say so to the person instead of guessing. A wrong
  call into the game corrupts play without an error message.
