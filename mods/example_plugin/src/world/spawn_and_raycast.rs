//! Non-blocking entity spawning and camera-aimed ground placement.
//!
//! How to try it:
//! - Call `world::spawn_and_raycast::spawn_at_look_target("em0010")` from a hotkey or scene
//!   callback to spawn `em0010` where the camera is pointing.
//! - Call `spawn_entity_at_position(...)` directly when you already know the coordinates or need
//!   custom `set_type` / `set_flag` / `set_rtn` spawn parameters.
//!
//! Always load an entity's assets through `g_ObjReadManager` before spawning, and poll across
//! frames with `queue_main` instead of blocking the main thread.

use nams_sdk::tracing::{info, warn};
use nierbindings::bindings::Hw::cVec3;
use nierbindings::bindings::Math::cVec4;
use nierbindings::bindings::app::Enums::eObj;
use nierbindings::bindings::cModel::Entity::SpawnData;
use nierbindings::game_globals;
use nierbindings::gameext::camera::ccameragameext::camera;
use nierbindings::gameext::physics::raycast::{RaycastLayer, ground_below, raycast};
use nierbindings::gameext::{get_player, queue_main, spawn_entity_ex};

const MAX_LOAD_WAIT_FRAMES: u32 = 600;

/// Requests asset loading for `entity_id` (such as `"em0010"` or `"bg0010"`) and spawns it at
/// `pos` once `g_ObjReadManager` reports the object as ready.
pub fn spawn_entity_at_position(
    entity_id: &str,
    pos: cVec3,
    set_type: Option<u32>,
    set_flag: Option<i32>,
    set_rtn: Option<u32>,
) {
    // Convert the human-readable object name (case-insensitive) into its `eObj` enum id.
    let target_id = entity_id.to_lowercase();
    let eobj = eObj::from_object_name(&target_id);
    if eobj == eObj::OBJ_INVALID {
        return;
    }

    // `BehaviorBg` and `BehaviorInstance` read `cObj.grid_nr` for room lookup and grid fade alpha;
    // with the default `grid_nr = 0`, `GridLoadList::GetFade` returns `0.0` while the map system
    // is active, leaving the model invisible.
    let is_bg = target_id.starts_with("bg");
    let set_type_i32 = set_type.map(|v| v as i32).unwrap_or(0);

    // Start asynchronous loading of the object's `.dat`/`.dtt` archives, then check readiness on
    // subsequent frames so the main thread never stalls.
    game_globals()
        .g_ObjReadManager
        .request_start(eobj, set_type_i32);
    poll_until_loaded_then_spawn(
        eobj,
        set_type_i32,
        pos,
        is_bg,
        set_type,
        set_flag,
        set_rtn,
        target_id,
        MAX_LOAD_WAIT_FRAMES,
    );
}

#[allow(clippy::too_many_arguments)]
fn poll_until_loaded_then_spawn(
    eobj: eObj,
    set_type_i32: i32,
    pos: cVec3,
    is_bg: bool,
    set_type: Option<u32>,
    set_flag: Option<i32>,
    set_rtn: Option<u32>,
    entity_name: String,
    remaining_frames: u32,
) {
    // Retry on the next main-thread tick until ready or the frame budget runs out.
    if !game_globals()
        .g_ObjReadManager
        .is_loaded(eobj, set_type_i32)
    {
        if remaining_frames == 0 {
            warn!("timed out waiting for {entity_name} archives to load");
            return;
        }
        queue_main(move || {
            poll_until_loaded_then_spawn(
                eobj,
                set_type_i32,
                pos,
                is_bg,
                set_type,
                set_flag,
                set_rtn,
                entity_name,
                remaining_frames - 1,
            );
        });
        return;
    }

    // Assets are resident: assemble `SpawnData` with position and any optional spawn parameters.
    let mut builder = SpawnData::new().with_position(pos);
    if is_bg {
        builder = builder.with_grid_nr(pos.get_grid_nr() as i32);
    }
    if let Some(st) = set_type {
        // Copied into `cObj.set_type` / `set_type_2` (and passed to `g_ObjReadManager.request_start`).
        builder = builder.with_set_type(st);
    }
    if let Some(sf) = set_flag {
        // Copied into `cObj.obj_flags`.
        builder = builder.with_set_flag(sf);
    }
    if let Some(sr) = set_rtn {
        // Copied into `cObj.enabled_type`; each class reads it in its own way (e.g. `BehaviorDoor` starts open with `1`).
        builder = builder.with_set_rtn(sr);
    }

    if let Some(spawned) = spawn_entity_ex(&pos, c"", eobj, Some(builder.build())) {
        let handle: u32 = spawned.get_handle().into();
        info!("spawned {entity_name} (handle {handle:#x}) at {:?}", pos);
    }
}

/// Spawns `entity_id` on the ground surface under the center of the camera view.
pub fn spawn_at_look_target(entity_id: &str) {
    if let Some(pos) = pick_spawn_position() {
        spawn_entity_at_position(entity_id, pos, None, None, None);
    }
}

/// Casts a 25-meter ray along the camera look direction and snaps the result down onto solid
/// ground. Falls back to 3 meters beside the player when the ray hits nothing (e.g. open sky).
pub fn pick_spawn_position() -> Option<cVec3> {
    let eye = camera().eye();
    let look = camera().look_target();
    let dx = look.x - eye.x;
    let dy = look.y - eye.y;
    let dz = look.z - eye.z;
    let len = (dx * dx + dy * dy + dz * dz).sqrt();
    if len < 0.001 {
        return None;
    }

    // Build start and end points 25 meters ahead of the camera eye.
    let mut from = cVec4::new(eye.x, eye.y, eye.z, 1.0);
    let mut to = cVec4::new(
        eye.x + (dx / len) * 25.0,
        eye.y + (dy / len) * 25.0,
        eye.z + (dz / len) * 25.0,
        1.0,
    );

    // Test against static world geometry first; if nothing is hit, place near the player instead.
    let mut pos = match raycast(&mut from, &mut to, RaycastLayer::Static) {
        Some(hit) => hit.position(),
        None => {
            let player = get_player()?;
            let p = player.get_pos();
            cVec3::new(p.x + 3.0, p.y, p.z)
        }
    };

    // Probe downward (starting 2 m above `pos`, searching 20 m down) so the spawn rests on the
    // floor rather than floating in mid-air.
    if let Some(ground_y) = ground_below(pos, 2.0, 20.0) {
        pos.y = ground_y;
    }
    Some(pos)
}
