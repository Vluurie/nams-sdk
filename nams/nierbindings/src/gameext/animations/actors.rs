//! Playing clips on an actor.
//!
//! An object gets an animation manager on its entity when it spawns and its object id has
//! animations; a `BehaviorAppBase` keeps a pointer to that same manager. On a `BehaviorAppBase`,
//! playing, stopping, blending and timing a clip go through its vtable, so a class can do them its
//! own way; `EmBase` plays its own way. Other behaviors have no such entries, and their clips are
//! played on the manager itself. The player and the enemies advance their clips and apply the root
//! motion of a tick through a tick of their own class, which their state handlers call once per
//! frame.

use std::ffi::CStr;
use std::ptr::from_ref;

use super::{AnimSlot, NodeKind};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    AnimationManager_AddMotionPack, AnimationManager_BindSourceArchives,
    AnimationManager_BindSourceArchivesIfNeeded, AnimationManager_HasNodeFlag,
    AnimationManager_IsSourceBound, AnimationManager_JumpSlotTo, AnimationManager_PlayAnimation,
    AnimationManager_SetSourceBoundFlag, AnimationManager_SweepSlotTo, AnimationManager_Tick,
    AnimationManagerNodes_GetSlotDuration, AnimationManagerNodes_GetSlotSpeed,
    AnimationManagerNodes_GetSlotTime, AnimationManagerNodes_SetBlendPoint,
    AnimationManagerNodes_SetSpeed, AnimationManagerNodes_StopSlot, BehaviorAppBase_AddMotionPack,
    BehaviorAppBase_BindAnimSourceArchives, BehaviorAppBase_ReleaseSlotSeqsAndClearFlags,
    BehaviorAppBase_TickAnimWithRootMotion, BehaviorAppBase_vSetSpeed,
    EmBase_TickAnimWithRootMotion, Pl0000_TickAnimWithRootMotion,
};
use crate::{
    CStrPtr, HasVTable,
    bindings::{
        Animation::{
            AnimationManager, AnimationManagerPlaybackFlags, AnimationManagerUpdateFlags,
            Motion::MotionNodeFlags,
        },
        BOOL,
        app::Enums::eObj,
        cModel::Behavior::{
            BAB::{BehaviorAppBase, Pl0000::Pl0000},
            EmBase::EmBase,
        },
    },
    game_globals,
};

/// What plays on an animation slot, read in one go.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimSlotState {
    pub slot: AnimSlot,
    pub kind: NodeKind,
    /// The name the clip or blend node was played under.
    pub name: String,
    pub flags: MotionNodeFlags,
    /// Seconds into the clip or blend node; `None` when it reports none.
    pub time: Option<f32>,
    /// Its length in seconds; `None` when it reports none.
    pub duration: Option<f32>,
    /// The speed it was given; 1 is the clip's own rate, 0 holds it.
    pub speed: f32,
    /// The weight it was given.
    pub local_weight: f32,
    /// Its share among its siblings; all siblings add up to 1.
    pub weight: f32,
}

impl BehaviorAppBase {
    /// What plays on `slot`; `None` when the slot holds nothing or the actor has no manager.
    pub fn anim_slot_state(&mut self, slot: AnimSlot) -> Option<AnimSlotState> {
        let node = self.try_get_anim_manager()?.node(slot)?;
        let (kind, name, flags, speed, local_weight, weight) = (
            node.kind(),
            node.name().to_owned(),
            node.flags,
            node.local_speed,
            node.local_weight,
            node.weight,
        );
        Some(AnimSlotState {
            slot,
            kind,
            name,
            flags,
            time: self.slot_time(slot),
            duration: self.slot_duration(slot),
            speed,
            local_weight,
            weight,
        })
    }

