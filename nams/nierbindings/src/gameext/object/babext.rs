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
    mem::{transmute, transmute_copy},
    ptr::from_ref,
};

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorAppBase_InitHealth, BehaviorAppBase_SetHealth, BehaviorAppBase_SetMaxHealth,
    BehaviorAppBase_setLevel, BehaviorAppBase_vHeal, BehaviorAppBase_vHurt,
};
use crate::bindings::funcgen::Funcs::{BehaviorInstance_SetupInstance, PlaySoundWithCharacterSuffix};
use crate::{
    AsCStrSafe, HasVTable,
    bindings::{
        BOOL,
        Hw::{SoundSourceType, cVec3},
        cModel::Behavior::{
            BAB::BehaviorAppBase, BehaviorInstance, BehaviorInstanceInstance, ParticleTargetInfo,
            SoundEventFlags,
        },
        func_ptr::Behavior_vGetDowncastList,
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
        let request = self.vt().request_motion_camera;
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
        if self.instanes.is_null() {
            return &mut [];
        }
        unsafe {
            std::slice::from_raw_parts_mut(
                transmute_copy(&self.instanes),
                self.int_0x830_instances_count_real as _,
            )
        }
    }
    /// The placed instances of this behavior's model, as many as its instance count; empty while no instance array is allocated.
    pub fn get_instances(&self) -> &[BehaviorInstanceInstance] {
        if self.instanes.is_null() {
            return &[];
        }
        unsafe {
            std::slice::from_raw_parts(
                transmute_copy(&self.instanes),
                self.int_0x830_instances_count_real as _,
            )
        }
    }
}

impl BehaviorAppBase {
    /// Clears or sets the actor's talk-disabled flag; the actor's init sets it, so talking starts disabled.
    pub fn set_talk_enabled(&mut self, enabled: bool) {
        self.talk_disabled = BOOL::from(!enabled);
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
        let f = self.vt().rotates_conditionally;
        // SAFETY: `target` is a local non-aliasing `cVec3` valid for the call.
        unsafe { f(self, &mut target, rate, min_angle) }
    }

    /// Vtable slot `rotates_conditionally` — rotates the actor toward `target`
    /// (a world position) at `rate`, clamped to `min_angle`.
    ///
    /// # Safety
    /// `target` must point to a readable `cVec3` valid for the duration of the call.
    #[inline(always)]
    pub unsafe fn rotate_conditionally(&mut self, target: *mut cVec3, rate: f32, min_angle: f32) {
        let f = self.vt().rotates_conditionally;
        // SAFETY: caller guarantees `target` points to a readable `cVec3`.
        unsafe { f(self, target, rate, min_angle) }
    }

    pub fn vfunc_0x3e0(&mut self) {
        let f = self.vt().fp_0x3e0;
        unsafe { transmute::<*mut (), unsafe extern "C" fn(*mut Self)>(f)(self) }
    }

    #[inline(always)]
    pub fn go_to_neutral_state(&mut self) {
        let f = self.vt().vGoToNeutralState;
        unsafe { f(self) }
    }

    #[inline(always)]
    /// Returns true if the pl0000 is controlled by the KBM / Controller and not an AI buddy
    pub fn is_player_controlled(&self) -> bool {
        unsafe { ((&(*self.vt)).vIsPlayerControlled)(self as *const _ as _) != 0 }
    }

    /// `cObj::get_ptr` vtable slot — returns the RTTI class-info pointer used by
    /// [`crate::bindings::funcgen::Funcs::DowncastListContains`] to test class
    /// membership.
    #[inline(always)]
    pub fn get_rtti_ptr(&mut self) -> *mut i64 {
        let f = self.vt().vGetDowncastList;
        unsafe {
            transmute::<Behavior_vGetDowncastList, extern "C" fn(&mut Self) -> *mut i64>(f)(self)
        }
    }
}
