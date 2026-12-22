//! Spawn requests.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ffi::CStr;
use std::ptr::{NonNull, null_mut};

use crate::bindings::Hw::{cFmerge, cVec3};
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BAB::Player::PhysicsManager;
use crate::bindings::cModel::Behavior::Behavior;
use crate::bindings::cModel::Entity::{
    EntityHandle, EntitySpawnParams, SceneEntitySystem, SpawnData,
};
use crate::bindings::funcgen::Funcs::{cObjReadManager_getData, model_manager_load_wmb};
use crate::bindings::hap::SubFileInfo;
use crate::bindings::undefined;
use crate::gameext::file_system::model_files::{ModelFiles, SET_TYPE};
use crate::gameext::physics::physics_manager_ext::find_physics_file;
use crate::gameext::threads::Scene;
use crate::{game_globals, zeroed_unchecked};

const NAME_CAPACITY: usize = 32;
const CLOTH_BLEND: f32 = 0.5;
const RESERVED: u32 = u32::MAX;

/// Why a spawn did not happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnError {
    /// The files of the object or of its look are not loaded.
    NotReady,
    /// The look's files hold no mesh.
    NoMesh,
    /// The eight entries that keep files for an entity are all taken.
    KeeperFull,
    /// The name is 32 bytes or longer.
    NameTooLong,
    /// The entity was not created.
    Refused,
}

/// A spawn of one object, set up before [`spawn`](Self::spawn) creates it.
pub struct SpawnRequest<'f> {
    behavior: eObj,
    name: &'static CStr,
    data: SpawnData,
    look: Option<&'f ModelFiles>,
}

impl<'f> SpawnRequest<'f> {
    /// A spawn of the object `behavior` at `position`, turned by `yaw` radians.
    pub fn new(behavior: eObj, position: cVec3, yaw: f32) -> Self {
        let data = SpawnData::new()
            .with_position(position)
            .with_rot_euler(&cVec3::new(0.0, yaw, 0.0))
            .build();
        Self {
            behavior,
            name: c"",
            data,
            look: None,
        }
    }

    /// Names the entity.
    pub fn name(mut self, name: &'static CStr) -> Self {
        self.name = name;
        self
    }

    /// Wears the mesh, textures and cloth of the model `files` belong to; the object keeps its own behavior, animations and data.
    pub fn look(mut self, files: &'f ModelFiles) -> Self {
        self.look = Some(files);
        self
    }

    /// Creates the entity; a look's files stay in memory as long as the entity lives.
    pub fn spawn(self, _scene: &mut Scene<'_>) -> Result<EntityHandle, SpawnError> {
        if self.name.count_bytes() >= NAME_CAPACITY {
            return Err(SpawnError::NameTooLong);
        }
        let set_type = self.data.set_type.cast_signed();
        if !game_globals()
            .g_ObjReadManager
            .is_loaded(self.behavior, set_type)
        {
            return Err(SpawnError::NotReady);
        }
        let mut params = EntitySpawnParams::new(&self.data, self.behavior)
            .with_behavior(self.behavior, self.name);
        params.instance_count = self.data.instance_count.cast_signed();
        let Some(look) = self.look else {
            return SceneEntitySystem::crate_entity(&params)
                .map(|entity| entity.get_handle())
                .ok_or(SpawnError::Refused);
        };
        let mut archive = look_archive(look.id())?;
        // SAFETY: `archive` describes loaded files that `look` holds for this call.
        let Some(wmb) = (unsafe { archive.load_subfile::<SubFileInfo>("wmb", 0) }) else {
            return Err(SpawnError::NoMesh);
        };
        // SAFETY: `wmb` lies in the loaded archive; the model data built from it is cached until that archive is unloaded.
        let model_data = unsafe { model_manager_load_wmb(wmb.as_ptr().cast(), 0) };
        if model_data.is_null() {
            return Err(SpawnError::NoMesh);
        }
        let (wta, wtp) = textures(&archive);
        // SAFETY: as for the mesh above.
        let object_params = unsafe { archive.get_game_file_parts::<undefined>("ObjectParam.bxm") };
        params.model_data = model_data;
        params.p_wta = wta;
        params.p_wtp = wtp;
        params.gamefileparts = object_params.map_or(null_mut(), |p| p.as_ptr().cast());
        let slot = reserve_keeper_slot(look.id()).ok_or(SpawnError::KeeperFull)?;
        let Some(entity) = SceneEntitySystem::crate_entity(&params) else {
            free_keeper_slot(slot, look.id());
            return Err(SpawnError::Refused);
        };
        let handle = entity.get_handle();
        if let Some(behavior) = entity.get_behavior_mut::<Behavior>() {
            wear_cloth(behavior, &mut archive);
        }
        bind_keeper_slot(slot, handle);
        Ok(handle)
    }
}