    /// Moves the clip or blend node on `slot` by `frames` frames, held between its start and its
    /// end. Nothing happens when the slot reports no time.
    pub fn step_slot(&mut self, slot: AnimSlot, frames: i32) {
        let (Some(time), Some(duration)) = (self.slot_time(slot), self.slot_duration(slot)) else {
            return;
        };
        let target = time + frames as f32 * *game_globals().FLOAT_FRAMETIME;
        self.jump_slot_to(slot, target.clamp(0.0, duration));
    }

    /// The behavior's animation manager; `None` while it has none.
    pub fn try_get_anim_manager(&self) -> Option<&AnimationManager> {
        unsafe { self.anim_manager.as_ref() }
    }

    /// The behavior's animation manager for changes; `None` while it has none.
    pub fn try_get_anim_manager_mut(&mut self) -> Option<&mut AnimationManager> {
        unsafe { self.anim_manager.as_mut() }
    }

    /// Plays clip `name` on `slot`, or on no slot with `None`, with a blend of `fade_secs`.
    /// `start_secs` -1 starts at 0, or at the end when `speed` is negative. Returns where the clip
    /// plays: `slot`, or its node handle for `None`; `None` when the clip or the manager is
    /// missing or `slot` is a node handle.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn play_animation(
        &mut self,
        name: &(impl CStrPtr + ?Sized),
        slot: Option<AnimSlot>,
        fade_secs: f32,
        flags: MotionNodeFlags,
        weight: f32,
        start_secs: f32,
        speed: f32,
    ) -> Option<AnimSlot> {
        if !self.esp_pilot_target_ok(slot, flags) {
            return None;
        }
        let raw = unsafe {
            (self.vt().vPlayAnimation)(
                self,
                name.as_cptr(),
                target_raw(slot),
                fade_secs,
                flags,
                weight,
                start_secs,
                speed,
            )
        };
        AnimSlot::from_raw(raw)
    }

    /// [`Self::play_animation`] with [`MotionNodeFlags::Once`] added to `flags`.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn play_animation_once(
        &mut self,
        name: &(impl CStrPtr + ?Sized),
        slot: Option<AnimSlot>,
        fade_secs: f32,
        flags: MotionNodeFlags,
        weight: f32,
        start_secs: f32,
        speed: f32,
    ) -> Option<AnimSlot> {
        if !self.esp_pilot_target_ok(slot, flags) {
            return None;
        }
        let raw = unsafe {
            (self.vt().vPlayAnimationOnce)(
                self,
                name.as_cptr(),
                target_raw(slot),
                fade_secs,
                flags,
                weight,
                start_secs,
                speed,
            )
        };
        AnimSlot::from_raw(raw)
    }

    /// Stops the clip or blend node on `slot`, fading it out over `fade_secs`; with 0 it is
    /// removed at once. A slot index is free again right away.
    #[inline(always)]
    pub fn stop_slot(&mut self, slot: AnimSlot, fade_secs: f32) {
        unsafe { (self.vt().vCancelAnimation)(self, slot.raw(), fade_secs) }
    }

    /// Starts a grid-blend node called `name` on `slot`, or on no slot with `None`, faded in
    /// over `fade_secs`. Its clips are added with [`Self::add_blend_child`] and weighted with
    /// [`Self::set_blend_point`]. `child_capacity` caps the number of clips; with `None` the
    /// list grows. Returns where the node sits: `slot`, or its node handle for `None`.
    #[inline(always)]
    pub fn make_node_grid_blend(
        &mut self,
        name: &(impl CStrPtr + ?Sized),
        slot: Option<AnimSlot>,
        fade_secs: f32,
        flags: MotionNodeFlags,
        child_capacity: Option<u32>,
    ) -> Option<AnimSlot> {
        let raw = unsafe {
            (self.vt().vMakeNodeGridBlend)(
                self,
                name.as_cptr(),
                target_raw(slot),
                fade_secs,
                flags,
                capacity_raw(child_capacity),
            )
        };
        AnimSlot::from_raw(raw.handle)
    }

    /// [`Self::make_node_grid_blend`] for a ring-blend node.
    #[inline(always)]
    pub fn make_node_ring_blend(
        &mut self,
        name: &(impl CStrPtr + ?Sized),
        slot: Option<AnimSlot>,
        fade_secs: f32,
        flags: MotionNodeFlags,
        child_capacity: Option<u32>,
    ) -> Option<AnimSlot> {
        let raw = unsafe {
            (self.vt().vMakeNodeRingBlend)(
                self,
                name.as_cptr(),
                target_raw(slot),
                fade_secs,
                flags,
                capacity_raw(child_capacity),
            )
        };
        AnimSlot::from_raw(raw)
    }

    /// Adds clip `name` to the blend node on `parent` at grid point `(x, y, z)`. With
    /// `child_slot` the clip also takes that slot and the slot comes back; with `None` the clip's
    /// node handle comes back. `None` when `parent` holds no blend node or the clip is missing.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn add_blend_child(
        &mut self,
        name: &(impl CStrPtr + ?Sized),
        parent: AnimSlot,
        x: i32,
        y: i32,
        z: i32,
        fade_secs: f32,
        flags: MotionNodeFlags,
        child_slot: Option<AnimSlot>,
    ) -> Option<AnimSlot> {
        let raw = unsafe {
            (self.vt().vAddBlendChild)(
                self,
                name.as_cptr(),
                parent.raw(),
                x,
                y,
                z,
                fade_secs,
                flags,
                target_raw(child_slot),
            )
        };
        AnimSlot::from_raw(raw.handle)
    }

    /// Moves the sample point of the grid- or ring-blend node on `slot` to `(x, y, z)`.
    /// Returns `false` when `slot` holds no blend node, or when the manager is missing or its
    /// clips are not bound.
    #[inline(always)]
    pub fn set_blend_point(&mut self, slot: AnimSlot, x: f32, y: f32, z: f32) -> bool {
        if self.anim_manager.is_null() {
            return false;
        }
        unsafe { (self.vt().vSetBlendPoint)(self, slot.raw(), x, y, z) != 0 }
    }

    /// The time in seconds of the clip or blend node on `slot`. `None` when `slot` holds none, or
    /// when the manager is missing or its clips are not bound.
    #[inline(always)]
    pub fn slot_time(&mut self, slot: AnimSlot) -> Option<f32> {
        if self.anim_manager.is_null() {
            return None;
        }
        let secs = unsafe { (self.vt().vGetProgressInSecs)(self, slot.raw()) };
        (secs != -1.0).then_some(secs)
    }

    /// The length in seconds of the clip or blend node on `slot`, with the same `None` cases as
    /// [`Self::slot_time`].
    #[inline(always)]
    pub fn slot_duration(&mut self, slot: AnimSlot) -> Option<f32> {
        if self.anim_manager.is_null() {
            return None;
        }
        let secs = unsafe { (self.vt().vGetAnimationDuration)(self, slot.raw()) };
        (secs != -1.0).then_some(secs)
    }

    /// Whether the clip on `slot` has finished. Also `true` when the actor has no animation
    /// manager or samples no clip at all.
    #[inline(always)]
    pub fn check_anim_done(&mut self, slot: AnimSlot) -> bool {
        unsafe { (self.vt().vCheckAnimDone)(self, slot.raw()) }.get()
    }

    /// Sets the playback speed of the clip or blend node on `slot` (1.0 is the clip's own rate,
    /// 0 pauses it). Only a node directly under the root takes it: a clip inside a blend node
    /// runs at its parent's speed. Nothing happens without an animation manager or before its
    /// clips are bound.
    #[allow(deprecated)]
    pub fn set_slot_speed(&mut self, slot: AnimSlot, speed: f32) {
        unsafe { BehaviorAppBase_vSetSpeed(self, slot.raw(), speed) }
    }

    /// Moves the clip or blend node on `slot` to `secs`; the stretch from the old time counts as
    /// not played. -1 is the start, or the end for a clip running backwards. Only a node directly
    /// under the root moves: a clip inside a blend node follows its parent.
    #[allow(deprecated)]
    pub fn jump_slot_to(&mut self, slot: AnimSlot, secs: f32) {
        if let Some(am) = self.try_get_anim_manager_mut() {
            unsafe { AnimationManager_JumpSlotTo(am, slot.raw(), secs) }
        }
    }

    /// [`Self::jump_slot_to`], but the stretch from the old time to `secs` counts as played.
    #[allow(deprecated)]
    pub fn sweep_slot_to(&mut self, slot: AnimSlot, secs: f32) {
        if let Some(am) = self.try_get_anim_manager_mut() {
            unsafe { AnimationManager_SweepSlotTo(am, slot.raw(), secs) }
        }
    }

    /// Binds `archive_obj`'s animation archive with `prefix_obj`'s motion prefix on this actor's animation manager.
    #[allow(deprecated)]
    pub fn bind_anim_source_archives(&mut self, archive_obj: eObj, prefix_obj: eObj) {
        unsafe { BehaviorAppBase_BindAnimSourceArchives(self, archive_obj, prefix_obj) }
    }

    /// Appends a motion pack pairing `archive_obj`'s archive with `prefix_obj`'s prefix on this actor's animation manager.
    #[allow(deprecated)]
    pub fn add_motion_pack(&mut self, archive_obj: eObj, prefix_obj: eObj) {
        unsafe { BehaviorAppBase_AddMotionPack(self, archive_obj, prefix_obj) }
    }

    /// Loads and attaches the seq file named `name` onto `slot` through this actor's class vtable, returning the seq index or -1.
    #[inline(always)]
    pub fn load_seq_file(&mut self, name: &CStr, slot: AnimSlot) -> i32 {
        unsafe { (self.vt().vLoadSeqFile)(self, name.as_cptr(), slot.raw()) }
    }

    /// Releases sequence files on `slot` and clears this actor's cached sequence flags and argument counts.
    #[allow(deprecated)]
    pub fn release_slot_seqs_and_clear_flags(&mut self, slot: AnimSlot) {
        unsafe { BehaviorAppBase_ReleaseSlotSeqsAndClearFlags(self, slot.raw()) }
    }

    fn esp_pilot_target_ok(&self, slot: Option<AnimSlot>, flags: MotionNodeFlags) -> bool {
        self.try_get_anim_manager()
            .is_none_or(|am| am.esp_pilot_target_ok(slot, flags))
    }
}

