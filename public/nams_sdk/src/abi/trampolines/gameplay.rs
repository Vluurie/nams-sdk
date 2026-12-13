use std::mem::{offset_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::slice::from_raw_parts;
use std::str::from_utf8;

use nierbindings::bindings::Fw::MainSceneState;
use nierbindings::bindings::Hw::GridLoaderSlot;
use nierbindings::bindings::Hw::SaveData::PlayerCharacterType;
use nierbindings::bindings::app::Enums::eObj;
use nierbindings::bindings::cModel::Behavior::BAB::EItemId;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Behavior::EmBase::EmBase;
use nierbindings::bindings::cModel::Behavior::cObj;
use nierbindings::bindings::cModel::CharaterController::CharacterController;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::gameext::threads::{Loader, Scene};

use crate::events::{
    CharacterInput, CharacterInputResult, CharacterKind, EnemyDamageEvent, FootstepEvent,
    PlayerDamageEvent,
};

use super::{options, read_sized_event};

const ENEMY_DAMAGE_MIN_SIZE: usize =
    offset_of!(EnemyDamageEvent, enemy) + size_of::<*const EmBase>();
const PLAYER_DAMAGE_MIN_SIZE: usize =
    offset_of!(PlayerDamageEvent, player) + size_of::<*const Pl0000>();

/// Table entry NAMS calls right before a spawning player (`Pl0000`) runs its awake step, with that
/// player: runs every `set_on_vawake_before` handler in the order they were added. A null or
/// misaligned pointer runs none; an unhandled panic exits the process via the plugin panic hook.
pub extern "C" fn on_vawake_before(player: *mut u8) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let player = player.cast::<Pl0000>();
        if player.is_null() || !player.is_aligned() {
            return;
        }
        // SAFETY: `player` is non-null, aligned, and uniquely borrowed for this callback.
        if let Some(player) = unsafe { player.as_mut() } {
            for handler in &options().on_vawake_before {
                handler(player);
            }
        }
    }));
}

/// Table entry NAMS calls right after a spawning player (`Pl0000`) ran its awake step, with that
/// player: runs every `set_on_vawake_after` handler in the order they were added. A null or
/// misaligned pointer runs none; an unhandled panic exits the process via the plugin panic hook.
pub extern "C" fn on_vawake_after(player: *mut u8) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let player = player.cast::<Pl0000>();
        if player.is_null() || !player.is_aligned() {
            return;
        }
        // SAFETY: `player` is non-null, aligned, and uniquely borrowed for this callback.
        if let Some(player) = unsafe { player.as_mut() } {
            for handler in &options().on_vawake_after {
                handler(player);
            }
        }
    }));
}

/// Table entry that hands a player whose meshes were just assembled, and its object id, to the
/// `set_on_post_assemble_meshes` handler; a null or misaligned pointer does nothing.
pub extern "C" fn on_post_assemble_meshes(player: *mut u8, obj_id: i32) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let player = player.cast::<Pl0000>();
        if player.is_null() || !player.is_aligned() {
            return;
        }
        // SAFETY: `player` is non-null, aligned, and uniquely borrowed for this callback.
        if let (Some(handler), Some(player)) =
            (options().on_post_assemble_meshes, unsafe { player.as_mut() })
        {
            handler(player, obj_id);
        }
    }));
}

/// Table entry NAMS calls when the scene task sees the scene manager's main state change: passes
/// the previous and the new state, raw `MainSceneState` values, to the `set_on_scene_state_changed` handler.
pub extern "C" fn on_scene_state_changed(from: u32, to: u32) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(handler) = options().on_scene_state_changed {
            // SAFETY: `from` and `to` come from valid `MainSceneState` values on the host.
            handler(unsafe { MainSceneState::from_repr(from) }, unsafe {
                MainSceneState::from_repr(to)
            });
        }
    }));
}

/// Table entry NAMS calls in each loading-screen frame in which the built-in tick lets the screen
/// end: returns 1 to let it end and 0 to keep it this frame, from the `set_on_loading_screen_tick`
/// handler; 1 when the handler is missing (an unhandled panic exits via the plugin panic hook).
pub extern "C" fn on_loading_screen_tick() -> u32 {
    catch_unwind(AssertUnwindSafe(|| match options().on_loading_screen_tick {
        Some(handler) => u32::from(handler()),
        None => 1,
    }))
    .unwrap_or(1)
}

