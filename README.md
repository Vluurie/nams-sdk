# NAMS SDK

> [!NOTE]
> **Pre-release:** This SDK targets the latest pre-release build of NAMS. Grab the matching NAMS build from [this workflow run](https://github.com/Vluurie/yp_launcher/actions/runs/49110512567) - 5.0.0 NAMS - This will be updated on the final release.

**NAMS** is the PC mod loader for NieR:Automata. It runs either as a drop-in proxy DLL (`nams.dll`, loaded directly by `NieRAutomata.exe` as `dinput8.dll`, `dxgi.dll`, or `d3d11.dll`) or as a standalone host (`NAMS.exe`), mounting mods from `<install folder>/nams/mods/` and loading any plugins they declare.

Three ways to build mods with this SDK:

- **Rust plugins (`nams_sdk` + `nierbindings`):** full native Rust DLLs for building anything from focused gameplay tweaks to major mods, complete combat and mechanics overhauls, new game modes, networking, custom D3D11/D3D12 rendering and overlays, and in-game tools. Backed by versioned host services (`nams_sdk`) and `nierbindings::gameext` (5,400+ high-level Rust APIs across 37 modules, resolved across 2021 and 2026 builds at load time). See the [SDK reference](public/docs/reference/README.md) and [example plugin](mods/example_plugin/).
- **Ruby scripts (no compiler):** drop a `.rb` file into `nams/scripts/` (or package `[[mod_script]]` in a mod) with live hot-reload on save. Build native in-game Mod Menu cards (`Nams.mod_menu`), hook gameplay events and `ON_*` signals, simulate or block inputs, and call all 875 registered object and command methods across 118 classes ([mruby scripts guide](public/docs/content/49_mruby_scripts.md) · [method catalog](public/docs/hap/_methods.md)).
- **Data-only content mods (no compiler):** TOML and asset definitions for items, weapons, quests, outfits, camera settings, lighting, music, and UI overrides, with live hot-reload ([content guides](public/docs/content/README.md)).

**Tools:** The **YoRHa Protocol Launcher** is a Mod Organizer 2–style desktop mod manager that uses NAMS as its virtual filesystem. It also ships the optional **YoRHa Protocol** in-game Devkit plugin (`F1` overlay or detachable window) with live inspectors, 3D visualizers, script/UI/lighting/camera editors, render profiling, and a built-in MCP server.

NAMS itself is developed in a separate repository; this SDK is published from it with each release.

If you have never made a NAMS mod, start with [Part I](#part-i-concepts), which introduces every
term the rest of the document uses. If you have, [Part II](#part-ii-tutorials) walks through a
live-reloading Ruby script, a first Rust plugin, combat events, and native settings with per-slot
saves, and [Part III](#part-iii-reference) is the reference.

---

## Contents

- [Part I: Concepts](#part-i-concepts)
  - [Anatomy of a mod](#anatomy-of-a-mod)
  - [Choosing an approach](#choosing-an-approach)
  - [Coming from Skyrim?](#coming-from-skyrim)
  - [Requirements](#requirements)
  - [Which version to build against](#which-version-to-build-against)
- [Part II: Tutorials](#part-ii-tutorials)
  - [Tutorial 1: Your first Ruby script and Mod Menu card](#tutorial-1-your-first-ruby-script-and-mod-menu-card)
  - [Tutorial 2: Your first Rust plugin](#tutorial-2-your-first-rust-plugin)
  - [Tutorial 3: Reacting to combat and gameplay events](#tutorial-3-reacting-to-combat-and-gameplay-events)
  - [Tutorial 4: Native Options settings and per-slot saves](#tutorial-4-native-options-settings-and-per-slot-saves)
  - [More guides and examples](#more-guides-and-examples)
- [Part III: Reference](#part-iii-reference)
  - [Mod manifest (`mod.toml`)](#mod-manifest-modtoml)
  - [Plugin callbacks (`InitOptions`)](#plugin-callbacks-initoptions)
  - [Tokens: what a callback may touch](#tokens-what-a-callback-may-touch)
  - [Reaching objects from a callback](#reaching-objects-from-a-callback)
  - [Host services](#host-services)
  - [Finding a game function or field](#finding-a-game-function-or-field)
  - [Hooking a game function](#hooking-a-game-function)
  - [Entity files](#entity-files)
  - [Behavior classes](#behavior-classes)
  - [Player states and act events](#player-states-and-act-events)
  - [HAP commands](#hap-commands)
  - [Custom HAP actions](#custom-hap-actions)
- [Part IV: Troubleshooting](#part-iv-troubleshooting)
- [Part V: Background](#part-v-background)
  - [Repository layout](#repository-layout)
  - [How NAMS works](#how-nams-works)
  - [Credits](#credits)
  - [Disclaimer](#disclaimer)
  - [License](#license)

---

# Part I: Concepts

## Anatomy of a mod

Start with the big picture. NAMS runs inside the running process, either as a drop-in proxy DLL
(`nams.dll` loaded by `NieRAutomata.exe`) or as a standalone host (`NAMS.exe` loading `game.bin`),
and feeds it the files and code of every mod in `nams/mods/`:

```text
  <install folder>/nams/mods/            the running process (nams.dll or NAMS.exe)
  ┌──────────────────┐                  ┌───────────────────────────────────┐
  │ my_mod/          │  data/ files     │   NAMS loader                     │
  │   data/       ───┼─────────────────▶│   ├─ mounts virtual files         │
  │   entities/   ───┼─────────────────▶│   ├─ registers entities & scripts │
  │   my_plugin.dll ─┼─────────────────▶│   └─ loads plugin DLLs            │
  └──────────────────┘                  │                 │                 │
  ┌──────────────────┐                  │                 ▼                 │
  │ someone_elses/ ──┼─────────────────▶│   ┌───────────────────────────┐   │
  └──────────────────┘                  │   │   NieRAutomata.exe        │   │
  ┌──────────────────┐                  │   │   (or game.bin in         │   │
  │ …              ──┼─────────────────▶│   │    NAMS.exe mode)         │   │
  └──────────────────┘                  │   └───────────────────────────┘   │
                                        └───────────────────────────────────┘
```

Where NAMS puts its `logs/` and `plugins/` depends on how it is launched:

- **`nams.dll` (proxy DLL):** placed in the install folder as `dinput8.dll`, `dxgi.dll`, or
  `d3d11.dll` and loaded directly when `NieRAutomata.exe` starts (for example through Steam or the
  YP Launcher). Its host folder is `<install folder>/nams/`, so `logs/` and `plugins/` live there.
- **`NAMS.exe` (standalone host):** has its own folder, with `logs/` and `plugins/` next to
  `NAMS.exe`. It finds the install folder automatically via Steam or `--nier-path <folder>`.

Inside, a NAMS mod is one folder. Everything in it is one of four things (or for a quick script, a
single `.rb` file dropped directly in `nams/scripts/` with no mod folder at all):

```text
<install folder>/nams/mods/my_mod/
├── mod.toml            the manifest: id, name, version, plugin DLL
├── data/               loose asset files matching the archive tree
├── entities/           TOML definitions (items, weapons, quests, outfits, scripts, custom objects)
└── my_plugin.dll       compiled Rust plugin
```

**`mod.toml`** names the mod and declares its plugin DLL (if any).

**`data/`** holds asset files: models, textures, animations, sounds, and scripts. Files under a
mod's `data/` override matching paths in the base archives (for example `data/quest/<name>.dat` for
a quest, `data/pl/<name>.dat` for an outfit, or `data/em/<name>.dat` for an enemy). When two mods
ship the same path, the later entry in `nams/mod_load_order.toml` wins.

**`entities/`** holds TOML files read by NAMS at startup (and hot-reloaded on save for supported
types). Each registers content such as items, weapons, quests, outfits, camera settings, lighting,
UI overrides, packaged Ruby scripts (`[[mod_script]]`), or custom object classes. See the
[content guides](public/docs/content/README.md) for every kind.

**HAP and mruby** form the built-in scripting layer. Quests, encounters, areas, and cutscene logic
live in HAP packages (XML _groups_ and _actions_ plus Ruby scripts), documented in the
[HAP reference](public/docs/hap/README.md). Standalone mod scripts run directly on the same mruby VM
without touching any HAP package ([mruby scripts guide](public/docs/content/49_mruby_scripts.md)).

**The plugin** is a compiled Rust DLL loaded at startup, giving your mod full native control over
the runtime through `nams_sdk` and `nierbindings`. Large mods and total overhauls are built here:
custom gameplay systems and game modes, networking, combat and camera overhauls,
custom D3D11/D3D12 render passes, shaders, and overlays, in-game editors and native UI, persistent
per-slot progression, and custom object classes, player states, and HAP actions.

**The tools around it.** **NAMS** (`nams.dll` or `NAMS.exe`) is the VFS and mod loader. Players install mods through the
**YoRHa Protocol Launcher**, which manages load order and profiles on top of NAMS. For development,
enable its optional **YoRHa Protocol** Devkit plugin (`F1` overlay or external window) to inspect
live objects, place custom IDs in 3D, edit scripts/UI/lighting, and profile render stages.

## Choosing an approach

```text
                       How to build your mod
                                 │
        ┌────────────────────────┼────────────────────────┐
        ▼                        ▼                        ▼
  DATA + TOML             MRUBY MOD SCRIPTS        RUST PLUGIN (+ DATA)
  entities/ + data/       nams/scripts/*.rb        compiled Rust DLL
  (live hot-reload)       or entities/             full native SDK & bindings
  no compiler             (live hot-reload)
                          no Rust compiler

  camera/FOV/pitch        frame, damage &          full overhauls & new game modes
  outfits, textures       death callbacks          networking, AI & in-game tools
  lighting, effects       native Mod Menu UI       D3D11/D3D12 overlays & shaders
  UI overrides            switches, sliders        native Options/Mod Menu & UI
  items, weapons          camera, time, foes       persistent saves & plugin IPC
  quests, audio           event signals, keys      custom classes, states & hooks
```

For quick tweaks without compiling, drop a single `.rb` file into `nams/scripts/` (no `mod.toml`
needed) or package `[[mod_script]]` entries under `entities/scripting/*.toml`. Scripts run directly
on the built-in **mruby** VM with live hot-reload on save, native Mod Menu UI (`Nams.mod_menu`),
input helpers, event hooks, and direct access to live objects and `ON_*` signals. See the
[mruby scripts guide](public/docs/content/49_mruby_scripts.md).

The Rust SDK spans `nams_sdk` (callbacks and host services) and `nierbindings::gameext` (5,400+
gameplay APIs; see the [SDK reference](public/docs/reference/README.md)):

| Area                   | Capabilities                                                                                                                                                                                                   | Entry points                                                                                                                                                                                                     |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Input & camera**     | Hotkeys, window-message interception (`prevent_default`), per-frame device/character input edits, freecam, and backbuffer capture (or data-only `[player_camera_settings]`)                                    | `InitOptions` (`set_on_input`, `set_on_character_input`, `set_on_message`, `set_on_camera_tick`), `gameext::{input, camera}`, [camera settings](public/docs/content/48_camera_settings.md) |
| **Menus & overlays**   | Native Options and Mod Menu controls from Rust (`native_menu_settings`, `mod_menu`) or Ruby (`Nams.mod_menu`), native UI widgets, or custom D3D11/D3D12 backbuffer overlays                                    | `host_services().{native_menu_settings, mod_menu, ui, text}`, `Nams.mod_menu`, `set_on_after_present_draw`, `gameext::ui`                                                                                        |
| **Combat & damage**    | Modify incoming damage before HP drops (`set_on_player_damage`, `set_on_enemy_damage`), read final HP lost after hits (`set_on_damage_dealt`), react to hits/deaths, edit hit records, and control slow motion | `InitOptions` (`set_on_player_damage`, `set_on_enemy_damage`, `set_on_damage_dealt`, `set_on_hit_received`, `set_on_death`), `gameext::{damagesys, runtime::slow_motion}`                                        |
| **Player & Pod**       | Custom player states, velocity/gravity tweaks, weapon and Pod firing controls, flight units, inventory, EXP/gold, and runtime outfit/model swaps                                                               | `gameext::{player, custom_behavior::PlayerState, inventory}`, [outfits](public/docs/content/05_outfit.md)                                                                                  |
| **Objects & AI**       | Custom `#[derive(CustomBehavior)]` classes, async entity spawning, enemy aggro/targeting control, and custom act events                                                                                        | `gameext::{custom_behavior, entity::spawn, enemy::enemy_ai, act_event}`                                                                                                                                          |
| **World & rendering**  | Raycasts, map/room queries, dynamic runtime lights, particle effects, custom render-order passes, and shader bytecode hooks                                                                                    | `gameext::{physics::raycast, world, light_manager::runtime_lights, effects}`, `host_services().render`, `set_on_shader_create`                                                                                   |
| **HAP, quests & Ruby** | Hot-reloading `.rb` mod scripts, custom HAP actions (`CustomAction`), `hap_command!` and mruby extensions, live layout edits, and quest archive loading                                                         | [mruby scripts](public/docs/content/49_mruby_scripts.md), `gameext::{custom_action, hap, quest::loader, mruby}`, `host_services().{hap_commands, script}`                                  |
| **Saves & hooks**      | Per-slot versioned plugin storage, cross-plugin messaging, and `.proxy(..)` detours on any bound function                                                                                                      | `host_services().{save, messaging}`, [Hooking a game function](#hooking-a-game-function)                                                                                                                         |

**Built into the NAMS runtime:**

- **Versioned ABI & multi-build resolution:** Host services negotiate by `ServiceId` + `VERSION` with layout-checked `#[derive(Abi)]` descriptors, and all 1,300+ `nierbindings` addresses resolve at load time across 2021 and 2026 patches without recompiling plugins.
- **Elastic heaps:** Fixed-size heaps are replaced with dynamic elastic heaps (`nierbindings::gameext::hw`), so large texture and model mods work without manual memory-pool tweaks.
- **Live hot-reload:** Ruby scripts, camera settings, textures, outfits, lighting, effects, UI overrides, and quests reload while playing ([`18_cheat_sheet.md`](public/docs/content/18_cheat_sheet.md), [`20_runtime_configuration.md`](public/docs/content/20_runtime_configuration.md)).
- **D3D11 & D3D12 support:** Runs on both graphics backends alongside ReShade, 3DMigoto, and third-party DLL mods ([`35_third_party.md`](public/docs/content/35_third_party.md)).

## Coming from Skyrim?

If you have modded Skyrim, the pieces map one to one:

| Skyrim                                                                | NAMS                                                                                  |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| Mod Organizer / Vortex                                                | the YoRHa Protocol Launcher                                                           |
| SKSE and its plugin DLLs                                              | NAMS (`nams.dll` / `NAMS.exe`) and the plugin DLLs of the mods                        |
| CommonLibSSE and the Address Library                                  | `nierbindings`, the bindings crate in this repository                                 |
| loose files in `Data/` overriding the BSAs, ordered by the load order | a mod's `data/` mounted over the base archives, ordered by `nams/mod_load_order.toml` |
| records in an `.esp`                                                  | the `entities/*.toml` files of a mod                                                  |
| Papyrus                                                               | HAP (XML actions plus Ruby scripts)                                                   |

The host services have their own SKSE column under [Host services](#host-services).

## Requirements

**For the plugin**

- Stable Rust 1.92 or newer (the crates use edition 2024, let chains, `Box::new_zeroed`, and
  const ASCII case checks) targeting `x86_64-pc-windows-msvc` (plugins are 64-bit Windows DLLs;
  the SDK crates are pure Rust with no C/C++ build dependencies).
- **On Windows:** Visual Studio Build Tools (the "Desktop development with C++" workload) or
  `cargo-xwin`.
- **On Linux or macOS:** no Windows installation required. Add the target
  (`rustup target add x86_64-pc-windows-msvc`) and cross-compile with `cargo-xwin`
  (`cargo xwin build --release --target x86_64-pc-windows-msvc`).
- NAMS installed. Its mods live in `<game folder>/nams/mods/`.

This repository is public; no account is needed to depend on it.

**Optional asset tools** (only needed if you edit 3D models, archives, or HAP quest packages; not
required for Ruby scripts or Rust plugins)

| Tool                                                                 | Role                                                                                               |
| -------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| [NieR2Blender2NieR](https://github.com/WoefulWolf/NieR2Blender2NieR) | Blender add-on for importing and exporting model, texture, and animation archives (Blender 2.80+). |
| [nier_cli](https://github.com/ArthurHeitmann/nier_cli)               | Extracts base `.dat` and `.dtt` archives.                                                          |
| [F-SERVO](https://github.com/ArthurHeitmann/F-SERVO)                 | Editor for HAP packages (quests, phases, layouts).                                                 |

## Which version to build against

Build against the SDK that belongs to the NAMS release you run, or an older one. A plugin carries
the version of the SDK it was built with, and NAMS checks it when it loads the plugin: one built
with a newer SDK than the installed NAMS, or with a plugin interface NAMS no longer supports, is
not loaded, and NAMS logs why (see [Troubleshooting](#part-iv-troubleshooting)).
`NAMS.exe --version` prints the version of NAMS itself, which is a different number from the SDK's.

---

# Part II: Tutorials

## Tutorial 1: Your first Ruby script and Mod Menu card

**Goal:** add live-adjustable combat controls to the native in-game Mod Menu and heal on every enemy
kill, with no Rust compiler and live hot-reload on save.

Create `<install folder>/nams/scripts/combat_tweaks.rb`:

```ruby
Nams.mod_menu("Combat Tweaks", "Live script controls") do |m|
  m.switch("Invulnerable", false, "Take zero damage.") do |on|
    Nams.set_player_invulnerable(on)
  end

  m.slider("Player Damage", 0.0, 5.0, 0.25, -> { Nams.player_damage_scale }, "x", "Incoming damage multiplier.") do |v|
    Nams.set_player_damage_scale(v)
  end

  m.button("Heal Full", "Restore HP to maximum.") do
    p = Nams.player
    p.hp = p.max_hp if p
  end
end

Nams.on_signal("ON_ENEMY_DEATH") do
  p = Nams.player
  p.hp = [p.hp + (p.max_hp / 20), p.max_hp].min if p
end
```

Launch through NAMS, open the native in-game **Mod Menu**, and edit and save `combat_tweaks.rb`
while playing: NAMS reloads the script and updates the menu card immediately. See the
[mruby scripts guide](public/docs/content/49_mruby_scripts.md) for hotkeys,
button simulation/blocking, camera/time-scale helpers, multi-language menus, and the full
[875-method catalog](public/docs/hap/_methods.md).

## Tutorial 2: Your first Rust plugin

**Goal:** a plugin that loads and writes one line to the log.

### Step 1: Create the crate

`Cargo.toml`:

```toml
[package]
name = "my_plugin"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
# Point at this repository's git URL:
nams_sdk = { git = "https://github.com/Vluurie/nams-sdk", branch = "main" } # pin to a release tag once published, e.g. tag = "v0.1.0"
nierbindings = { git = "https://github.com/Vluurie/nams-sdk", branch = "main" } # pin to a release tag once published, e.g. tag = "v0.1.0"

# Or depend on a local clone of this repository:
# nams_sdk = { path = "../nams-sdk/public/nams_sdk" }
# nierbindings = { path = "../nams-sdk/nams/nierbindings" }
```

`nams_sdk` is the entry point and the callbacks NAMS offers a plugin; it also re-exports
`tracing`, the logging crate, so a plugin does not depend on it itself. `nierbindings` exposes the
runtime types, functions, and globals, plus the `gameext` helpers built on top of them.

### Step 2: Write the entry point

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

The string in `plugin_config!` is the plugin's id. `options` is an `InitOptions`: each of its
setters registers one callback, and `set_on_init` is the one that runs once right after the DLL
loads. The full list is under [Plugin callbacks](#plugin-callbacks-initoptions).

### Step 3: Build

`cargo build --release` produces `target/release/my_plugin.dll`. The first build compiles
`nierbindings`, whose generated files are large; later builds only recompile your crate.

To build the bundled example plugin directly from a clone of this repository, run:

```sh
cargo build --release -p example_plugin
```

This produces `target/release/example_plugin.dll`.

### Step 4: Put it in a mod folder

```text
<game folder>/nams/mods/my_mod/
├── mod.toml
└── my_plugin.dll
```

`mod.toml`:

```toml
id = "my_mod"
display_name = "My Mod"
version = "1.0.0"
plugin = "my_plugin.dll"
```

The keys are under [Mod manifest](#mod-manifest-modtoml).

### Step 5: Launch through NAMS

Press play in the YP Launcher, launch through Steam (with `nams.dll` installed as a proxy DLL), or
run `NAMS.exe` directly. `logs/nams.log` (under `<install folder>/nams/` with `nams.dll`, or next
to `NAMS.exe`) then shows

```text
[NAMS] Mod 'my_mod' 1.0.0: loaded plugin 'my_plugin' 0.1.0
```

and your plugin's own log at `logs/my_plugin.log` (as well as console output, pass `--console` with
`nams.dll`) shows your `info!` line.

> **Good to know**
>
> - The DLL is locked while running: close the process before copying a new build.
> - A panic in plugin code is not caught by NAMS. It ends the process, with the panic message
>   in the log.

## Tutorial 3: Reacting to combat and gameplay events

**Goal:** a plugin that gives the character you play some health back each time a player
character defeats an enemy. No model, no entity file, no class: one callback and two API calls.

Most plugins have this shape. NAMS tells the plugin that something happened, through a
**callback**: a function of yours that you register once and that NAMS then calls. Inside it the
plugin calls helpers on live world objects. Those helpers live in
`nierbindings::gameext`, sorted into one folder per subject.

### Step 1: Register the callback

`src/lib.rs`, in a crate set up as in [Tutorial 2](#tutorial-2-your-first-rust-plugin):

```rust
use nams_sdk::tracing::info;
use nams_sdk::{DeathEvent, plugin_config};
use nierbindings::gameext::get_player;

plugin_config!("lifesteal", |options| {
    options.set_on_death(on_death);
});
```

`set_on_death` registers a function that runs once for every object that had health and has none
any more, at the start of the next frame. [Plugin callbacks](#plugin-callbacks-initoptions) lists
every other moment a plugin can be called at.

### Step 2: Read what happened

```rust
fn on_death(event: &DeathEvent) {
    if event.flags & DeathEvent::KILLER_IS_PLAYER == 0 {
        return;
    }
```

The callback receives a `DeathEvent`. `dying` and `killer` are **handles**: a handle is a number
that names one object, and it stays safe to ask for that object later, when it may be gone.
`dying_obj` and `killer_obj` are their object ids. `flags` holds `DeathEvent::DYING_IS_PLAYER` and
`DeathEvent::KILLER_IS_PLAYER`; the second is set when the cause of the last damage the object
took is a player character.

### Step 3: Heal the player

```rust
    let Some(player) = get_player() else {
        return;
    };
    let amount = player.get_max_health() / 20;
    player.heal(amount);
    info!("lifesteal: +{amount} HP");
}
```

`get_player()` returns the player character the camera follows, as a `Pl0000` (the class of
every player character), or `None` while there is none, as on the title screen.
`get_max_health()` is its maximum health in hit points, with level and equipment counted in.
`heal(amount)` adds hit points and never goes above that maximum.

### Step 4: Build, install, play

Build and install the DLL as in [Tutorial 2](#tutorial-2-your-first-rust-plugin), with
`name = "lifesteal"` under `[package]` in `Cargo.toml`, so that the build gives
`target/release/lifesteal.dll`, and `plugin = "lifesteal.dll"` in `mod.toml`. Then lose some health
and defeat an enemy: the health
bar rises by a twentieth of its length, and `logs/lifesteal.log` gets one line with
`lifesteal: +` and the hit points for each enemy defeated.

For pre-hit damage scaling (`set_on_player_damage`, `set_on_enemy_damage`), post-hit damage meters
(`set_on_damage_dealt`), and slow-motion triggers, see
[`mods/example_plugin/src/basic/combat_tweaks.rs`](mods/example_plugin/src/basic/combat_tweaks.rs).

### Step 5: Find the function for your own idea

Every other plugin of this shape differs in two places: which callback, and which functions.

- The callback: the tables under [Plugin callbacks](#plugin-callbacks-initoptions) say when each
  one runs and what it receives.
- The functions: the [SDK reference](public/docs/reference/README.md) has one page per subject
  (`player`, `enemy`, `camera`, `audio`, `input`, `inventory`, `ui`, `world`, …) with every
  function and the comment that stands above it in the source. Where a function has a comment,
  it says what it does, in which unit its numbers are, and when it does nothing; some have none
  yet. Searching the pages for a word of your idea (`heal`, `shake`, `vibration`) finds it faster
  than reading.

> **Good to know**
>
> - Your partner is a player character too, so `KILLER_IS_PLAYER` is also set for the enemies
>   the partner defeats.
> - `player` is only valid inside this one call. To remember an object for a later frame, keep
>   its `EntityHandle` (`player.get_handle()`) and ask for the object again each time with
>   `handle.get_behavior::<Pl0000>()` (or `handle.get_behavior_mut::<Pl0000>()` for mutable access).

## Tutorial 4: Native Options settings and per-slot saves

**Goal:** add a native settings page under **Options -> NAMS**, persist its values per save slot,
and apply them to incoming player damage. The complete compilable version lives in
[`mods/example_plugin/src/basic/settings_and_save.rs`](mods/example_plugin/src/basic/settings_and_save.rs).

```rust
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use nams_sdk::events::PlayerDamageEvent;
use nams_sdk::plugin_config;
use nams_sdk::services::{SettingsCategory, SettingsPage, host_services};
use nams_sdk::tracing::warn;
use nierbindings::gameext::threads::PluginLoad;

const SAVE_SECTION: &str = "my_plugin.combat_settings";
const SAVE_VERSION: u16 = 1;

static NO_DAMAGE: AtomicBool = AtomicBool::new(false);
static DAMAGE_SCALE_STEP: AtomicU32 = AtomicU32::new(10); // 10 = 100%

plugin_config!("my_settings", |options| {
    options.set_on_init(on_init);
    options.set_on_player_damage(on_player_damage);
    options.set_on_save_write(on_save_write);
    options.set_on_save_loaded(on_save_loaded);
});

fn on_init(_load: &mut PluginLoad) {
    let page = SettingsPage::new("combat_settings", "Combat Settings", "Adjust incoming damage.")
        .toggle(
            "no_damage",
            "Negate Damage",
            "Prevent incoming hits from reducing player HP.",
            || NO_DAMAGE.load(Ordering::Relaxed),
            |on| NO_DAMAGE.store(on, Ordering::Relaxed),
        )
        .slider(
            "damage_scale",
            "Damage Scale (x10%)",
            "Scale incoming damage from 0% to 200%.",
            20,
            || DAMAGE_SCALE_STEP.load(Ordering::Relaxed),
            |step| DAMAGE_SCALE_STEP.store(step, Ordering::Relaxed),
        );

    host_services()
        .native_menu_settings
        .add(SettingsCategory::Nams, page);
}

fn on_player_damage(event: &PlayerDamageEvent) -> i32 {
    if NO_DAMAGE.load(Ordering::Relaxed) {
        return 0;
    }
    let step = i64::from(DAMAGE_SCALE_STEP.load(Ordering::Relaxed).min(20));
    ((i64::from(event.damage) * step) / 10).clamp(0, i64::from(i32::MAX)) as i32
}

fn on_save_write(slot: i32) {
    let bytes = [
        u8::from(NO_DAMAGE.load(Ordering::Relaxed)),
        DAMAGE_SCALE_STEP.load(Ordering::Relaxed).min(20) as u8,
    ];
    if !host_services()
        .save
        .write(slot, SAVE_SECTION, SAVE_VERSION, &bytes)
    {
        warn!("failed to write settings for save slot {slot}");
    }
}

fn on_save_loaded(slot: i32) {
    if let Some(bytes) = host_services().save.read(slot, SAVE_SECTION, SAVE_VERSION)
        && let [no_damage, step] = bytes.as_slice()
    {
        NO_DAMAGE.store(*no_damage != 0, Ordering::Relaxed);
        DAMAGE_SCALE_STEP.store(u32::from((*step).min(20)), Ordering::Relaxed);
    } else {
        NO_DAMAGE.store(false, Ordering::Relaxed);
        DAMAGE_SCALE_STEP.store(10, Ordering::Relaxed);
    }
}
```

Use `host_services().mod_menu` if you want a card in the dedicated **Mod Menu** instead of an
Options page (see [`mod_menu`](#mod_menu-cards-in-the-mod-menu)).

## More guides and examples

- **Camera, runtime lights, async spawning, and raycasts:**
  [`mods/example_plugin/src/world/`](mods/example_plugin/src/world/)
- **Player stats, weapons, inventory, and combat scaling:**
  [`mods/example_plugin/src/basic/`](mods/example_plugin/src/basic/)
- **Custom enemy walkthrough (`Creeper` / `em1200`, Blender archives, `CustomBehavior`, YoRHa Protocol placement):**
  [Building a custom enemy](public/docs/custom_enemy.md)
- **Custom player states, act events, HAP actions, HAP commands, Ruby bindings, and plugin IPC:**
  [`mods/example_plugin/src/advanced/`](mods/example_plugin/src/advanced/)

---

# Part III: Reference

Every public function, type and macro of the SDK is listed in the
[SDK reference](public/docs/reference/README.md), one page per subject: the player, enemies,
objects, the world, the camera, input, sound, inventory, UIs, effects, saves, HAP and the rest. Those
pages are generated from the comments in the source each time this repository is published, so
they always match the code. The sections below explain what a list of functions cannot.

## Mod manifest (`mod.toml`)

| Key                | Meaning                                                                                                                                                                                                                                                                                                          |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `id`               | Required. Normalised to lowercase letters, digits and `_`. It does not have to equal the folder name.                                                                                                                                                                                                            |
| `display_name`     | The name shown to users.                                                                                                                                                                                                                                                                                         |
| `version`          | The mod's own version string.                                                                                                                                                                                                                                                                                    |
| `author`           | Shown when the mod's plugin crashes, so the user knows whom to tell.                                                                                                                                                                                                                                             |
| `issues_url`       | Where users report bugs of the mod. A crash of the mod's plugin shows this link in the crash dialog and the log.                                                                                                                                                                                                 |
| `support_url`      | Where users get help with the mod (a Discord invite, a forum). Used in the crash dialog when `issues_url` is not set.                                                                                                                                                                                            |
| `nams_min_version` | The oldest NAMS the mod's plugin runs on, e.g. `3.0.0`; only read for a mod with `plugin`. On an older NAMS the plugin is not loaded, and NAMS logs it and shows a dialog telling the user to update NAMS. The mod's `data/` and entity files still load. A value that is not `major.minor.patch` counts as met. |
| `plugin`           | Path of the DLL, relative to the mod folder.                                                                                                                                                                                                                                                                     |
| `requires_plugins` | For a mod that uses a plugin from _another_ mod. It does not ship the DLL but declares `requires_plugins = ["my_plugin"]` (the plugin id). If that plugin is not loaded, NAMS skips the mod's entities and data and logs it (see [Troubleshooting](#part-iv-troubleshooting)).                                   |

Files the launcher writes next to `nams/mods/`, and which NAMS reads at start:

| File                       | Holds                                                                                                               |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `nams/disabled_mods.toml`  | mods switched off                                                                                                   |
| `nams/mod_load_order.toml` | the order; the later mod wins for a file both ship                                                                  |
| `nams/default_mods.toml`   | the outfit and animation mods active from boot; read only when `experimental_default_outfits = true` in `nams.toml` |

## Plugin callbacks (`InitOptions`)

`plugin_config!` hands you an `InitOptions`; each setter registers one callback. Everything runs on
the main thread unless the table says otherwise.

> [!IMPORTANT]
> **Shared state without locks:** never use `Mutex`, `RwLock`, `OnceLock`, or `LazyLock` for
> plugin state. Callbacks run across multiple threads and can re-enter your plugin (for example
> scene ticks, Ruby callbacks, cleanup, and shutdown), where a held lock stalls frames or
> deadlocks the process. Use atomics for scalars and `nams_sdk::arc_swap::{ArcSwap, ArcSwapOption}`
> with `.load_full()` / `.rcu(...)` for structs (see `mods/example_plugin/src/advanced/ruby_and_hap.rs`).
> Never block, sleep, or perform slow I/O inside callbacks.

Behavior classes and states need none of these: they are published when the DLL is loaded.
Commands and actions need one call in `on_init`, shown in their sections.

Where the per-frame callbacks fall in one frame (the three passes over all objects are where
your class's `pre_update` / `update` run):

```text
  one frame
  │
  ├─ scene task, one step of the scene loop
  │   ├─ on_scene_state_changed                        when the state differs from the last step
  │   ├─ on_subphase_changed, on_controlled_character_changed    when the value changed
  │   ├─ on_hit_received / on_damage_dealt / on_death  for the previous frame
  │   ├─ on_footstep                                   for the previous frame
  │   ├─ queued tasks: tasks.add_task
  │   ├─ on_weapon_equipped / on_weapon_unequipped     when the active weapons changed
  │   ├─ per plugin: its queue_main tasks, then its pre_update
  │   ├─ scene tick
  │   │   ├─ act events, and a CustomActEvent's start
  │   │   ├─ on_before_behavior_pre_update
  │   │   ├─ pass 1: vPreUpdate on every object        player reads inputs
  │   │   ├─ on_after_behavior_pre_update
  │   │   ├─ pass 2: vUpdate on every object           player's movement state machine
  │   │   ├─ on_post_behavior_update
  │   │   ├─ pass 3: vPostUpdate on every object
  │   │   ├─ on_after_behavior_post_update
  │   │   └─ on_camera_tick, camera manager, on_camera_tick_after
  │   │   (during a loading screen instead: on_loading_screen_tick, see its row)
  │   └─ on_post_scene_tick
  ├─ draw job, alongside the update: on_draw at its end
  └─ main loop, after both: on_frame, the file callbacks, on_audio (audio thread),
     render passes submitted, then, if the frame is presented:
     per plugin its queue_render tasks and on_render_tick, the NAMS overlays,
     the tasks.add_render_task tasks, on_after_present_draw
```

`on_camera_tick` runs each time the camera manager is ticked, before it. `on_camera_tick_after`
runs after it, except in frames where the camera rests: while a menu shows a model or the
equipment page is open.

### Startup and shutdown

| Setter                             | Runs / Effect                                                                                                                               |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `set_on_dll_main(fn())`            | once, while NAMS loads the DLL, before everything else                                                                                      |
| `set_on_init(fn(&mut PluginLoad))` | once, right after loading, before runtime memory heaps exist                                                                                |
| `set_on_heaps_ready(fn())`         | once, after the heaps exist; the earliest point for `cHeapInfo::alloc`                                                                      |
| `set_on_shutdown(fn())`            | once on closing, before the built-in cleanup; write files, close connections                                                                |
| `set_max_thread_count(u8)`         | lowers the entity-update job thread count below `DEFAULT_MAX_THREAD_COUNT` (`6`); when several plugins set it, NAMS uses the smallest value |

### Every frame

| Setter                                                                    | Runs                                                                                                                                                                                            |
| ------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `set_pre_update(fn(&mut Scene) -> OnUpdateResult)`                        | every frame before the scene tick; the place to change game state. Tasks queued from other threads with `nierbindings::gameext::queue_main` run right before it                                 |
| `set_on_input(fn(&mut Update))`                                           | every frame after keyboard, mouse and pads are read; device edits apply to the whole frame                                                                                                      |
| `set_on_character_input(fn(&mut CharacterInput) -> CharacterInputResult)` | every frame per character before its input is processed (runs on worker threads); return flags to skip mouse, keyboard or gamepad input                                                         |
| `set_on_before_behavior_pre_update(fn(&mut Scene))`                       | every frame on the scene task before the first update pass (`vPreUpdate`, where the player reads inputs); the frame's managers (layout spawning, act events, lock-on) already ran |
| `set_on_after_behavior_pre_update(fn(&mut Scene))`                        | every frame on the scene task between `vPreUpdate` (inputs, auto-chips, hit detection) and `vUpdate`: inputs read, nothing moved yet                                              |
| `set_on_post_behavior_update(fn(&mut Scene))`                             | every frame on the scene task between `vUpdate` and `vPostUpdate`; for changes the update pass would overwrite                                                                    |
| `set_on_after_behavior_post_update(fn(&mut Scene))`                       | every frame on the scene task after `vPostUpdate` (including pod follow) and before animation managers and the camera manager; use `pod.move_to(pos)` or `set_pos` + `update_physics` here |
| `set_on_post_scene_tick(fn(&mut Scene))`                                  | every frame after the scene tick, also in frames that are not rendered                                                                                                                          |
| `set_on_camera_tick(fn() -> Option<CameraTickConfig>)`                    | every frame before the camera manager; return `None` to leave the camera untouched                                                                                                              |
| `set_on_camera_tick_after(fn(&mut Scene))`                                | after the camera manager, in the frames the camera is updated (not while a menu shows a model or the equipment page is open)                                                                    |
| `set_on_after_handle_buttons(fn(&mut CharacterController))`               | every frame during `vPreUpdate` (before auto-chips, may run on a worker thread) right after button presses are read; press or hold actions to inject inputs                                     |
| `set_on_loading_screen_tick(fn() -> bool)`                                | during a loading screen, in the frames in which the built-in tick decided the screen can end; `false` keeps it up for this frame, e.g. until your own data finished loading                     |
| `set_on_frame(fn(&Frame))`                                                | every frame once the update and the draw job are both done, on the main loop thread                                                                                                             |
| `set_on_audio(fn(&Audio))`                                                | every frame on the audio thread                                                                                                                                                                 |

`set_pre_update` returns an `OnUpdateResult`. `Normal` ticks the scene and ends the frame as
usual. `NoRender` ticks the scene and runs `on_post_scene_tick`, then the next tick follows at once
in the same frame, so this tick is never drawn. `NoFrame` skips the scene tick and calls
`pre_update` again at once, in the same frame: return it only for a bounded number of calls, or
the game hangs. When plugins disagree, `NoFrame` wins over `NoRender`, which wins over `Normal`;
every plugin's `pre_update` is called either way.

### Rendering

| Setter                                                                     | Runs                                                                                                                                                                                                                                                                                                                                            |
| -------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `set_on_render_tick(fn(&Present))`                                         | once per present, on the main loop thread after `on_frame`; on D3D11 the immediate context is current and your `queue_render` tasks run right before it; on D3D12 there is no D3D11 context                                                                                                                                                     |
| `set_on_after_present_draw(fn(&Present, &BackBufferView))`                 | once per present, on the main loop thread, after the overlays are drawn, on either D3D11 or D3D12, with `backend()`, `d3d11()`, `d3d12()`, and `read_rgba()`                                                                                                                                                                                    |
| `set_on_draw(fn(&Draw))`                                                   | every frame at the end of the draw job, on its own thread, while the update runs at the same time                                                                                                                                                                                                                                               |
| `set_on_swapchain_resize_pre(fn())` / `set_on_swapchain_resize_post(fn())` | before / after the back buffers are recreated on a window size or resolution change; release, then recreate what you built from them                                                                                                                                                                                                            |
| `set_on_vram_exhausted(fn() -> u64)`                                       | when video memory ran out creating a render target or the swapchain; free what you can and return the bytes freed, the allocation is retried when anyone freed                                                                                                                                                                                  |
| `set_on_shader_create(fn(&mut ShaderCreate))`                              | before a vertex, pixel, or compute shader is compiled on D3D11 or D3D12 (may run on startup or asset-loading worker threads); inspect `stage()`, `backend()`, `name()`, `bytecode()`, `checksum()`, or call `override_bytecode(&[u8])` to validate and substitute replacement bytecode (falls back automatically if device creation rejects it) |
| `set_on_message(fn(&mut WndprocEvent))`                                    | for each window message before it is handled (not `WM_SETCURSOR`, not Alt+F4); `prevent_default(result)` swallows it: the window procedure returns `result` and later plugins do not see the message                                                                                                                                            |

```rust
use nams_sdk::prelude::*;

plugin_config!("my_shader_mod", |options| {
    options.set_on_shader_create(on_shader_create);
});

fn on_shader_create(shader: &mut ShaderCreate) {
    if shader.stage() == ShaderStage::Pixel && shader.name() == Some("SaoMain") {
        let _ = shader.override_bytecode(include_bytes!("my_sao_main.pso"));
    }
}
```

### Scene and world

| Setter                                                           | Runs                                                                                                                                                                                                                                            |
| ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `set_on_scene_state_changed(fn(MainSceneState, MainSceneState))` | on a switch between loading screen, gameplay, fade-out and scene teardown, with the previous and the new state; replaces polling the state every frame                                                                                          |
| `set_on_scene_cleanup(fn(&mut Scene))`                           | when the scene is torn down (phase change, back to the title screen), in the scene's last step. Its entities were already destroyed during the fade-out before it: do not touch objects you kept, drop the handles and state that refer to them |
| `set_on_subphase_changed(fn(i32, u32))`                          | on entering another phase or subphase, with the phase group and the subphase name hash                                                                                                                                                          |
| `set_on_grid_loaded(fn(&Loader, &mut GridLoaderSlot))`           | when the textures and models of a map grid finished loading, on the loader thread                                                                                                                                                               |
| `set_on_room_unload(fn(&mut cRoomReadInfo))`                     | when a room (one streamed map grid) was unloaded; the objects in it are gone                                                                                                                                                                    |
| `set_on_file_read_end(fn(&FileEvent))`                           | once per load when a file finished reading, with its path, handle, type and bytes                                                                                                                                                               |
| `set_on_file_release(fn(&FileEvent))`                            | before a loaded file's bytes are freed; pointers into them are invalid afterwards                                                                                                                                                               |
| `set_on_file_not_found(fn(&FileEvent))`                          | when a requested file does not exist; it has no bytes                                                                                                                                                                                           |
| `set_on_background_music(fn(&str, i32) -> bool)`                 | before a music track starts, with its name (`BGM_…`) and flags; `false` keeps it from playing                                                                                                                                                   |
| `set_on_mruby_script_loaded(fn())`                               | after the Ruby scripting engine compiled a script and NAMS added its Ruby methods; add yours here so HAP scripts can call them                                                                                                                  |
| `set_on_title_menu_transition_out(fn(&mut MainMenuData))`        | when the player picked the title-menu entry that leaves the menu and it switched to `STARTING_TRANSITION_OUT`; the menu goes on from the state you leave                                                                                        |

### Objects

| Setter                                                | Runs                                                                                                                                                                                                                                                                                                                                              |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `set_on_entity_spawned(fn(EntityHandle, eObj))`       | whenever an object is created in the world (enemy, item, prop, player), with its handle and object id; on the creating thread, which can be a job thread                                                                                                                                                                                          |
| `set_on_before_terminate(fn(&mut cObj) -> bool)`      | when an object is about to be deleted, on the deleting thread, which can be a job thread; `true` keeps it alive                                                                                                                                                                                                                                   |
| `set_on_hit_received(fn(&HitEvent))`                  | for every hit an object took in the previous frame, with target, cause, damage type and hit position; at the start of the next frame, before `pre_update`                                                                                                                                                                                         |
| `set_on_damage_dealt(fn(&DamageEvent))`               | after damage applies to a player or `EmBase` enemy, reporting final `applied` HP lost (`health_before - health_after`), `requested`, `health_before`, `health_after`, `cause`, and `KILLING_BLOW` (for damage meters & kill counters); delivered at the start of the next frame. Boss parts and blocks are not `EmBase` objects and send no event |
| `set_on_death(fn(&DeathEvent))`                       | once when an object that had health has none any more, with the cause of its last damage as the killer; at the start of a frame, before `pre_update`                                                                                                                                                                                              |
| `set_on_enemy_damage(fn(&EnemyDamageEvent) -> i32)`   | each time an `EmBase` enemy takes damage, on the thread that applies it, with the enemy, hit metadata, and damage worked out from the base damage and the level difference, before the hit's multiplier, taunt, damage scale and shields; return the damage the hit goes on with. Several plugins are called in turn                              |
| `set_on_player_damage(fn(&PlayerDamageEvent) -> i32)` | each time a player (`Pl0000`) is about to take damage, before health is reduced; return the damage to apply (`0` negates the hit). Several plugins are called in turn                                                                                                                                                                             |

### Player

| Setter                                                                       | Runs                                                                                                                                                                                                                                                                                      |
| ---------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `set_on_vawake_before(fn(&mut Pl0000))`                                      | when a player (`Pl0000`) spawns, before its `vAwake`                                                                                                                                                                                                                                      |
| `set_on_vawake_after(fn(&mut Pl0000))`                                       | when a player spawns, after its `vAwake`                                                                                                                                                                                                                                                  |
| `set_on_post_assemble_meshes(fn(&mut Pl0000, i32))`                          | after a player's meshes are built, with the player and its object id; show or hide meshes here                                                                                                                                                                                            |
| `set_on_controlled_character_changed(fn(PlayerCharacterType))`               | whenever the player gets control of a character: on a switch between 2B, 9S and A2, after a respawn following death, and after a phase jump; with the character now controlled                                                                                                            |
| `set_on_weapon_equipped(fn(i32))`, `set_on_weapon_unequipped(fn(i32))`       | checked at the start of every frame, before `pre_update`: when a weapon of the player's active weapon set changed (equip, weapon-set switch, character switch), when its level changed (unequip, then equip, of the same weapon), and unequip on scene cleanup; with the weapon id        |
| `set_on_accessory_equipped(fn(u32))`, `set_on_accessory_unequipped(fn(u32))` | when the player equips or takes off an accessory (equipping the one already worn takes it off), with the accessory id, which is not the item id; only while the accessories content of NAMS is on                                                                                         |
| `set_on_item_used(fn(EItemId))`                                              | when the player used an item from the inventory                                                                                                                                                                                                                                           |
| `set_on_item_drop_gotten(fn(&mut cObj, u32) -> bool)`                        | when the player picks up a drop or opens a container, before the loot is handed out, with the drop and its loot table id; `true` means you handed it out                                                                                                                                  |
| `set_on_player_exp(fn(i32, bool))`                                           | when the player gains experience, with the amount and whether it is a quest reward; before NAMS decides whether the gain is blocked                                                                                                                                                       |
| `set_on_enemy_hijacked(fn(&mut EmBase, EntityHandle, i32))`                  | when the player hacked into an enemy and took it over, with the enemy, the player's handle and the hack type                                                                                                                                                                              |
| `set_on_control_hack_ended(fn(&mut Pl0000))`                                 | when remote control of a hacked enemy ends and the player is back in their own body                                                                                                                                                                                                       |
| `set_on_footstep(fn(&mut Scene, &FootstepEvent))`                            | for every step the motion of the played character or the partner made in the previous frame, and for every landing; at the start of the next frame, before `pre_update`; with the character, the foot, the kind of step (walk, run, landing), the floor's surface and the foot's position |

### Saves

| Setter                                                       | Runs                                                                                                                             |
| ------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------- |
| `set_on_save_write(fn(i32))` / `set_on_save_loaded(fn(i32))` | right before a save slot is written / after one finished loading, with the slot index; store or read your own data for that slot |

### Rules

- Each setter holds one handler; calling it again replaces the previous one. Only the two
  `set_on_vawake_*` setters add a handler per call.

## Tokens: what a callback may touch

Many callbacks hand your function a first argument such as `&mut Scene` or `&mut Update`. That
value is a **token**. It carries no data. It stands for the thread and the moment of the frame
your function is running in, and the functions in `nierbindings::gameext` that are only safe at
that moment take it as an argument. Calling one of them from the wrong place does not compile.

```text
          ┌ Update ── tasks ── Scene ⇄ Lane ×6 ┐
Window ───┤                                    ├── Frame ──┬─────────┬── Present
          └ Draw ──────────────────────────────┘           └─ Audio ─┘

Init: before the first frame             Loader: grid loader, on its own
```

| Token        | The moment it stands for                                                          | Callbacks that hand it to you                                                                                                                    |
| ------------ | --------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `PluginLoad` | NAMS is loading your plugin, before startup finishes                              | `set_on_init`                                                                                                                                    |
| `Update`     | the main loop's update job: input is read, then the tasks run                     | `set_on_input`                                                                                                                                   |
| `Scene`      | a task is running, and tasks run one at a time, so nothing else changes the world | `set_pre_update`, `set_on_post_behavior_update`, `set_on_post_scene_tick`, `set_on_camera_tick_after`, `set_on_scene_cleanup`, `set_on_footstep` |
| `Frame`      | the main loop after the update and the draw job both finished                     | `set_on_frame`                                                                                                                                   |
| `Draw`       | the draw job, on its own thread, while the update runs at the same time           | `set_on_draw`                                                                                                                                    |
| `Audio`      | the audio thread                                                                  | `set_on_audio`                                                                                                                                   |
| `Present`    | the main loop sorting the render lists and presenting                             | `set_on_render_tick`, `set_on_after_present_draw`                                                                                                |
| `Loader`     | the thread that loads map grids                                                   | `set_on_grid_loaded`                                                                                                                             |

What each token lets a function do:

| To                          | A function asks for              | Tokens that qualify       |
| --------------------------- | -------------------------------- | ------------------------- |
| read or change objects      | `&impl CanTouchEntities`         | `Scene`                   |
| read or change UIs          | `&impl CanTouchUi`               | `Scene`                   |
| play effects                | `&impl CanPlay`                  | `Scene`, `Lane`           |
| read the frame's input      | `&impl CanReadInput`             | `Update`, `Scene`, `Lane` |
| change the frame's input    | `&impl CanWriteInput`            | `Update`, `Scene`         |
| read HAP groups and actions | `&impl CanReadHap`               | `Scene`                   |
| register HAP action classes | `&impl CanRegisterActionClasses` | `PluginLoad`, `Scene`     |

A function can also ask for one token by name, as `request_partner(&mut Scene, …)` does. A custom
HAP action's `on_execute` and `update` receive `&mut Tick<'_, '_>`, whose `tick.token()` returns
`&mut ActionTick`; `ActionTick` qualifies for everything in the table except reading HAP and
registering action classes.

So the token in your callback's signature tells you what that callback is for. `set_pre_update`
hands you `&mut Scene`: there you may read and change objects, UIs and input, and play effects.
`set_on_draw` hands you `&Draw`: none of the rows above accept it.

When the token does not fit, the compiler says so in these words:

```text
error: entities cannot be read or changed in `Draw<'_>`
note: touch entities from a scene callback (`&Scene`); keep the `EntityHandle` between callbacks
```

> **Good to know**
>
> - Pass the token you were given on to the functions you call. Every token also has an
>   `unsafe fn with`, which makes one out of nothing; its safety text states what has to be true,
>   and a plugin callback that needs it is in the wrong place.
> - A token is only valid during the call that handed it to you. It cannot be stored.

## Reaching objects from a callback

Import plain-English aliases and lookup helpers from `nams_sdk::entities` instead of navigating
deep `nierbindings::bindings::...` paths. Each alias is a zero-cost `pub type`, so every
`nierbindings::gameext` method works directly on it:

| What you want | `nams_sdk::entities` | Underlying class | `eObj` ID(s) | How to reach it |
| --- | --- | --- | --- | --- |
| Player (2B, 9S, A2) & AI buddy | `Player` (`FaceAccessory`) | `Pl0000` (`PlFaceMask`) | `pl0000`, `pl0100`, `pl0200` | `get_player()`, `ControlledBehaviorRef::get(scene)`, `player.buddy()` / `player.buddy_mut()` |
| Companion Pod (042 / 153 / C) & laser | `Pod`, `PodLaser` | `BehaviorFunnel`, `BehaviorPodLaser` | `wp3000`, `wp3001`, `wp3002` | `player.get_pod()` / `player.get_pod_mut()` (call `pod.move_to(pos)` in `set_on_after_behavior_post_update`) |
| Flight Unit | `FlightUnit` | `BehaviorFlightUnit` | `pl0010` | `get_all_behaviors_mut::<FlightUnit>()` |
| Enemies & bosses | `Enemy` (`Marx`, `Engels`, `Beauvoir`, `Grun`, `Eve`, `RedGirl`, `KoshiRoshi`, `SphereBoss`, `Stubby`, ...) | `EmBase` (`Em1000`, `Em1100`, `Em3000`, `Em4000`, ...) | `em0000`.., `em1010`, `em1030`, `em1100`..`em8802` | `get_all_behaviors_mut::<Enemy>()` (downcast or filter by `enemy.objID`) |
| Story NPCs & Emil shop | `Npc`, `EmilShop` | `NPC`, `Pl1010` | `pl1000`..`pl2030`, `pl1010` | `get_all_behaviors_mut::<Npc>()` / `get_all_behaviors_mut::<EmilShop>()` |
| Hacking targets & enemies | `HackableTarget`, `SubTowerShield`, `HackingEnemy`, `CreditsEnemy` | `BehaviorHacking`, `Bg6001`, `HackingEnemy`, `EndRollEnemy` | `bg6000`/`bg6001`, `ba2017`/`ba2018` | `get_all_behaviors_mut::<T>()`, `nierbindings::gameext::hacking` |
| Wildlife | `Animal`, `Boar`, `Moose`, `Bird` | `BaAnimal`, `Baa000`, `Baa010`, `Baa020` | `ema000`..`ema020` | `get_all_behaviors_mut::<Animal>()` |
| Pickups, drops, doors, ladders, blocks, chests, camera | `WorldItem`, `DroppedItem`, `Door`, `AutoDoor`, `Ladder`, `MovableBlock`, `Chest`, `AccessPoint`, `Camera` | `BehaviorSetItem`, `BehaviorDropItem`, `BehaviorDoor`, `BehaviorAutoDoor`, `BehaviorLadder`, `BehaviorMovableBlock`, `Ba2014`, `BaAccess`, `cCameraGame` | `ba2014`..`ba2016` | `get_all_behaviors_mut::<T>()`, `world::ladders::LaddersRef`, `camera` |
| Attached behavior extensions | `AttackExt`, `DamageExt`, `CollisionExt`, `LockOnExt`, `CatchExt`, `CommandExt` | `ExAttack`, `ExDamage`, `ExCollision`, `ExLockOn`, `ExCatch`, `ExSendCommand` | - | `behavior.behav_ext_info.get_mut::<LockOnExt>()` |

For the full character, boss, machine, and class hierarchy catalog, see
[Entity and class map](public/docs/content/resources/entity_classes.md).

- `nams_sdk::entities::get_player()` returns `Option<&mut Player>` (`Pl0000`).
- `get_all_behaviors_mut::<T>()` returns every object alive this frame as `&mut T`; the references
  are valid for this frame only. `T` is also the filter: `Actor` (`Behavior`) matches every object,
  and a base class such as `Enemy` (`EmBase`) matches objects of that class and any custom class
  derived from it.
- For a custom `#[derive(CustomBehavior)]` type, `MyClass::instance(behavior)` returns `Some` when
  a behavior belongs to your class (`BehaviorLayout` must be in scope).

`get_all_behaviors_mut` walks every object alive, so use it for occasional sweeps rather than every
frame. When you already hold an `EntityHandle` (from `set_on_entity_spawned`, `DeathEvent`, or an
act event), resolve it directly with `handle.get_behavior::<T>()` / `handle.get_behavior_mut::<T>()`.

Iterating every active enemy in one sweep:

```rust
use nams_sdk::entities::{Enemy, get_all_behaviors_mut};

for enemy in get_all_behaviors_mut::<Enemy>() {
    if enemy.base.health > 0 {
        enemy.base.health = (enemy.base.health / 2).max(1);
    }
}
```

### Memory and lifetime safety

`nierbindings::gameext` provides direct typed wrappers over live process memory rather than isolated
copies:

- **Borrow lifetime:** references returned by helpers such as `game_globals()`,
  `EntityHandle::get_behavior()`, `EntityHandle::get_behavior_mut()`, or `get_all_behaviors()`
  borrow live state on the active tick. Do not store them across frames or across callbacks; keep an
  `EntityHandle` instead and resolve it again when needed.
- **No overlapping `&mut` references:** calling two helpers that return `&mut` to the same live
  object at the same time (for example resolving the same handle twice or holding `&mut` from
  `game_globals()` alongside another mutable reference to the same field) violates Rust aliasing
  rules. Finish with one mutable borrow before taking another.
- **Callback views:** borrowed payloads passed to callbacks (`PlayerDamageEvent`,
  `EnemyDamageEvent`, `ScriptValue`, `Message`, `FileEvent`, `BackBufferView`, `ShaderCreate`) are
  valid only for the duration of that callback invocation. `ModInfo` (from
  `nams_sdk::abi::mod_info()`) stays valid for the lifetime of the process.

## Host services

`nams_sdk::services::host_services()` returns the services NAMS runs for every plugin. Each is a
field with safe methods; all of them can be called from `on_init` on.

| Service                | Purpose                                                                                | SKSE counterpart            |
| ---------------------- | -------------------------------------------------------------------------------------- | --------------------------- |
| `text`                 | HUD log messages and UI strings                                                        | none                        |
| `custom_fst`           | folders of loose data files mounted over `data/`                                       | none                        |
| `effects`              | the effect rules and kept numbers mods declare in TOML                                 | none                        |
| `save`                 | the plugin's own records in a save slot                                                | the serialization interface |
| `messaging`            | messages between plugins                                                               | the messaging interface     |
| `tasks`                | work for the main thread or the render thread                                          | the task interface          |
| `render`               | a command in the frame's order table                                                   | none                        |
| `script`               | Ruby methods for HAP scripts                                                           | native Papyrus functions    |
| `ui`                   | custom in-game UI widgets (`Widget` + `UidBuilder`)                                    | none                        |
| `time`                 | time scale control (`time_manager()`)                                                  | none                        |
| `fps`                  | frame-rate cap control (`fps_manager()`)                                               | none                        |
| `hap_commands`         | HAP receiver methods declared with `hap_command!`                                      | native Papyrus functions    |
| `native_menu_settings` | the plugin's own settings pages in the options menu                                    | none                        |
| `mod_menu`             | localized cards (switches, sliders, steppers, choices, buttons) in the native Mod Menu | none                        |

Plugins can also query runtime host and mod info through `nams_sdk::abi`:
`mod_info()` (`mod_id()`, `mod_version()`, `mod_dir()`, `config_dir()`, …), `nams_version()`,
`graphics_backend()`, `is_plugin_loaded(name)`, and `is_mod_loaded(mod_id)`.

### `text`: HUD log messages and UI strings

`register_tmd(id, text)` stores a text under a name, `show_log(id, duration_frames, icon)` shows
it as a HUD log line; `icon` is an `nierbindings::bindings::UI::sLogCtrlType` value.
`register_mcd_text(event_name, text, font_id)` stores a UI string of the active language that UI
parts find through the hash of `event_name` (`u32::MAX` keeps the default font). To log to the HUD
from a background or network thread, queue the call for the main thread:

```rust
let msg = msg.to_owned();
let idx = LOG_COUNTER.fetch_add(1, Ordering::Relaxed) % 8;
host_services().tasks.add_task(move || {
    let key = format!("MY_PLUGIN_LOG_{idx}");
    let text = &host_services().text;
    text.register_tmd(&key, &msg);
    text.show_log(&key, duration, icon);
});
```

### `custom_fst`: folders of loose data files

A mounted folder mirrors `data/`: a request for `my_mod/custom.dat` finds
`<folder>/my_mod/custom.dat`. `register(path)` mounts a folder for good and returns its handle,
`unregister(handle)` removes it. A slot (`create_slot()`) holds one folder at a time:
`set_slot_path(slot, path)` swaps the folder, `clear_slot(slot)` empties it, which is how an outfit
switcher points the same model paths at another folder. Mounting changes which file the next load
reads; data already loaded stays until it is loaded again. Every mounted folder is one more lookup
per file open. Mounting a folder `dir` into a slot, checking that a file resolves, and clearing it:

```rust
const ASSET_PATH: &str = "my_mod/custom.dat";
let fst = &host_services().custom_fst;
let slot = fst.create_slot();
fst.set_slot_path(slot, &dir.to_string_lossy())
    .ok_or_else(|| format!("{} could not be mounted", dir.display()))?;
if !FileRead::Manager::file_exists(ASSET_PATH) {
    return Err(format!("{ASSET_PATH} is not visible after mounting"));
}
if !fst.clear_slot(slot) {
    return Err("clear_slot returned false".to_owned());
}
```

### `effects`: effect rules and kept numbers

Content files can declare rules that change a named value while their source is active: an
`[effect.<name>]` rule in a weapon, accessory, outfit or item file, or a
`[scenario_flag.effect.<name>]` rule, changes the value under a path such as
`player.flashlight.needs_charge`. A `[[scenario_variable]]` with a `path` is a _kept number_: a
value that lives in the save. The TOML for both is in the content guides
([counters and switches](public/docs/content/23_scenario_variables.md),
[special effects](public/docs/content/11_special_effects.md)); this service
is how a plugin reads them.

| Method                       | Returns                                                                                |
| ---------------------------- | -------------------------------------------------------------------------------------- |
| `flag(path)`                 | whether an active rule switches the path on                                            |
| `number(path, base)`         | `base` with every active rule applied (all `mul`, then all `add`, then the last `set`) |
| `resource(path)`             | a kept number                                                                          |
| `resource_max(path)`         | its cap                                                                                |
| `add_resource(path, amount)` | moves the kept number, capped                                                          |
| `set_resource(path, value)`  | sets the kept number, capped                                                           |

A path no mod declared leaves everything unchanged: `flag` is `false`, `number` returns `base`,
`resource` is `None`, `add_resource` returns `false`.

### `save`: the plugin's own records in a save slot

NAMS keeps a file paired with every save slot (`nams\_internal\custom_save\slot_<n>.bin` inside the install folder, see
[the NAMS save file](public/docs/content/43_nams_save_file.md)); a plugin
stores named sections in it. `write(slot, name, version, bytes)` replaces the section of that name,
`read(slot, name, version)` returns it or `None` when the slot has no section of that name in that
version, and `delete(slot, name)` removes it. Write in `set_on_save_write`, read in `set_on_save_loaded`; both hand you the slot. Prefix
the name with your plugin name and bump `version` when the layout changes:

```rust
let save = &host_services().save;
let bytes = 0x1CE_u32.to_le_bytes();
if !save.write(SAVE_SLOT, SAVE_SECTION, SAVE_VERSION, &bytes) {
    return Err("write returned false".to_owned());
}
let back = save
    .read(SAVE_SLOT, SAVE_SECTION, SAVE_VERSION)
    .ok_or("the section was not found after writing")?;
```

### `messaging`: messages between plugins

`register_listener(sender, callback)` subscribes a closure or function to every message the plugin
named `sender` dispatches from now on (one listener per sender), `unregister_listener(sender)`
removes it, and `dispatch(message_type, payload, receiver)` delivers bytes to every listener of
this plugin, or only to `receiver`. Delivery is synchronous on
the dispatching thread and nothing is queued. The number and the payload layout are a contract
between the two plugins. The example plugin sends an ice cream to YoRHa Protocol whenever an
object spawns:

```rust
const ICE_CREAM: u32 = 0x1CE;

fn entity_spawned(_entity: EntityHandle, _object: eObj) {
    host_services()
        .messaging
        .dispatch(ICE_CREAM, b"ice cream", Some("yorha_protocol"));
}
```

and YoRHa Protocol listens:

```rust
fn on_example_message(message: &Message) {
    if message.sender() == "example_plugin"
        && message.message_type == ICE_CREAM
        && message.payload() == b"ice cream"
    {
        // ...
    }
}

host_services()
    .messaging
    .register_listener("example_plugin", on_example_message);
```

### `tasks`: work for the main thread or the render thread

`add_task(closure)` runs the closure once on the main thread at the start of the next frame,
before any plugin callback of that frame; `add_render_task(closure)` runs it once on the render
thread during presentation on either D3D11 or D3D12, receiving a `&BackBufferView` valid during
the call. Both take `Send` closures, so a worker thread can hand work to the main or render thread:

```rust
host_services().tasks.add_task(|| TASK_RAN.store(true, Ordering::SeqCst));

let _ = host_services()
    .tasks
    .add_render_task(|view: &BackBufferView| {
        let ok = view.d3d11().is_some() || view.d3d12().is_some();
        RENDER_TASK_RAN.store(ok, Ordering::SeqCst);
    });
```

### `render`: a command in the frame's order table

Each frame renders as a list of commands sorted into numbered slots. Each slot begins with
a begin command, then the model draws of that slot, then an end command.
`add_pass(at, callback)` submits your own command every frame. `at` says when: `PassAt::Before(stage)`
or `PassAt::After(stage)` with a `FrameStage` (`DepthPrepass`, `Shadows`, `Ssao`, `OpaqueMeshes`,
`AlphaMeshes`, `AntiAliasing`, `Filters`, `ToneMap`, `Ui`), or `PassAt::Slot(slot, point)` for a
moment no stage names. It returns a `RenderPass`: dropping it stops the command, `keep()` leaves it
registered for as long as the plugin is loaded. A refusal is a `RenderPassError` that says why.
`add_pass_ordered(at, order, callback)` fixes the order among commands at the same moment.

The callback receives `cGraphicsRenderContext` and a `RenderPassInfo` (`slot()`,
`layer()`, `order()`), on the render thread. The slots behind every stage are documented on `PassAt`,
the state contract on `RenderApi`, both in `public/nams_sdk/src/services/render.rs`. Registering a
pass after the opaque meshes:

```rust
fn on_pass(_context: &mut cGraphicsRenderContext, info: &RenderPassInfo) {
    PASS_RUNS.fetch_add(1, Ordering::SeqCst);
    SLOT.store(info.slot() as u32, Ordering::SeqCst);
}

let pass = host_services()
    .render
    .add_pass(PassAt::After(FrameStage::OpaqueMeshes), on_pass)?;
// Keep the pass registered (or store `pass` in a static `ArcSwapOption` to unregister on drop).
pass.keep();
```

### `script`: Ruby methods for HAP scripts

`register_module_function(module, name, argc, closure)` defines `Module.name(args)` in the built-in
mruby, now and again after every script compile, and `unregister_module_function(module, name)`
detaches your closure from it: the method stays defined in the running mruby and returns `nil`.
Arguments arrive as `ScriptValue` (nil, bool,
int, float, text; integers are 32-bit, a text is valid during the call) and the closure returns a
`ScriptReturn`. A plugin owns the names it registered; a second plugin's attempt to register the
same name returns `false`. The example plugin adds:

```rust
host_services()
    .script
    .register_module_function("Nams", "example_ice_cream", 1, |args| {
        let flavour = args.first().and_then(|v| v.as_str()).unwrap_or("classic");
        ScriptReturn::Text(format!("{flavour} ice cream from example_plugin"))
    });
```

and a HAP or mod script calls
`Nams.example_ice_cream("chocolate")` and gets `"chocolate ice cream from example_plugin"`.

### `native_menu_settings`: the plugin's own settings pages in the options menu

`add(category, page)` puts a `SettingsPage` into the options menu: a row at the end of `category`
opens it. `SettingsCategory` lists the tiles in menu order: the six built-in categories plus Screen
(NAMS) and the NAMS tile. A page holds rows made with `toggle` (On/Off),
`list` (one of several labels), `slider` (the steps 0 to `steps`) and `page` (a row that opens
another page). Every row has a key, a name, and a help text shown while it is selected. A
`MenuText` is one text for every language; `with(language, text)` replaces it for one language
(`jp`, `us`, `fr`, `it`, `de`, `es`, `kr`, `cn`, `tw`).

`get` gives the value a row shows and is called whenever the row is drawn; `set` receives the
value the player picked, on the next frame. The values stay the plugin's, so keep and save them
yourself, for example in a file under `mod_info().and_then(|m| m.config_dir())`. Pages show from the next time the
options menu opens. `add` returns `false` when NAMS refused the page, for example a page key the
plugin used before, a page without rows, a list without labels or with more than 256, a slider
without steps, or while NAMS's in-game settings are switched off; none of it is shown then. Adding a
settings page to the NAMS tile:

```rust
let page = SettingsPage::new("my_settings", "My Settings", "Configure My Mod.")
    .toggle(
        "toggle",
        "Enable Feature",
        "Turns the feature on or off.",
        || TOGGLE.load(Ordering::SeqCst),
        |on| TOGGLE.store(on, Ordering::SeqCst),
    )
    .list(
        "list",
        "Mode",
        "Selects the active mode.",
        ["Alpha", "Beta", "Gamma"],
        || LIST.load(Ordering::SeqCst),
        |index| LIST.store(index, Ordering::SeqCst),
    );
host_services()
    .native_menu_settings
    .add(SettingsCategory::Nams, page);
```

### `mod_menu`: cards in the Mod Menu

`add(card)` registers a `ModMenuCard` in the native in-game **Mod Menu** with controller, mouse,
and keyboard navigation. Build a card with `switch`, `slider`, `stepper`, `choice`, `button`,
`.unit(...)`, and `.info(...)`; `ModMenuText::new("English").de("Deutsch").jp("日本語")` provides
localized labels. Like `native_menu_settings`, `get` is polled while the menu is open and `set`/`run`
execute on the main thread:

```rust
use std::sync::atomic::{AtomicBool, Ordering};

use nams_sdk::services::{ModMenuCard, ModMenuText, host_services};

static FAST: AtomicBool = AtomicBool::new(false);

fn fast() -> bool { FAST.load(Ordering::Relaxed) }
fn set_fast(on: bool) { FAST.store(on, Ordering::Relaxed); }

const TITLE: ModMenuText = ModMenuText::new("My Mod");
const FAST_MODE: ModMenuText = ModMenuText::new("Fast mode").de("Schneller Modus");

host_services()
    .mod_menu
    .add(ModMenuCard::new(TITLE).switch(FAST_MODE, fast, set_fast));
```

Standalone Ruby scripts can register cards into the same Mod Menu with `Nams.mod_menu` (see
[Tutorial 1](#tutorial-1-your-first-ruby-script-and-mod-menu-card)).

## Finding a game function or field

`nierbindings` plays the role CommonLibSSE and the Address Library play for SKSE plugins: the
game's types with exact layouts, and its functions resolved against the module at runtime. Both
are generated from the team's Ghidra project; the generated files are under
`nams/nierbindings/src/bindings/`.

- **Functions** are in `funcgen.rs`, one `ghidra_func!` line each with the argument names and
  types. Import one from `nierbindings::bindings::funcgen::Funcs` and call it. Search the file for
  the class or verb you need. A name ending in `_maybe` means the function or field has not been
  identified yet.
- **Types and their fields** are in `structs.rs`; **globals** in `basemodel.rs`, reached through
  `game_globals()`.
- **Helpers**: `nams/nierbindings/src/gameext/` holds the hand-written helpers (entities, handles,
  HAP, UI, effects, mruby). When a helper exists for a raw function, the raw one carries a
  deprecation note naming it.

## Hooking a game function

> [!WARNING]
> **Direct `.proxy(..)` hooks are deprecated and unsupported.** Installing a direct proxy can
> break on new NAMS updates and collides with NAMS's own hooks or any other plugin proxying the
> same function (NAMS emits both a compile-time deprecation warning and a runtime log warning on
> install). Never use `ReadProcessMemory`, byte/signature scanning, or hardcoded binary offsets
> (raw `ProxyT` construction is unavailable in public builds). Prefer `InitOptions` callbacks and
> `nierbindings::gameext` wrappers; if none covers what you need, open an issue and request a
> coordinated host callback instead.

Every function in `funcgen.rs` can be detoured: `.proxy(..)` puts your closure in front of it and
hands the closure the next function as its last argument. The closure runs on every call to that
function, on its calling threads. Halving the damage every enemy takes:

```rust
use nierbindings::bindings::funcgen::Funcs::EmBase_CalculateDamage;
use nierbindings::gameext::threads::PluginLoad;

fn on_init(_load: &mut PluginLoad) {
    unsafe {
        EmBase_CalculateDamage.proxy(|em, base_dmg, level_diff, next| {
            next(em, base_dmg / 2, level_diff)
        });
    }
}
```

`EmBase::CalculateDamage(this, base_dmg, level_diff)` computes the damage for an enemy hit; the
hook passes half of `base_dmg` on. (For enemy damage in real plugins, use `set_on_enemy_damage`
instead of hooking; this example only shows `.proxy(..)`.)

- Install hooks in `on_init` or `on_dll_main`; the target image (`NieRAutomata.exe` under
  `nams.dll`, or `game.bin` under `NAMS.exe`; see [How NAMS works](#how-nams-works)) is loaded
  before either runs.
- The closure must be `'static`: it can capture what it owns (`move` an owned value in, or read a
  `static`), not a borrowed local.
- A hook stays installed for the rest of the process; there is no call that removes it.
- `proxy` is `unsafe`: the compiler holds the closure to the function's `ghidra_func!` line, but a
  `ghidra_func!` line that does not match the game function, or a closure that breaks what the
  function's callers rely on, is undefined behavior.

## Entity files

Entity files live anywhere under a mod's `entities/`; NAMS scans every subfolder.

**For these kinds the file name carries the kind:** `entity`, `item`, `quest`, `weapon`,
`weapon_patch`, `outfit`, `accessory`, `mail`, `novel`, `archive`, `reward`, `voice_bank`,
`char_name` and `map`. The name is `<kind>_<name>.toml`: the kind, an underscore, and the
content's `name`, or its `id` for kinds whose ids are numbers. If the file does not state the
`name` (or `id`) inside, NAMS takes it from the file name.

Any other file is read table by table: each top-level key is a kind (`[[music]]`, `[[phase]]`,
…), whatever the file is called. That is why `em1200.toml` holding `name` and `class` is not an
entity file: NAMS logs `unknown entity kind 'name'` and `unknown entity kind 'class'`. A `.json`
file names its kind in a top-level `kind` field.

Each kind has its page in the [content guides](public/docs/content/README.md).
The `entity` kind, which registers an object with a behavior class, takes these fields:

| Field      | Required | Meaning                                                                                                                                                                                                                                                                                                                                                                                   |
| ---------- | -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`     | yes      | The object name. Its archives are `data/em/em1200.dat` and `.dtt`.                                                                                                                                                                                                                                                                                                                        |
| `class`    | no       | The class published by a plugin. Without it the object uses the vanilla class of its template.                                                                                                                                                                                                                                                                                            |
| `template` | no       | Base object whose construction entry is copied (class, update lane, and flags; archive files are not copied). Defaults to the `?000` object of the id's block (`em1000` for `em1200`). When `class` is set, your constructor and class name replace the template's. If no object exists at the default, NAMS logs `no vanilla object 0x… to copy for 0x21200`; set `template` explicitly. |
| `lane`     | no       | 0 to 17. Overrides the update lane. `em1000` uses lane 5 (shared by 138 of the 239 built-in `em` objects); the player runs in lane 3. Values outside `0..=17` log `lane N is outside 0..=17`.                                                                                                                                                                                             |
| `[intel]`  | no       | Adds the object's intel entry (the in-game enemy database); see [intel](public/docs/content/42_intel.md).                                                                                                                                                                                                                                                           |

## Behavior classes

A behavior class is a `#[repr(C)]` struct with `#[derive(CustomBehavior)]` from
`nierbindings::gameext::custom_behavior`. `#[behavior(key = "…", class = "…")]` names it: `key` is
what an entity file's `class` picks, and `class` is the runtime class name. Classes are
published when the DLL is loaded; no registration call in `on_init` is needed. For a full
end-to-end walkthrough, see [Building a custom enemy](public/docs/custom_enemy.md).

### Base classes

The first field is marked `#[base]` and holds the base class yours extends. Enemies use
`EmBase`, so an enemy's first field is `#[base] base: EmBase`.

| `#[base]` type    | Used by                                                                  |
| ----------------- | ------------------------------------------------------------------------ |
| `Behavior`        | the root of the behavior classes; objects with no vanilla specialisation |
| `BehaviorBa`      | background actors                                                        |
| `BehaviorBg`      | background objects                                                       |
| `BehaviorAnim`    | animated background actors                                               |
| `BehaviorAppBase` | players, enemies and NPCs                                                |
| `EmBase`          | enemies (built on `BehaviorAppBase`)                                     |
| `BehaviorItem`    | items (see below)                                                        |
| `BehaviorSetItem` | complete pickups (see below)                                             |

The two item classes in detail:

- `BehaviorItem`: an item that reads which item it is from the `ItemTable` parameter of its layout
  entry on spawn (see [save state](public/docs/hap/_save_state.md)) and can pull itself towards a
  close player. On its own it does not glow, shows no prompt and never gives the item.
- `BehaviorSetItem`: a complete pickup on top of `BehaviorItem`: glows, shows the interact prompt,
  plays the player's pickup animation, gives the item, fades out and stays gone in the save. With
  object flag `0x1000` the interact button sends the HAP signal `ON_CHECK` (see
  [signals](public/docs/hap/_signals.md)) instead. Map markers, auto collect and the
  money/hacking/pod rewards exist only for vanilla item ids; a new id still gets prompt and pickup.

### Fields

Every other field is initialized at object construction with `Default::default()`
or with the value of `#[init(default = …)]`, and dropped when the object is removed. A field marked
`#[attach]`, such as a `CommandReceiver`, is also entered into the object's extension list right
after; that has to happen before the spawn, which fills the list.

### Hooks

The hooks are the methods of `BehaviorHooks`; `impl BehaviorHooks for MyBehavior {}` is required, every
method in it is optional. The SDK calls the vanilla method of the base class around each one.

| Hook               | Runs                                                                                            |
| ------------------ | ----------------------------------------------------------------------------------------------- |
| `on_spawn`         | after the vanilla spawn, when it succeeded; `false` fails the spawn, as a vanilla class would   |
| `pre_update`       | every frame, after the vanilla pre-update                                                       |
| `update`           | every frame, before the vanilla update, which ends by putting the model where the object stands |
| `skip_base_update` | asked after `update`; `true` skips the vanilla update and `after_update` this frame             |
| `after_update`     | every frame, after the vanilla update                                                           |
| `on_free`          | when the object is removed, before its fields are dropped and the vanilla class frees it        |

A base class with methods of its own adds a second trait, required next to `BehaviorHooks` for a
class built on it:

| Trait          | For `#[base]`     | Hooks                                                                                             |
| -------------- | ----------------- | ------------------------------------------------------------------------------------------------- |
| `EmBaseHooks`  | `EmBase`          | `try_dodge`, `on_damage`, `update_camera_alpha`, `viewer_counter_total`, `viewer_counter_current` |
| `SetItemHooks` | `BehaviorSetItem` | `on_pickup`, after the vanilla pickup gave the item                                               |

A hook that returns `Option` leaves the decision to the vanilla method with `None`.

### The field chain

Your struct wraps the vanilla class, which wraps its own base: `self.base` is the `EmBase` and
`self.base.base` the `BehaviorAppBase`. Below that the fields are no longer called `base`:
`BehaviorAppBase` holds a `Behavior`, which holds a `cObj`, which holds a `cModel`. Those levels
are reached by deref:

```text
┌─ Creeper ──────────────────────────────────────────────┐
│  fuse: f32                                             │
│  base: ┌─ EmBase ─────────────────────────────────┐    │   self.base
│        │  (enemy fields)                          │    │
│        │  base: ┌─ BehaviorAppBase ───────────┐   │    │   self.base.base
│        │        │  health, max_health, …      │   │    │
│        │        │  ┌─ Behavior ────────────┐  │   │    │   reached by deref:
│        │        │  │ state, …; cObj below  │  │   │    │   self.state
│        │        │  └───────────────────────┘  │   │    │   self.terminate()
│        │        └─────────────────────────────┘   │    │
│        └──────────────────────────────────────────┘    │
└────────────────────────────────────────────────────────┘
```

The struct derefs to `Behavior`, the root of the behavior classes, which itself derefs to `cObj`
and `cModel`. That is why `self.state` and `self.set_animation_state(..)` (on `Behavior`) and
`self.terminate()` (on `cObj`) need no `.base`, while health needs `self.base.base`.

### Animation

`set_animation_state(state, substate, param_4, variant)` is the vanilla state switch. `Neutral` is
the state in which an enemy stands and plays its idle animation.

## Player states and act events

The player's movement state machine is `Pl0000::HandleMovementState`: every frame it runs the case
for the player's current `state`. A custom `PlayerState` adds a new state case; while active, your
`enter` and `update` handlers drive the player directly (for dashes, custom moves, cut-in actions,
or grab states).

You can enter a custom state directly on the scene thread with `player.set_custom_state(&MY_STATE)`.
When a state needs to be triggered from another object's worker lane (such as an enemy grabbing the
player), queue a `CustomActEvent` instead so the request crosses safely to the main thread:

```text
  Creeper::update      ActEventManager        CustomActEvent start     Pl0000
  (on its lane)        (runtime)              (main thread)            (the player)
       │                     │                      │                      │
       │ CREEPER_CATCH       │                      │                      │
       │  .push(handle)      │                      │                      │
       │────────────────────▶│                      │                      │
       │                     │ tick: at most one    │                      │
       │                     │ event per frame      │                      │
       │                     │─────────────────────▶│ start_catch(source)  │
       │                     │                      │ is_uninteractable()? │
       │                     │                      │─────────────────────▶│ no
       │                     │                      │ set_custom_state(    │
       │                     │                      │  &HELD_BY_CREEPER)   │
       │                     │                      │─────────────────────▶│ state = held_by_creeper
       │                     │                      │                      │
       │                     │                      │       first frame    │ enter: start the clip
       │                     │                      │       every frame    │ update: drive root motion
       │                     │                      │       while held     │
       │                     │                      │                      │ check_anim_done
       │                     │                      │                      │ → StateOutcome::Neutral
```

```rust
use nierbindings::bindings::Animation::Motion::MotionNodeFlags;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::gameext::act_event::CustomActEvent;
use nierbindings::gameext::animations::AnimSlot;
use nierbindings::gameext::custom_behavior::{PlayerState, StateOutcome};
use nierbindings::gameext::get_player;
use nierbindings::inventory;

pub const HELD_BY_CREEPER: PlayerState = PlayerState::new("held_by_creeper", enter, update);
pub const CREEPER_CATCH: CustomActEvent = CustomActEvent::new(8, start_catch);

inventory::submit! { HELD_BY_CREEPER }
inventory::submit! { CREEPER_CATCH }

fn enter(pl: &mut Pl0000) {
    pl.play_animation_once(
        c"em/em1076.dat/pl0000_0120",
        Some(AnimSlot::PRIMARY),
        0.0,
        MotionNodeFlags::None,
        1.0,
        -1.0,
        1.0,
    );
}

fn update(pl: &mut Pl0000) -> StateOutcome {
    pl.tick_anim_with_root_motion(1.0, 1.0, 1.0, 1.0);
    if pl.check_anim_done(AnimSlot::PRIMARY) {
        return StateOutcome::Neutral;
    }
    StateOutcome::Continue
}

fn start_catch(_source: EntityHandle) {
    let Some(player) = get_player() else {
        return;
    };
    if player.is_uninteractable() {
        return;
    }
    player.set_custom_state(&HELD_BY_CREEPER);
}
```

In the creeper's `update`, when it has reached the player:

```rust
CREEPER_CATCH.push(self.get_handle());
```

### The state

- `PlayerState::new(name, enter, update)` declares the state and `inventory::submit!` publishes it
  when the DLL loads.
- `player.set_custom_state(&HELD_BY_CREEPER)` enters it. It returns `false` when the state is not
  published, or another plugin published a state of the same name first; the load log names
  such a name.
- `enter` runs on the state's first frame, `update` on every frame, the first one right after
  `enter`. `update` returns `Continue` to stay, `Neutral` to leave for the player's neutral state,
  or `Switch(&OTHER)` to enter another state of your own; a switch that cannot enter `OTHER` goes
  to neutral instead. When `enter` or `update` leaves the state itself, the rest of that frame's
  handling is skipped.
- `play_animation_once` plays a clip on the player by path; the clip here is the player's held
  animation that the enemy's archive ships (`pl0000_0120.mot` inside `em1076.dat`).
  `tick_anim_with_root_motion` moves the player with the clip's root motion; `check_anim_done` is
  true when the clip has ended.
- A state that holds the player the way the vanilla scripted states do calls
  `hold_scripted_state()` in `enter` and `update`: it keeps the hit flags, lets only act events
  below 9 run and blocks shooting. The player's update clears the first two every frame; the
  shooting block is a timer that runs out a moment after the state ends.

### The request

An enemy's `update` runs on its behavior lane, where it must not change the player. It queues an
act event instead; `ActEventManager` collects them and NAMS starts yours right
after the manager's tick, on the main thread.

- `CustomActEvent::new(number, start)` declares the event and `inventory::submit!` publishes it.
  `start` gets the handle of the object that queued it.
- The number is the event's priority. Per frame the tick runs at most one event, the lowest number
  among those it considers; when several objects queued the same number, the one nearest the player
  wins. While a cutscene or a caption runs, nothing runs. While a scripted player state or a menu
  suppresses act events, only numbers below 9 run.
- Built-in events reserve 0–7, 10–14, 20–21, 30, 40–42, 50–51, and 60–62; declared as a
  `const`, a reserved number or one from 320 up fails the build. 8 is the only free number below 9. A number another plugin published first is refused: the load log names it, and `push`
  queues nothing.
- `CREEPER_CATCH.push(handle)` queues it from the enemy and returns whether it did; the manager
  locks, so it is safe from a lane.
- `player.is_uninteractable()` says whether events and grabs have to leave the player alone right
  now; check it before entering the state.

## HAP commands

A HAP command is a method without arguments that HAP scripts and `SendCommand` actions can call
on an object: the player, enemies, NPCs, HAP actions, about 80 receiver classes in all. It is the
closest thing NAMS has to a native Papyrus function.

```rust
use nierbindings::hap_command;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;

hap_command!(Pl0000, exampleHello, fn example_hello(player: &mut Pl0000) {
    // ...
});
```

- The three arguments are the receiver type, the name the script uses, and the Rust function.
- Register it once in `on_init` with `host_services().hap_commands.register(exampleHello)`. It
  returns `false` when that receiver and name are already registered with another handler. NAMS
  itself owns `setFearLv1` to `setFearLv4`, `clearFear` and `drinkLiquor` on `Pl0000`.
- Scripts then call it as `player.exampleHello`.

## Custom HAP actions

A HAP action is one node of a package's XML. A custom action is a Rust struct whose first field is
the vanilla action it extends, plus the fields the action's XML carries.
[`mods/example_plugin/src/advanced/custom_action.rs`](mods/example_plugin/src/advanced/custom_action.rs) is the complete version
of this, with its imports:

```rust
#[derive(CustomAction)]
#[action(name = "ExampleAction")]
#[repr(C)]
pub struct ExampleAction {
    #[base]
    base: EntityLayoutAction,
    #[field("count", default = 1)]
    count: i32,
}

impl CustomAction for ExampleAction {
    fn on_execute(&mut self, _tick: &mut Tick<'_, '_>) {
        info!("ExampleAction: count = {}", self.count);
    }
}
```

- The `#[base]` field is the vanilla action the struct extends; the SDK constructs it and reads its
  own properties (here the layouts of `EntityLayoutAction`).
- `#[field("count", default = 1)]` is one property of the action's XML. It starts at the default
  and is read when the package is parsed; a property the XML leaves out keeps the default. A field
  marked `#[runtime]` instead is not in the XML; it holds the action's own state.
- The methods of `CustomAction` are optional hooks, each running after the base's own handler;
  `on_execute` runs when the HAP executes the action.
- The action's `<code>` in the XML is the CRC32 of `name`: standard zlib CRC32 over the bytes,
  `0x6718686c` for `ExampleAction`. The type id is the same CRC32; a name whose CRC32 is below
  `0x10000` collides with built-in type ids and fails the build.
- Register it in `on_init` with `custom_action::register::<ExampleAction>(load)`. It returns `false`,
  without a log line, when a node with the same name CRC or type id already exists.

---

# Part IV: Troubleshooting

NAMS writes its messages to `logs/nams.log` in its host folder (`<install folder>/nams/` with
`nams.dll`, or next to `NAMS.exe`); each plugin writes its own to `logs/<plugin name>.log` in the
same folder. A successful plugin load logs:

```text
[NAMS] Mod 'my_mod' 1.0.0: loaded plugin 'my_plugin' 0.1.0
```

### Loading

| In the log                                                                         | Meaning                                                                                                                                                                           |
| ---------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `… exports no nams_plugin_entry: not a NAMS plugin`                                | The DLL was not built against `nams_sdk`; it is not a NAMS plugin.                                                                                                                |
| `This mod needs a newer NAMS than the one installed: …`                            | The plugin was built with a newer SDK than your installed NAMS. Update NAMS or rebuild against an older SDK tag.                                                                  |
| `This mod was built with SDK …, whose plugin interface NAMS … no longer supports.` | The plugin's interface version does not match this NAMS, or the plugin never registered with `plugin_config!`. Rebuild against the SDK matching your NAMS, with `plugin_config!`. |
| `This mod uses N addresses unknown to this NAMS (…)`                               | The plugin references bindings this NAMS build does not know. Update NAMS or rebuild against a matching SDK.                                                                      |
| `[NAMS] skipping disabled mod: "my_mod"`                                           | The mod is switched off: the launcher lists it in `nams/disabled_mods.toml`.                                                                                                      |
| Nothing from the plugin at all                                                     | Wrong `plugin =` path in `mod.toml`, or the mod is switched off (the line above).                                                                                                 |
| The process closes right after start, with a panic message in the log              | A panic in plugin code is not caught by NAMS; it ends the process.                                                                                                                |
| `Mod 'x' requires plugin 'y', but it is not loaded`                                | The mod depends on a plugin that is missing or disabled; its entities and data are skipped.                                                                                       |

### Entities and classes

| In the log                                                                             | Meaning                                                                                                                                              |
| -------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `unknown behavior class 'x'`                                                           | An entity file names a `class` no loaded plugin published. Check the spelling against `#[behavior(key = "…", class = "…")]`.                         |
| `0x… is a vanilla object id`                                                           | The entity's `name` collides with a built-in object id; pick another.                                                                                |
| `[Native] …\em1200.toml [name]: unknown entity kind 'name'` (and the same for `class`) | The entity file has no kind prefix, so NAMS read each of its top-level keys as a kind. Name it `entity_em1200.toml`.                                 |
| `no vanilla object 0x… to copy for 0x21200`                                            | No built-in object exists at the default template; set `template` explicitly.                                                                        |
| `lane N is outside 0..=17`                                                             | `lane` is out of range.                                                                                                                              |
| The class loads but the enemy never appears                                            | The archives are missing or not named after the object, the layout entry's `objId` differs from `name`, or the entity file is not under `entities/`. |
| Two plugins publish the same class name                                                | The second is ignored and logs a warning in the plugin log.                                                                                          |

### Silent failures

| Symptom                                           | Meaning                                                                                                                                                  |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `custom_action::register` returns `false`         | The name CRC or type id is already taken; nothing is logged.                                                                                             |
| `set_custom_state` returns `false`                | No player state of that name is registered, or the name belongs to a state another plugin published.                                                     |
| `script.register_module_function` returns `false` | Another plugin owns that `Module.name`, the module or name is empty or contains a NUL byte, `argc` is above 31, or 256 functions are already registered. |

---

# Part V: Background

## Repository layout

| Path                                                                                                | Content                                                                                                                                                                                                                  |
| --------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`public/nams_sdk/`](public/nams_sdk)                                                               | `plugin_config!`, `InitOptions`, the host services, the loader ABI                                                                                                                                                       |
| [`public/nams_sdk_derive/`](public/nams_sdk_derive)                                                 | procedural derive macros (`CustomBehavior`, `CustomAction`, `Abi`)                                                                                                                                                       |
| [`nams/nierbindings/src/gameext/`](nams/nierbindings/src/gameext)                                   | high-level Rust gameplay API: 5,400+ functions across 37 modules (player, combat, AI, spawning, camera, rendering, HAP, UI, saves)                                                                                       |
| [`nams/nierbindings/src/bindings/`](nams/nierbindings/src/bindings)                                 | generated types and 1,300+ function bindings underneath `gameext`: `structs.rs`, `funcgen.rs`, `basemodel.rs`                                                                                                            |
| [`public/docs/reference/`](public/docs/reference/README.md)                                         | generated API index across `nams_sdk` and every `nierbindings::gameext` module, one page per subject                                                                                                                     |
| [`public/docs/content/`](public/docs/content/README.md) | content guides: mod folder, items, weapons, quests, phases, layouts, intel, and Ruby scripts                                                                                                                             |
| [`public/docs/hap/`](public/docs/hap/README.md)                                                     | HAP reference: packages, groups, actions and fields, areas, conditions, signals, and script methods                                                                                                                      |
| [`crates/bindings_enums/`](crates/bindings_enums)                                                   | generated enums                                                                                                                                                                                                          |
| [`mods/example_plugin/`](mods/example_plugin)                                                       | buildable example plugin split into `src/basic/` (combat, settings, saves), `src/world/` (spawning, raycast, camera, lights, particles), and `src/advanced/` (custom behaviors, actions, player states, Ruby, messaging) |

## How NAMS works

NAMS builds from one loader core into two host forms:

- **`nams.dll` (proxy DLL; 2026+ Steam builds):** placed in the install folder
  as `dinput8.dll`, `dxgi.dll`, or `d3d11.dll`, forwarding the real system exports to `System32`.
  When `NieRAutomata.exe` starts, `DllMain` hooks its PE entry point; before startup runs, NAMS
  sets `NAMS_HOST_DIR` to `<install folder>/nams`, initializes the loader and plugins, restores the
  entry bytes, and jumps back to `NieRAutomata.exe`. Pass `--vanilla` to bypass mods or `--console`
  to open a log window.
- **`NAMS.exe` (standalone host + CLI; all supported builds, including 2021):** prepares a loadable
  copy of `NieRAutomata.exe` once into `runtime/game.bin` (leaving `NieRAutomata.exe` untouched)
  and loads `game.bin` as a DLL inside its own process. It also provides CLI commands (`info`,
  `verify`, `mods`, `plugins`, `textures`, `rebuild`, `mcp`).

```text
  Mode A: nams.dll (dinput8/dxgi/d3d11.dll)   Mode B: NAMS.exe (standalone host)
  NieRAutomata.exe loads nams.dll             NieRAutomata.exe ──converted once──▶ runtime/game.bin
                  │                                                                       │
                  └───────────────────────┐   ┌───────────────────────────────────────────┘
                                          ▼   ▼
  ┌─ running process ─────────────────────────────────────────────────────┐
  │                                                                       │
  │   ┌─ target image (NieRAutomata.exe or game.bin) ────────────────┐    │
  │   │   file system        object table        mruby               │    │
  │   └───────▲───────────────────▲──────────────────────▲───────────┘    │
  │           │                   │                      │                │
  │   every mod's data/    every mod's entities/     NAMS host            │
  │   mounted as a layer   construction entries,     hooks target image,  │
  │                        items, quests, …          runs host services,  │
  │                                                  fans callbacks to:   │
  │                                                        │              │
  │   ┌─ plugin DLLs: <host>/plugins/, then one per mod ───▼─────────┐    │
  │   │   yorha_protocol.dll      my_plugin.dll      …               │    │
  │   └──────────────────────────────────────────────────────────────┘    │
  └───────────────────────────────────────────────────────────────────────┘
```

Everything else follows from that:

- **Manager.** The YP Launcher installs mods from folders or archives (`.zip`, `.7z`, `.rar`,
  `.tar`, `.gz`, `.bz2`) into `nams/mods/` and manages load order, disabled mods, and profiles via
  plain TOML files next to it. It launches with `nams.dll` or `NAMS.exe` (via Wine/Proton on Linux
  and macOS), detects companion tools (ReShade, 3DMigoto, LodMod, NAIOM), bundles the content
  guides, and includes scaffolding builders for new mods.
- **Bindings.** `structs.rs` defines runtime types as compile-time layout-checked `#[repr(C)]`
  structs, and `funcgen.rs` exposes bound functions resolved at plugin load time. Both are
  generated from the team's Ghidra project.
- **Hooks.** Every function in `funcgen.rs` can be detoured with `.proxy(..)` (see
  [Hooking a game function](#hooking-a-game-function)). The callbacks of `InitOptions` are such
  hooks, installed by NAMS and fanned out to every plugin.
- **Classes.** `#[derive(CustomBehavior)]` copies the base class's vtable into your DLL and
  replaces the spawn, update and free slots and the slots of the hooks the base class adds. The
  entity file then registers a construction entry for your object id, copied from the `template`
  object with your constructor and class name. NAMS answers lookups of that id with it, so your
  class constructs and ticks alongside built-in objects.

## Credits

- **NAMS Team and contributors** for the loader, SDK, reverse engineering, bindings, and documentation.
- **NieR:Automata modding community** for format research and companion authoring tools referenced in the guides:
  - [NieR2Blender2NieR](https://github.com/WoefulWolf/NieR2Blender2NieR) (WoefulWolf and contributors)
  - [nier_cli](https://github.com/ArthurHeitmann/nier_cli), [F-SERVO](https://github.com/ArthurHeitmann/F-SERVO), and [NierDocs](https://github.com/ArthurHeitmann/NierDocs) (ArthurHeitmann and contributors)
- **Open-source ecosystem:** [Ghidra](https://ghidra-sre.org/), [mruby](https://mruby.org/), AMD `win-libm`, [zlib](https://zlib.net/), and the Rust crate authors (`windows`, `serde`, `syn`/`quote`/`proc-macro2`, `inventory`, `tracing`, `arc-swap`, `bytemuck`, `bitcode`, `crossbeam-queue`, `ctor`, `encoding_rs`). See [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) for full third-party license notices.

## Disclaimer

NAMS, the NAMS SDK, and YoRHa Protocol are independent, unofficial community modding projects.
They are not affiliated with, endorsed by, sponsored by, or otherwise connected to **Square Enix Co., Ltd.** or **PlatinumGames Inc.**

_NieR:Automata_ and all related titles, characters, trademarks, and assets are the property of Square Enix Co., Ltd. and PlatinumGames Inc.

- **No copyrighted assets:** This repository contains no copyrighted game files, assets, or binaries. A legitimate, legally owned PC copy of _NieR:Automata_ is required to use NAMS or any mod built with this SDK.
- **Reverse-engineered interfaces:** All struct layouts, bindings, scripting references, and method catalogs are produced through independent reverse engineering for interoperability and modding. Names and descriptions reflect community analysis and may change across updates.
- **No warranty:** Provided "as is" without warranty of any kind. Back up your save files before installing mods or running custom scripts.

## License

Copyright (C) 2026 NAMS Team, GNU GPL v3.0 only (`LICENSE`). A plugin links this code, so the
GPL's terms apply to a plugin you distribute; contact the NAMS Team if you need other terms.

Report problems as issues here; pull requests are not accepted, the code is published from the
NAMS repository with each release.