/// The target `slot` argument of a play call: the slot, or -1 for no slot.
fn target_raw(slot: Option<AnimSlot>) -> u32 {
    slot.map_or(u32::MAX, AnimSlot::raw)
}

/// The `child_capacity` argument of a blend node: the cap, or -1 for a list that grows.
fn capacity_raw(child_capacity: Option<u32>) -> i32 {
    child_capacity.map_or(-1, |capacity| capacity as i32)
}

impl BehaviorAppBase {
    /// Advances this actor's clips by one tick with slot 0 at `anim_speed`, and scales the position
    /// change they produce by `xz_move_scale` on the ground plane and by `y_move_scale` upwards.
    #[allow(deprecated)]
    pub fn tick_anim_with_root_motion(
        &mut self,
        anim_speed: f32,
        xz_move_scale: f32,
        y_move_scale: f32,
    ) {
        unsafe {
            BehaviorAppBase_TickAnimWithRootMotion(self, anim_speed, xz_move_scale, y_move_scale)
        }
    }
}

impl Pl0000 {
    /// Advances this player's clips by one tick and applies their root motion: slot 0 runs at
    /// `anim_speed`, the position change the clips produce is scaled by `xz_move_scale` on the
    /// ground plane and by `y_move_scale` upwards, and the turn by `turn_scale`. A player state
    /// handler calls it once per frame; one that does not leaves its clips standing still. It
    /// also refreshes the seq flag words of the playing clips.
    #[inline(always)]
    #[allow(deprecated)]
    pub fn tick_anim_with_root_motion(
        &mut self,
        anim_speed: f32,
        xz_move_scale: f32,
        y_move_scale: f32,
        turn_scale: f32,
    ) {
        unsafe {
            Pl0000_TickAnimWithRootMotion(self, anim_speed, xz_move_scale, y_move_scale, turn_scale)
        }
    }
}

