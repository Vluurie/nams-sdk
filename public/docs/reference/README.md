# SDK reference

_Generated from the comments in the source._

Every public function, type and macro a plugin can use, with the comment that stands above it
in the source. `nams_sdk` is the plugin interface: the callbacks, the host services and the
event types. `nierbindings::gameext` is what a plugin calls on the objects of NieR:Automata,
one page per subject.

## `nams_sdk`

| Page | Subject | Functions | Without a comment |
| --- | --- | --- | --- |
| [`nams_sdk`](nams_sdk/_root.md) | Plugin SDK for NAMS. | 5 | 0 |
| [`nams_sdk::abi`](nams_sdk/abi.md) | Plugin ABI entry point, host and plugin tables, mod metadata, and versioning. | 16 | 0 |
| [`nams_sdk::entities`](nams_sdk/entities.md) | Plain-English aliases and entry points for live NieR:Automata objects. | 0 | 0 |
| [`nams_sdk::events`](nams_sdk/events.md) | Event payloads passed to plugin callbacks. | 32 | 0 |
| [`nams_sdk::plugin`](nams_sdk/plugin.md) | Plugin registration (`plugin_config!`) and callback configuration (`InitOptions`). | 62 | 0 |
| [`nams_sdk::services`](nams_sdk/services.md) | Host services exposed to plugins (`host_services()`): text, render, tasks, saves, UI, messaging, scripting, menus, and time. | 85 | 0 |

## `nierbindings::gameext`

| Page | Subject | Functions | Without a comment |
| --- | --- | --- | --- |
| [`nierbindings::gameext::animations`](gameext/animations.md) | Animation: the clips an actor plays and the tree that blends them. | 125 | 0 |
| [`nierbindings::gameext::audio`](gameext/audio.md) | Sound events and sound areas. | 17 | 0 |
| [`nierbindings::gameext::binary_files`](gameext/binary_files.md) | Binary archive, XML/YAX/BXM, model, texture, and audio file parsers. | 230 | 0 |
| [`nierbindings::gameext::bnk`](gameext/bnk.md) | Wwise soundbank (`.bnk`) reading and building. | 8 | 0 |
| [`nierbindings::gameext::camera`](gameext/camera.md) | The camera and the screen. | 134 | 0 |
| [`nierbindings::gameext::custom_action`](gameext/custom_action.md) | HAP actions. | 16 | 0 |
| [`nierbindings::gameext::custom_behavior`](gameext/custom_behavior.md) | Behavior classes. | 15 | 0 |
| [`nierbindings::gameext::custom_class`](gameext/custom_class.md) | Vtable storage helpers shared by custom behavior and action classes. | 2 | 0 |
| [`nierbindings::gameext::damagesys`](gameext/damagesys.md) | Combat attacks, hit records, and damage handling. | 74 | 1 |
| [`nierbindings::gameext::effects`](gameext/effects.md) | Effects: the particles, glows and other visuals that objects, rooms and animations show. | 174 | 5 |
| [`nierbindings::gameext::enemy`](gameext/enemy.md) | Enemies. | 155 | 32 |
| [`nierbindings::gameext::entity`](gameext/entity.md) | Entities: the records, handles and lists of the objects that exist. | 160 | 3 |
| [`nierbindings::gameext::est`](gameext/est.md) | Reading and writing `.est`/`.sst` effect files. | 33 | 0 |
| [`nierbindings::gameext::extension`](gameext/extension.md) | Extensions: what a behavior can take part in. | 41 | 0 |
| [`nierbindings::gameext::file_system`](gameext/file_system.md) | The file manager, archive reads and the files behind an object id. | 58 | 0 |
| [`nierbindings::gameext::hacking`](gameext/hacking.md) | Hacking. | 41 | 0 |
| [`nierbindings::gameext::hap`](gameext/hap.md) | HAP. | 341 | 1 |
| [`nierbindings::gameext::hapExt`](gameext/hapExt.md) | HAP script action and shooting-curve action extensions. | 19 | 0 |
| [`nierbindings::gameext::hw`](gameext/hw.md) | Memory heaps, graphics devices, and movie playback. | 315 | 1 |
| [`nierbindings::gameext::input`](gameext/input.md) | Keyboard, mouse and pad input. | 44 | 0 |
| [`nierbindings::gameext::inventory`](gameext/inventory.md) | Contains extension methods for inventory related things like [items] or [pluginchips] | 88 | 0 |
| [`nierbindings::gameext::light_manager`](gameext/light_manager.md) | Lighting: the look of a room. | 335 | 73 |
| [`nierbindings::gameext::math`](gameext/math.md) | Vectors, matrices, transforms and the C runtime's math functions. | 47 | 0 |
| [`nierbindings::gameext::mcd`](gameext/mcd.md) | Message files. | 18 | 0 |
| [`nierbindings::gameext::models`](gameext/models.md) | Loaded models: their data, meshes and levels of detail. | 24 | 0 |
| [`nierbindings::gameext::mruby`](gameext/mruby.md) | Embedded mruby VM values, evaluation, and Ruby bindings. | 71 | 0 |
| [`nierbindings::gameext::object`](gameext/object.md) | Objects: the classes every object in the world is built on. | 235 | 18 |
| [`nierbindings::gameext::physics`](gameext/physics.md) | Collision, rays, hits between objects and cloth. | 56 | 1 |
| [`nierbindings::gameext::player`](gameext/player.md) | Playable characters, their weapons, pods and flight units. | 420 | 16 |
| [`nierbindings::gameext::progress`](gameext/progress.md) | Progress: save data, phases, scenario flags, scene states, mail and novels. | 488 | 1 |
| [`nierbindings::gameext::puid`](gameext/puid.md) | HAP object references (`Puid`) and lookup helpers. | 20 | 0 |
| [`nierbindings::gameext::quest`](gameext/quest.md) | Quests: definitions, chapter progress, completion state, conditions, and reload helpers. | 25 | 0 |
| [`nierbindings::gameext::runtime`](gameext/runtime.md) | The running process: threads, tasks, heaps, time, game state and message slots. | 120 | 0 |
| [`nierbindings::gameext::textures`](gameext/textures.md) | Loaded textures: where they came from, their checksum, previews and dumps. | 18 | 0 |
| [`nierbindings::gameext::ui`](gameext/ui.md) | HUD elements, menus, widgets, text, and UI layouts. | 1093 | 29 |
| [`nierbindings::gameext::world`](gameext/world.md) | The world: the map, its rooms and areas, and what lies in them. | 211 | 47 |
