//! `NPC`: a character that is neither player nor enemy.
//!
//! Built directly on `BehaviorAppBase`, beside `Pl0000` and `EmBase`, so it animates and acts like
//! them but fights on no side. Devola is one.

use std::marker::PhantomData;
use std::ptr::{NonNull, from_ref};

use nams_sdk_derive::with_unchecked;

use crate::bindings::{
    BOOL,
    Hw::cVec3,
    Math::cVec4,
    cModel::{
        Behavior::{
            BAB::{NPC, Player::BoneAttachment},
            EmBase::EmBase,
            Entity,
            StateMachine::ENpcState,
        },
        Entity::{BoneLookAtController, EntityHandle},
        NPC::NPCManagerImplement,
    },
    funcgen::Funcs::NPC_dieDevola,
    hap::Puid,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BoneAttachment_AttachToEntityBone, BoneAttachment_CopyFrom, BoneAttachment_GetTargetEntity,
    BoneAttachment_RegisterOwner, BoneAttachment_Reset, GetActiveFollowNpcBehavior, GetNPCManager,
    NPCManagerImplement_vGetMainNpcState, NPCManagerImplement_vGetPartnerNpcState,
    NPC_IsHackingEnabled, NPC_IsPl1020ActiveFollowable, NPC_ResetAtPosRot, NPC_SetTarget,
    NPC_TeleportAndResetWaypoint, NPC_changeSetTypeFollow, NPC_changeSetTypeIdle,
    NPC_vIsPartnerControlled, NPC_vRequestMove, NPC_vRequestPath, NPC_vRequestRoute,
    NPC_vRequestTurn, NPC_vShowModel, StateMachineNodeArray_HasState,
};
use crate::gameext::threads::Scene;

/// Read view of the NPC manager tracking active NPC handles, main NPC, and partner NPC.
#[derive(Clone, Copy)]
pub struct NpcManagerRef<'t> {
    ptr: NonNull<NPCManagerImplement>,
    _token: PhantomData<&'t ()>,
}

impl<'t> NpcManagerRef<'t> {
    /// Borrows the NPC manager on the scene thread; `None` before allocation or after shutdown.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn of(_scene: &'t Scene<'_>) -> Option<Self> {
        // SAFETY: `&Scene` excludes scene setup/shutdown races while reading the manager pointer.
        let ptr = unsafe { GetNPCManager() };
        Some(Self {
            ptr: NonNull::new(ptr)?,
            _token: PhantomData,
        })
    }

    fn mgr(self) -> &'t NPCManagerImplement {
        // SAFETY: `&Scene` excludes concurrent scene updates to the NPC manager for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Number of NPC handles registered with the manager, at most 256.
    pub fn len(self) -> usize {
        self.mgr().entity_handles.as_slice().len()
    }

    /// Whether no NPC handles are currently registered.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Handles of all NPCs registered with the manager.
    pub fn handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        self.mgr().entity_handles.as_slice().iter().copied()
    }

    /// Live `NPC` behaviors resolved from the registered handles.
    pub fn npcs(self) -> impl Iterator<Item = &'t NPC> + 't {
        self.handles()
            .filter_map(|handle| handle.get_behavior::<NPC>())
    }

    /// Registered main NPC handle, or `None` when unset.
    pub fn main_npc_handle(self) -> Option<EntityHandle> {
        let handle = self.mgr().main_npc_handle;
        handle.is_some().then_some(handle)
    }

    /// Live behavior of the registered main NPC, or `None` when unset or gone.
    pub fn main_npc(self) -> Option<&'t NPC> {
        self.main_npc_handle()?.get_behavior::<NPC>()
    }

    /// Registered partner NPC handle, or `None` when unset.
    pub fn partner_npc_handle(self) -> Option<EntityHandle> {
        let handle = self.mgr().partner_npc_handle;
        handle.is_some().then_some(handle)
    }

    /// Live behavior of the registered partner NPC, or `None` when unset or gone.
    pub fn partner_npc(self) -> Option<&'t NPC> {
        self.partner_npc_handle()?.get_behavior::<NPC>()
    }

    /// Stored state value tracked for the main NPC.
    #[allow(deprecated)]
    pub fn main_npc_state(self) -> i32 {
        // SAFETY: `&Scene` prevents concurrent mutations and the callee only reads one integer field.
        unsafe { NPCManagerImplement_vGetMainNpcState(self.ptr.as_ptr()) }
    }

    /// Stored state value tracked for the partner NPC.
    #[allow(deprecated)]
    pub fn partner_npc_state(self) -> i32 {
        // SAFETY: `&Scene` prevents concurrent mutations and the callee only reads one integer field.
        unsafe { NPCManagerImplement_vGetPartnerNpcState(self.ptr.as_ptr()) }
    }
}