impl EmBase {
    /// Advances this enemy's clips by one tick and applies their root motion: slot 0 runs at
    /// `anim_speed` when it holds a clip, the turn the clips produce is scaled by `turn_scale`,
    /// and the position change by `xz_move_scale` on the ground plane and `y_move_scale`
    /// upwards. While [`Self::lock_movement_for`] runs, `xz_move_scale` counts as 0. The
    /// position is only rescaled when `xz_move_scale` is not 1, so with 1 the clips move the
    /// enemy unscaled whatever `y_move_scale` is.
    #[allow(deprecated)]
    pub fn tick_anim_with_root_motion(
        &mut self,
        anim_speed: f32,
        xz_move_scale: f32,
        y_move_scale: f32,
        turn_scale: f32,
    ) {
        unsafe {
            EmBase_TickAnimWithRootMotion(self, anim_speed, xz_move_scale, y_move_scale, turn_scale)
        }
    }
}

const CLOCK_FLAGS: AnimationManagerUpdateFlags = unsafe {
    AnimationManagerUpdateFlags::from_repr(
        AnimationManagerUpdateFlags::AdvanceWithEntityTime.to_repr()
            | AnimationManagerUpdateFlags::AdvanceFixedRate.to_repr(),
    )
};

impl AnimationManager {
    /// What plays on `slot`; `None` when the slot holds nothing.
    pub fn slot_state(&mut self, slot: AnimSlot) -> Option<AnimSlotState> {
        let node = self.node(slot)?;
        let (kind, name, flags, speed, local_weight, weight) = (
            node.kind(),
            node.name().to_owned(),
            node.flags,
            node.local_speed,
            node.local_weight,
            node.weight,
        );
        Some(AnimSlotState {
            slot,
            kind,
            name,
            flags,
            time: self.slot_time(slot),
            duration: self.slot_duration(slot),
            speed,
            local_weight,
            weight,
        })
    }

