# `nierbindings::gameext::puid`

_Generated from the comments in the source._

## `nierbindings::gameext::puid`

HAP object references (`Puid`) and lookup helpers.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/puid/mod.rs)

| Item | What it does |
| --- | --- |
| `fn Puid::clear(&mut self)` | Clears the puid in place. |
| `fn Puid::is_set(&self) -> bool` | Whether this puid points at anything. |
| `fn Puid::layout(scene_id: u32) -> Option<Self>` | The layout entity with this scene id, as an XML `<puid>` with the `app::EntityLayout` code resolves it. |
| `fn Puid::action(action_id: u32) -> Option<Self>` | The hap action with this id, the puid a script `Action` object answers. |
| `fn Puid::group(group_id: u32) -> Option<Self>` | The hap group with this id. |
| `fn Puid::hap(hap_id: u32) -> Option<Self>` | The hap list with this id. |
| `fn Puid::global_group() -> Option<Self>` | The global group, the target a script names as `global`. |
| `fn Puid::scene_entity(alias: &str) -> Option<Self>` | The named scene entity with alias `alias`, such as `"player"` or `"buddy"`. |
| `fn Puid::state_object(name: &str) -> Option<Self>` | The singleton state object named `name`, such as `"@MISC"`, `"@SCENE"`, or `"@Quest"`. |
| `fn Puid::resolves(&self) -> bool` | Whether this puid currently resolves to a live target object. |
| `fn Puid::name(&self) -> Option<HashedStr>` | The name reported by this puid's mixin, or `None` when unset. |
| `fn Puid::call_command(&self, command: &str, args: &str) -> Option<i32>` | Invokes a command (`Class.method`, short method name, or state label) with text `args`. |
| `fn Puid::of(code: u32, id: u32) -> Option<Self>` | The puid of the object with `id` among the objects of the class whose name has crc `code` (the `code` a file writes); `None` when that class owns no ids. |
| `fn Puid::code(&self) -> u32` | The `code` a file writes for this puid: the crc of the name of the class whose ids it names; 0 when it names nothing. |
| `fn Puid::entity_get(&self) -> Option<&'static mut EntityGet>` | The EntityGet mixin of the class this puid's mixin belongs to. |
| `fn Puid::entity(&self) -> Option<&'static mut Entity>` | The live entity: the mixin's by-id lookup, then the EntityGet of its class. |
| `fn Puid::behavior(&self) -> Option<&'static mut Behavior>` | The behavior of the live entity. |
| `fn Puid::to_puid_ref(&self) -> PuidRef` | Builds a `PuidRef` pairing this identifier with its owner class's `EntityGet` mixin. |
| `fn PuidRef::entity(&mut self) -> Option<&'static mut Entity>` | Resolves this reference to its live `Entity` when its mixin is an `EntityGet`. |
| `fn MatrixPuid::set(&mut self, puid: &Puid, n_parts: i32)` | Names the object `puid` names, and which of its matrices: `n_parts`, or -1 for its own. The getter becomes the MatrixGet mixin of `puid`'s class, as the game's own reader sets it. |
| `fn MatrixPuid::world_matrix(&self) -> Option<Matrix4x4f>` | The world matrix of the object it names, `None` when it names nothing or the object does not resolve. |

### `ruby.rs`

Source: [ruby.rs](../../../../nams/nierbindings/src/gameext/puid/ruby.rs) (re-exported from `nierbindings::gameext::puid`)

| Item | What it does |
| --- | --- |
| `fn Puid::from_value(value: mrb_value) -> Option<Self>` | The puid a script value holds: a `Puid`, an `EntityPuid`, or anything that answers `puid`. |
| `fn Puid::to_entity_puid(&self) -> Option<mrb_value>` | A Ruby `EntityPuid` holding this puid, built for a script variable. |
| `fn Puid::to_action(&self) -> Option<mrb_value>` | A Ruby `Action` holding this puid's action id, built for a script variable. |
| `fn Puid::to_puid(&self) -> Option<mrb_value>` | A Ruby `Puid` holding this puid, built for a script variable. |