/// Write view of the NPC manager tracking active NPC handles, main NPC, and partner NPC.
pub struct NpcManagerMut<'t> {
    inner: NpcManagerRef<'t>,
}

impl<'t> NpcManagerMut<'t> {
    /// Borrows the NPC manager for mutation on the scene thread; `None` before allocation or after shutdown.
    #[with_unchecked]
    pub fn of(_scene: &'t mut Scene<'_>) -> Option<Self> {
        // SAFETY: `&mut Scene` or caller guarantees exclusive scene-thread access while reading the manager pointer.
        let inner = unsafe { NpcManagerRef::of_unchecked() }?;
        Some(Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> NpcManagerRef<'_> {
        self.inner
    }

    /// Raw mutable pointer to the underlying `NPCManagerImplement`.
    pub fn as_mut_ptr(&mut self) -> *mut NPCManagerImplement {
        self.inner.ptr.as_ptr()
    }
}

/// Active followable companion NPC (`pl1020`) linked to the controlled player, or `None` when none is active.
#[allow(deprecated)]
pub fn active_follow_npc<'t>(_scene: &'t Scene<'_>) -> Option<&'t NPC> {
    // SAFETY: `&Scene` prevents concurrent entity mutation and the callee only reads controlled-player handles.
    let behavior = unsafe { GetActiveFollowNpcBehavior().as_ref() }?;
    behavior.downcast::<NPC>()
}

impl NPC {
    pub fn die_devola(&mut self) {
        unsafe {
            NPC_dieDevola(self);
        }
    }

    /// The enemy this NPC fights, `None` when its target is empty or not an `EmBase`; the stored target can be any entity, since a hit stores the attacker.
    pub fn target_enemy(&self) -> Option<&EmBase> {
        self.target_enemy.get_behavior::<EmBase>()
    }

    /// Makes `target` this NPC's target and, only when it differs from the current one, sets the retarget cooldown to `cooldown_secs` seconds clamped at zero; does nothing while the target is locked or `target` does not resolve, so it cannot clear the target, and only an `EmBase` target is fought.
    #[allow(deprecated)]
    pub fn set_target(&mut self, mut target: EntityHandle, cooldown_secs: f32) {
        // SAFETY: `self` is a live `NPC` and `target` is a local handle the call only reads.
        unsafe { NPC_SetTarget(self, &mut target, cooldown_secs.max(0.0)) }
    }

    /// Seconds left before this NPC re-evaluates its target, counted down by the time scale at 60 ticks per second even while the target is locked; while above zero the target is neither dropped nor auto-picked, even beyond 20 m.
    pub fn retarget_cooldown(&self) -> f32 {
        self.retarget_cooldown
    }

    /// Sets the seconds, clamped at zero, before this NPC re-evaluates its target; until then it keeps its target at any distance and picks no new one.
    pub fn set_retarget_cooldown(&mut self, secs: f32) {
        self.retarget_cooldown = secs.max(0.0);
    }

    /// Whether this NPC's target is locked against `set_target` and the per-frame target update; the warp and bezier jump states still clear a locked target.
    pub fn target_locked(&self) -> bool {
        self.target_locked.get()
    }