    /// Plays clip `name` on `slot`, or on no slot with `None`, with a blend of `fade_secs`.
    /// `start_secs` -1 starts at 0, or at the end when `speed` is negative. Returns where the clip
    /// plays: `slot`, or its node handle for `None`; `None` when the clip is missing or `slot` is
    /// a node handle.
    #[allow(deprecated, clippy::too_many_arguments)]
    pub fn play_animation(
        &mut self,
        name: &(impl CStrPtr + ?Sized),
        slot: Option<AnimSlot>,
        fade_secs: f32,
        flags: MotionNodeFlags,
        weight: f32,
        start_secs: f32,
        speed: f32,
    ) -> Option<AnimSlot> {
        if !self.esp_pilot_target_ok(slot, flags) {
            return None;
        }
        let raw = unsafe {
            AnimationManager_PlayAnimation(
                self,
                name.as_cptr(),
                target_raw(slot),
                fade_secs,
                weight,
                flags,
                start_secs,
                speed,
            )
        };
        AnimSlot::from_raw(raw)
    }

    /// Stops the clip or blend node on `slot`, fading it out over `fade_secs`; with 0 it is
    /// removed at once. A slot index is free again right away.
    #[allow(deprecated)]
    pub fn stop_slot(&mut self, slot: AnimSlot, fade_secs: f32) {
        unsafe {
            AnimationManagerNodes_StopSlot(
                &mut self.nodes,
                &mut self.motion_info,
                slot.raw(),
                fade_secs,
            )
        }
    }

