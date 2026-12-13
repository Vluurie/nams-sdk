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
| `fn InitOptions::set_on_post_behavior_update(&mut self, handler: fn(&mut Scene))` | Runs every frame after all entities updated (`BehaviorSystem::UpdateBehaviors`). Use it for changes the entity update would overwrite, e.g. mesh visibility. |
| `fn InitOptions::set_on_after_behavior_post_update(&mut self, handler: fn(&mut Scene))` | Runs on the scene task after the post-update pass (`vPostUpdate`), before animation managers and the camera manager run. Use this for post-update overrides such as moving a pod (`BehaviorFunnel::move_to`, or `set_pos` followed by `update_physics`). Later than `set_on_post_behavior_update`, which runs between the update and the post-update pass. See `set_on_before_behavior_pre_update`. |
| `fn InitOptions::set_on_post_scene_tick(&mut self, handler: fn(&mut Scene))` | Runs every frame after the whole scene tick, also in frames that are not rendered. |
| `fn InitOptions::set_on_render_tick(&mut self, handler: fn(&Present))` | Runs once per present, on the main loop thread after `set_on_frame`. On D3D11 the immediate context is current and the tasks queued with `nierbindings::gameext::queue_render` run right before it. On D3D12 there is no D3D11 context, and those tasks do not run. |
| `fn InitOptions::set_on_after_present_draw(&mut self, handler: fn(&Present, &BackBufferView))` | Runs once per present on the main loop thread, after NAMS drew its overlays into the back buffer and before the frame is shown, with a view of that back buffer: the frame as the player sees it. |
| `fn InitOptions::set_on_frame(&mut self, handler: fn(&Frame))` | Runs on the main loop thread each time the update and the draw job both finished, before the audio thread is woken. |
| `fn InitOptions::set_on_draw(&mut self, handler: fn(&Draw))` | Runs at the end of each draw job, on the draw job's thread, while the update runs at the same time. |
| `fn InitOptions::set_on_audio(&mut self, handler: fn(&Audio))` | Runs every frame on the audio thread. |
| `fn InitOptions::set_on_camera_tick(&mut self, handler: fn() -> Option<CameraTickConfig>)` | Runs each time the camera manager is ticked, before it. Return `Some(config)` to override the active camera mode, or `None` to leave the camera untouched; when several plugins return `Some`, the last plugin in load order decides. |
| `fn InitOptions::set_on_camera_tick_after(&mut self, handler: fn(&mut Scene))` | Runs after the camera manager in the frames the camera is updated: not while a menu shows a model or the equipment page is open. |
| `fn InitOptions::set_on_swapchain_resize_pre(&mut self, handler: fn())` | Runs when the window size or resolution changes, before the back buffers are recreated. Release every texture or view you created from the old back buffers; they are invalid afterwards. |
| `fn InitOptions::set_on_swapchain_resize_post(&mut self, handler: fn())` | Runs after the back buffers were recreated for the new window size or resolution. Recreate what you released in `set_on_swapchain_resize_pre`. |
| `fn InitOptions::set_on_vram_exhausted(&mut self, handler: fn() -> u64)` | Runs when video memory ran out while a render target or the swapchain was created. Free GPU memory you can live without and return the number of bytes you freed; the allocation is retried when NAMS and the plugins together freed anything. |
| `fn InitOptions::set_on_shader_create(&mut self, handler: fn(&mut ShaderCreate))` | Runs before a vertex, pixel, or compute shader is compiled on D3D11 or D3D12 (may run on startup or asset-loading worker threads). Inspect metadata or bytecode, or call `ShaderCreate::override_bytecode` to validate and substitute replacement bytecode. |
| `fn InitOptions::set_on_message(&mut self, handler: fn(&mut WndprocEvent))` | Runs for each window message before it is handled, except `WM_SETCURSOR` and Alt+F4. `WndprocEvent::prevent_default` swallows the message: the window procedure returns the result passed to it, and the plugins after this one do not see the message. |
| `fn InitOptions::set_on_input(&mut self, handler: fn(&mut Update))` | Runs every frame after the keyboard, mouse and pads are read. Changes made there through `keyboard_device_mut`, `mouse_device_mut` or `pad_device_mut` apply to the whole frame. |
| `fn InitOptions::set_on_character_input(&mut self, handler: fn(&mut CharacterInput) -> CharacterInputResult)` | Runs every frame for each character before its input is processed, on the gameplay workers, for several characters at the same time. A skip returned by any plugin counts. |
| `fn InitOptions::set_on_after_handle_buttons(&mut self, handler: fn(&mut CharacterController))` | Runs every frame during `vPreUpdate` (before auto-chips; may run on a worker thread) right after button and key presses are read into the character controller. Press or hold actions here to inject inputs; to clear or gate actions on the main thread after auto-chips, use `set_on_after_behavior_pre_update`. |

