//! Spawning: how an object comes into the world.
//!
//! Every enemy, prop, item and the player starts as an entity the scene entity system creates
//! from an object id. The id decides everything about the kind: the archives to load, named
//! after it (`em1000.dat`/`.dtt` for `em1000`), and the construction entry with the behavior
//! class that will run it. What varies per spawn travels in the spawn data: where the object
//! stands, how it is rotated and scaled, the state and flags it starts with, the grid it is filed
//! under, how many model instances it carries, and its group. Layout entries in HAP packages
//! carry this data for placed objects.

use std::ffi::CStr;
use std::mem::MaybeUninit;
use std::ptr::from_ref;

use crate::bindings::Hw::{cFmerge, cVec3};
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::{Entity, cObj};
use crate::bindings::cModel::Entity::{EntitySpawnParams, SceneEntitySystem, SpawnData};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    EntitySpawnParams_ctor, SpawnManager_CreateEntity, SpawnManager_SpawnEntityEx,
    spawn_main_character as native_spawn_main_character,
};
use crate::{AsCStrSafe, CStrPtr, ToPtr, cstr, game_globals};

/// Builder for [`SpawnData`], started with [`SpawnData::new`].
#[derive(Debug)]
pub struct SpawnBuilder {
    data: SpawnData,
}

impl SpawnData {
    /// Starts a [`SpawnBuilder`]: identity transform, position and rotation zero, scale one,
    /// instance count 1, group id -1, everything else 0.
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> SpawnBuilder {
        let transform_matrix = Matrix4x4f::IDENTITY;

        let spawn_data = MaybeUninit::<SpawnData>::zeroed();
        let mut spawn_data = unsafe { spawn_data.assume_init() };

        spawn_data.transform = transform_matrix;
        spawn_data.position = cVec3::ZERO;
        spawn_data.rot_euler = cVec3::ZERO;
        spawn_data.scale = cVec3::ONE;
        spawn_data.set_type = 0;
        spawn_data.set_rtn = 0;
        spawn_data.set_flag = 0;
        spawn_data.grid_nr = 0;
        spawn_data.instance_count = 1;
        spawn_data.sceneID = 0;
        spawn_data.group_id = -1;
        spawn_data.em_lvl_range_and_ba_flag = 0;

        SpawnBuilder { data: spawn_data }
    }
}

impl SpawnBuilder {
    /// Sets `em_lvl_range_and_ba_flag`, defaults to 0.
    pub fn with_em_level_range_and_ba_flag(mut self, em_lvl_range_and_ba_flag: u32) -> Self {
        self.data.em_lvl_range_and_ba_flag = em_lvl_range_and_ba_flag;
        self
    }

    /// Sets the transform, defaults to [`Matrix4x4f::IDENTITY`].
    pub fn with_transform(mut self, matrix: &Matrix4x4f) -> Self {
        self.data.transform = *matrix;
        self
    }

    /// Sets the position, defaults to [`cVec3::ZERO`].
    pub fn with_position(mut self, pos: cVec3) -> Self {
        self.data.position = pos;
        self
    }

    /// Sets the euler rotation, defaults to [`cVec3::ZERO`].
    pub fn with_rot_euler(mut self, rot: &cVec3) -> Self {
        self.data.rot_euler = *rot;
        self
    }

    /// Sets the scale, defaults to [`cVec3::ONE`].
    pub fn with_scale(mut self, scale: &cVec3) -> Self {
        self.data.scale = *scale;
        self
    }

    /// Sets `set_type`, defaults to 0.
    pub fn with_set_type(mut self, set_type: u32) -> Self {
        self.data.set_type = set_type;
        self
    }

    /// Sets `set_rtn`, defaults to 0. Spawning copies it into the object's `enabled_type`,
    /// which each class reads in its own way: a door (`BehaviorDoor`) with 1 starts open;
    /// a pickup (`BehaviorSetItem`) with 0 rolls the drop table its `item_id` names, with 1
    /// gives the item `item_id` is, and an it0040 or it0041 with 3 gives pod C.
    pub fn with_set_rtn(mut self, set_rtn: u32) -> Self {
        self.data.set_rtn = set_rtn;
        self
    }

    /// Sets `set_flag`, defaults to 0.
    pub fn with_set_flag(mut self, set_flag: i32) -> Self {
        self.data.set_flag = set_flag;
        self
    }

    /// Sets the grid number, defaults to 0.
    pub fn with_grid_nr(mut self, grid_nr: i32) -> Self {
        self.data.grid_nr = grid_nr;
        self
    }