    /// The time in seconds of the clip or blend node on `slot`. `None` when `slot` holds none or
    /// the manager's clips are not bound.
    #[allow(deprecated)]
    pub fn slot_time(&mut self, slot: AnimSlot) -> Option<f32> {
        if !unsafe { AnimationManager_IsSourceBound(self) }.get() {
            return None;
        }
        let secs = unsafe { AnimationManagerNodes_GetSlotTime(&mut self.nodes, slot.raw()) };
        (secs != -1.0).then_some(secs)
    }

    /// The length in seconds of the clip or blend node on `slot`, with the same `None` cases as
    /// [`Self::slot_time`].
    #[allow(deprecated)]
    pub fn slot_duration(&mut self, slot: AnimSlot) -> Option<f32> {
        if !unsafe { AnimationManager_IsSourceBound(self) }.get() {
            return None;
        }
        let secs = unsafe { AnimationManagerNodes_GetSlotDuration(&mut self.nodes, slot.raw()) };
        (secs != -1.0).then_some(secs)
    }

    /// Sets the playback speed of the clip or blend node on `slot` (1.0 is the clip's own rate,
    /// 0 pauses it). Only a node directly under the root takes it: a clip inside a blend node
    /// runs at its parent's speed. Nothing happens before the manager's clips are bound.
    #[allow(deprecated)]
    pub fn set_slot_speed(&mut self, slot: AnimSlot, speed: f32) {
        if unsafe { AnimationManager_IsSourceBound(self) }.get() {
            unsafe { AnimationManagerNodes_SetSpeed(&mut self.nodes, slot.raw(), speed) };
        }
    }

    /// Moves the sample point of the grid- or ring-blend node on `slot` to `(x, y, z)`, returning `false` when unbound or missing.
    #[allow(deprecated)]
    pub fn set_blend_point(&mut self, slot: AnimSlot, x: f32, y: f32, z: f32) -> bool {
        if !self.is_source_bound() {
            return false;
        }
        unsafe { AnimationManagerNodes_SetBlendPoint(&mut self.nodes, slot.raw(), x, y, z) }.get()
    }

    /// Moves the clip or blend node on `slot` to `secs`; the stretch from the old time counts as
    /// not played. -1 is the start, or the end for a clip running backwards. Only a node directly
    /// under the root moves: a clip inside a blend node follows its parent.
    #[allow(deprecated)]
    pub fn jump_slot_to(&mut self, slot: AnimSlot, secs: f32) {
        unsafe { AnimationManager_JumpSlotTo(self, slot.raw(), secs) }
    }

    /// [`Self::jump_slot_to`], but the stretch from the old time to `secs` counts as played.
    #[allow(deprecated)]
    pub fn sweep_slot_to(&mut self, slot: AnimSlot, secs: f32) {
        unsafe { AnimationManager_SweepSlotTo(self, slot.raw(), secs) }
    }

    /// Moves the clip or blend node on `slot` by `frames` frames, held between its start and its
    /// end. Nothing happens when the slot reports no time.
    pub fn step_slot(&mut self, slot: AnimSlot, frames: i32) {
        let (Some(time), Some(duration)) = (self.slot_time(slot), self.slot_duration(slot)) else {
            return;
        };
        let target = time + frames as f32 * *game_globals().FLOAT_FRAMETIME;
        self.jump_slot_to(slot, target.clamp(0.0, duration));
    }

    /// With [`MotionNodeFlags::CarryEspPilot`] a play call takes the effect pilot of the node on
    /// the target slot without checking that the slot holds one.
    fn esp_pilot_target_ok(&self, slot: Option<AnimSlot>, flags: MotionNodeFlags) -> bool {
        if !flags.contains(MotionNodeFlags::CarryEspPilot) {
            return true;
        }
        slot.is_some_and(|slot| self.node(slot).is_some())
    }

    /// Whether a tick moves the actor by the motion of its clips' root bone.
    pub fn root_motion_enabled(&self) -> bool {
        !self
            .playback_flags
            .contains(AnimationManagerPlaybackFlags::NoRootMotion)
    }

