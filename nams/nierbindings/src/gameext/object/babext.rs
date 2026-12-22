//! `BehaviorAppBase`: an object that acts.
//!
//! Everything that moves of its own accord is built on it: the player, the enemies, the pods,
//! bullets and weapons. A `Behavior` has an animation state; a `BehaviorAppBase` has the animation
//! manager that plays the clips behind that state, each clip requested by name and run on one of
//! the manager's slots. An actor also knows whether a player or the AI is driving it.
//!
//! `BehaviorInstance`, also here, is a `Behavior` whose single model is placed many times, the
//! way a layout scatters props.

use std::{
    ffi::CStr,
    mem::{transmute, transmute_copy},
    ptr::{from_mut, from_ref, null_mut},
};

use nams_sdk_derive::with_unchecked;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorAppBase_CheckBehaviorFlag, BehaviorAppBase_ClearMoveRequest,
    BehaviorAppBase_ClearPathRequest, BehaviorAppBase_ClearRouteRequest,
    BehaviorAppBase_ClearTurnRequest, BehaviorAppBase_HasMotion, BehaviorAppBase_InitHealth,
    BehaviorAppBase_SetHealth, BehaviorAppBase_SetMaxHealth, BehaviorAppBase_doDrops,
    BehaviorAppBase_setLevel, BehaviorAppBase_vHeal, BehaviorAppBase_vHurt, EmParts_SetOwnerEntity,
    EmParts_SetSingleBoneAttach, EmParts_SyncBonesAndResetModel, EmParts_SyncBonesToOwner,
};
use crate::bindings::funcgen::Funcs::{
    BehaviorInstance_SetupInstance, PlaySoundWithCharacterSuffix,
};
use crate::gameext::threads::Scene;
use crate::{
    AsCStrSafe, CStrPtr, HasVTable,
    bindings::{
        BOOL,
        Hw::{SoundSourceType, cVec3},
        UI::IconType,
        app::Enums::AnimationState,
        cModel::{
            Behavior::{
                BAB::{BehaviorAppBase, WAIT_FLAGS},
                BehaviorBg::BehaviorStgBg,
                BehaviorInstance, BehaviorInstanceInstance, BehaviorTowerControl,
                EmBase::NoticeAreaFlags,
                Entity, ParticleTargetInfo, SoundEventFlags,
            },
            Entity::EntityHandle,
        },
        func_ptr::Behavior_vGetDowncastList,
        lib::StaticArrays::EmParts,
    },
    c_str,
};

impl BehaviorAppBase {
    /// Runs this actor's talk or interact handler.
    pub fn on_interact(&mut self) {
        // SAFETY: `self` is a valid `BehaviorAppBase` and `vOnInteract` takes only `*mut BehaviorAppBase`.
        unsafe { (self.vt().vOnInteract)(self) }
    }

    /// The stored health in hit points; a playable character's update copies its own health record into it.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// Sets the stored health to `health` hit points, unclamped and with no death handling; a playable character's update overwrites it from its own health record.
    #[allow(deprecated)]
    pub fn set_health(&mut self, health: i32) {
        unsafe { BehaviorAppBase_SetHealth(self, health) }
    }

    /// The stored maximum health in hit points; the player's virtual maximum adds its bonus to it.
    pub fn max_health(&self) -> i32 {
        self.max_health
    }

    /// Sets the stored maximum health in hit points; current health is neither clamped nor changed.
    #[allow(deprecated)]
    pub fn set_max_health(&mut self, max_health: i32) {
        // SAFETY: `self` is a valid `BehaviorAppBase`; `SetMaxHealth` only writes its maximum health.
        unsafe { BehaviorAppBase_SetMaxHealth(self, max_health) }
    }

    /// Sets both the stored maximum and the current health to `health` hit points.
    #[allow(deprecated)]
    pub fn init_health(&mut self, health: i32) {
        // SAFETY: `self` is a valid `BehaviorAppBase`; `InitHealth` only writes its two health fields.
        unsafe { BehaviorAppBase_InitHealth(self, health) }
    }