### `options/gameplay.rs`

Source: [options/gameplay.rs](../../../nams_sdk/src/plugin/options/gameplay.rs) (re-exported from `nams_sdk::plugin`)

| Item | What it does |
| --- | --- |
| `fn InitOptions::set_on_vawake_before(&mut self, handler: fn(&mut Pl0000))` | Runs right before `Pl0000::vAwake` of every player that spawns, with that player. |
| `fn InitOptions::set_on_vawake_after(&mut self, handler: fn(&mut Pl0000))` | Runs right after `Pl0000::vAwake` of every player that spawns, with that player. |
| `fn InitOptions::set_on_post_assemble_meshes(&mut self, handler: fn(&mut Pl0000, i32))` | Runs after `AssembleMeshes` built the meshes of a player, with the player and its object id. Use it to show or hide meshes. |
| `fn InitOptions::set_on_controlled_character_changed(&mut self, handler: fn(PlayerCharacterType))` | Runs when the character the player controls changes, i.e. when control passes between 2B, 9S and A2, with the new character. |
| `fn InitOptions::set_on_accessory_equipped(&mut self, handler: fn(u32))` | Runs when the player equips an accessory, with its accessory id, which is not its item id. Only called while the accessories content of NAMS is on. |
| `fn InitOptions::set_on_accessory_unequipped(&mut self, handler: fn(u32))` | Runs when the player takes off an accessory, also by equipping the one already worn, with its accessory id, which is not its item id. Only called while the accessories content of NAMS is on. |
| `fn InitOptions::set_on_weapon_equipped(&mut self, handler: fn(i32))` | Runs when a weapon of the player's active weapon set is new since the last frame, with its weapon id: after equipping one, after a switch of the weapon set or of the character, and again for the same weapon when its level changed. Checked once at the start of every frame, before `set_pre_update`. |
| `fn InitOptions::set_on_weapon_unequipped(&mut self, handler: fn(i32))` | Runs when a weapon is no longer in the player's active weapon set, with its weapon id: after unequipping it, after a switch of the weapon set or of the character, for a weapon whose level changed (followed by the equip callback), and for both weapons on scene cleanup. Checked once at the start of every frame, before `set_pre_update`. |
| `fn InitOptions::set_on_entity_spawned(&mut self, handler: fn(EntityHandle, eObj))` | Runs whenever an object is created in the world, be it an enemy, an item, a prop or the player (`SpawnManager::SpawnEntityEx` returned it). The handler gets the entity's handle and its object id (`em1000`, `pl0000`, …) and runs on the thread that created the object, which can be a job thread. Use it to notice new enemies or to attach state of your own to them. |
| `fn InitOptions::set_on_before_terminate(&mut self, handler: fn(&mut cObj) -> bool)` | Runs when an object is about to be deleted (`cObj::terminate`), on the thread that deletes it, which can be a job thread. Return `true` to keep the object alive: the delete does not run. Return `false` to let it go; this is the moment to forget the object. |
| `fn InitOptions::set_on_item_used(&mut self, handler: fn(EItemId))` | Runs when the player used an item from the inventory, with the item's id. |
| `fn InitOptions::set_on_item_drop_gotten(&mut self, handler: fn(&mut cObj, u32) -> bool)` | Runs when the player picks up a dropped item or opens a container, before the loot is handed out. The handler gets the drop object and the id of its loot table (the `ItemTable` of its layout entry). Return `true` when you gave the player the loot yourself; nothing else is handed out then. |
| `fn InitOptions::set_on_player_exp(&mut self, handler: fn(i32, bool))` | Runs when the player gains experience, with the amount and whether it is a quest reward. It runs before NAMS decides whether the gain is blocked (Proof of Oath, effect rules), so the amount is the one requested. |
| `fn InitOptions::set_on_enemy_hijacked(&mut self, handler: fn(&mut EmBase, EntityHandle, i32))` | Runs when the player hacked into an enemy and took it over, with the enemy, the handle of the player and the hack type as passed to `EmBase::OnHijacked`. |
| `fn InitOptions::set_on_control_hack_ended(&mut self, handler: fn(&mut Pl0000))` | Runs when the player's remote control of a hacked enemy ends and the player is back in their own body, with the player. |
| `fn InitOptions::set_on_hit_received(&mut self, handler: fn(&HitEvent))` | Runs for every hit an object took during the previous frame, at the start of the next one before `set_pre_update`. The hit is what the object's damage extension collected; whether it hurt is told by `set_on_damage_dealt`. |
| `fn InitOptions::set_on_damage_dealt(&mut self, handler: fn(&DamageEvent))` | Runs for every damage request an object's own damage function handled during the previous frame, with the health before and after, at the start of the next frame before `set_pre_update`. Covers players and every enemy built on `EmBase`; boss parts, weapons and blocks (`Em*Parts`, `Em4000*`, `Em5000*`) take damage through their owner and send no event of their own. |
| `fn InitOptions::set_on_death(&mut self, handler: fn(&DeathEvent))` | Runs once when an object that had health has none any more, at the start of a frame before `set_pre_update`, with the cause of the last damage it took as the killer. |
| `fn InitOptions::set_on_enemy_damage(&mut self, handler: fn(&EnemyDamageEvent) -> i32)` | Runs each time an enemy built on `EmBase` takes damage, with the enemy, hit metadata, and damage worked out from the hit's base damage and the level difference, before the hit's multiplier, the taunt, the damage scale and the shields are applied. Returns the damage the hit goes on with. With several plugins, each one receives the value the previous one returned in `event.damage`. |
| `fn InitOptions::set_on_player_damage(&mut self, handler: fn(&PlayerDamageEvent) -> i32)` | Runs each time a player (`Pl0000`) is about to take damage, before health is reduced. Return the adjusted damage (`0` negates the hit). With several plugins, each one receives the value the previous one returned in `event.damage`. |
| `fn InitOptions::set_on_footstep(&mut self, handler: fn(&mut Scene, &FootstepEvent))` | Runs for every step a playable character's motion made during the previous frame, and for every landing, at the start of the next frame before `set_pre_update`. Covers the played character and the partner; enemies, animals and NPCs send no event. |