    /// Sets the model instance count (1 + layout instances), defaults to 1.
    pub fn with_instance_count(mut self, instance_count: u32) -> Self {
        self.data.instance_count = instance_count;
        self
    }

    /// Sets the scene state id, defaults to 0.
    pub fn with_scene_state_id(mut self, scene_state_id: i32) -> Self {
        self.data.sceneID = scene_state_id;
        self
    }

    /// Sets the group id, defaults to -1.
    pub fn with_group_id(mut self, group_id: i32) -> Self {
        self.data.group_id = group_id;
        self
    }

    /// The finished [`SpawnData`].
    pub fn build(self) -> SpawnData {
        self.data
    }
}

/// Spawns the entity `index` under the name `name` with `spawn_data` (`None` spawns with the
/// defaults) and moves it to `fallback_pos`. Returns its behavior, or `None` when nothing was
/// spawned.
pub fn spawn_entity_ex(
    fallback_pos: &cVec3,
    name: impl AsCStrSafe,
    index: impl Into<eObj>,
    spawn_data: Option<SpawnData>,
) -> Option<&'static mut cObj> {
    let index = index.into();

    let spawn_data_ptr = spawn_data
        .map(|data| {
            let data_ptr: *mut SpawnData = Box::into_raw(Box::new(data));
            unsafe { &mut *data_ptr }
        })
        .to_ptr();

    let ent_info = unsafe {
        SpawnManager_SpawnEntityEx(
            game_globals().g_SceneEntitySystem.as_ptr(),
            name.as_cstr().cast::<cstr>().cast_mut(),
            index,
            spawn_data_ptr,
        )
    };

    if let Some(behav) = unsafe {
        ent_info
            .as_mut()
            .and_then(|ent| ent.get_behavior_mut::<cObj>())
    } {
        behav.set_pos(*fallback_pos);
        Some(behav)
    } else {
        None
    }
}

impl EntitySpawnParams {
    /// Constructs default spawn parameters for `obj_id` using `spawn_data`.
    pub fn new(spawn_data: &SpawnData, obj_id: eObj) -> Self {
        let mut out = MaybeUninit::<Self>::zeroed();
        // SAFETY: `EntitySpawnParams_ctor` initializes every field of `out`.
        let mut result = unsafe {
            EntitySpawnParams_ctor(out.as_mut_ptr());
            out.assume_init()
        };
        result.file_obj_id = obj_id;
        result.p_spawn_data = from_ref(spawn_data).cast_mut();
        result.name = c"".as_cptr();
        result
    }

    /// Attaches `ext_info` to these spawn parameters.
    pub fn set_ext_info(&mut self, ext_info: &cFmerge) {
        self.dat_ext_info = from_ref(ext_info).cast_mut();
    }

    /// Sets the behavior object id and entity name on these spawn parameters.
    pub fn with_behavior(mut self, behavior_obj_id: eObj, name: &'static CStr) -> Self {
        self.behavior_obj_id = behavior_obj_id;
        self.name = name.as_cptr();
        self
    }
}

impl SceneEntitySystem {
    /// Spawns `obj_id` as a `class_name` entity built from `spawn_data`.
    #[allow(deprecated)]
    pub fn spawn_entity<'a>(
        class_name: &CStr,
        obj_id: eObj,
        spawn_data: &mut SpawnData,
    ) -> Option<&'a mut Entity> {
        // SAFETY: `class_name` is NUL-terminated and `spawn_data` is valid.
        unsafe {
            SpawnManager_SpawnEntityEx(
                game_globals().g_SceneEntitySystem.as_ptr(),
                class_name.as_cptr(),
                obj_id,
                spawn_data,
            )
            .as_mut()
        }
    }

    /// Creates an entity directly from `spawn_params`.
    #[allow(deprecated)]
    pub fn crate_entity<'a>(spawn_params: &EntitySpawnParams) -> Option<&'a mut Entity> {
        // SAFETY: `spawn_params` is valid for the synchronous creation call.
        unsafe {
            SpawnManager_CreateEntity(
                game_globals().g_SceneEntitySystem.as_ptr(),
                from_ref(spawn_params).cast_mut(),
            )
            .as_mut()
        }
    }
}

/// Spawns the controlled player for the phase group `phase_group`, with its HUD and camera.
/// Does nothing for the phase groups `0xf00`, `0xf40` and `0xf60`.
pub fn spawn_main_character(phase_group: i32) {
    unsafe { native_spawn_main_character(phase_group) };
}
