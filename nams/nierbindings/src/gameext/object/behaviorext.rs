//! `Behavior`: an object that runs.
//!
//! A `cObj` stands in the world; a `Behavior` is one the behavior system ticks. Each frame the
//! system walks its lanes and calls the update passes of every behavior in them, and the behavior
//! advances whatever it is doing, most visibly its animation state. A layout gives the object an
//! alias, and under that name scripts and cutscenes find the behavior again and signal it.

use bindings_enums::enums::cModel::Behavior::ModelnfoMode;

use crate::bindings::Animation::AnimationManager;
use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::app::EntityLayout;
use crate::bindings::cModel::Behavior::BAB::Player::PhysicsManager;
use crate::bindings::cModel::Behavior::ModelInfoExt;
use crate::bindings::cModel::cModelBoneInfo;
use crate::bindings::cModel::cModelWork::{cBone, cBoneExt, cMesh2InfoFlag, cModelData};
use crate::bindings::func_ptr::Behavior_SetAnimationState;
use crate::bindings::funcgen::Funcs::{
    Behavior_InitModelWork, Behavior_signal, Entity_GetAnimationManager,
};
use crate::bindings::funcgen::Funcs::{Behavior_RegisterAliasByCRC, Behavior_SetLayoutUserSlotBit};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Behavior_LoadCollision, Behavior_StateEquals, Behavior_isSuspend, Behavior_offCollision,
    Behavior_onCollision, cCollisionDataObjectImpl_SetUnload, cModelBoneInfo_GetBone_nParts,
};
use crate::bindings::hap::State;
use crate::gameext::scenestate::crc32_ci;
use crate::gameext::signal::SignalName;
use crate::{
    HasVTable,
    bindings::{app::Enums::AnimationState, cModel::Behavior::Behavior},
};
use std::mem::{transmute, transmute_copy};
use std::ptr::from_ref;

impl Behavior {
    /// Runs this behavior's access interaction handler.
    pub fn on_access(&mut self) {
        // SAFETY: `self` is a valid `Behavior` and `vOnAccess` takes only `*mut Behavior`.
        unsafe { (self.vt().vOnAccess)(self) }
    }

    /// Tells the behavior that a hack on it finished with a clear instead of a success.
    pub fn on_hacking_clear(&mut self) {
        unsafe { (self.vt().vOnHackingClear)(self) }
    }

    /// Tells the behavior that a hack failed; `is_target` is 1 on the hacked object and 0 on
    /// the hacker.
    pub fn on_hacking_failed(&mut self, is_target: u32) {
        unsafe { (self.vt().vOnHackingFailed)(self, is_target) }
    }

    /// Switches the behavior's loaded collision on or off, the same for every actor class; nothing happens while none is loaded.
    #[allow(deprecated)]
    pub fn set_collision_enabled(&mut self, enabled: bool) {
        unsafe {
            if enabled {
                Behavior_onCollision(self);
            } else {
                Behavior_offCollision(self);
            }
        }
    }

    /// Loads the `col` file of the object's archive as the behavior's collision and returns true, false when the archive has none; when the model carries the collision flag, `register` true registers the collision and false only recomputes its bounds.
    #[allow(deprecated)]
    pub fn load_collision(&mut self, register: bool) -> bool {
        unsafe { Behavior_LoadCollision(self, BOOL::from(register)) }.get()
    }

    /// Marks the behavior's collision data for unloading and drops it, so [`Self::has_collision`] turns false; nothing happens while none is held.
    #[allow(deprecated)]
    pub fn release_collision(&mut self) {
        unsafe { cCollisionDataObjectImpl_SetUnload(&mut self.collision_data_object) }
    }

    /// Whether the behavior holds collision data.
    pub fn has_collision(&self) -> bool {
        !self.collision_data_object.is_null()
    }

    /// Whether the behavior's suspend flag is set; the hit sweep skips the body of a suspended behavior.
    #[allow(deprecated)]
    pub fn is_suspended(&mut self) -> bool {
        unsafe { Behavior_isSuspend(self) }.get()
    }

    /// Runs the update pass of the behavior's class once.
    pub fn v_update(&mut self) {
        let f = self.vt().vUpdate;
        unsafe { f(self) }
    }

    /// Advances the animation manager by one frame: the clips move on, the seq tracks run and the
    /// pose is applied. Nothing happens before the manager's clips are bound.
    pub fn tick_anim_manager(&mut self) {
        unsafe { (self.vt().vTickAnimManager)(self) }
    }

    /// Whether the update loop has stopped running this behavior's own update. While set, each
    /// frame only refreshes the model: the animation manager is ticked once, if slot 0 holds a
    /// clip, and the model follows the pose. A cutscene puts its actors in this mode.
    pub fn is_event_driven(&self) -> bool {
        self.event_driven != 0
    }

    /// Switches the update mode [`Self::is_event_driven`] reports.
    pub fn set_event_driven(&mut self, event_driven: bool) {
        self.event_driven = event_driven as i32;
    }