    /// Takes `damage` hit points off health, clamped at 0, or at 1 with `keep_alive` even when health was already 0; changes health only, with no death or state handling.
    #[allow(deprecated)]
    pub fn hurt(&mut self, damage: i32, keep_alive: bool) {
        // SAFETY: `self` is a valid `BehaviorAppBase` and `vHurt` only reads and writes its health.
        unsafe { BehaviorAppBase_vHurt(self, damage, BOOL::from(keep_alive)) }
    }

    /// Adds `amount` hit points to health, capped at the virtual maximum (the player's includes its bonus); `amount <= 0` does nothing, and an actor at 0 health is raised too.
    #[allow(deprecated)]
    pub fn heal(&mut self, amount: i32) {
        // SAFETY: `self` is a valid `BehaviorAppBase`; `vHeal` writes its health and reads its maximum.
        unsafe { BehaviorAppBase_vHeal(self, amount) }
    }

    /// Whether health is 0 or below or the entity is gone, per class: an enemy reports false while its float timer is positive, and a hacking enemy returns its own flag.
    pub fn is_dead_or_gone(&self) -> bool {
        let f = self.vt().vIsDeadOrGone;
        // SAFETY: `self` is a valid `BehaviorAppBase`; every `vIsDeadOrGone` override only reads it.
        unsafe { f(from_ref(self).cast_mut()) }.get()
    }

    /// Applies `level` and returns whether it did: the player only up to the last level of its experience table, an enemy always (clamped to 1..=99), any other actor never.
    #[allow(deprecated)]
    pub fn set_level(&mut self, level: i32) -> bool {
        // SAFETY: `self` is a valid `BehaviorAppBase`; `setLevel` calls its own `vSetLevel` override.
        unsafe { BehaviorAppBase_setLevel(self, level) }
    }

    pub fn request_motion_camera(&mut self, suppress: bool) {
        let request = self.vt().vRequestMotionCamera;
        unsafe { request(self, u32::from(suppress)) }
    }

    pub fn make_particle_target_info(&mut self, info: &mut ParticleTargetInfo, mode: u32) -> bool {
        unsafe { (self.vt().vMakeParticleTargetInfo)(&mut self.Behavior, info, mode) != 0 }
    }

    /// `emit_sound_simple` with the character suffix and `SE_CharaType` of `source_type`
    /// instead of the type derived from this object.
    pub fn emit_sound_as(&mut self, name: impl AsCStrSafe, source_type: SoundSourceType) -> u32 {
        unsafe {
            PlaySoundWithCharacterSuffix(
                name.as_cstr() as *mut c_str,
                self,
                u32::MAX,
                u32::from(SoundEventFlags::SOUND_EVENT_FLAG_NONE),
                source_type,
            )
        }
    }
}

impl BehaviorInstance {
    /// Places instance `index` and marks its model info dirty.
    pub fn setup_instance(
        &mut self,
        index: u32,
        position: &mut cVec3,
        rotation: &mut cVec3,
        scale: &mut cVec3,
    ) {
        unsafe {
            BehaviorInstance_SetupInstance(
                self,
                index,
                position.as_mut(),
                rotation.as_mut(),
                scale.as_mut(),
            )
        }
    }

    /// The placed instances of this behavior's model for changes, as many as its instance count; empty while no instance array is allocated.
    pub fn get_instances_mut(&mut self) -> &mut [BehaviorInstanceInstance] {
        if self.instances.is_null() {
            return &mut [];
        }
        unsafe {
            std::slice::from_raw_parts_mut(
                transmute_copy(&self.instances),
                self.instance_count as _,
            )
        }
    }
    /// The placed instances of this behavior's model, as many as its instance count; empty while no instance array is allocated.
    pub fn get_instances(&self) -> &[BehaviorInstanceInstance] {
        if self.instances.is_null() {
            return &[];
        }
        unsafe {
            std::slice::from_raw_parts(transmute_copy(&self.instances), self.instance_count as _)
        }
    }

    /// Target fade alpha of this instanced prop group.
    pub fn fade_alpha(&self) -> f32 {
        self.fade_alpha
    }

    /// Last fade alpha applied to this instanced prop group.
    pub fn applied_fade_alpha(&self) -> f32 {
        self.applied_fade_alpha
    }

    /// Current camera-proximity fade alpha of this instanced prop group.
    pub fn current_camera_alpha(&self) -> f32 {
        self.current_camera_alpha
    }