/// Table entry that passes a newly created object's handle and its object id, a raw `eObj` value,
/// to the `set_on_entity_spawned` handler.
pub extern "C" fn on_entity_spawned(handle: EntityHandle, obj_id: u32) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(handler) = options().on_entity_spawned {
            // SAFETY: `obj_id` comes from a valid `eObj` discriminant on the host.
            handler(handle, unsafe { eObj::from_repr(obj_id) });
        }
    }));
}

/// Table entry NAMS calls before an object is deleted: returns 1 when the `set_on_before_terminate`
/// handler keeps the object, else 0, also for a null or misaligned pointer (an unhandled panic
/// exits via the plugin panic hook). After a 1 the plugins that come later are not asked.
pub extern "C" fn on_before_terminate(obj: *mut cObj) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        if obj.is_null() || !obj.is_aligned() {
            return 0;
        }
        // SAFETY: `obj` is non-null, aligned, and uniquely borrowed for this callback.
        match (options().on_before_terminate, unsafe { obj.as_mut() }) {
            (Some(handler), Some(obj)) => u32::from(handler(obj)),
            _ => 0,
        }
    }))
    .unwrap_or(0)
}

/// Table entry that passes the newly controlled character, a raw `PlayerCharacterType` value, to
/// the `set_on_controlled_character_changed` handler.
pub extern "C" fn on_controlled_character_changed(character: u32) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(handler) = options().on_controlled_character_changed {
            // SAFETY: `character` comes from a valid `PlayerCharacterType` on the host.
            handler(unsafe { PlayerCharacterType::from_repr(character) });
        }
    }));
}

/// Table entry NAMS calls after an item use succeeded: passes the item's id, a raw `EItemId` value,
/// to the `set_on_item_used` handler.
pub extern "C" fn on_item_used(item_id: u32) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(handler) = options().on_item_used {
            // SAFETY: `item_id` comes from a valid `EItemId` discriminant on the host.
            handler(unsafe { EItemId::from_repr(item_id) });
        }
    }));
}

/// Table entry NAMS calls before a picked-up drop hands out its loot: returns 1 when the
/// `set_on_item_drop_gotten` handler gave the loot itself, else 0, also for a null or misaligned
/// object (an unhandled panic exits via the plugin panic hook). After a 1 nothing else is handed
/// out and later plugins are not asked.
pub extern "C" fn on_item_drop_gotten(obj: *mut cObj, item_table: u32) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        if obj.is_null() || !obj.is_aligned() {
            return 0;
        }
        // SAFETY: `obj` is non-null, aligned, and uniquely borrowed for this callback.
        match (options().on_item_drop_gotten, unsafe { obj.as_mut() }) {
            (Some(handler), Some(obj)) => u32::from(handler(obj, item_table)),
            _ => 0,
        }
    }))
    .unwrap_or(0)
}

/// Table entry NAMS calls for every positive experience gain, before it decides whether the gain is
/// blocked: passes the amount and `is_quest_reward != 0` to the `set_on_player_exp` handler.
pub extern "C" fn on_player_exp(exp: i32, is_quest_reward: u32) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(handler) = options().on_player_exp {
            handler(exp, is_quest_reward != 0);
        }
    }));
}

/// Table entry that returns the damage an enemy hit goes on with: the `set_on_enemy_damage`
/// handler's value, or `event.damage` when the event names no aligned enemy or no handler is set.
/// A null `event` or one too small to hold the enemy pointer gives 0; an unhandled panic exits the
/// process via the plugin panic hook.
pub extern "C" fn on_enemy_damage(event: *const EnemyDamageEvent) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: host passes a valid size-prefixed `EnemyDamageEvent` or null.
        let Some(event) = (unsafe { read_sized_event(event, ENEMY_DAMAGE_MIN_SIZE) }) else {
            return 0;
        };
        if event.enemy.is_null() || !event.enemy.is_aligned() {
            return event.damage;
        }
        match options().on_enemy_damage {
            Some(handler) => handler(&event),
            None => event.damage,
        }
    }))
    .unwrap_or(0)
}