    /// The stored health in hit points for every actor class built on `BehaviorAppBase`; 0 for a plain `Behavior`.
    pub fn get_health(&self) -> i32 {
        let f = self.vt().vGetHealth;
        unsafe { f(from_ref(self).cast_mut()) }
    }

    /// For every actor class built on `BehaviorAppBase`, whether the behavior has an entity that is neither cleared nor waiting for assets and its health is above 0.
    pub fn is_alive(&self) -> bool {
        let f = self.vt().vIsAlive;
        unsafe { f(from_ref(self).cast_mut()) }.get()
    }

    /// Builds the mesh, bone and extended model work for `model_data` on this behavior.
    /// `instance_count` is 1 for a single model, or 1 + the number of layout instances.
    pub fn init_model_work(
        &mut self,
        model_data: &mut cModelData,
        instance_count: i32,
        unique_model_data: u32,
    ) -> bool {
        let has_no_meshes = (model_data.m_nMeshes < 1) as u32;
        unsafe {
            Behavior_InitModelWork(
                self,
                model_data,
                has_no_meshes,
                &raw mut self.cObj,
                instance_count,
                unique_model_data,
            )
        }
        .get()
    }

    ///Sets the [AnimationState] of the player to `new_anim_state`
    pub fn set_animation_state(
        &mut self,
        new_anim_state: AnimationState,
        substate: u32,
        param_4: i32,
        variant: i32,
    ) {
        // SAFETY: `self` is a valid `Behavior`; vtable slot `set_animation_state` accepts these 5 arguments.
        unsafe {
            let f = transmute::<
                Behavior_SetAnimationState,
                unsafe extern "C" fn(*mut Self, AnimationState, u32, i32, i32),
            >(self.vt().set_animation_state);
            f(self, new_anim_state, substate, param_4, variant);
        }
    }

    /// Resolves a [Behavior] from a layout scene id via
    /// `app_EntityLayout_get_by_scene_id` index.
    pub fn from_layout_scene_id(scene_id: u32) -> Option<&'static mut Behavior> {
        EntityLayout::from_scene_id(scene_id)?
            .entity_handle
            .get_behavior_mut::<Behavior>()
    }

    /// Tints the entity identified by `scene_id`. ARGB is 0xAARRGGBB.
    pub fn tint_by_layout_scene_id(scene_id: u32, argb: u32) {
        if let Some(behavior) = Self::from_layout_scene_id(scene_id) {
            behavior.cObj.cModel.set_tint(cVec4::from_argb(argb));
        }
    }

    /// World position of the entity identified by `scene_id`.
    pub fn pos_by_layout_scene_id(scene_id: u32) -> Option<[f32; 3]> {
        let behavior = Self::from_layout_scene_id(scene_id)?;
        let pos = behavior.cObj.cModel.get_pos();
        Some([pos.x, pos.y, pos.z])
    }

    /// Sets mesh color by name on the entity identified by `scene_id`.
    /// ARGB is 0xAARRGGBB.
    pub fn color_mesh_by_layout_scene_id(scene_id: u32, mesh_name: &str, argb: u32) {
        if let Some(behavior) = Self::from_layout_scene_id(scene_id) {
            behavior
                .cObj
                .cModel
                .cMesh2Info
                .set_mesh_color(mesh_name, cVec4::from_argb(argb));
        }
    }

    #[inline(always)]
    pub fn set_visible(&mut self, visible: bool) {
        self.cMesh2Info
            .m_Flags
            .set_flag(cMesh2InfoFlag::SKINNING_ENABLED, visible);
        self.modelInfoExt.set_visibility(visible);
    }

    /// Returns the [AnimationState] the [Behavior] has, e.g. [AnimationState::Jump]
    #[inline(always)]
    pub fn get_state(&self) -> AnimationState {
        self.state
    }

    /// The behavior's animation state, the same value [`Self::get_state`] returns.
    pub fn get_animationstate(&self) -> AnimationState {
        self.state
    }

    /// The behavior's cloth physics manager, `None` while it has none.
    pub fn get_physics_manager(&self) -> Option<&PhysicsManager> {
        unsafe { self.physic_manager.as_ref() }
    }
    /// The behavior's cloth physics manager for changes, `None` while it has none.
    pub fn get_physics_manager_mut(&mut self) -> Option<&mut PhysicsManager> {
        unsafe { self.physic_manager.as_mut() }
    }

    pub fn set_suspend(&mut self, suspend: bool) {
        let Some(vt) = (unsafe { self.vt.as_ref() }) else {
            return;
        };
        let func =
            unsafe { transmute_copy::<_, extern "C" fn(&mut Behavior, u32)>(&vt.vSetSuspend) };
        func(self, suspend as u32);
    }

    /// Ticks the physics manager if active, using the behavior's time scale.
    pub fn tick_physics(&mut self) {
        let ts = self.get_time_scale();
        if ts > 0.0 {
            unsafe {
                if let Some(pm) = self.physic_manager.as_mut()
                    && pm.isActive.get()
                {
                    pm.update(ts);
                }
            }
        }
    }

    /// The animation manager the behavior's entity holds, `None` without an entity or a manager.
    pub fn get_animation_manager_mut(&mut self) -> Option<&mut AnimationManager> {
        if self.entity_info.is_null() {
            return None;
        }
        unsafe { Entity_GetAnimationManager(self.entity_info).as_mut() }
    }

    /// Builds a transient [`State`] from `crc` and fires it at this behavior
    pub fn signal_by_crc(&mut self, crc: u32) -> bool {
        let mut state = State::from_crc(crc);
        state.state_value = 0;
        unsafe { Behavior_signal(self, &mut state) }
    }

    /// Fires the named event at this behavior, the one `event_trigger` in a script waits for
    pub fn signal(&mut self, name: impl Into<SignalName>) -> bool {
        self.signal_by_crc(name.into().0)
    }

    /// Sets or clears layout user slot bit `slot`.
    pub fn set_layout_user_slot_bit(&mut self, slot: i16, set: bool) {
        unsafe { Behavior_SetLayoutUserSlotBit(self, slot, set) }
    }

    /// Registers this behavior under `name`, replacing its previous alias.
    pub fn register_alias(&mut self, name: &str) {
        unsafe { Behavior_RegisterAliasByCRC(self, crc32_ci(name)) }
    }

    /// `get_hp_rate` vtable slot — current HP as a 0..1 fraction (overridden per behavior,
    /// e.g. `Em5000`).
    pub fn get_hp_rate(&mut self) -> f32 {
        // SAFETY: `self` is a valid `Behavior` and `vGetHpRate` takes only `*mut Behavior`.
        unsafe { (self.vt().vGetHpRate)(self) }
    }
}