    /// Room identifier associated with this instanced prop group.
    pub fn room_id(&self) -> i32 {
        self.m_RoomId
    }
}

impl BehaviorTowerControl {
    /// Linked tower elevator entity handle, or `None` when unset.
    pub fn elevator_handle(&self) -> Option<EntityHandle> {
        self.elevator_handle
            .is_some()
            .then_some(self.elevator_handle)
    }

    /// Non-zero entity handles controlled by this tower controller.
    pub fn linked_handles(&self) -> impl Iterator<Item = EntityHandle> + '_ {
        self.handles
            .iter()
            .copied()
            .filter(|handle| handle.is_some())
    }
}

impl BehaviorStgBg {
    /// Local attachment offset relative to the parent entity.
    pub fn attach_local_offset(&self) -> cVec3 {
        self.attach_local_offset
    }

    /// Parent entity handle this stage background attaches to, or `None` when unset.
    pub fn parent_entity_handle(&self) -> Option<EntityHandle> {
        self.parent_entity_handle
            .is_some()
            .then_some(self.parent_entity_handle)
    }

    /// Whether this stage background's effect socket is currently active.
    pub fn is_stage_fx_active(&self) -> bool {
        self.stage_fx_active.get()
    }
}

impl EmParts {
    /// Owning entity handle this part attaches to, or `None` when unset.
    pub fn owner_handle(&self) -> Option<EntityHandle> {
        self.owner_handle.is_some().then_some(self.owner_handle)
    }

    /// Whether single-bone attachment to the owner is enabled.
    pub fn is_single_bone_attach_enabled(&self) -> bool {
        self.single_bone_attach_enabled.get()
    }

    /// Bone id on the owner to which this part attaches.
    pub fn attach_owner_bone_id(&self) -> i32 {
        self.attach_owner_bone_id
    }

    /// Bone id on this part aligned to the owner attachment bone.
    pub fn attach_self_bone_id(&self) -> i32 {
        self.attach_self_bone_id
    }

    /// Whether animation manager ticking is enabled on this part.
    pub fn is_tick_anim_enabled(&self) -> bool {
        self.tick_anim_enabled.get()
    }

    /// Assigns `entity` as this part's owner entity, or does nothing when `None`.
    #[allow(deprecated)]
    pub fn set_owner_entity(&mut self, entity: Option<&mut Entity>) {
        let entity_ptr = entity.map_or(null_mut(), from_mut);
        unsafe { EmParts_SetOwnerEntity(self, entity_ptr) }
    }

    /// Copies bone transforms from this part's owner entity onto this part.
    #[allow(deprecated)]
    pub fn sync_bones_to_owner(&mut self) {
        unsafe { EmParts_SyncBonesToOwner(self) }
    }

    /// Synchronizes bones to the owner entity and resets this part's model work state.
    #[allow(deprecated)]
    pub fn sync_bones_and_reset_model(&mut self) {
        unsafe { EmParts_SyncBonesAndResetModel(self) }
    }

    /// Enables single-bone attachment aligning `attach_self_bone_id` to `attach_owner_bone_id` on the owner.
    #[allow(deprecated)]
    pub fn set_single_bone_attach(&mut self, attach_owner_bone_id: i32, attach_self_bone_id: i32) {
        unsafe { EmParts_SetSingleBoneAttach(self, attach_owner_bone_id, attach_self_bone_id) }
    }
}

impl BehaviorAppBase {
    /// Clears or sets the actor's talk-disabled flag; the actor's init sets it, so talking starts disabled.
    pub fn set_talk_enabled(&mut self, enabled: bool) {
        self.talk_disabled = BOOL::from(!enabled);
    }

    /// Whether talking interaction is currently disabled on this actor.
    pub fn is_talk_disabled(&self) -> bool {
        self.talk_disabled.get()
    }

    /// Whether this actor is currently in a talking dialogue state.
    pub fn is_talking(&self) -> bool {
        unsafe { (self.vt().vIsTalking)(from_ref(self).cast_mut()) }.get()
    }

    /// Animation playback speed multiplier of this actor.
    pub fn anim_speed_rate(&self) -> f32 {
        self.anim_speed_rate
    }