    /// Lets a tick move the actor by its clips' root motion, or keeps it in place. Some classes
    /// switch it themselves: an enemy turns root motion back on when it plays a clip.
    pub fn set_root_motion_enabled(&mut self, enabled: bool) {
        self.playback_flags
            .set_flag(AnimationManagerPlaybackFlags::NoRootMotion, !enabled);
    }

    /// Whether a tick moves the clips on in time.
    pub fn is_time_running(&self) -> bool {
        (self.update_flags & CLOCK_FLAGS).any()
    }

    /// Stops time for this manager's clips: a tick still poses the bones, but no clip moves on.
    /// Returns the clock flags it cleared, to hand to [`Self::resume_time`].
    pub fn pause_time(&mut self) -> AnimationManagerUpdateFlags {
        let cleared = self.update_flags & CLOCK_FLAGS;
        self.update_flags &= !CLOCK_FLAGS;
        cleared
    }

    /// Restarts time with the clock flags [`Self::pause_time`] returned.
    pub fn resume_time(&mut self, clock: AnimationManagerUpdateFlags) {
        self.update_flags |= clock & CLOCK_FLAGS;
    }

    /// Whether this animation manager has its motion source archives bound.
    #[allow(deprecated)]
    pub fn is_source_bound(&self) -> bool {
        // SAFETY: `self` is live and `AnimationManager_IsSourceBound` only reads it.
        unsafe { AnimationManager_IsSourceBound(from_ref(self).cast_mut()) }.get()
    }

    /// Marks whether this animation manager has its motion source archives bound.
    #[allow(deprecated)]
    pub fn set_source_bound(&mut self, bound: bool) {
        unsafe { AnimationManager_SetSourceBoundFlag(self, BOOL::from(bound)) }
    }

    /// Binds `archive_obj`'s animation archive using the motion prefix of `prefix_obj`.
    #[allow(deprecated)]
    pub fn bind_source_archives(&mut self, archive_obj: eObj, prefix_obj: eObj) {
        unsafe { AnimationManager_BindSourceArchives(self, archive_obj, prefix_obj) }
    }

    /// Checks source binding and binds `archive_obj`'s animation archive using `prefix_obj`'s prefix.
    #[allow(deprecated)]
    pub fn bind_source_archives_if_needed(&mut self, archive_obj: eObj, prefix_obj: eObj) {
        unsafe { AnimationManager_BindSourceArchivesIfNeeded(self, archive_obj, prefix_obj) }
    }

    /// Appends a motion pack pairing `archive_obj`'s archive with `prefix_obj`'s prefix, returning whether a free pack slot existed.
    #[allow(deprecated)]
    pub fn add_motion_pack(&mut self, archive_obj: eObj, prefix_obj: eObj) -> bool {
        unsafe { AnimationManager_AddMotionPack(self, archive_obj, prefix_obj) }.get()
    }

    /// Whether the node on `slot` (or this manager for negative flag bits) has any bit of `flag` set.
    #[allow(deprecated)]
    pub fn has_node_flag(&mut self, slot: AnimSlot, flag: MotionNodeFlags) -> bool {
        unsafe { AnimationManager_HasNodeFlag(self, slot.raw(), flag) }.get()
    }

    /// Evaluates active animation nodes and updates bone poses for one tick.
    #[allow(deprecated)]
    pub fn tick(&mut self) {
        unsafe { AnimationManager_Tick(self) }
    }

    /// Playback speed of the node on `slot` (0 when empty), or `None` while clips are not bound.
    #[allow(deprecated)]
    pub fn slot_speed(&self, slot: AnimSlot) -> Option<f32> {
        if !self.is_source_bound() {
            return None;
        }
        // SAFETY: `self` is live and `AnimationManagerNodes_GetSlotSpeed` only reads the node table.
        Some(unsafe {
            AnimationManagerNodes_GetSlotSpeed(from_ref(&self.nodes).cast_mut(), slot.raw())
        })
    }
}