    /// Locks or releases this NPC's target; the warp and bezier jump states still clear a locked target, and entering or leaving the attack and escape states overwrites the lock.
    pub fn set_target_locked(&mut self, locked: bool) {
        self.target_locked = BOOL::from(locked);
    }

    /// Whether this NPC picks the nearest visible enemy within 20 m on its own, which spawn turns on for pl1001 and off for every other NPC; the search runs only while the retarget cooldown is zero and the target is not locked, and can switch away from a target still in range.
    pub fn auto_target(&self) -> bool {
        self.auto_target.get()
    }

    /// Turns picking the nearest visible enemy within 20 m on or off until the next spawn; the search runs only while the retarget cooldown is zero and the target is not locked.
    pub fn set_auto_target(&mut self, on: bool) {
        self.auto_target = BOOL::from(on);
    }

    /// Whether this NPC asked this frame to warp back to the player after falling over 5 seconds, staying stuck far away or standing in a trigger action; recomputed every update, false while an unknown NPC flag is set, and the follow and close states also warp without it.
    pub fn warp_requested(&self) -> bool {
        self.warp_requested.get()
    }

    /// World position the next warp drops this NPC 10 m above, written by each path that requests a warp; a trigger with no played character sets the origin, a fall-out with no player leaves it unchanged.
    pub fn warp_position(&self) -> cVec3 {
        self.warp_position
    }

    /// Most world units this NPC may move in one frame, 40 m or more from the player, and still count as stuck; spawn sets 1.
    pub fn warp_stall_distance(&self) -> f32 {
        self.warp_stall_distance
    }

    /// Sets the most world units per frame this NPC, 40 m or more from the player, may move and still count as stuck; spawn resets it to 1.
    pub fn set_warp_stall_distance(&mut self, distance: f32) {
        self.warp_stall_distance = distance;
    }

    /// Seconds a stuck NPC 40 m or more from the player waits before it warps; spawn sets 5 and zeroes the countdown with it.
    pub fn warp_stall_time(&self) -> f32 {
        self.warp_stall_time
    }

    /// Sets the seconds, clamped at zero, a stuck NPC 40 m or more from the player waits before it warps; the countdown takes it at its next reload, and spawn resets it to 5.
    pub fn set_warp_stall_time(&mut self, secs: f32) {
        self.warp_stall_time = secs.max(0.0);
    }

    /// Seconds left before a stuck NPC 40 m or more from the player warps, counted down by the time scale at 60 ticks per second; after firing it stays at zero until the NPC comes within 40 m or moves more than the stall distance in one frame.
    pub fn warp_stall_timer(&self) -> f32 {
        self.warp_stall_timer
    }

    /// Seconds this NPC has been falling, always 0 for pl1001; past 5 seconds it warps back to the player, checked only on frames with no trigger action at its position and an unknown NPC flag clear.
    pub fn fall_time(&self) -> f32 {
        self.fall_time
    }

    /// Layout set type of this NPC: 0 follow, 1 idle, other values per NPC type; pl1000 and pl1001 keep follow and idle in another field, so for them it shows neither.
    pub fn current_set_type(&self) -> i32 {
        self.current_set_type
    }

    /// Puts this NPC at the world `position` with the euler `rotation` in radians, resets its matrices, animation, physics and velocity and releases its layout-parent pin; a rotation with a non-zero x or z goes into the model matrix and leaves the euler rotation at zero.
    #[allow(deprecated)]
    pub fn teleport(&mut self, mut position: cVec3, mut rotation: cVec3) {
        // SAFETY: `self` is a live `NPC` and both vectors are locals the call only reads.
        unsafe { NPC_ResetAtPosRot(self, &mut position, &mut rotation) }
    }