    /// Sets the animation playback speed multiplier of this actor, clamped at zero.
    pub fn set_anim_speed_rate(&mut self, rate: f32) {
        self.anim_speed_rate = rate.max(0.0);
    }

    /// Current push impulse direction vector.
    pub fn push_direction(&self) -> cVec3 {
        self.push_direction
    }

    /// Current push impulse speed magnitude.
    pub fn push_speed(&self) -> f32 {
        self.push_speed
    }

    /// Damping factor reducing the push speed each frame.
    pub fn push_damping(&self) -> f32 {
        self.push_damping
    }

    /// Applies an external push velocity along `direction` with `speed` and per-frame `damping`.
    pub fn set_push(&mut self, direction: cVec3, speed: f32, damping: f32) {
        self.push_direction = direction;
        self.push_speed = speed;
        self.push_damping = damping;
    }

    /// Overhead icon category displayed for this actor.
    pub fn icon_type(&self) -> IconType {
        self.iconType
    }

    /// Overhead icon display priority for this actor.
    pub fn icon_priority(&self) -> i32 {
        self.icon_priority
    }

    /// Whether a scripted path movement is currently running on this actor.
    pub fn is_path_in_progress(&self) -> bool {
        self.bPathInProgress.get()
    }

    /// Movement speed used while following a scripted route.
    pub fn route_move_speed(&self) -> f32 {
        self.route_move_speed
    }

    /// Notice area bitflags currently overlapping this actor.
    pub fn notice_area_flags(&self) -> NoticeAreaFlags {
        self.notice_area_flags
    }

    /// Active wait state flags on this actor.
    pub fn wait_flags(&self) -> WAIT_FLAGS {
        self.wait_flags
    }

    /// Collision surface attribute of the floor beneath this actor.
    pub fn floor_collision_attribute(&self) -> u32 {
        self.floor_collision_attribute
    }

    /// Whether this actor's lock-on target point is within screen bounds.
    pub fn is_lockon_in_screen(&self) -> bool {
        self.lockon_is_in_screen.get()
    }

    /// Previous animation state before the latest state transition.
    pub fn prev_anim_state(&self) -> AnimationState {
        self.prev_anim_state
    }

    /// Current substate counter inside the active animation state.
    pub fn substate(&self) -> u32 {
        self.substate
    }

    /// The same check as [`Self::is_player_controlled`]: true for a `Pl0000` the player drives, false for every enemy class.
    #[deprecated(note = "this is is_player_controlled(), it says nothing about a partner")]
    pub fn is_partner_auto_play(&self) -> bool {
        self.is_player_controlled()
    }

    /// False for every class but `Pl0000`, which answers from two of its object flags; the `NPC` class answers false too.
    pub fn is_npc(&self) -> bool {
        unsafe {
            transmute_copy::<_, extern "C" fn(*const BehaviorAppBase) -> i32>(
                &(*self.vt).base.is_npc_maybe,
            )(self)
                != 0
        }
    }

    /// Rotates the actor toward `target` (a world position) at `rate`, clamped to `min_angle`.
    #[inline(always)]
    pub fn rotate_towards(&mut self, mut target: cVec3, rate: f32, min_angle: f32) {
        let f = self.vt().vRotateTowardPoint;
        // SAFETY: `target` is a local non-aliasing `cVec3` valid for the call.
        unsafe { f(self, &mut target, rate, min_angle) }
    }

    /// Rotates the actor toward `target` (a world position) at `rate`, clamped to `min_angle`.
    ///
    /// # Safety
    /// `target` must point to a readable `cVec3` valid for the duration of the call.
    #[inline(always)]
    pub unsafe fn rotate_conditionally(&mut self, target: *mut cVec3, rate: f32, min_angle: f32) {
        let f = self.vt().vRotateTowardPoint;
        // SAFETY: caller guarantees `target` points to a readable `cVec3`.
        unsafe { f(self, target, rate, min_angle) }
    }

    pub fn vfunc_0x3e0(&mut self) {
        let f = self.vt().vUpdateTalkState;
        unsafe { f(self) }
    }

    #[inline(always)]
    pub fn go_to_neutral_state(&mut self) {
        let f = self.vt().vGoToNeutralState;
        unsafe { f(self) }
    }