### `options/mod.rs`

Source: [options/mod.rs](../../../nams_sdk/src/plugin/options/mod.rs) (re-exported from `nams_sdk::plugin`)

| Item | What it does |
| --- | --- |
| `struct InitOptions` | The callbacks a plugin registers in `plugin_config!`. |
| `fn InitOptions::name(&self) -> &str` | The plugin's name as given to `plugin_config!`. |
| `fn InitOptions::set_max_thread_count(&mut self, max_thread_count: u8)` | Lowers the number of job threads the entity update runs on. The value must be below `DEFAULT_MAX_THREAD_COUNT`. When several plugins set it, NAMS uses the smallest value. |
| `fn InitOptions::set_on_dll_main(&mut self, handler: fn())` | Runs once while NAMS loads the plugin, right after the `plugin_config!` callback and before the handler of `set_on_init`. |
| `fn InitOptions::set_on_init(&mut self, handler: fn(&mut PluginLoad))` | Runs once right after NAMS loaded the plugin, after `set_on_dll_main` and before the heaps exist. Code that allocates on a heap belongs in `set_on_heaps_ready`. |
| `fn InitOptions::set_on_heaps_ready(&mut self, handler: fn())` | Runs once right after all heaps are created, after the handler of `set_on_init`. The earliest point where heap allocations such as `cHeapInfo::alloc` are allowed. |
| `fn InitOptions::set_on_shutdown(&mut self, handler: fn())` | Runs once on closing, before the built-in cleanup. Write files, close connections. A panic in plugin code ends the process without it. |

### `options/world.rs`

Source: [options/world.rs](../../../nams_sdk/src/plugin/options/world.rs) (re-exported from `nams_sdk::plugin`)