impl ModelInfoExt {
    #[inline(always)]
    pub const fn set_visibility(&mut self, visible: bool) -> bool {
        let Some(model_info) = (unsafe { self.base.p_model_info.as_mut() }) else {
            return false;
        };

        model_info
            .flag_0xd0_transparency_related
            .set_flag(ModelnfoMode::VISIBLE, visible);
        true
    }
}

impl cBone {
    pub const fn get_pos(&self) -> cVec3 {
        self.m_vPosition
    }
}

const NO_TABLE_ENTRY: u16 = 0xffff;
const NO_BONE: u16 = 0xfff;

impl cModelBoneInfo {
    /// The index into the bones of the bone with part number `bone_id`, as the model's bone index
    /// translation table resolves it.
    #[allow(deprecated)]
    pub fn bone_index(&self, bone_id: u16) -> Option<usize> {
        let index = unsafe { cModelBoneInfo_GetBone_nParts(from_ref(self).cast_mut(), bone_id) };
        (0..self.maybe_nBones)
            .contains(&index)
            .then_some(index as usize)
    }

    /// Every part number the bone index translation table resolves, with the index of its bone,
    /// in ascending part number order. Reads the table entries [`Self::bone_index`] reads for
    /// these part numbers and no others.
    pub fn bone_ids(&self) -> Vec<(u16, usize)> {
        let table = self.m_pBoneIndexTranslationTable;
        let mut ids = Vec::new();
        if table.is_null() {
            return ids;
        }
        let entry = |at: usize| unsafe { table.add(at).read() };
        for high in 0..16u16 {
            let middle_base = entry(usize::from(high));
            if middle_base == NO_TABLE_ENTRY {
                continue;
            }
            for middle in 0..16u16 {
                let low_base = entry(usize::from(middle_base) + usize::from(middle));
                if low_base == NO_TABLE_ENTRY {
                    continue;
                }
                for low in 0..16u16 {
                    let index = entry(usize::from(low_base) + usize::from(low));
                    if index != NO_BONE && i32::from(index) < self.maybe_nBones {
                        ids.push((high << 8 | middle << 4 | low, usize::from(index)));
                    }
                }
            }
        }
        ids
    }
}

impl ModelInfoExt {
    /// The bone with part number `bone_id`, `None` when the model's bone table does not resolve that part number.
    pub fn get_bone(&self, bone_id: u16) -> Option<&cBoneExt> {
        let index = self.bones.bone_index(bone_id)?;
        unsafe { self.bones.m_pBones.add(index).as_ref() }
    }

    /// The bone with part number `bone_id` for changes, `None` when the model's bone table does not resolve that part number.
    pub fn get_bone_mut(&mut self, bone_id: u16) -> Option<&mut cBoneExt> {
        let index = self.bones.bone_index(bone_id)?;
        unsafe { self.bones.m_pBones.add(index).as_mut() }
    }
}

impl Behavior {
    /// Whether the behavior's animation state is `state`.
    #[allow(deprecated)]
    pub fn state_equals(&self, state: AnimationState) -> bool {
        unsafe { Behavior_StateEquals(from_ref(self).cast_mut(), state).get() }
    }
}