    /// Teleports this NPC to `position`, zeroes velocity, clears its target handle, and resets waypoint path state; false when `position` is not finite.
    #[allow(deprecated)]
    pub fn teleport_and_reset_waypoint(&mut self, position: cVec3) -> bool {
        if !position.is_finite() {
            return false;
        }
        let mut pos = cVec4::new(position.x, position.y, position.z, 1.0);
        // SAFETY: `self` is a live `NPC` and `pos` is a local vector the callee only reads.
        unsafe { NPC_TeleportAndResetWaypoint(self, &mut pos) };
        true
    }

    /// Whether `state` is among the states this NPC's state machine holds, the test it runs on itself; false before spawn builds the state machine.
    #[allow(deprecated)]
    pub fn is_in_state(&self, state: ENpcState) -> bool {
        let nodes = self.state_machine_nodes;
        if nodes.is_null() {
            return false;
        }
        // SAFETY: `nodes` is the state machine array of this live NPC and the call only reads it.
        unsafe { StateMachineNodeArray_HasState(nodes, i32::from(state)) }.get()
    }

    /// Switches this NPC to its follow set type, after which idle hands it to following or supporting the played character, pl1000 and pl1001 through their own idle flag and states; also clears its x and z rotation and stores pl1000, pl1001 and pl1020 with the played character, the first two as `buddy_pascal`.
    #[allow(deprecated)]
    pub fn follow(&mut self, _scene: &mut Scene<'_>) {
        // SAFETY: `self` is a live `NPC`; `&mut Scene` keeps lanes off the played character and scene names.
        unsafe { NPC_changeSetTypeFollow(self) }
    }

    /// Switches this NPC to its idle set type, after which following hands it to idle and idle to its stand state, pl1000 and pl1001 through their own idle flag and states.
    #[allow(deprecated)]
    pub fn stay(&mut self) {
        // SAFETY: `self` is a live `NPC`, exclusively borrowed, and the call writes only its own fields.
        unsafe { NPC_changeSetTypeIdle(self) }
    }

    /// Whether this NPC (`pl1000` or `pl1001`) is currently in partner-controlled mode.
    #[allow(deprecated)]
    pub fn is_partner_controlled(&self) -> bool {
        // SAFETY: `self` is a live `NPC` and the callee only reads its object id and mode field.
        unsafe { NPC_vIsPartnerControlled((&raw const *self).cast_mut()) }.get()
    }

    /// Whether this NPC is an active followable `pl1020` companion not currently in state 14.
    #[allow(deprecated)]
    pub fn is_pl1020_active_followable(&self) -> bool {
        // SAFETY: `self` is a live `NPC` and the callee only reads its object id, set type, and state array.
        unsafe { NPC_IsPl1020ActiveFollowable((&raw const *self).cast_mut()) }.get()
    }

    /// Enables model display visibility for this NPC and propagates visibility flags to its model info.
    #[allow(deprecated)]
    pub fn show_model(&mut self) {
        // SAFETY: `self` is a live `NPC`, exclusively borrowed for the visibility update.
        unsafe { NPC_vShowModel(self) };
    }

    /// Requests this NPC to move toward `target_pos` with movement parameter `move_param`, switching idle set type if needed; false when `target_pos` is not finite.
    #[allow(deprecated)]
    pub fn request_move(&mut self, target_pos: cVec3, move_param: i32) -> bool {
        if !target_pos.is_finite() {
            return false;
        }
        let mut pos = cVec4::new(target_pos.x, target_pos.y, target_pos.z, 1.0);
        // SAFETY: `self` is a live `NPC` and `pos` is a local vector the callee only reads.
        unsafe { NPC_vRequestMove(self, &mut pos, move_param) };
        true
    }

    /// Requests a waypoint path move with `path_param`, switching idle set type if needed.
    #[allow(deprecated)]
    pub fn request_path(&mut self, path_param: i32) {
        // SAFETY: `self` is a live `NPC`, exclusively borrowed for the call.
        unsafe { NPC_vRequestPath(self, path_param) };
    }