/// Table entry that returns the damage a player takes: the `set_on_player_damage` handler's value,
/// or `event.damage` when the event names no aligned player or no handler is set. A null `event`
/// or one too small to hold the player pointer gives 0; an unhandled panic exits the process via
/// the plugin panic hook.
pub extern "C" fn on_player_damage(event: *const PlayerDamageEvent) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: host passes a valid size-prefixed `PlayerDamageEvent` or null.
        let Some(event) = (unsafe { read_sized_event(event, PLAYER_DAMAGE_MIN_SIZE) }) else {
            return 0;
        };
        if event.player.is_null() || !event.player.is_aligned() {
            return event.damage;
        }
        match options().on_player_damage {
            Some(handler) => handler(&event),
            None => event.damage,
        }
    }))
    .unwrap_or(0)
}

/// Table entry NAMS calls before a background music track starts: returns 1 to let it play and 0
/// to keep it from playing, from the `set_on_background_music` handler, which gets the track name
/// (`""` when null, empty or not UTF-8) and `flags`; 1 when the handler is missing (an unhandled
/// panic exits via the plugin panic hook).
pub extern "C" fn on_background_music(track: *const u8, len: usize, flags: i32) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(handler) = options().on_background_music else {
            return 1;
        };
        let track = if track.is_null() || len == 0 || len > isize::MAX as usize {
            ""
        } else {
            // SAFETY: `track` is non-null and valid for `len` bytes during this call.
            from_utf8(unsafe { from_raw_parts(track, len) }).unwrap_or("")
        };
        u32::from(handler(track, flags))
    }))
    .unwrap_or(1)
}

/// Table entry that copies `event` up to this SDK's size and runs the `set_on_footstep` handler
/// with the scene token and that copy; a null `event` or one whose `size` is below 4 bytes does nothing.
pub extern "C" fn on_footstep(event: *const FootstepEvent) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: host passes a valid size-prefixed `FootstepEvent` or null.
        if let (Some(handler), Some(event)) = (options().on_footstep, unsafe {
            read_sized_event(event, size_of::<u32>())
        }) {
            // SAFETY: the loader invokes this callback on the scene thread, outside its parallel phases.
            unsafe { Scene::with(|scene| handler(scene, &event)) };
        }
    }));
}

/// Table entry that runs the `set_on_grid_loaded` handler with the loader token and the grid loader
/// slot that finished loading; a null or misaligned slot does nothing.
pub extern "C" fn on_grid_loaded(slot: *mut GridLoaderSlot) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if slot.is_null() || !slot.is_aligned() {
            return;
        }
        // SAFETY: `slot` is non-null, aligned, and uniquely borrowed on the loader thread.
        if let (Some(handler), Some(slot)) = (options().on_grid_loaded, unsafe { slot.as_mut() }) {
            // SAFETY: the loader invokes this callback on the grid loader thread.
            unsafe { Loader::with(|loader| handler(loader, slot)) };
        }
    }));
}

/// Table entry that runs the `set_on_character_input` handler with the character's handle, its kind
/// and its input state, and returns the handler's `CharacterInputResult` as raw bits; `NORMAL` for a
/// null or misaligned input or a missing handler (an unhandled panic exits via the plugin panic
/// hook). NAMS combines the results of all plugins.
pub extern "C" fn on_character_input(
    handle: EntityHandle,
    kind: u32,
    input: *mut CharacterController,
) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        if input.is_null() || !input.is_aligned() {
            return CharacterInputResult::NORMAL.raw();
        }
        // SAFETY: `input` is non-null, aligned, and uniquely borrowed for this callback.
        let (Some(handler), Some(input)) =
            (options().on_character_input, unsafe { input.as_mut() })
        else {
            return CharacterInputResult::NORMAL.raw();
        };
        let mut character = CharacterInput {
            handle,
            kind: CharacterKind::from_raw(kind),
            input,
        };
        handler(&mut character).raw()
    }))
    .unwrap_or(CharacterInputResult::NORMAL.raw())
}
