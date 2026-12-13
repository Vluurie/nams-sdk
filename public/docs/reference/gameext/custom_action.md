# `nierbindings::gameext::custom_action`

_Generated from the comments in the source._

## `nierbindings::gameext::custom_action`

HAP actions.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/custom_action/mod.rs)

| Item | What it does |
| --- | --- |
| `fn register<A: CustomAction>(_token: &mut impl CanRegisterActionClasses) -> bool` | Registers `A` as a HAP action class, so an action whose `<code>` is the crc of `A`'s name is created and parsed as an `A`; false when `A` is already registered or a class with the same name crc or type id exists. |

### `base.rs`

Source: [base.rs](../../../../nams/nierbindings/src/gameext/custom_action/base.rs) (re-exported from `nierbindings::gameext::custom_action`)

| Item | What it does |
| --- | --- |
| `unsafe trait ActionBase` | A vanilla action a custom action is built on, held as the custom action's first field. Safety: The vtable and node addresses must be the type's own, `VTABLE_SLOTS` must not exceed its vtable, and the type must start with `Action`. |

### `class.rs`

Source: [class.rs](../../../../nams/nierbindings/src/gameext/custom_action/class.rs) (re-exported from `nierbindings::gameext::custom_action`)

| Item | What it does |
| --- | --- |
| `struct CustomActionSlots` |  |
| `const fn CustomActionSlots::new() -> Self` | Empty slots: no vtable, node or create mixin yet, not registered and no parse error recorded. |
| `const fn type_id_of(name: &CStr) -> u32` | The type id of an action named `name`: its CRC32. The game's own action type ids are small counter values, so an id below `0x10000` is refused at compile time; rename the action. |
| `unsafe trait ActionLayout` | What `#[derive(CustomAction)]` generates: where the base and the fields are, how they are built, read, shown and dropped. Safety: Only the derive implements it. The struct is `#[repr(C)]` with the base as its first field, `init_fields` initialises every other field, and `drop_fields` drops exactly those. |
| `trait CustomAction` | A HAP action of ours. Derive the layout with `#[derive(CustomAction)]` and implement the hooks that need more than the base does; each hook runs after the base's own handler. |
| `fn last_parse_error<A: CustomAction>() -> Option<&'static str>` | The field whose read failed when an action of type `A` was last parsed, by XML name. |

### `field.rs`

Source: [field.rs](../../../../nams/nierbindings/src/gameext/custom_action/field.rs) (re-exported from `nierbindings::gameext::custom_action`)

| Item | What it does |
| --- | --- |
| `struct ParseError` | A field the package did not hold in a readable form, by its XML name. |
| `fn ParseError::at(name: &'static CStr) -> Self` | The error for the field `name`; a name that is not UTF-8 reads as `<non-utf8 field name>`. |
| `trait ActionField` | A value a custom action reads from its package. |
| `trait ActionRecord` | A struct read from one `value` element of a list, or from a nested node. |
| `fn read_record<R: ActionRecord>(record: &mut R, archive: &mut Archive, name: &'static CStr) -> Result<(), ParseError>` | Reads a record from the node `name`; a missing node leaves the record as it is. While the archive writes, writes the record into the node. |

### `tick.rs`

Source: [tick.rs](../../../../nams/nierbindings/src/gameext/custom_action/tick.rs) (re-exported from `nierbindings::gameext::custom_action`)

| Item | What it does |
| --- | --- |
| `struct Tick` | One call of an action's execute or update hook: the HAP's update context and the hook's token. Whatever is borrowed from it stays inside the hook. |
| `fn Tick::dt(&self) -> f32` | The frame time scaled by the scene time scale. |
| `fn Tick::time_scale(&self) -> f32` | The scene's time scale, 1 when neither a scene time-scale entry nor the time-scale manager exists. |
| `fn Tick::force_check(&self) -> bool` | Whether the HAP runs this update to re-check its conditions. |
| `fn Tick::list(&self) -> Option<ListHandle>` | The list that runs the action. |
| `fn Tick::result(&self) -> ActionUpdateResult` | The result this update hands back to the list run: `NONE` unless a handler that ran earlier in this update, the base action's included, set another. |
| `fn Tick::set_result(&mut self, result: ActionUpdateResult)` | Sets the result this update hands back to the list run; for an action the list has just started, `NONE` and `SKIP` let it start its next action in the same update, `WAIT`, `LOCK` and `RESET` stop it there. |
| `fn Tick::token(&mut self) -> &mut ActionTick<'s>` | The hook's token, for entities, effects, UI and input; the HAP system cannot be read here. |
| `fn Tick::player(&self) -> Option<&Pl0000>` | The `Pl0000` behind the camera's cached entity handle, `None` when that entity is not a `Pl0000`. |
| `fn Tick::player_mut(&mut self) -> Option<&mut Pl0000>` | The `Pl0000` behind the camera's cached entity handle, writable, `None` when that entity is not a `Pl0000`. |
| `fn Tick::camera(&self) -> &cCameraGame` | The camera global, borrowed for the hook only. |