    /// Requests this NPC to follow the route action identified by `puid` with `route_param`.
    #[allow(deprecated)]
    pub fn request_route(&mut self, _scene: &mut Scene<'_>, mut puid: Puid, route_param: i32) {
        // SAFETY: `self` is a live `NPC` and `&mut Scene` excludes concurrent HAP action lookups.
        unsafe { NPC_vRequestRoute(self, &mut puid, route_param) };
    }

    /// Requests this NPC to turn toward the target entity or action identified by `puid`.
    #[allow(deprecated)]
    pub fn request_turn(&mut self, _scene: &mut Scene<'_>, mut puid: Puid) {
        // SAFETY: `self` is a live `NPC` and `&mut Scene` excludes concurrent HAP/entity lookups.
        unsafe { NPC_vRequestTurn(self, &mut puid) };
    }

    /// Whether this NPC is currently grounded on walkable geometry.
    pub fn is_grounded(&self) -> bool {
        self.is_grounded.get()
    }

    /// Current local-space movement velocity vector of this NPC.
    pub fn local_velocity(&self) -> cVec3 {
        self.local_velocity
    }

    /// Whether gravity simulation is currently disabled on this NPC.
    pub fn is_gravity_disabled(&self) -> bool {
        self.disable_gravity.get()
    }

    /// Enables or disables gravity simulation on this NPC.
    pub fn set_gravity_disabled(&mut self, disabled: bool) {
        self.disable_gravity = BOOL::from(disabled);
    }

    /// Current camera-proximity fade alpha of this NPC (0.0..=1.0).
    pub fn camera_fade_alpha(&self) -> f32 {
        self.camera_fade_alpha
    }

    /// Initial world position recorded when this NPC first spawned.
    pub fn initial_spawn_pos(&self) -> cVec3 {
        self.initial_spawn_pos
    }

    /// Initial euler rotation recorded when this NPC first spawned.
    pub fn initial_spawn_rot(&self) -> cVec3 {
        self.initial_spawn_rot
    }

    /// Whether a scripted connect-walk transition is currently active on this NPC.
    pub fn is_connect_walk_active(&self) -> bool {
        self.connect_walk_active.get()
    }

    /// World-space destination of the active connect-walk transition.
    pub fn connect_walk_target_pos(&self) -> cVec3 {
        self.connect_walk_target_pos
    }

    /// Embedded head look-at controller of this NPC.
    pub fn head_look_at(&self) -> &BoneLookAtController {
        &self.head_look_at_ctrl
    }

    /// Mutable embedded head look-at controller of this NPC.
    pub fn head_look_at_mut(&mut self) -> &mut BoneLookAtController {
        &mut self.head_look_at_ctrl
    }

    /// Whether hacking interaction is enabled on this NPC.
    #[allow(deprecated)]
    pub fn is_hacking_enabled(&self) -> bool {
        // SAFETY: `self` is a live `NPC` and the callee only reads its hacking-enabled flag.
        unsafe { NPC_IsHackingEnabled(from_ref(self).cast_mut()) }.get()
    }

    /// Remaining scanner highlight duration on this NPC in seconds.
    pub fn scanner_highlight_remaining(&self) -> f32 {
        self.scanner_highlight_timer
    }

    /// Triggers or extends the scanner highlight glow on this NPC for `secs` seconds, clamped at zero.
    pub fn trigger_scanner_highlight(&mut self, secs: f32) {
        self.scanner_highlight_timer = secs.max(0.0);
    }

    /// Whether the lock-on targetable override flag is set on this NPC.
    pub fn lockon_targetable_override(&self) -> bool {
        self.lockon_targetable_override.get()
    }

    /// Sets the lock-on targetable override applied each update when talk is enabled.
    pub fn set_lockon_targetable_override(&mut self, targetable: bool) {
        self.lockon_targetable_override = BOOL::from(targetable);
    }

    /// Whether the scripted connect-walk transition has finished on this NPC.
    pub fn is_connect_walk_done(&self) -> bool {
        self.connect_walk_done.get()
    }