    #[inline(always)]
    /// Returns true if the pl0000 is controlled by the KBM / Controller and not an AI buddy
    pub fn is_player_controlled(&self) -> bool {
        unsafe { ((&(*self.vt)).vIsPlayerControlled)(self as *const _ as _).get() }
    }

    /// Returns the RTTI class-info pointer used to test class membership.
    #[inline(always)]
    pub fn get_rtti_ptr(&mut self) -> *mut i64 {
        let f = self.vt().vGetDowncastList;
        unsafe {
            transmute::<Behavior_vGetDowncastList, extern "C" fn(&mut Self) -> *mut i64>(f)(self)
        }
    }

    /// Clears any active waypoint path request and resets path tracking counters on this actor.
    #[allow(deprecated)]
    pub fn clear_path_request(&mut self) {
        // SAFETY: `self` is a live `BehaviorAppBase`, exclusively borrowed for the call.
        unsafe { BehaviorAppBase_ClearPathRequest(self) };
    }

    /// Clears any active route-follow request flag on this actor.
    #[allow(deprecated)]
    pub fn clear_route_request(&mut self) {
        // SAFETY: `self` is a live `BehaviorAppBase`, exclusively borrowed for the call.
        unsafe { BehaviorAppBase_ClearRouteRequest(self) };
    }

    /// Whether animation sequence behavior flag `bit` (`0..64`) is set on this actor.
    #[allow(deprecated)]
    pub fn has_seq_flag(&self, bit: u8) -> bool {
        if bit >= 64 {
            return false;
        }
        // SAFETY: `self` is a live `BehaviorAppBase`, `bit < 64` keeps the word index in range, and the callee only reads flags.
        unsafe { BehaviorAppBase_CheckBehaviorFlag(from_ref(self).cast_mut(), i32::from(bit)) }
            .get()
    }

    /// First non-zero argument stored in animation sequence flag slot `slot` (`0..4`), or 0 when none is set.
    pub fn first_non_zero_seq_flag_arg(&self, slot: u32) -> i32 {
        let Some(args) = self.seq_flag_args.get(slot as usize) else {
            return 0;
        };
        let count = usize::try_from(self.seq_flag_arg_counts[slot as usize])
            .unwrap_or(0)
            .min(args.len());
        args[..count]
            .iter()
            .copied()
            .find(|&arg| arg != 0)
            .map_or(0, i32::from)
    }

    /// Lower 32 animation sequence behavior flag bits on this actor.
    pub fn seq_flags_0(&self) -> u32 {
        self.seq_flags_0
    }

    /// Upper 32 animation sequence behavior flag bits on this actor.
    pub fn seq_flags_1(&self) -> u32 {
        self.seq_flags_1
    }

    /// Elapsed talking dialogue frame counter on this actor.
    pub fn talking_frames(&self) -> i32 {
        self.talking_frames
    }

    /// Whether this actor reports its NPC behavior flag through its class implementation.
    pub fn is_npc_flag(&self) -> bool {
        unsafe { (self.vt().vIsNpc)(from_ref(self).cast_mut()) != 0 }
    }

    /// Triggers this actor's item drop table roll and returns whether drops were spawned.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn do_drops(&mut self, _scene: &mut Scene<'_>) -> bool {
        // SAFETY: `self` is a live `BehaviorAppBase` and `&mut Scene` serializes entity spawning.
        unsafe { BehaviorAppBase_doDrops(self) }.get()
    }

    /// Clears any pending movement request and resets the requested move target on this actor.
    #[allow(deprecated)]
    pub fn clear_move_request(&mut self) {
        unsafe { BehaviorAppBase_ClearMoveRequest(self) }
    }

    /// Clears any pending turn request and resets the requested turn target on this actor.
    #[allow(deprecated)]
    pub fn clear_turn_request(&mut self) {
        unsafe { BehaviorAppBase_ClearTurnRequest(self) }
    }

    /// Whether this actor's animation manager contains a motion clip named `name`.
    #[allow(deprecated)]
    pub fn has_motion(&mut self, name: &CStr) -> bool {
        unsafe { BehaviorAppBase_HasMotion(self, name.as_cptr()) }.get()
    }
}
