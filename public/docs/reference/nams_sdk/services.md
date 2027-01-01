# `nams_sdk::services`

_Generated from the comments in the source._

## `nams_sdk::services`

Source: [mod.rs](../../../nams_sdk/src/services/mod.rs)

| Item | What it does |
| --- | --- |
| `fn HostServices::has_plugin_arg(&self, arg: &str) -> bool` | Whether NAMS was started with `--plugin-arg <arg>` or `--plugin-arg <arg>=<val>`. |
| `fn HostServices::get_plugin_arg(&self, arg: &str) -> Option<String>` | The string value of `--plugin-arg <arg>=<val>`, or None if not set. |
| `fn host_services() -> &'static HostServices` | The services NAMS handed this plugin; before `nams_plugin_entry` every call does nothing. |
| `fn time_manager() -> &'static TimeApi` | The time scale shared by NAMS and every plugin. |
| `fn fps_manager() -> &'static FpsApi` | The frame-rate limit shared by NAMS and every plugin. |

### `effects.rs`

Source: [effects.rs](../../../nams_sdk/src/services/effects.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `struct EffectsApi` | The effect rules and kept numbers that mods declare in their TOML files. |
| `fn EffectsApi::flag(&self, path: &str) -> bool` | Whether an active rule switches `path` on, i.e. sets or adds a value other than `0`. |
| `fn EffectsApi::number(&self, path: &str, base: f32) -> f32` | `base` with every active rule for `path` applied: all `mul` rules, then all `add` rules, and the last `set` rule replaces the result. Returns `base` unchanged when no rule is active or `path` is unknown. |
| `fn EffectsApi::resource(&self, path: &str) -> Option<i32>` | The kept number bound to `path`, or `None` when no scenario variable is bound to it. |
| `fn EffectsApi::resource_max(&self, path: &str) -> Option<i64>` | The `max` of the kept number bound to `path`, or `None` when it has no `max` or no scenario variable is bound to it. |
| `fn EffectsApi::add_resource(&self, path: &str, amount: f64) -> bool` | Adds `amount` to the kept number bound to `path`, capped at its `max`. A negative `amount` subtracts. Returns `false` when no scenario variable is bound to `path`. |
| `fn EffectsApi::set_resource(&self, path: &str, value: f64) -> bool` | Sets the kept number bound to `path` to `value`, capped at its `max`. Returns `false` when no scenario variable is bound to `path`. |

### `fst.rs`

Source: [fst.rs](../../../nams_sdk/src/services/fst.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `struct CustomFstApi` | Mounts folders of loose data files. |
| `fn CustomFstApi::register(&self, path: &str) -> Option<u64>` | Mounts the folder `path`. Returns its handle, or `None` if it could not be mounted. |
| `fn CustomFstApi::unregister(&self, handle: u64) -> bool` | Unmounts a folder mounted with `register`. |
| `fn CustomFstApi::create_slot(&self) -> u64` | Creates an empty slot. |
| `fn CustomFstApi::set_slot_path(&self, slot: u64, path: &str) -> Option<u64>` | Mounts the folder `path` in `slot`, replacing the folder it held before. Returns the handle of the mounted folder, or `None` if it could not be mounted. |
| `fn CustomFstApi::clear_slot(&self, slot: u64) -> bool` | Unmounts the folder held by `slot`. |

### `hap_commands.rs`

Source: [hap_commands.rs](../../../nams_sdk/src/services/hap_commands.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `struct HapCommandsApi` |  |
| `fn HapCommandsApi::register<T: HapCommandTarget>(&self, command: HapCommand<T>) -> bool` | Submits a method for its declared receiver type to the NAMS host. |

### `messaging.rs`

Source: [messaging.rs](../../../nams_sdk/src/services/messaging.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `type MessageFn` | Native message listener callback. |
| `struct Message` | A message another plugin dispatched. |
| `fn Message::sender(&self) -> &str` | The `plugin_config!` name of the plugin that dispatched the message. |
| `fn Message::payload(&self) -> &[u8]` | The bytes the sender passed to `dispatch`. |
| `struct MessagingApi` | Messages between plugins. |
| `fn MessagingApi::register_listener<F: Fn(&Message) + Send + Sync + 'static>(&self, sender: &str, callback: F) -> bool` | Calls `callback` for every message `sender` dispatches from now on. A plugin has one listener per sender; `false` when this plugin already listens to `sender`. |
| `fn MessagingApi::unregister_listener(&self, sender: &str) -> bool` | Removes this plugin's listener for `sender`. Returns `false` when none was registered. |
| `fn MessagingApi::dispatch(&self, message_type: u32, payload: &[u8], receiver: Option<&str>) -> u32` | Delivers `payload` under `message_type` to the listeners of this plugin, or only to `receiver` when given. Returns how many listeners were called. |

### `mod_menu.rs`

Source: [mod_menu.rs](../../../nams_sdk/src/services/mod_menu.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `struct ModMenuText` | A text of the mod menu in the game's languages; English stands in for a language without one. |
| `const fn ModMenuText::new(english: &'static str) -> Self` | `english` in every language until another is given. |
| `const fn ModMenuText::jp(self, text: &'static str) -> Self` | The Japanese text. |
| `const fn ModMenuText::fr(self, text: &'static str) -> Self` | The French text. |
| `const fn ModMenuText::it(self, text: &'static str) -> Self` | The Italian text. |
| `const fn ModMenuText::de(self, text: &'static str) -> Self` | The German text. |
| `const fn ModMenuText::es(self, text: &'static str) -> Self` | The Spanish text. |
| `const fn ModMenuText::kr(self, text: &'static str) -> Self` | The Korean text. |
| `const fn ModMenuText::cn(self, text: &'static str) -> Self` | The Simplified Chinese text. |
| `const fn ModMenuText::tw(self, text: &'static str) -> Self` | The Traditional Chinese text. |
| `fn ModMenuText::text(&self) -> &'static str` | The text in the language the game shows. |
| `struct ModMenuCard` | A plugin's card in the mod menu and the entries listed under it. |
| `fn ModMenuCard::new(title: ModMenuText) -> Self` | A card titled `title`, without entries. |
| `fn ModMenuCard::subtitle(mut self, subtitle: ModMenuText) -> Self` | The line under the title. |
| `fn ModMenuCard::switch(self, name: ModMenuText, get: fn() -> bool, set: fn(bool)) -> Self` | An entry that shows On or Off; confirm, left and right give `set` the other value. |
| `fn ModMenuCard::button(self, name: ModMenuText, run: fn()) -> Self` | An entry that runs `run` when it is confirmed. |
| `fn ModMenuCard::stepper(self, name: ModMenuText, get: fn() -> f32, set: fn(f32), steps: &'static [f32]) -> Self` | An entry that shows `get`; left and right give `set` the next lower or higher of `steps`. |
| `fn ModMenuCard::slider(self, name: ModMenuText, get: fn() -> f32, set: fn(f32), min: f32, max: f32, step: f32) -> Self` | A slider ranging from `min` to `max` in increments of `step`. |
| `fn ModMenuCard::choice(self, name: ModMenuText, get: fn() -> usize, set: fn(usize), labels: &'static [ModMenuText]) -> Self` | A choice entry cycling across `labels`. |
| `fn ModMenuCard::unit(mut self, suffix: &'static str) -> Self` | Unit suffix appended when formatting the last added slider or stepper value (e.g. `"x"`, `"%"`). |
| `fn ModMenuCard::info(mut self, info: ModMenuText) -> Self` | The text the info box shows while the entry added last is selected. |
| `struct ModMenuApi` | The mod menu, as the host offers it. |
| `fn ModMenuApi::add(&self, card: ModMenuCard) -> bool` | Puts `card` into the mod menu as the plugin's card, from the next time the menu opens. `false` when the plugin has a card already. |

### `native_menu_settings.rs`

Source: [native_menu_settings.rs](../../../nams_sdk/src/services/native_menu_settings.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `enum SettingsCategory` | Where the row that opens a settings page is added in the options menu, in the order the tiles are shown; each value is the menu's own id of the category. |
| `struct MenuText` | A text shown in every language, with replacements for single languages. |
| `fn MenuText::new(text: impl Into<String>) -> Self` | `text` in every language. |
| `fn MenuText::with(mut self, language: impl Into<String>, text: impl Into<String>) -> Self` | Shows `text` in `language` instead: `jp`, `us`, `fr`, `it`, `de`, `es`, `kr`, `cn` or `tw`. |
| `struct SettingsPage` | A page of rows in the options menu, opened from a row of its own. |
| `fn SettingsPage::new(key: impl Into<String>, name: impl Into<MenuText>, help: impl Into<MenuText>) -> Self` | A page without rows; the row that opens it shows `name`, and `help` while it is selected. `key` tells the plugin's pages apart. |
| `fn SettingsPage::toggle(self, key: impl Into<String>, name: impl Into<MenuText>, help: impl Into<MenuText>, get: impl Fn() -> bool + Send + Sync + 'static, set: impl Fn(bool) + Send + Sync + 'static) -> Self` | Adds an On/Off row. `get` gives the value the row shows; `set` gets the value the player picked, on the frame after. |
| `fn SettingsPage::list<L: Into<MenuText>>(self, key: impl Into<String>, name: impl Into<MenuText>, help: impl Into<MenuText>, labels: impl IntoIterator<Item = L>, get: impl Fn() -> usize + Send + Sync + 'static, set: impl Fn(usize) + Send + Sync + 'static) -> Self` | Adds a row that picks one of `labels`; `get` and `set` take the index of the label. |
| `fn SettingsPage::slider(self, key: impl Into<String>, name: impl Into<MenuText>, help: impl Into<MenuText>, steps: u32, get: impl Fn() -> u32 + Send + Sync + 'static, set: impl Fn(u32) + Send + Sync + 'static) -> Self` | Adds a slider with the steps 0 to `steps`; `get` and `set` take the step. |
| `fn SettingsPage::page(mut self, page: SettingsPage) -> Self` | Adds a row that opens `page`. |
| `struct NativeMenuSettingsApi` | Pages of a plugin's own settings in the options menu. |
| `fn NativeMenuSettingsApi::add(&self, category: SettingsCategory, page: SettingsPage) -> bool` | Adds `page` to the options menu with the row that opens it in `category`, shown from the next time the options menu opens. `false`, with none of it shown, for a page key that is empty, holds a `/` or names a page the plugin added before, two sub pages of one page with the same key, an empty row key, a page without rows, a list without labels or with more than 256, a slider without steps, or while NAMS's in-game settings are switched off. |

### `player_states.rs`

Source: [player_states.rs](../../../nams_sdk/src/services/player_states.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `enum StateAction` | Outcome returned by a player state `pre_update` or `update` handler. |
| `const fn StateAction::transition(state: AnimationState) -> Self` | Transitions to `state` with zeroed sub-state parameters. |
| `enum TransitionAction` | Outcome returned by a player state transition interceptor. |
| `struct StateTransition` | Mutable description of an upcoming player state transition. |
| `fn StateTransition::from(&self) -> AnimationState` | State the player is currently in. |
| `fn StateTransition::to(&self) -> AnimationState` | Target state requested for this transition. |
| `fn StateTransition::set_to(&mut self, state: AnimationState)` | Redirects this transition to `state`. |
| `fn StateTransition::set(&mut self, state: AnimationState, sub_state: u32, sub_sub_state: i32, variant: i32)` | Replaces the full target state tuple. |
| `struct AnimationStateEvent` | Notification delivered after `Pl0000::SetAnimationState` applies a state tuple. |
| `fn AnimationStateEvent::entity(&self) -> EntityHandle` | Entity handle of the player whose state was updated. |
| `fn AnimationStateEvent::from(&self) -> AnimationState` | State before this call. |
| `fn AnimationStateEvent::to(&self) -> AnimationState` | State after this call. |
| `fn AnimationStateEvent::state_changed(&self) -> bool` | Whether the state changed rather than re-entering the same state. |
| `type StateStepFn` | Handler signature for `pre_update` and `update` steps. |
| `type StateEdgeFn` | Handler signature for `on_enter` and `on_exit` edges. |
| `type StateTransitionFn` | Handler signature for global transition interception. |
| `type AnimationStateFn` | Handler signature for direct animation-state observation. |
| `struct StateOverride` | Registration for overriding an existing `Pl0000` `AnimationState`. |
| `const fn StateOverride::new(state: AnimationState) -> Self` | Creates an empty override descriptor for `state` at priority `0`. |
| `const fn StateOverride::priority(mut self, priority: i32) -> Self` | Sets the override priority; higher values run first. |
| `const fn StateOverride::pre_update(mut self, handler: StateStepFn) -> Self` | Sets the `pre_update` handler run before movement-state transition checks. |
| `const fn StateOverride::on_enter(mut self, handler: StateEdgeFn) -> Self` | Sets the `on_enter` handler run right after entering this state. |
| `const fn StateOverride::update(mut self, handler: StateStepFn) -> Self` | Sets the `update` handler run in place of this state's movement step. |
| `const fn StateOverride::on_exit(mut self, handler: StateEdgeFn) -> Self` | Sets the `on_exit` handler run right before leaving this state. |
| `struct CustomPlayerState` | Registration for a custom `Pl0000` state with full lifecycle callbacks. |
| `const fn CustomPlayerState::new(name: &'static str, update: StateStepFn) -> Self` | Creates a custom state descriptor with `name` and per-frame `update` handler. |
| `const fn CustomPlayerState::pre_update(mut self, handler: StateStepFn) -> Self` | Sets the `pre_update` handler for this custom state. |
| `const fn CustomPlayerState::on_enter(mut self, handler: StateEdgeFn) -> Self` | Sets the `on_enter` handler for this custom state. |
| `const fn CustomPlayerState::on_exit(mut self, handler: StateEdgeFn) -> Self` | Sets the `on_exit` handler for this custom state. |
| `struct PlayerStatesApi` | Service for overriding `Pl0000` animation states, registering custom states, and observing state changes. |
| `fn PlayerStatesApi::override_state(&self, entry: StateOverride) -> bool` | Registers an in-place override for a built-in `Pl0000` animation state; call during `on_init`. |
| `fn PlayerStatesApi::register_custom_state(&self, entry: CustomPlayerState) -> Option<AnimationState>` | Registers a new custom `Pl0000` state and returns its assigned `AnimationState` id; call during `on_init`. |
| `fn PlayerStatesApi::on_transition(&self, priority: i32, handler: StateTransitionFn) -> bool` | Registers a global transition interceptor run before `Pl0000::SetAnimationState`; call during `on_init`. |
| `fn PlayerStatesApi::on_animation_state(&self, handler: AnimationStateFn) -> bool` | Registers an observer run right after `Pl0000::SetAnimationState` applies a state. |

### `render.rs`

Source: [render.rs](../../../nams_sdk/src/services/render.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `struct RenderPassInfo` | What the order table tells a command when it runs. |
| `const fn RenderPassInfo::layer(&self) -> u8` | The layer the command runs on: 1 is the main scene. |
| `const fn RenderPassInfo::slot(&self) -> u8` | The order-table slot the command runs in. |
| `const fn RenderPassInfo::order(&self) -> u32` | The order the command was registered with. |
| `enum PassPoint` | Where in a slot the command runs. |
| `enum FrameStage` | A stage of the frame. The frame runs the stages in the order they are listed here. |
| `enum PassAt` | When in the frame a command runs. |
| `const fn PassAt::slot(self) -> (u8, PassPoint)` | The order-table slot and the point in it this resolves to. |
| `enum RenderPassError` | Why a command was not registered. |
| `struct RenderPass` | A registered command. Dropping it stops the command; commands of the frames already built still run. |
| `const fn RenderPass::id(&self) -> u32` | The id NAMS gave the command. |
| `fn RenderPass::keep(self)` | Leaves the command registered for as long as the plugin is loaded. |
| `type RenderPassCallback` | A command in the frame's order table. |
| `struct RenderApi` | Commands in the frame's order table. |
| `fn RenderApi::add_pass<F: Fn(&mut cGraphicsRenderContext, &RenderPassInfo) + Send + Sync + 'static>(&self, at: PassAt, callback: F) -> Result<RenderPass, RenderPassError>` | Runs `callback` every frame at `at` until the returned `RenderPass` is dropped. |
| `fn RenderApi::add_pass_ordered<F: Fn(&mut cGraphicsRenderContext, &RenderPassInfo) + Send + Sync + 'static>(&self, at: PassAt, order: u32, callback: F) -> Result<RenderPass, RenderPassError>` | `add_pass` with an order: of the commands at the same `at`, the one with the lower `order` runs first, and commands with the same order run in the order they were added. |
| `fn RenderApi::register_render_pass<F: Fn(&mut cGraphicsRenderContext, &RenderPassInfo) + Send + Sync + 'static>(&self, sort_order: u8, point: PassPoint, z_order: u32, callback: F) -> u32` | The raw form of `add_pass_ordered`: returns the id to unregister the command with, or 0 when the slot `sort_order` or `z_order` is out of range or the plugin already holds 64 commands. |
| `fn RenderApi::unregister_render_pass(&self, id: u32) -> bool` | Stops submitting the command `id`. Commands of the frames already built still run. `false` when `id` is not a command this plugin holds. |

### `save.rs`

Source: [save.rs](../../../nams_sdk/src/services/save.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `enum SaveProfileError` | Error returned when switching the active save profile fails. |
| `struct SaveApi` | A plugin's own data in a save slot and isolated save profile control. |
| `fn SaveApi::write(&self, slot: i32, name: &str, version: u16, bytes: &[u8]) -> bool` | Stores `bytes` as the section `name` of `slot`, replacing an older one of that name. |
| `fn SaveApi::read(&self, slot: i32, name: &str, version: u16) -> Option<Vec<u8>>` | The section `name` of `slot` as written with `version`, `None` when the slot has none. |
| `fn SaveApi::delete(&self, slot: i32, name: &str) -> bool` | Deletes the section `name` from `slot`. Returns `true` when a section was removed. |
| `fn SaveApi::set_profile(&self, name: Option<&str>) -> Result<(), SaveProfileError>` | Switches to an isolated save profile (`Some(name)`) or back to the default save set (`None`). Callable at startup or while idle on the title screen; redirects save files and sidecars and refreshes title/load slot headers. |
| `fn SaveApi::current_profile(&self) -> Option<String>` | Name of the active isolated save profile, or `None` when using the default save set. |

### `script.rs`

Source: [script.rs](../../../nams_sdk/src/services/script.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `struct ScriptValueKind` | The kind of a `ScriptValue`. |
| `struct ScriptValue` | A Ruby value crossing between a script and a plugin: nil, a boolean, an integer, a float or a string. Integers are 32-bit in the game's Ruby; a text pointer is valid only during the call it was passed to. |
| `fn ScriptValue::bool(value: bool) -> Self` | A boolean value (`int` 1 or 0); a script receives it as Ruby `true` or `false`. |
| `fn ScriptValue::int(value: i64) -> Self` | An integer value; a script receives it as a Ruby integer cut to its low 32 bits, so values outside the `i32` range wrap. |
| `fn ScriptValue::float(value: f64) -> Self` | A float value; a script receives it as a Ruby float. |
| `fn ScriptValue::is_nil(&self) -> bool` | True for a nil value: a script's `nil`, and also any script argument other than a boolean, integer, float, string or symbol (an array or a hash, for example). |
| `fn ScriptValue::as_bool(&self) -> Option<bool>` | The boolean of a `Bool` value, `None` for every other kind; a script's `nil` is not `false` here. |
| `fn ScriptValue::as_int(&self) -> Option<i64>` | The integer of an `Int` value, `None` for every other kind; a float is not converted. |
| `fn ScriptValue::as_float(&self) -> Option<f64>` | The float, or the integer converted when the script passed one. |
| `fn ScriptValue::as_bytes(&self) -> Option<&[u8]>` | The raw bytes of a `Text` value, `&[]` when it is empty; `None` for every other kind or a null text pointer. |
| `fn ScriptValue::as_str(&self) -> Option<&str>` | The text of a `Text` value (script strings and symbols arrive as text), `""` when it is empty; `None` for every other kind, a null text pointer, or text that is not UTF-8. |
| `enum ScriptReturn` | What a plugin's Ruby method returns to the script. |
| `type ScriptFn` | A native Ruby method implemented by a plugin. |
| `struct ScriptApi` | Ruby methods a plugin adds to the scripting runtime. |
| `fn ScriptApi::register_module_function<F: Fn(&[ScriptValue]) -> ScriptReturn + Send + Sync + 'static>(&self, module: &str, name: &str, argc: u32, callback: F) -> bool` | Defines `Module.name` with `argc` required arguments, implemented by `callback`. Returns `false` when another plugin owns that name or the name is invalid. Registering a name this plugin already owns replaces the implementation. |
| `fn ScriptApi::unregister_module_function(&self, module: &str, name: &str) -> bool` | Unregisters `Module.name` previously registered by this plugin: the closure is detached, and the method stays defined in the running mruby and returns `nil` from then on. Returns `false` if this plugin does not own a registered method with that name. |

### `tasks.rs`

Source: [tasks.rs](../../../nams_sdk/src/services/tasks.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `enum RenderTaskError` |  |
| `struct TaskApi` | Queues one-shot closures from any thread to run on the scene task or presentation thread. Both queues drain even when the plugin registers no frame or render callbacks. |
| `fn TaskApi::add_task<F: FnOnce() + Send + 'static>(&self, task: F)` | Runs `task` once on the scene task at the start of the next frame, before `set_pre_update`. |
| `fn TaskApi::add_scene_task<F: FnOnce(&mut Scene<'_>) + Send + 'static>(&self, task: F)` | Runs `task` once on the scene task at the start of the next frame with a `&mut Scene` token, before `set_pre_update`. |
| `fn TaskApi::add_render_task<F: FnOnce(&BackBufferView) + Send + 'static>(&self, task: F) -> Result<(), RenderTaskError>` | Runs `task` once on the presentation thread with the active frame's `BackBufferView`. |

### `text.rs`

Source: [text.rs](../../../nams_sdk/src/services/text.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `struct TextApi` | HUD log messages and UI strings. |
| `fn TextApi::register_tmd(&self, id: &str, text: &str)` | Registers `text` under the name `id`, e.g. `"MY_PLUGIN_BATTERY_EMPTY"`. |
| `fn TextApi::show_log(&self, id: &str, duration: f32, icon: impl Into<u32>)` | Shows the text registered under `id` as a HUD log message. `duration` is in frames (60 is one second), `icon` is a `sLogCtrlType` or raw `u32`. |
| `fn TextApi::register_mcd_text(&self, event_name: &str, text: &str, font_id: u32)` | Registers `text` as a UI string of the active language. UI parts find it through the hash of `event_name`. `font_id` picks the font size, `u32::MAX` keeps the default font. |

### `time.rs`

Source: [time.rs](../../../nams_sdk/src/services/time.rs) (re-exported from `nams_sdk::services`)

| Item | What it does |
| --- | --- |
| `struct TimeApi` | The time scale, as NAMS runs it. |
| `fn TimeApi::set_timescale(&self, timescale: f32)` | Sets the time scale: `1.0` is normal speed, `0.5` half speed. Above `2.0` the engine ticks several times per frame, `10.0` ticks it five times. In deterministic mode it always ticks once. |
| `fn TimeApi::get_timescale(&self) -> f32` | The current time scale. |
| `fn TimeApi::is_deterministic(&self) -> bool` | Whether every frame advances by exactly `get_timescale`, independent of the real frame time. |
| `struct FpsApi` | The frame-rate limit, as NAMS runs it. |
| `fn FpsApi::set_target_fps(&self, fps: f32)` | Sets the frame-rate limit. |
| `fn FpsApi::get_target_fps(&self) -> f32` | The current frame-rate limit. |
| `fn FpsApi::is_uncapped(&self) -> bool` | Whether the frame-rate limit is switched off. |

## `nams_sdk::services::graphics`

Source: [graphics.rs](../../../nams_sdk/src/services/graphics.rs)

| Item | What it does |
| --- | --- |
| `const GRAPHICS_SUPPRESS_RT_SUN_SHADOWS` |  |
| `const GRAPHICS_SUPPRESS_RTAO` |  |
| `const GRAPHICS_SUPPRESS_RT_WATER_REFLECTIONS` |  |
| `const GRAPHICS_SUPPRESS_UPSCALER` |  |
| `const GRAPHICS_SUPPRESS_SHADOW_MAPS` |  |
| `const GRAPHICS_SUPPRESS_MAIN_OPAQUE_DRAWS` |  |
| `const GRAPHICS_SUPPRESS_SSAO` |  |
| `const GRAPHICS_SUPPRESS_VOLUMETRIC_LIGHT` |  |
| `const GRAPHICS_SUPPRESS_MOTION_BLUR` |  |
| `const GRAPHICS_SUPPRESS_BLOOM` |  |
| `const GRAPHICS_SUPPRESS_TONEMAP` |  |
| `const GRAPHICS_SUPPRESS_SUBSURFACE` |  |
| `const GRAPHICS_SUPPRESS_DOF` |  |
| `const GRAPHICS_SUPPRESS_FXAA` |  |
| `const GRAPHICS_SUPPRESS_MSAA` |  |
| `const GRAPHICS_SUPPRESS_SMAA` |  |
| `const GRAPHICS_PIPELINE_KEEP_VELOCITY_PASS` |  |
| `const GRAPHICS_PIPELINE_FORCE_GBUFFER` |  |
| `const GRAPHICS_PIPELINE_USE_UPSCALED_OUTPUT` |  |
| `const GRAPHICS_CULL_DISABLE_CAMERA` |  |
| `const GRAPHICS_CULL_DISABLE_MANUAL` |  |
| `const GRAPHICS_CULL_FORCE_HQ_SHADOW_MESHES` |  |
| `const GRAPHICS_CULL_FORCE_ALL_SHADOW_CASTERS` |  |
| `const GRAPHICS_RT_SCENE_KEEP_TLAS` |  |
| `const GRAPHICS_RT_SCENE_CAPTURE_MAIN_PASS` |  |
| `const GRAPHICS_RT_SCENE_INCLUDE_NON_OPAQUE` |  |
| `const GRAPHICS_JITTER_MODE_DEFAULT` |  |
| `const GRAPHICS_JITTER_MODE_PLUGIN` |  |
| `const GRAPHICS_JITTER_MODE_DISABLED` |  |
| `const RT_INSTANCE_FLAG_OPAQUE` |  |
| `const RT_INSTANCE_FLAG_SKINNED` |  |
| `const RT_INSTANCE_FLAG_NON_OPAQUE` |  |
| `const RT_INSTANCE_FLAG_NORMAL_IS_TANGENT` |  |
| `const RT_INSTANCE_MAX_TEXTURES` |  |
| `const D3D12_DRAW_CALLBACK_MATCH_PIXEL_SHADER` |  |
| `const D3D12_DRAW_CALLBACK_MATCH_VERTEX_SHADER` |  |
| `const D3D12_DRAW_CALLBACK_MATCH_SOURCE_HASH` |  |
| `const D3D12_DRAW_CALLBACK_ALLOW_COMMAND_LIST` |  |
| `const fn shader_bytecode_hash(bytes: &[u8]) -> u64` |  |
| `const fn material_name_hash(name: &str) -> u64` |  |
| `enum FrameTargetId` | Identifies a frame render target exposed to D3D12 pass callbacks. |
| `const fn FrameTargetId::from_raw(raw: u32) -> Option<Self>` |  |
| `struct D3d12TargetInfo` | Raw D3D12 render target description passed across the C ABI. |
| `struct D3d12TargetView` | Borrowed view of a D3D12 frame target valid for the duration of a pass callback. |
| `fn D3d12TargetView::resource(&self) -> Option<&ID3D12Resource>` |  |
| `const fn D3d12TargetView::dimensions(&self) -> (u32, u32)` |  |
| `const fn D3d12TargetView::format(&self) -> DXGI_FORMAT` |  |
| `const fn D3d12TargetView::sample_count(&self) -> u32` |  |
| `const fn D3d12TargetView::state(&self) -> D3D12_RESOURCE_STATES` |  |
| `const fn D3d12TargetView::srv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE>` |  |
| `const fn D3d12TargetView::rtv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE>` |  |
| `const fn D3d12TargetView::dsv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE>` |  |
| `const fn D3d12TargetView::uav_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE>` |  |
| `struct D3d12TlasInfo` | Raw DXR top-level acceleration structure metadata passed across the C ABI. |
| `struct D3d12TlasView` | Borrowed view of the active DXR top-level acceleration structure. |
| `fn D3d12TlasView::resource(&self) -> Option<&ID3D12Resource>` |  |
| `const fn D3d12TlasView::gpu_address(&self) -> u64` |  |
| `const fn D3d12TlasView::instance_count(&self) -> u32` |  |
| `const fn D3d12TlasView::rigid_instances(&self) -> u32` |  |
| `const fn D3d12TlasView::skinned_instances(&self) -> u32` |  |
| `const fn D3d12TlasView::frame_index(&self) -> u64` |  |
| `const fn D3d12TlasView::srv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE>` |  |
| `struct D3d12RtTextureInfo` | Bound texture metadata attached to a DXR TLAS instance. |
| `const fn D3d12RtTextureInfo::format(&self) -> DXGI_FORMAT` |  |
| `const fn D3d12RtTextureInfo::srv_handle(&self) -> Option<D3D12_CPU_DESCRIPTOR_HANDLE>` |  |
| `struct D3d12RtInstanceInfo` | Per-instance metadata matching the active DXR TLAS ordering. |
| `fn D3d12RtInstanceInfo::textures(&self) -> &[D3d12RtTextureInfo]` |  |
| `enum D3d12DrawAction` | Action returned by a D3D12 per-draw callback. |
| `const fn D3d12DrawAction::from_raw(raw: u32) -> Self` |  |
| `struct D3d12DrawCallbackDesc` | Filter describing which D3D12 draws trigger a registered draw callback. |
| `const fn D3d12DrawCallbackDesc::new() -> Self` |  |
| `const fn D3d12DrawCallbackDesc::match_pixel_shader(mut self, hash: u64) -> Self` |  |
| `const fn D3d12DrawCallbackDesc::match_vertex_shader(mut self, hash: u64) -> Self` |  |
| `const fn D3d12DrawCallbackDesc::match_source_hash(mut self) -> Self` |  |
| `const fn D3d12DrawCallbackDesc::allow_command_list(mut self) -> Self` |  |
| `struct D3d12DrawContext` | Raw D3D12 draw context passed to shader-matched per-draw callbacks. |
| `type D3d12DrawCallback` | C-ABI callback invoked inside the D3D12 recorder for draws matching a filter. |
| `struct D3d12DrawView` | Borrowed safe wrapper around `D3d12DrawContext`. |
| `fn D3d12DrawView::device(&self) -> Option<&ID3D12Device>` |  |
| `fn D3d12DrawView::command_list(&self) -> Option<&ID3D12GraphicsCommandList>` |  |
| `const fn D3d12DrawView::is_indexed(&self) -> bool` |  |
| `const fn D3d12DrawView::index_or_vertex_count(&self) -> u32` |  |
| `const fn D3d12DrawView::instance_count(&self) -> u32` |  |
| `const fn D3d12DrawView::start_index_or_vertex(&self) -> u32` |  |
| `const fn D3d12DrawView::base_vertex(&self) -> i32` |  |
| `const fn D3d12DrawView::start_instance(&self) -> u32` |  |
| `const fn D3d12DrawView::topology(&self) -> u32` |  |
| `const fn D3d12DrawView::vertex_shader_hash(&self) -> u64` |  |
| `const fn D3d12DrawView::vertex_shader_source_hash(&self) -> u64` |  |
| `const fn D3d12DrawView::pixel_shader_hash(&self) -> u64` |  |
| `const fn D3d12DrawView::pixel_shader_source_hash(&self) -> u64` |  |
| `const fn D3d12DrawView::frame_index(&self) -> u64` |  |
| `unsafe fn D3d12DrawView::set_vertex_srv(&self, slot: u32, srv: D3D12_CPU_DESCRIPTOR_HANDLE) -> bool` | Safety: `srv` must be a live non-shader-visible CPU descriptor handle valid through draw completion. |
| `unsafe fn D3d12DrawView::set_pixel_srv(&self, slot: u32, srv: D3D12_CPU_DESCRIPTOR_HANDLE) -> bool` | Safety: `srv` must be a live non-shader-visible CPU descriptor handle valid through draw completion. |
| `fn D3d12DrawView::clear_srv(&self, stage: u32, slot: u32) -> bool` |  |
| `fn D3d12DrawView::set_vertex_cbv_gpu(&self, slot: u32, gpu_address: u64, size_bytes: u32) -> bool` |  |
| `fn D3d12DrawView::set_pixel_cbv_gpu(&self, slot: u32, gpu_address: u64, size_bytes: u32) -> bool` |  |
| `fn D3d12DrawView::set_vertex_cbv_data(&self, slot: u32, data: &[u8]) -> bool` |  |
| `fn D3d12DrawView::set_pixel_cbv_data(&self, slot: u32, data: &[u8]) -> bool` |  |
| `unsafe fn D3d12DrawView::set_vertex_sampler(&self, slot: u32, sampler: D3D12_CPU_DESCRIPTOR_HANDLE) -> bool` | Safety: `sampler` must be a live non-shader-visible CPU descriptor handle valid through draw completion. |
| `unsafe fn D3d12DrawView::set_pixel_sampler(&self, slot: u32, sampler: D3D12_CPU_DESCRIPTOR_HANDLE) -> bool` | Safety: `sampler` must be a live non-shader-visible CPU descriptor handle valid through draw completion. |
| `fn D3d12DrawView::clear_sampler(&self, stage: u32, slot: u32) -> bool` |  |
| `fn D3d12DrawView::vertex_cbv_gpu(&self, slot: u32) -> Option<(u64, u32)>` |  |
| `fn D3d12DrawView::pixel_cbv_gpu(&self, slot: u32) -> Option<(u64, u32)>` |  |
| `fn D3d12DrawView::cbv_gpu(&self, stage: u32, slot: u32) -> Option<(u64, u32)>` |  |
| `fn D3d12DrawView::read_vertex_cbv(&self, slot: u32, out: &mut [u8]) -> usize` |  |
| `fn D3d12DrawView::read_pixel_cbv(&self, slot: u32, out: &mut [u8]) -> usize` |  |
| `fn D3d12DrawView::read_cbv(&self, stage: u32, slot: u32, out: &mut [u8]) -> usize` |  |
| `fn D3d12DrawView::vertex_srv(&self, slot: u32) -> Option<D3d12TargetView<'_>>` |  |
| `fn D3d12DrawView::pixel_srv(&self, slot: u32) -> Option<D3d12TargetView<'_>>` |  |
| `fn D3d12DrawView::srv(&self, stage: u32, slot: u32) -> Option<D3d12TargetView<'_>>` |  |
| `struct D3d12DrawCallbackHandle` | RAII handle for a registered D3D12 draw callback. Dropping unregisters it. |
| `const fn D3d12DrawCallbackHandle::id(&self) -> u32` |  |
| `fn D3d12DrawCallbackHandle::keep(self)` |  |
| `struct D3d12PassContext` | Raw D3D12 pass execution context passed to plugin callbacks inside the recorder. |
| `type D3d12PassCallback` | C-ABI callback invoked inside the D3D12 command recorder at a registered order-table slot. |
| `struct D3d12PassView` | Borrowed safe wrapper around `D3d12PassContext`. |
| `fn D3d12PassView::device(&self) -> Option<&ID3D12Device>` |  |
| `fn D3d12PassView::queue(&self) -> Option<&ID3D12CommandQueue>` |  |
| `fn D3d12PassView::command_list(&self) -> Option<&ID3D12GraphicsCommandList>` |  |
| `fn D3d12PassView::swap_chain(&self) -> Option<&IDXGISwapChain3>` |  |
| `const fn D3d12PassView::back_buffer_index(&self) -> u32` |  |
| `const fn D3d12PassView::swap_chain_format(&self) -> DXGI_FORMAT` |  |
| `const fn D3d12PassView::swap_chain_color_space(&self) -> i32` |  |
| `const fn D3d12PassView::layer(&self) -> u8` |  |
| `const fn D3d12PassView::slot(&self) -> u8` |  |
| `const fn D3d12PassView::point(&self) -> PassPoint` |  |
| `const fn D3d12PassView::render_size(&self) -> (u32, u32)` |  |
| `const fn D3d12PassView::display_size(&self) -> (u32, u32)` |  |
| `const fn D3d12PassView::frame_index(&self) -> u64` |  |
| `fn D3d12PassView::target(&self, id: FrameTargetId) -> Option<D3d12TargetView<'_>>` |  |
| `fn D3d12PassView::transition_target(&self, id: FrameTargetId, state: D3D12_RESOURCE_STATES) -> bool` |  |
| `fn D3d12PassView::flush_barriers(&self)` |  |
| `fn D3d12PassView::uav_barrier(&self, target: Option<FrameTargetId>) -> bool` |  |
| `fn D3d12PassView::tlas(&self) -> Option<D3d12TlasView<'_>>` |  |
| `fn D3d12PassView::build_tlas(&self) -> bool` |  |
| `fn D3d12PassView::rt_instance_count(&self) -> usize` |  |
| `fn D3d12PassView::rt_instances(&self, out: &mut [D3d12RtInstanceInfo]) -> usize` |  |
| `struct GraphicsOverrideDesc` | Runtime pass, pipeline, culling, RT scene, scaling, and jitter overrides requested by a plugin. |
| `const fn GraphicsOverrideDesc::new() -> Self` |  |
| `const fn GraphicsOverrideDesc::pipeline(mut self, flags: u32) -> Self` |  |
| `const fn GraphicsOverrideDesc::suppress(mut self, flags: u64) -> Self` |  |
| `const fn GraphicsOverrideDesc::culling(mut self, flags: u32) -> Self` |  |
| `const fn GraphicsOverrideDesc::rt_scene(mut self, flags: u32) -> Self` |  |
| `const fn GraphicsOverrideDesc::render_scale(mut self, scale: f32) -> Self` |  |
| `const fn GraphicsOverrideDesc::display_scale(mut self, scale: f32) -> Self` |  |
| `const fn GraphicsOverrideDesc::mip_bias(mut self, bias: f32) -> Self` |  |
| `const fn GraphicsOverrideDesc::rt_cull_margin(mut self, margin: f32) -> Self` |  |
| `const fn GraphicsOverrideDesc::jitter_mode(mut self, mode: u32) -> Self` |  |
| `struct FrameCameraInfo` | Per-frame unjittered camera matrices, jitter offset, and dimensions. |
| `struct GraphicsCapabilities` | Active graphics backend capabilities and feature state. |
| `const fn GraphicsCapabilities::backend(&self) -> GraphicsBackend` |  |
| `struct D3d12RenderPass` | RAII handle for a registered D3D12 render pass. Dropping unregisters the pass. |
| `const fn D3d12RenderPass::id(&self) -> u32` |  |
| `fn D3d12RenderPass::keep(self)` |  |
| `struct GraphicsOverride` | RAII handle for runtime graphics overrides. Dropping restores NAMS defaults. |
| `const fn GraphicsOverride::id(&self) -> u32` |  |
| `fn GraphicsOverride::update(&self, desc: &GraphicsOverrideDesc) -> bool` |  |
| `fn GraphicsOverride::keep(self)` |  |
| `struct GraphicsApi` | Versioned D3D12, DXR, camera, jitter, and pass-override service. |
| `fn GraphicsApi::capabilities(&self) -> Option<GraphicsCapabilities>` |  |
| `fn GraphicsApi::add_d3d12_pass<F: Fn(&D3d12PassView<'_>) + Send + Sync + 'static>(&self, at: PassAt, callback: F) -> Result<D3d12RenderPass, RenderPassError>` |  |
| `fn GraphicsApi::add_d3d12_pass_ordered<F: Fn(&D3d12PassView<'_>) + Send + Sync + 'static>(&self, at: PassAt, order: u32, callback: F) -> Result<D3d12RenderPass, RenderPassError>` |  |
| `fn GraphicsApi::add_d3d12_pass_on_layer<F: Fn(&D3d12PassView<'_>) + Send + Sync + 'static>(&self, layer: u8, at: PassAt, order: u32, callback: F) -> Result<D3d12RenderPass, RenderPassError>` |  |
| `fn GraphicsApi::acquire_override(&self, desc: &GraphicsOverrideDesc) -> Option<GraphicsOverride>` |  |
| `fn GraphicsApi::frame_camera(&self) -> Option<FrameCameraInfo>` |  |
| `fn GraphicsApi::set_jitter(&self, jitter_x_px: f32, jitter_y_px: f32, reset_history: bool) -> bool` |  |
| `fn GraphicsApi::add_d3d12_draw_callback<F: Fn(&D3d12DrawView<'_>) -> D3d12DrawAction + Send + Sync + 'static>(&self, desc: &D3d12DrawCallbackDesc, callback: F) -> Option<D3d12DrawCallbackHandle>` |  |

## `nams_sdk::services::signals`

Source: [mod.rs](../../../nams_sdk/src/services/signals/mod.rs)

| Item | What it does |
| --- | --- |
| `const SIGNAL_FLAG_SCENE_THREAD` | Flag set on `SignalEnvelope::flags` when dispatched on the scene task. |
| `const SIGNAL_FLAG_DEFERRED` | Flag set on `SignalEnvelope::flags` when deferred from another thread to the scene task. |
| `const HAP_SIGNAL_PREFIX` | Prefix for native HAP signal topics (`"hap.signal.<NAME>"`). |
| `const HAP_SIGNAL_WILDCARD` | Wildcard topic receiving every native HAP signal. |
| `struct SignalHandle` | Opaque handle returned by `SignalsApi` subscription methods (`0` means invalid). |
| `const fn SignalHandle::is_valid(self) -> bool` |  |
| `const fn signal_hash(bytes: &[u8]) -> u64` | FNV-1a 64-bit hash used to key signal topics and payload schemas across DLLs. |
| `struct SignalEnvelope` | Header delivered to every raw signal subscriber. |
| `fn SignalEnvelope::topic(&self) -> &str` | UTF-8 topic name of this signal, or empty string if missing. |
| `fn SignalEnvelope::payload_bytes(&self) -> &[u8]` | Raw payload bytes attached to this signal. |
| `fn SignalEnvelope::decode<T: SignalPayload>(&self) -> Option<T>` | Decodes the attached payload as `T` when its schema hash matches. |
| `fn SignalEnvelope::on_scene_thread(&self) -> bool` | Whether this callback is executing on the scene task. |
| `type SignalFn` |  |
| `unsafe trait SignalPayload` | Marker trait for `#[repr(C)]` signal payload structs starting with `size: u32`. Safety: Implementors must be `#[repr(C)]`, begin with `pub size: u32`, have no implicit uninitialized padding bytes, and allow all-zero bytes as a valid value for every field. |
| `struct SignalTopic` | Compile-time typed signal topic pairing a UTF-8 topic name with its payload struct `T`. |
| `const fn SignalTopic::new(name: &'static str) -> Self` |  |
| `const fn SignalTopic::hash(self) -> u64` |  |
| `struct SignalsApi` | Unified, lock-free signal bus for NAMS events, native HAP signals, and custom mod topics. |
| `fn SignalsApi::on<T, F>(&self, topic: SignalTopic<T>, callback: F) -> SignalHandle` | Subscribes to a typed built-in or shared signal topic. |
| `fn SignalsApi::on_hap_signal<F>(&self, signal_name: &str, callback: F) -> SignalHandle` | Subscribes to a specific native HAP signal by name (for example `"ON_HACKING_CLEAR"`). |
| `fn SignalsApi::on_topic<F>(&self, topic: &str, callback: F) -> SignalHandle` | Subscribes to any string topic and receives the raw `SignalEnvelope`. |
| `fn SignalsApi::unsubscribe(&self, handle: SignalHandle) -> bool` | Removes a previously registered subscription. |
| `fn SignalsApi::emit_typed<T: SignalPayload>(&self, topic: SignalTopic<T>, payload: &T) -> u32` | Emits a typed payload on `topic`. Returns the number of subscribers notified. |
| `fn SignalsApi::emit_topic(&self, topic: &str, payload: &[u8]) -> u32` | Emits raw bytes on a custom string topic. Returns the number of subscribers notified. |
| `fn SignalsApi::subscriber_count(&self, topic: &str) -> u32` | Number of active subscribers on `topic`. |

## `nams_sdk::services::signals::payloads`

Source: [payloads.rs](../../../nams_sdk/src/services/signals/payloads.rs)

| Item | What it does |
| --- | --- |
| `const QUEST_FLAG_CHANGED` | Bitmask flags on `QuestStateSignal::flags`. |
| `const QUEST_FLAG_SUB_QUEST` |  |
| `const QUEST_FLAG_INITIALIZED` |  |
| `struct QuestStateSignal` | Payload for `QUEST_STATE_CHANGED`. |
| `fn QuestStateSignal::changed(&self) -> bool` |  |
| `fn QuestStateSignal::is_sub_quest(&self) -> bool` |  |
| `fn QuestStateSignal::is_initialized(&self) -> bool` |  |
| `fn QuestStateSignal::raw_state(&self) -> &str` |  |
| `const SCENE_STATE_FLAG_ACTIVE` | Bitmask flags on `SceneStateSignal::flags`. |
| `const SCENE_STATE_FLAG_RESTORE` |  |
| `const SCENE_STATE_FLAG_GROUP_CLEAR` |  |
| `const SCENE_STATE_FLAG_FULL_CLEAR` |  |
| `struct SceneStateSignal` | Payload for `SCENE_STATE_SET` and `SCENE_STATE_CLEARED`. |
| `fn SceneStateSignal::active(&self) -> bool` |  |
| `fn SceneStateSignal::is_restore(&self) -> bool` |  |
| `fn SceneStateSignal::is_group_clear(&self) -> bool` |  |
| `fn SceneStateSignal::is_full_clear(&self) -> bool` |  |
| `fn SceneStateSignal::name(&self) -> &str` |  |
| `struct ScenarioFlagSignal` | Payload for `SCENARIO_FLAG_CHANGED`. |
| `fn ScenarioFlagSignal::value(&self) -> bool` |  |
| `fn ScenarioFlagSignal::old_value(&self) -> bool` |  |
| `fn ScenarioFlagSignal::name(&self) -> &str` |  |
| `struct ScenarioVarSignal` | Payload for `SCENARIO_VAR_CHANGED`. |
| `fn ScenarioVarSignal::name(&self) -> &str` |  |
| `struct HapSignalEvent` | Payload for `HAP_SIGNAL` and per-name HAP signal subscriptions. |
| `fn HapSignalEvent::name(&self) -> &str` |  |
| `struct AccessPointSignal` | Payload for `ACCESS_POINT_UNLOCKED` and `FAST_TRAVEL_STARTED`. |
| `fn AccessPointSignal::is_first_unlock(&self) -> bool` |  |
| `fn AccessPointSignal::codename(&self) -> &str` |  |
| `struct EndingSignal` | Payload for `ENDING_UNLOCKED`. |
| `fn EndingSignal::new(ending_letter: u8, flag_bit: u32, is_new: bool) -> Self` |  |
| `fn EndingSignal::letter(&self) -> char` |  |
| `fn EndingSignal::is_new(&self) -> bool` |  |
| `struct AchievementSignal` | Payload for `ACHIEVEMENT_UNLOCKED`. |
| `fn AchievementSignal::new(achievement: Achievement_ALL) -> Self` |  |
| `struct SessionLaunchSignal` | Payload for `NEW_GAME` and `CONTINUE_GAME`. |
| `fn SessionLaunchSignal::new(slot: i32, difficulty: Difficulty, is_new_game: bool) -> Self` |  |
| `fn SessionLaunchSignal::is_new_game(&self) -> bool` |  |
| `struct BackToTitleSignal` | Payload for `BACK_TO_TITLE`. |
| `fn BackToTitleSignal::new(from_gameplay: bool) -> Self` |  |
| `fn BackToTitleSignal::from_gameplay(&self) -> bool` |  |
| `struct SaveSlotSignal` | Payload for `SAVE_DELETED`. |
| `fn SaveSlotSignal::new(slot: i32) -> Self` |  |
| `const PAUSE_KIND_UNKNOWN` | Pause category codes on `PauseSignal::kind`. |
| `const PAUSE_KIND_MAIN_MENU` |  |
| `const PAUSE_KIND_EVENT` |  |
| `const PAUSE_KIND_HACKING` |  |
| `const PAUSE_KIND_SHORTCUT` |  |
| `const PAUSE_KIND_CORPSE` |  |
| `const PAUSE_KIND_MOD_MENU` |  |
| `struct PauseSignal` | Payload for `PAUSE_CHANGED`. |
| `fn PauseSignal::new(paused: bool, kind: u32) -> Self` |  |
| `fn PauseSignal::paused(&self) -> bool` |  |
| `struct DifficultyChangedSignal` | Payload for `DIFFICULTY_CHANGED`. |
| `fn DifficultyChangedSignal::new(old_difficulty: Difficulty, new_difficulty: Difficulty) -> Self` |  |
| `struct ShopStockSignal` | Payload for `SHOP_STOCK_LOADED`. |
| `fn ShopStockSignal::shop_name(&self) -> &str` |  |
| `fn ShopStockSignal::state_name(&self) -> &str` |  |
| `struct LanguageChangedSignal` | Payload for `LANGUAGE_CHANGED`. |
| `fn LanguageChangedSignal::new(old_language: CoreLanguage, new_language: CoreLanguage) -> Self` |  |

## `nams_sdk::services::signals::topics`

Source: [topics.rs](../../../nams_sdk/src/services/signals/topics.rs)

| Item | What it does |
| --- | --- |
| `const QUEST_STATE_CHANGED` |  |
| `const SCENE_STATE_SET` |  |
| `const SCENE_STATE_CLEARED` |  |
| `const SCENARIO_FLAG_CHANGED` |  |
| `const SCENARIO_VAR_CHANGED` |  |
| `const HAP_SIGNAL` |  |
| `const ACCESS_POINT_UNLOCKED` |  |
| `const FAST_TRAVEL_STARTED` |  |
| `const ENDING_UNLOCKED` |  |
| `const ACHIEVEMENT_UNLOCKED` |  |
| `const NEW_GAME` |  |
| `const CONTINUE_GAME` |  |
| `const BACK_TO_TITLE` |  |
| `const SAVE_DELETED` |  |
| `const PAUSE_CHANGED` |  |
| `const DIFFICULTY_CHANGED` |  |
| `const SHOP_STOCK_LOADED` |  |
| `const LANGUAGE_CHANGED` |  |

## `nams_sdk::services::ui`

Source: [ui.rs](../../../nams_sdk/src/services/ui.rs)

| Item | What it does |
| --- | --- |
| `pub use nierbindings::gameext::ui::Closed` | Re-exported from `nierbindings::gameext::ui`. |
| `pub use nierbindings::gameext::ui::Handle` | Re-exported from `nierbindings::gameext::ui`. |
| `pub use nierbindings::gameext::ui::Tick` | Re-exported from `nierbindings::gameext::ui`. |
| `pub use nierbindings::gameext::ui::UiApi` | Re-exported from `nierbindings::gameext::ui`. |
| `pub use nierbindings::gameext::ui::UiMut` | Re-exported from `nierbindings::gameext::ui`. |
| `pub use nierbindings::gameext::ui::Widget` | Re-exported from `nierbindings::gameext::ui`. |