    /// Whether ground snapping is disabled on this NPC.
    pub fn is_ground_snap_disabled(&self) -> bool {
        self.disable_ground_snap.get()
    }

    /// Enables or disables ground snapping on this NPC.
    pub fn set_ground_snap_disabled(&mut self, disabled: bool) {
        self.disable_ground_snap = BOOL::from(disabled);
    }

    /// Gravity acceleration applied to this NPC.
    pub fn gravity_accel(&self) -> f32 {
        self.gravity_accel
    }

    /// Sets the gravity acceleration applied to this NPC.
    pub fn set_gravity_accel(&mut self, accel: f32) {
        self.gravity_accel = accel;
    }

    /// Whether this NPC is currently riding an elevator.
    pub fn is_riding_elevator(&self) -> bool {
        self.elevator_ride_active.get()
    }

    /// Handle of the elevator entity this NPC is riding, or `None` when unset.
    pub fn elevator_entity_handle(&self) -> Option<EntityHandle> {
        self.elevator_entity_handle
            .is_some()
            .then_some(self.elevator_entity_handle)
    }

    /// Embedded bone attachment state of this NPC.
    pub fn bone_attachment(&self) -> &BoneAttachment {
        &self.bone_attachment
    }

    /// Mutable embedded bone attachment state of this NPC.
    pub fn bone_attachment_mut(&mut self) -> &mut BoneAttachment {
        &mut self.bone_attachment
    }
}

impl BoneAttachment {
    /// Handle of the owning entity using this bone attachment, or `None` when unset.
    pub fn owner_handle(&self) -> Option<EntityHandle> {
        self.owner.is_some().then_some(self.owner)
    }

    /// Handle of the target entity this bone attachment follows, or `None` when unset.
    pub fn target_handle(&self) -> Option<EntityHandle> {
        self.target.is_some().then_some(self.target)
    }

    /// Live target entity resolved from [`Self::target_handle`], or `None` when unset or gone.
    #[allow(deprecated)]
    pub fn target_entity(&self) -> Option<&Entity> {
        // SAFETY: `self` is a live `BoneAttachment` and the callee resolves its target handle without mutating it.
        unsafe { BoneAttachment_GetTargetEntity(from_ref(self).cast_mut()).as_ref() }
    }

    /// Mutable [`Self::target_entity`].
    #[allow(deprecated)]
    pub fn target_entity_mut(&mut self) -> Option<&mut Entity> {
        // SAFETY: `self` is a live `BoneAttachment` and the resolved entity pointer is checked for null.
        unsafe { BoneAttachment_GetTargetEntity(self).as_mut() }
    }

    /// Bone index on the target entity used for attachment.
    pub fn bone_idx(&self) -> i32 {
        self.bone_idx
    }

    /// Whether this bone attachment is currently disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled.get()
    }

    /// Copies bone attachment target, bone index, offset, and disable flags from `other`.
    #[allow(deprecated)]
    pub fn copy_from(&mut self, other: &BoneAttachment) {
        // SAFETY: `self` is exclusively borrowed and `other` is only read by the copy.
        unsafe { BoneAttachment_CopyFrom(self, from_ref(other).cast_mut()) };
    }

    /// Resets this bone attachment's transform matrices, displacement, and target handle.
    #[allow(deprecated)]
    pub fn reset(&mut self) {
        unsafe { BoneAttachment_Reset(self) }
    }

    /// Attaches this bone attachment to `bone_id` on `entity`.
    #[allow(deprecated)]
    pub fn attach_to_entity_bone(&mut self, entity: &mut Entity, bone_id: i32) {
        unsafe { BoneAttachment_AttachToEntityBone(self, entity, bone_id) }
    }

    /// Registers `owner` as the owning entity for this bone attachment, returning whether registration succeeded.
    #[allow(deprecated)]
    pub fn register_owner(&mut self, owner: &mut Entity) -> bool {
        unsafe { BoneAttachment_RegisterOwner(self, owner) }.get()
    }
}