fn look_archive(look: eObj) -> Result<cFmerge, SpawnError> {
    if !game_globals().g_ObjReadManager.is_loaded(look, SET_TYPE) {
        return Err(SpawnError::NotReady);
    }
    // SAFETY: all zero is a valid archive info: two null pointers.
    let mut archive: cFmerge = unsafe { zeroed_unchecked() };
    // SAFETY: the read manager is the global one and `archive` is a local the call fills.
    let found = unsafe {
        cObjReadManager_getData(game_globals().g_ObjReadManager.as_ptr(), &mut archive, look)
    };
    if !found.get() || archive.dat.is_null() {
        return Err(SpawnError::NotReady);
    }
    Ok(archive)
}

fn textures(archive: &cFmerge) -> (*mut SubFileInfo, *mut SubFileInfo) {
    // SAFETY: `archive` describes loaded files.
    let own = unsafe {
        (
            archive.load_subfile::<SubFileInfo>("wta", 0),
            archive.load_subfile::<SubFileInfo>("wtp", 0),
        )
    };
    if let (Some(wta), Some(wtp)) = own {
        return (wta.as_ptr(), wtp.as_ptr());
    }
    let core = &game_globals().CoreFileHandler.core_ext;
    // SAFETY: the core archive is loaded at startup and stays for the whole run.
    let (wta, wtp) = unsafe {
        (
            core.get_game_file_parts::<SubFileInfo>("pre_texture.wta"),
            core.get_game_file_parts::<SubFileInfo>("pre_texture.wtp"),
        )
    };
    (
        wta.map_or(null_mut(), NonNull::as_ptr),
        wtp.map_or(null_mut(), NonNull::as_ptr),
    )
}

fn reserve_keeper_slot(look: eObj) -> Option<usize> {
    let keeper = &mut *game_globals().g_EntityObjReadKeeper;
    let (lock, slots) = (&mut keeper.lock, &mut keeper.slots);
    let slot = lock.with(|| {
        let index = slots.iter().position(|slot| slot.entity.is_none())?;
        let keep = &mut slots[index];
        keep.obj_id = look;
        keep.set_type = SET_TYPE;
        keep.entity.handle = RESERVED;
        Some(index)
    })?;
    game_globals()
        .g_ObjReadManager
        .request_start(look, SET_TYPE);
    Some(slot)
}

fn bind_keeper_slot(slot: usize, entity: EntityHandle) {
    let keeper = &mut *game_globals().g_EntityObjReadKeeper;
    let (lock, slots) = (&mut keeper.lock, &mut keeper.slots);
    lock.with(|| slots[slot].entity = entity);
}

fn free_keeper_slot(slot: usize, look: eObj) {
    let keeper = &mut *game_globals().g_EntityObjReadKeeper;
    let (lock, slots) = (&mut keeper.lock, &mut keeper.slots);
    lock.with(|| slots[slot].entity.reset());
    game_globals().g_ObjReadManager.decrement(look, SET_TYPE);
}

fn wear_cloth(behavior: &mut Behavior, archive: &mut cFmerge) {
    // SAFETY: the cloth manager is a separate allocation the behavior owns for its whole life.
    if let Some(manager) = unsafe { behavior.physic_manager.as_mut() } {
        wear_cloth_set(manager, behavior, archive, 0);
    }
    let Some(player) = behavior.downcast_mut::<Pl0000>() else {
        return;
    };
    let id = player.objID;
    let a2 = u32::from(id).wrapping_sub(u32::from(eObj::pl0100)) < 2;
    if a2 || [eObj::pl0000, eObj::pl0200, eObj::pl0203, eObj::pl2000].contains(&id) {
        wear_cloth_set(
            &mut player.physics_manager_1,
            &mut player.BehaviorAppBase.Behavior,
            archive,
            1,
        );
    }
    if a2 {
        wear_cloth_set(
            &mut player.physics_manager_2,
            &mut player.BehaviorAppBase.Behavior,
            archive,
            2,
        );
    }
}

fn wear_cloth_set(
    manager: &mut PhysicsManager,
    behavior: &mut Behavior,
    archive: &mut cFmerge,
    set: u32,
) {
    let clp = find_physics_file(archive, &format!("_0_{set}_clp.bxm"));
    if clp.is_null() {
        manager.destroy();
        return;
    }
    // SAFETY: `clp` is a loaded `.clp` buffer from `archive`.
    unsafe { manager.load_clp(clp, behavior, CLOTH_BLEND) };
    let clh = find_physics_file(archive, &format!("_0_{set}_clh.bxm"));
    // SAFETY: `clh` is null or a loaded `.clh` buffer from `archive`.
    unsafe { manager.load_clh(clh, behavior) };
    let clw = find_physics_file(archive, &format!("_0_{set}_clw.bxm"));
    // SAFETY: `clw` is null or a loaded `.clw` buffer from `archive`.
    unsafe { manager.load_clw(clw, behavior) };
}
