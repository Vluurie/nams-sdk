# Building a custom enemy

**Goal:** create a new enemy, a _creeper_ with the object name `em1200`, that stands in the world, takes damage, and disappears after a fuse expires. It reuses the Rust plugin crate from [Tutorial 2](../../README.md#tutorial-2-your-first-rust-plugin) inside a mod folder named `my_enemy`.

## How object names tie the pieces together

Every spawnable object (enemy, prop, item, player) has an **object name** of two letters and four hex digits, such as `em1200`:

```text
      e m 1 2 0 0
      └┬┘ └──┬──┘
       │     └── four hex digits: the object's number
       └──────── category: em = enemy, ba / bg = background actor / object, ...
                 and the subfolder under data/:  data/em/em1200.dat

      the loader derives the numeric object id from the whole name:  em1200  →  0x21200
```

When `em1200` spawns, each layer of the mod is matched by that name:

```text
  HAP package                       entity file
  data/quest/….dat                  entities/entity_em1200.toml
  ┌───────────────────────┐         ┌───────────────────────┐
  │ layout entry          │         │ name  = "em1200"      │
  │ <objId>em1200</objId> │         │ class = "creeper"     │
  └──────────┬────────────┘         └──────────┬────────────┘
             │ spawn em1200                    │ which class
             ▼                                 ▼
          ┌────────────────────────────────────────┐
          │           the object in the world      │
          └────────────────────────────────────────┘
             ▲                                 ▲
             │ what it looks like              │ the code it runs
  ┌──────────┴────────────┐         ┌──────────┴────────────┐
  │ data/em/em1200.dat    │         │ class "creeper"       │
  │ data/em/em1200.dtt    │         │ (Rust, in the DLL)    │
  └───────────────────────┘         └───────────────────────┘
  model files                       plugin DLL
```

Two names hold the three parts of `my_enemy` together, the object name `em1200` and the class name `creeper`:

```text
  nams/mods/my_enemy/
  │
  ├── data/em/                      Step 3
  │   ├── em1200.dat   animations, tables   ◀──┐
  │   └── em1200.dtt   model, textures      ◀──┤ name = "em1200"
  │                                            │ loads these two
  ├── entities/                     Step 4     │
  │   └── entity_em1200.toml ─────────────────┤
  │         name  = "em1200"                   │ class = "creeper"
  │         class = "creeper"                  │ runs this
  │                                            │
  └── my_plugin.dll                 Step 5     │
        #[derive(CustomBehavior)]              │
        #[behavior(key = "creeper", …)] ◀──────┘
        struct Creeper { #[base] base: EmBase, … }
```

## Step 1: Pick the names

| Name        | Example    | Where it is used                                                                     |
| ----------- | ---------- | ------------------------------------------------------------------------------------ |
| mod id      | `my_enemy` | `mod.toml`                                                                           |
| object name | `em1200`   | the model file names, the entity file, the layout entry that places it               |
| class name  | `creeper`  | `#[behavior(key = …)]` in the plugin (Step 5) and the entity file's `class` (Step 4) |

**The object name** must not collide with a built-in id: the base object table holds 239 `em` objects, so `em1200` is free while `em1080`, for instance, is not. A taken id is skipped with `0x… is a vanilla object id` in the log.

**The class name** must be unique across loaded plugins. A second plugin publishing the same name is ignored and logs a warning.

## Step 2: Create the mod folder

```text
<install folder>/nams/mods/my_enemy/
├── mod.toml
├── my_plugin.dll
├── entities/
│   └── behavior/
│       └── entity_em1200.toml
└── data/
    └── em/
        ├── em1200.dat
        └── em1200.dtt
```

`mod.toml` matches Tutorial 2 with `id = "my_enemy"`. The `behavior/` subfolder is optional (see [Entity files](../../README.md#entity-files)).

## Step 3: Make the model archives

`em1000` is the default template for `em1200`, so for a first test reuse its model:

1. Extract `em1000.dat` and `em1000.dtt` with [nier_cli](https://github.com/ArthurHeitmann/nier_cli).
2. Import them into Blender with [NieR2Blender2NieR](https://github.com/WoefulWolf/NieR2Blender2NieR). The import populates the exporter's DAT and DTT content lists with the extracted files.
3. Rename every object-specific file to `em1200` yourself and point the two content lists at the renamed files. The exporter writes files under the names listed; it does not rename them.
4. Export with **Base Name** `em1200`.

What to rename inside `em1000.dat` and `em1000.dtt`:

- **Rename to `em1200`:** in `em1000.dat`, `em1000.wta`, `em1000.bnk`, `em1000_0000.mot`, `em1000_0000_0_seq.bxm`, `em1000EmInfo.csv`, `em1000AtkInfo.csv`, `em1000BaseInfo.csv`, and `em1000ExpInfo.csv`; in `em1000.dtt`, `em1000.wmb` and `em1000.wtp`.
- **Keep as is:** `EmComnInfo.csv`, the shared table.

See the add-on's [export guide](https://github.com/WoefulWolf/NieR2Blender2NieR#exporting-for-nierautomata) for the export panel options. Copying local extracted files into your mod folder is for local testing only; published mods must only redistribute your own or properly licensed assets.

## Step 4: Write the entity file

`entities/behavior/entity_em1200.toml`:

```toml
name = "em1200"
class = "creeper"
```

NAMS reads entity files at startup. Once the class exists (next step), `logs/nams.log` shows:

```text
[CustomEntity] 0x21200 -> Creeper (from 0x21000, lane 5, class creeper)
```

## Step 5: Write the class

Add this to the plugin's `src/lib.rs` next to `plugin_config!`. No registration call is needed: a class derived with `CustomBehavior` is published when the DLL loads.

A behavior class implements hooks called at fixed moments in an object's lifecycle. The creeper uses three:

```text
  #[init] ────▶ on_spawn ──────▶ update ◀──┐ every frame
                                    │       │
  constructed     placed into       │       │
  in memory       the world         └───────┘
  fuse = 180      health = 100      fuse -= 1
                                    at 0: terminate()
                                    ▲
                                    │ fuse -= 30
                               on_damage
                               whenever the player lands a hit
```

```rust
use nierbindings::bindings::app::Enums::AnimationState;
use nierbindings::bindings::cModel::Behavior::EmBase::EmBase;
use nierbindings::bindings::cModel::cDmgHitWk;
use nierbindings::gameext::custom_behavior::{BehaviorHooks, CustomBehavior, EmBaseHooks};

#[derive(CustomBehavior)]
#[behavior(key = "creeper", class = "Creeper")]
#[repr(C)]
pub struct Creeper {
    #[base]
    base: EmBase,
    #[init(default = 180.0)]
    fuse: f32,
}

impl BehaviorHooks for Creeper {
    fn on_spawn(&mut self) -> bool {
        self.base.base.health = 100;
        self.base.base.max_health = 100;
        true
    }

    fn update(&mut self) {
        self.fuse -= 1.0;
        if self.fuse <= 0.0 || self.base.base.health <= 0 {
            self.terminate();
            return;
        }
        if self.state != AnimationState::Neutral {
            self.set_animation_state(AnimationState::Neutral, 1, 0, 0);
        }
    }
}

impl EmBaseHooks for Creeper {
    fn on_damage(&mut self, _damage: i32, _hit: Option<&mut cDmgHitWk>, _scale: f32) {
        self.fuse -= 30.0;
    }
}
```

Key points:

- `key = "creeper"` is what the entity file's `class` field references; `class` is the runtime class name (`Creeper` in the log line).
- The `#[base]` field embeds the base class `EmBase`; health lives one level down on `BehaviorAppBase`, so it is reached via `self.base.base.health` (see [Behavior classes](../../README.md#behavior-classes)).
- Each hook runs alongside the base method called by the SDK: `on_spawn` after base spawn, `update` before base update, and `on_damage` before base damage handling. `EmBase` applies incoming hits automatically; movement, attacks, animations, and death sequences are yours to write.

Build with `cargo build --release`, copy the DLL into the mod folder while closed, and launch through NAMS. The log now shows the `[CustomEntity]` line from Step 4.

## Step 6: Spawn it in-game

With the optional **YoRHa Protocol** Devkit plugin enabled (`<install folder>/nams/plugins/yorha_protocol.dll` with `nams.dll`, or `<NAMS folder>/plugins/yorha_protocol.dll` with `NAMS.exe`):

1. Press `F1` in-game (default key) to open the overlay.
2. Open the **ENTITY MANAGER** tab.
3. Type `em1200` into "Custom ID (e.g. em0000)" and click **Place**.
4. Click a spot in the world to stream the archives and spawn the object there.

## Step 7: Place it in the world

To place the enemy permanently in a mod, add a layout entry (`<objId>em1200</objId>`) in a HAP package edited with [F-SERVO](https://github.com/ArthurHeitmann/F-SERVO):

- [EntityLayoutAction](hap/EntityLayoutAction.md) documents the action that holds layout entries.
- [Making a change](hap/03_getting_started.md) explains shipping a standalone quest package under `data/quest/<name>.dat` registered via `entities/quest_<id>.toml`.

## Where to go next

- Give a custom behavior a grab or custom player movement state: [Player states and act events](../../README.md#player-states-and-act-events).
- Expose script methods on your class: [HAP commands](../../README.md#hap-commands).
- See the full compiled example: [`mods/example_plugin/src/advanced/custom_behavior.rs`](../../mods/example_plugin/src/advanced/custom_behavior.rs).