| Item | What it does |
| --- | --- |
| `fn InitOptions::set_on_scene_state_changed(&mut self, handler: fn(MainSceneState, MainSceneState))` | Runs on a switch between the top-level states: loading screen (`STATE_LOADINGSCREEN`), gameplay (`STATE_PLAY`), the fade-out before a scene is left (`STATE_FADEOUT_AND_SUSPEND`), `STATE_3`, and the teardown of a scene (`CLEANUP`). The handler gets the previous and the new state. Use it to know when gameplay resumes or a loading screen begins, instead of polling the state every frame. |
| `fn InitOptions::set_on_loading_screen_tick(&mut self, handler: fn() -> bool)` | Runs during a loading screen in each frame in which the built-in tick decided the screen can end; it is not called in the other frames. Return `false` to keep the screen up for this frame, for instance until data of your own has finished loading; it ends only when that tick and every plugin return `true`. |
| `fn InitOptions::set_on_scene_cleanup(&mut self, handler: fn(&mut Scene))` | Runs when the current scene is torn down, on a phase change and on the return to the title screen, in the scene's last step. The scene's entities were already destroyed during the fade-out before it, so do not touch objects you kept. Drop everything you hold that refers to entities or to the current map here. |
| `fn InitOptions::set_on_subphase_changed(&mut self, handler: fn(i32, u32))` | Runs on entering another section of the story or map: the phase (a chapter, a dungeon, the title screen) or the subphase within it. The handler gets the phase group and the hash of the subphase name, the two values of `currentGlobalePhase`. |
| `fn InitOptions::set_on_grid_loaded(&mut self, handler: fn(&Loader, &mut GridLoaderSlot))` | Runs when the textures and models of a map grid finished loading, on the loader thread. |
| `fn InitOptions::set_on_room_unload(&mut self, handler: fn(&mut cRoomReadInfo))` | Runs when a part of the map (a room, i.e. one streamed grid) was unloaded, with the room. Objects that lived in it are gone. |
| `fn InitOptions::set_on_file_read_end(&mut self, handler: fn(&FileEvent))` | Runs once per load when a file finished reading, with the file and its bytes. The file manager is locked during the call: do not wait for another thread in it. |
| `fn InitOptions::set_on_file_release(&mut self, handler: fn(&FileEvent))` | Runs before a loaded file's bytes are freed, with the file. Pointers into the bytes are invalid after the call, and a request for the file made in it is dropped. The file manager is locked during the call: do not wait for another thread in it. Files still loaded at shutdown are freed without it. |
| `fn InitOptions::set_on_file_not_found(&mut self, handler: fn(&FileEvent))` | Runs when a requested file does not exist, with the file; it has no bytes. The file manager is locked during the call: do not wait for another thread in it. |
| `fn InitOptions::set_on_mruby_script_loaded(&mut self, handler: fn())` | Runs after the Ruby scripting engine compiled a script and NAMS added its own Ruby methods to it. The moment to add Ruby methods of your own, so HAP scripts can call them. |
| `fn InitOptions::set_on_background_music(&mut self, handler: fn(&str, i32) -> bool)` | Runs before a background music track starts, with the track's name (`BGM_…`) and the flags passed along. Return `false` to keep the track from playing. |
| `fn InitOptions::set_on_title_menu_transition_out(&mut self, handler: fn(&mut MainMenuData))` | Runs when the title menu switches to `UIMainState::STARTING_TRANSITION_OUT` because the player picked the entry that leaves it, with the menu. The menu goes on from whatever state the handler leaves in it. |
| `fn InitOptions::set_on_save_write(&mut self, handler: fn(i32))` | Runs in the save-IO tick right before a save slot is written to disk, with the slot index. Store what belongs to that slot now through `SaveApi`; there is no `Scene` token here, so read only your own plugin state (e.g. atomics) rather than touching scene, entity, or HUD objects. |
| `fn InitOptions::set_on_save_loaded(&mut self, handler: fn(i32))` | Runs in the save-IO tick after a save slot finished loading (typically during scene cleanup, before the new scene or HUD exists), with the slot index. Read your sections of that slot back through `SaveApi` into plugin state (e.g. atomics); defer any scene, entity, or HUD work to a `&mut Scene` callback such as `set_pre_update`. |
