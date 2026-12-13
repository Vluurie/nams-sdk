# `nams_sdk::services`

_Generated from the comments in the source._

## `nams_sdk::services`

Source: [mod.rs](../../../nams_sdk/src/services/mod.rs)

| Item | What it does |
| --- | --- |
| `struct HostServices` | What NAMS offers every plugin. |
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
| `struct SaveApi` | A plugin's own data in a save slot. |
| `fn SaveApi::write(&self, slot: i32, name: &str, version: u16, bytes: &[u8]) -> bool` | Stores `bytes` as the section `name` of `slot`, replacing an older one of that name. |
| `fn SaveApi::read(&self, slot: i32, name: &str, version: u16) -> Option<Vec<u8>>` | The section `name` of `slot` as written with `version`, None when the slot has none. |
| `fn SaveApi::delete(&self, slot: i32, name: &str) -> bool` | Deletes the section `name` from `slot`. Returns `true` when a section was removed. |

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
| `struct TaskApi` | Work handed to NAMS to run on one of its two threads. |
| `fn TaskApi::add_task<F: FnOnce() + Send + 'static>(&self, task: F)` | Runs `task` once on the main thread at the start of the next frame. |
| `fn TaskApi::add_render_task<F: FnOnce(&BackBufferView) + Send + 'static>(&self, task: F) -> Result<(), RenderTaskError>` | Runs `task` once on the render thread during presentation (D3D11 or D3D12) with the active frame's `BackBufferView`. |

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
