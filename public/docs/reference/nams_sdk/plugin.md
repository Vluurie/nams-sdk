# `nams_sdk::plugin`

_Generated from the comments in the source._

## `nams_sdk::plugin`

Source: [mod.rs](../../../nams_sdk/src/plugin/mod.rs)

| Item | What it does |
| --- | --- |
| `macro plugin_config!` | Declares the plugin: its name, its state and the callbacks it registers. |

### `options/frame.rs`

Source: [options/frame.rs](../../../nams_sdk/src/plugin/options/frame.rs) (re-exported from `nams_sdk::plugin`)

| Item | What it does |
| --- | --- |
| `fn InitOptions::set_pre_update(&mut self, handler: fn(&mut Scene) -> OnUpdateResult)` | Runs every frame on the scene task before the scene tick, the place to change any state safely, with the scene token every scene-only call takes. Tasks queued with `nierbindings::gameext::queue_main` run right before it each frame. |
| `fn InitOptions::set_on_before_behavior_pre_update(&mut self, handler: fn(&mut Scene))` | Each frame every object is updated in three passes over all entities: the pre-update (`vPreUpdate`, where the player reads its inputs), the update (`vUpdate`, where the player's movement state machine runs) and the post-update (`vPostUpdate`, where pods run their follow movement). This handler runs on the scene task right before the first pass. The frame's managers (layout spawning, act events, lock-on) have already run by then. |
| `fn InitOptions::set_on_after_behavior_pre_update(&mut self, handler: fn(&mut Scene))` | Runs on the scene task between the pre-update pass (`vPreUpdate`, including input reading, auto-chips, and hit detection) and the update pass (`vUpdate`): inputs are populated, nothing has moved yet. See `set_on_before_behavior_pre_update`. |
| `fn InitOptions::set_on_post_behavior_update(&mut self, handler: fn(&mut Scene))` | Runs every frame on the scene task after all entities updated, with `&mut Scene`. Use it for changes the entity update would overwrite, e.g. mesh visibility. |
| `fn InitOptions::set_on_after_behavior_post_update(&mut self, handler: fn(&mut Scene))` | Runs on the scene task after the post-update pass (`vPostUpdate`), before animation managers and the camera manager run. Use this for post-update overrides such as moving a pod (`BehaviorFunnel::move_to`, or `set_pos` followed by `update_physics`). Later than `set_on_post_behavior_update`, which runs between the update and the post-update pass. See `set_on_before_behavior_pre_update`. |
| `fn InitOptions::set_on_post_scene_tick(&mut self, handler: fn(&mut Scene))` | Runs every frame on the scene task after the whole scene tick, also in frames that are not rendered, with `&mut Scene`. |
| `fn InitOptions::set_on_render_tick(&mut self, handler: fn(&Present))` | Runs once per present, on the main loop thread after `set_on_frame`. On D3D11 the immediate context is current and the tasks queued with `nierbindings::gameext::queue_render` run right before it. On D3D12 there is no D3D11 context, and those tasks do not run. |
| `fn InitOptions::set_on_after_present_draw(&mut self, handler: fn(&Present, &BackBufferView))` | Runs once per present on the main loop thread, after NAMS drew its overlays into the back buffer and before the frame is shown, with a view of that back buffer: the frame as the player sees it. |
| `fn InitOptions::set_on_frame(&mut self, handler: fn(&Frame))` | Runs on the main loop thread each time the update and the draw job both finished, before the audio thread is woken. |
| `fn InitOptions::set_on_draw(&mut self, handler: fn(&Draw))` | Runs at the end of each draw job, on the draw job's thread, while the update runs at the same time. |
| `fn InitOptions::set_on_audio(&mut self, handler: fn(&Audio))` | Runs every frame on the audio thread. |
| `fn InitOptions::set_on_camera_tick(&mut self, handler: fn() -> Option<CameraTickConfig>)` | Runs on the scene task before the camera manager ticks. Return `Some(config)` to override the active camera mode, or `None` to leave the camera untouched; when several plugins return `Some`, the last plugin in load order decides. |
| `fn InitOptions::set_on_camera_tick_after(&mut self, handler: fn(&mut Scene))` | Runs on the scene task after the camera manager in frames where the camera is updated, with `&mut Scene` (skipped while a menu shows a model or the equipment page is open). |
| `fn InitOptions::set_on_swapchain_resize_pre(&mut self, handler: fn())` | Runs on the main loop thread when the window size or resolution changes, before the back buffers are recreated. Release every texture or view created from the old back buffers. |
| `fn InitOptions::set_on_swapchain_resize_post(&mut self, handler: fn())` | Runs on the main loop thread after the back buffers are recreated for the new window size or resolution. Recreate what you released in `set_on_swapchain_resize_pre`. |
| `fn InitOptions::set_on_vram_exhausted(&mut self, handler: fn() -> u64)` | Runs on the main loop thread when video memory runs out while a render target or swapchain is created. Free GPU memory you can live without and return the bytes freed. |
| `fn InitOptions::set_on_shader_create(&mut self, handler: fn(&mut ShaderCreate))` | Runs before a vertex, pixel, or compute shader is compiled on D3D11 or D3D12 (may run on startup or asset-loading worker threads). Inspect metadata or bytecode, or call `ShaderCreate::override_bytecode` to validate and substitute replacement bytecode. |
| `fn InitOptions::set_on_message(&mut self, handler: fn(&mut WndprocEvent))` | Runs on the main loop (window) thread for each window message before it is handled, except `WM_SETCURSOR` and Alt+F4. `WndprocEvent::prevent_default` swallows the message: the window procedure returns the result passed to it, and plugins after this one do not see it. |
| `fn InitOptions::set_on_input(&mut self, handler: fn(&mut Update))` | Runs every frame on the main loop thread with `&mut Update` after the keyboard, mouse, and pads are read. Changes made through `keyboard_device_mut`, `mouse_device_mut`, or `pad_device_mut` apply to the whole frame. |
| `fn InitOptions::set_on_character_input(&mut self, handler: fn(&mut CharacterInput) -> CharacterInputResult)` | Runs every frame on gameplay worker threads (`Lane`), in parallel across characters, before each character's input is processed. Do not touch scene-only globals here. A skip returned by any plugin counts. |
| `fn InitOptions::set_on_after_handle_buttons(&mut self, handler: fn(&mut CharacterController))` | Runs every frame on gameplay workers (`Lane`) during `vPreUpdate` (before auto-chips) right after button and key presses are read into the character controller. To clear or gate actions on the scene task after auto-chips, use `set_on_after_behavior_pre_update`. |

### `options/gameplay.rs`

Source: [options/gameplay.rs](../../../nams_sdk/src/plugin/options/gameplay.rs) (re-exported from `nams_sdk::plugin`)

| Item | What it does |
| --- | --- |
| `fn InitOptions::set_on_vawake_before(&mut self, handler: fn(&mut Pl0000))` | Runs right before `Pl0000::vAwake` of every spawning player, on the spawning thread (scene task or gameplay worker). |
| `fn InitOptions::set_on_vawake_after(&mut self, handler: fn(&mut Pl0000))` | Runs right after `Pl0000::vAwake` of every spawning player, on the spawning thread (scene task or gameplay worker). |
| `fn InitOptions::set_on_post_assemble_meshes(&mut self, handler: fn(&mut Pl0000, i32))` | Runs after `AssembleMeshes` builds a player's meshes, on the caller thread (scene task or gameplay worker), with the player and its object id. |
| `fn InitOptions::set_on_controlled_character_changed(&mut self, handler: fn(PlayerCharacterType))` | Runs on the scene task when control passes between playable characters, with the new character. |
| `fn InitOptions::set_on_accessory_equipped(&mut self, handler: fn(u32))` | Runs on the caller thread (scene task or gameplay worker) when the player equips an accessory, with its accessory id. Only called while NAMS accessories content is enabled. |
| `fn InitOptions::set_on_accessory_unequipped(&mut self, handler: fn(u32))` | Runs on the caller thread (scene task or gameplay worker) when the player removes an accessory, with its accessory id. Only called while NAMS accessories content is enabled. |
| `fn InitOptions::set_on_weapon_equipped(&mut self, handler: fn(i32))` | Runs on the scene task at the start of each frame (before `set_pre_update`) when a weapon of the active weapon set is new since the previous frame or changed level. |
| `fn InitOptions::set_on_weapon_unequipped(&mut self, handler: fn(i32))` | Runs on the scene task at the start of each frame (before `set_pre_update`) when a weapon leaves the active weapon set, changes level, or on scene cleanup. |
| `fn InitOptions::set_on_entity_spawned(&mut self, handler: fn(EntityHandle, eObj))` | Runs on the spawning thread (scene task or gameplay worker) whenever `SpawnManager::SpawnEntityEx` creates an object, with its handle and object id. |
| `fn InitOptions::set_on_before_terminate(&mut self, handler: fn(&mut cObj) -> bool)` | Runs on the terminating thread (scene task or gameplay worker) before `cObj::terminate`. Return `true` to keep the object alive, or `false` to let termination proceed. |
| `fn InitOptions::set_on_item_used(&mut self, handler: fn(EItemId))` | Runs on the caller thread (scene task or gameplay worker) after `ItemManager::UseItem` consumes an item, with its item id. |
| `fn InitOptions::set_on_item_drop_gotten(&mut self, handler: fn(&mut cObj, u32) -> bool)` | Runs on a gameplay worker (`Lane`) before pickup or container loot is granted; return `true` when handled. |
| `fn InitOptions::set_on_player_exp(&mut self, handler: fn(i32, bool))` | Runs on the caller thread (scene task or gameplay worker) for positive experience gains before experience blocking rules run. Prefer `set_on_exp_modify` to alter or cancel the gain. |
| `fn InitOptions::set_on_enemy_hijacked(&mut self, handler: fn(&mut EmBase, EntityHandle, i32))` | Runs on a gameplay worker thread (`Lane`) after `EmBase::OnHijacked` transfers control of an enemy to the player. |
| `fn InitOptions::set_on_control_hack_ended(&mut self, handler: fn(&mut Pl0000))` | Runs on the caller thread (scene task or gameplay worker) at the end of `Pl0000::endControlHack` when remote enemy control ends. |
| `fn InitOptions::set_on_hit_received(&mut self, handler: fn(&HitEvent))` | Runs on the scene task at the start of the next frame (before `set_pre_update`) for every hit collected during the previous frame. |
| `fn InitOptions::set_on_damage_dealt(&mut self, handler: fn(&DamageEvent))` | Runs on the scene task at the start of the next frame (before `set_pre_update`) for every damage request handled during the previous frame. |
| `fn InitOptions::set_on_death(&mut self, handler: fn(&DeathEvent))` | Runs on the scene task at the start of the next frame (before `set_pre_update`) once when an object transitions from alive to zero health. |
| `fn InitOptions::set_on_enemy_damage(&mut self, handler: fn(&EnemyDamageEvent) -> i32)` | Runs on a gameplay worker thread (`Lane`) each time an `EmBase` enemy takes damage, before final scaling and shields. Return the adjusted damage; multiple plugins chain via `event.damage`. |
| `fn InitOptions::set_on_player_damage(&mut self, handler: fn(&PlayerDamageEvent) -> i32)` | Runs on a gameplay worker thread (`Lane`) each time a player (`Pl0000`) is about to take damage, before health is reduced. Return the adjusted damage (`0` negates the hit). |
| `fn InitOptions::set_on_footstep(&mut self, handler: fn(&mut Scene, &FootstepEvent))` | Runs on the scene task at the start of the next frame (before `set_pre_update`) with `&mut Scene` for every playable-character footstep or landing from the previous frame. |
| `fn InitOptions::set_on_animation_state(&mut self, handler: AnimationStateFn)` | Runs on the caller thread (scene task or gameplay worker) right after `Pl0000::SetAnimationState` applies a state to a playable character. |
| `fn InitOptions::set_on_shop_transaction(&mut self, handler: fn(&ShopTransactionEvent) -> ShopTransactionResult)` | Runs on the scene task before a shop transaction mutates inventory or currency. |
| `fn InitOptions::set_on_shop_can_transact(&mut self, handler: fn(&ShopCanTransactEvent) -> bool)` | Runs on the scene task when the shop UI checks whether an item can be transacted; returns the final availability. |
| `fn InitOptions::set_on_item_acquire(&mut self, handler: fn(&ItemAcquireEvent) -> ItemAcquireResult)` | Runs on the caller context before an item is added to player inventory. |
| `fn InitOptions::set_on_money_change(&mut self, handler: fn(&MoneyChangeEvent) -> i32)` | Runs on the caller context before player currency changes; return the adjusted signed delta (`0` cancels). |
| `fn InitOptions::set_on_exp_modify(&mut self, handler: fn(&ExpModifyEvent) -> i32)` | Runs on the caller context before positive experience is added; return the adjusted amount (`<= 0` cancels). |
| `fn InitOptions::set_on_can_damage(&mut self, handler: fn(&CanDamageEvent) -> bool)` | Runs on a gameplay worker (`Lane`) right after hitbox overlap succeeds, before the hit is applied; return `false` to cancel. |

### `options/mod.rs`

Source: [options/mod.rs](../../../nams_sdk/src/plugin/options/mod.rs) (re-exported from `nams_sdk::plugin`)

| Item | What it does |
| --- | --- |
| `struct InitOptions` | Callbacks registered through `plugin_config!`. |
| `fn InitOptions::name(&self) -> &str` | The plugin's name as given to `plugin_config!`. |
| `fn InitOptions::set_max_thread_count(&mut self, max_thread_count: u8)` | Lowers the number of job threads the entity update runs on. The value must be below `DEFAULT_MAX_THREAD_COUNT`. When several plugins set it, NAMS uses the smallest value. |
| `fn InitOptions::set_on_dll_main(&mut self, handler: fn())` | Runs once on the main loop thread while NAMS loads the plugin, right after the `plugin_config!` callback and before the handler of `set_on_init`. |
| `fn InitOptions::set_on_init(&mut self, handler: fn(&mut PluginLoad))` | Runs once on the main loop thread right after NAMS loaded the plugin, after `set_on_dll_main` and before the heaps exist, with `&mut PluginLoad`. Code that allocates on a heap belongs in `set_on_heaps_ready`. |
| `fn InitOptions::set_on_heaps_ready(&mut self, handler: fn())` | Runs once on the main loop thread right after all heaps are created, after `set_on_init`. The earliest point where heap allocations such as `cHeapInfo::alloc` are allowed. |
| `fn InitOptions::set_on_shutdown(&mut self, handler: fn())` | Runs once on the main loop thread on closing, before built-in cleanup. Flush files and stop any background threads here. A panic in plugin code ends the process without it. |

### `options/world.rs`

Source: [options/world.rs](../../../nams_sdk/src/plugin/options/world.rs) (re-exported from `nams_sdk::plugin`)

| Item | What it does |
| --- | --- |
| `fn InitOptions::set_on_scene_state_changed(&mut self, handler: fn(MainSceneState, MainSceneState))` | Runs on the scene task on a switch between `MainSceneState` values, with the previous and new state. |
| `fn InitOptions::set_on_loading_screen_tick(&mut self, handler: fn() -> bool)` | Runs on the scene task during a loading screen in each frame in which the built-in tick decided the screen can end. Return `false` to keep the screen up for this frame. |
| `fn InitOptions::set_on_scene_cleanup(&mut self, handler: fn(&mut Scene))` | Runs on the scene task with `&mut Scene` when the current scene is torn down, on a phase change and on return to the title screen. Entities are already destroyed; drop any per-scene state here. |
| `fn InitOptions::set_on_subphase_changed(&mut self, handler: fn(i32, u32))` | Runs on the scene task when entering another phase group or subphase, with the phase group and subphase name CRC. |
| `fn InitOptions::set_on_grid_loaded(&mut self, handler: fn(&Loader, &mut GridLoaderSlot))` | Runs on the grid loader thread with `&Loader` when the textures and models of a map grid finish loading. |
| `fn InitOptions::set_on_room_unload(&mut self, handler: fn(&mut cRoomReadInfo))` | Runs on the scene task when a streamed room grid is unloaded. Objects that lived in it are gone. |
| `fn InitOptions::set_on_file_read_end(&mut self, handler: fn(&FileEvent))` | Runs on the main loop / file-manager thread once per load when a file finishes reading. The file manager lock is held during this call: do not block on another thread. |
| `fn InitOptions::set_on_file_release(&mut self, handler: fn(&FileEvent))` | Runs on the main loop / file-manager thread before a loaded file's bytes are freed. The file manager lock is held during this call: do not block on another thread. |
| `fn InitOptions::set_on_file_not_found(&mut self, handler: fn(&FileEvent))` | Runs on the main loop / file-manager thread when a requested file does not exist in the mounted file system. The file manager lock is held during this call. |
| `fn InitOptions::set_on_mruby_script_loaded(&mut self, handler: fn())` | Runs on the scene task after the Ruby scripting runtime compiles a script and NAMS registers its built-in Ruby methods. |
| `fn InitOptions::set_on_background_music(&mut self, handler: fn(&str, i32) -> bool)` | Runs on the caller thread (scene task or gameplay worker) before a background music track starts, with the track name (`BGM_…`) and flags. Return `false` to suppress the track. |
| `fn InitOptions::set_on_title_menu_transition_out(&mut self, handler: fn(&mut MainMenuData))` | Runs on the scene task when the title menu transitions out. |
| `fn InitOptions::set_on_save_write(&mut self, handler: fn(i32))` | Runs on the save-IO tick right before a save slot is written to disk, with the slot index. |
| `fn InitOptions::set_on_save_loaded(&mut self, handler: fn(i32))` | Runs on the save-IO tick after a save slot finishes loading, with the slot index. |
