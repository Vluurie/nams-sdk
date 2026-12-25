# `nierbindings::gameext::custom_behavior`

_Generated from the comments in the source._

## `nierbindings::gameext::custom_behavior`

Behavior classes.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/custom_behavior/mod.rs)

| Item | What it does |
| --- | --- |
| `const fn zero_is_none<T>() -> bool` | Whether all zeroes is `None` for an `Option<T>`. |
| `struct BehaviorClass` | A custom behavior an entity TOML picks with `class = "<name>"`. |
| `const fn BehaviorClass::new<B: BehaviorLayout>(prepare: extern "C" fn()) -> Self` | The class record of `B`: its entity-file key, its class name, its constructor, `prepare`, and the name of its base class. |
| `fn BehaviorClass::base_name(&self) -> &str` | The native class declared by the behavior's base field. |
| `fn BehaviorClass::name(&self) -> &str` | The name an entity file's `class` picks this behavior by; empty when the stored name is missing or not UTF-8. |
| `fn BehaviorClass::c_name(&self) -> &CStr` | The behavior's class name as a C string, empty when none is stored. |
| `fn publish_classes() -> Vec<&'static str>` | Publishes every `BehaviorClass` submitted in this image (NAMS or a plugin) to the one shared registry. `inventory` only sees the image it is linked into, so each image publishes its own. Returns the names another image already published. |
| `fn behavior_class(name: &str) -> Option<&'static BehaviorClass>` | The class published under `name`, from whichever image published it. |
| `fn register<B>() -> bool` | Builds `B`'s vtable from its base class's on the first call and returns true; later calls return false, and a call made while another thread builds it waits for that build. |
| `fn register_with_hooks<B>() -> bool` | Builds `B`'s vtable with opt-in base hooks installed on the first call and returns true. |

### `base.rs`

Source: [base.rs](../../../../nams/nierbindings/src/gameext/custom_behavior/base.rs) (re-exported from `nierbindings::gameext::custom_behavior`)

| Item | What it does |
| --- | --- |
| `unsafe trait BehaviorBase` | Native behavior base class a custom behavior can extend. Safety: `Self::Class` must be a `Behavior` subclass whose vtable matches `Self::VTable` and has at least `VTABLE_SLOTS` entries, and `new` must construct `Self::Class` in place. |
| `trait BaseClass` | The marker of a game behavior class, which `#`base`` names by the class itself. |

### `class.rs`

Source: [class.rs](../../../../nams/nierbindings/src/gameext/custom_behavior/class.rs) (re-exported from `nierbindings::gameext::custom_behavior`)

| Item | What it does |
| --- | --- |
| `type BehaviorVTable` |  |
| `unsafe trait BehaviorLayout` | What `#[derive(CustomBehavior)]` generates. Safety: Only the derive implements it. The struct is `#[repr(C)]` with the base as its first field, `init_fields` initialises every other field, and `drop_fields` drops exactly those. |
| `unsafe extern "C" fn construct<B: BehaviorLayout>(heap: *mut cHeapInfo) -> *mut Behavior` | Allocates the behavior on `heap`, constructs its base where it lies and writes its fields. Safety: `heap` must be null or point to a valid, mutable `cHeapInfo` with `B::Base`'s class state initialized. |
| `trait AttachExtension` | An extension a behavior embeds as a field marked `#`attach``, entered into the behavior's extension map while the object is built, before its base spawns and fills the map. The base detaches it after the fields are dropped, so the derive refuses a type that needs dropping. |

### `hooks.rs`

Source: [hooks.rs](../../../../nams/nierbindings/src/gameext/custom_behavior/hooks.rs) (re-exported from `nierbindings::gameext::custom_behavior`)

| Item | What it does |
| --- | --- |
| `trait BehaviorHooks` | The hooks every behavior has. Each runs around the base class's own handler, in the order subclasses keep. |
| `trait ItemHooks` | Optional hooks for a behavior built on `BehaviorItem`, enabled with `#[behavior(..., hooks)]`. |
| `trait SetItemHooks` | The hooks a behavior built on `BehaviorSetItem` adds. |
| `trait BabHooks` | Optional hooks for a behavior built on `BehaviorAppBase`, enabled with `#[behavior(..., hooks)]`. |
| `trait EmBaseHooks` | The hooks a behavior built on `EmBase` adds. |
| `trait InstallHooks` | Puts the hooks a base adds into the behavior's vtable. |
| `trait InstallOptInHooks` | Puts opt-in base hooks into the behavior's vtable when `#[behavior(..., hooks)]` is used. |

### `state.rs`

Player states, mostly for an enemy that grabs the player.

Source: [state.rs](../../../../nams/nierbindings/src/gameext/custom_behavior/state.rs) (re-exported from `nierbindings::gameext::custom_behavior`)

| Item | What it does |
| --- | --- |
| `const CUSTOM_STATE_BASE` |  |
| `enum StateOutcome` | What a player state's `update` asks for at the end of the frame. |
| `struct PlayerState` | A player state of a plugin's own, entered with `Pl0000::set_custom_state`. |
| `const fn PlayerState::new(name: &'static str, enter: fn(&mut Pl0000), update: fn(&mut Pl0000) -> StateOutcome) -> Self` | `enter` runs on the state's first frame, `update` on every frame, the first one after `enter`. |
| `fn PlayerState::name(&self) -> &str` | The state's name, which the shared registry keys it by; empty when the stored name is missing or not UTF-8. |
| `fn PlayerState::run(&'static self, behavior: &mut Behavior)` | Runs one frame of this state on `behavior`. |
| `fn PlayerState::publish_all() -> Vec<&'static str>` | Publishes every state submitted in this image to the shared registry and returns the names it refused, those another state already holds. |
| `fn Pl0000::set_custom_state(&mut self, state: &PlayerState) -> bool` | Enters `state`; `false` when no image published it, or another image published a state of the same name. |
| `fn Behavior::run_custom_state(&mut self) -> bool` | Runs one frame of the published custom state the behavior's state number names and returns true; false when the state is no custom one or no state is published at its index, and for a behavior that is no `Pl0000` nothing runs. |
