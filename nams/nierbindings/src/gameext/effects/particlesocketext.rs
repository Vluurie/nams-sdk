//! Particle sockets: what holds a running effect.
//!
//! A running effect is attached to a socket, whether it plays on an object, on one of its bones or
//! free in the world. Whoever emits provides the socket; the pod carries one for its flashlight.
//! The socket keeps the effect's controller, and behind the controller the particles that are
//! alive; through it the owner knows whether the effect still runs, fades it out or stops it.
//!
//! # The asset
//!
//! An effect is an `.est` file: a list of records, one per emitter. A record says how long the
//! emitter lives and what it hangs off, the target, one of its bones or world space. Effects live
//! in `.eff` containers, one per object and one per room, each effect under a number, and
//! `effect/core.eff` holds the core effects that anyone may use. The flashlight is core effect 85,
//! the file `085.est` in that container.
//!
//! # Example
//!
//! When the flashlight is switched, the pod stops what its socket holds and emits the new light
//! into the same socket. From then on the socket says whether the light is on:
//!
//! ```ignore
//! pod.flashlight_fx_socket.fade_out();
//! let mut target = ParticleTargetInfo::for_socket(pod.entity_info, &mut pod.flashlight_fx_socket);
//! target.emit(eObj::new_unchecked(0x7c0000), EParticle::new_unchecked(0x55));
//!
//! pod.flashlight_fx_socket.is_active()
//! ```

use std::mem::transmute;
use std::ptr::from_ref;

use nams_sdk_derive::with_unchecked;

use crate::bindings::Effect::ParticleSocket;
use crate::bindings::Effect::{
    ControllerBase, EspEmitFlags, EspPartFlags0, EspStateFlags, cEspBase,
};
use crate::bindings::Math::cVec4;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Effect_ControllerBase_AddEffect, Effect_ControllerBase_DestroyAllEffects,
    EspManager_KillAllSubScreenEffects, ParticleSocket_CreateController,
    ParticleSocket_DestroyAllEffects, ParticleSocket_DestroyEffects,
    ParticleSocket_DestroyEffectsByTag, ParticleSocket_FadeOutEffects,
    ParticleSocket_FadeOutTagged, ParticleSocket_GetEffectCount, ParticleSocket_HasTaggedEffect,
    ParticleSocket_IsActive, ParticleSocket_ResetController, ParticleSocket_SetColor,
    ParticleSocket_detach_or_stop_maybe, ParticleSocket_dtor,
};
use crate::gameext::threads::Scene;

/// Starts the fade-out of every effect on `socket` and detaches nothing: each effect waits `delay`, then fades over `length`, both counted down once per effect update; with `flag` 0 an effect that sets its own vanish times keeps those and effects marked to ignore fades are skipped.
///
/// # Safety
/// `socket` must point to a valid, live [`ParticleSocket`] (or a compatible layout starting with one) safe to mutate for the call.
pub unsafe fn particle_socket_fade_out<T>(socket: *mut T, length: f32, delay: f32, flag: u32) {
    #[allow(deprecated)]
    let f: unsafe extern "C" fn(*mut T, f32, f32, u32) =
        unsafe { transmute(*ParticleSocket_detach_or_stop_maybe) };
    unsafe { f(socket, length, delay, flag) };
}

/// Starts the fade-out of every effect on `socket`, as [`particle_socket_fade_out`] does; `fade_in` is the fade length and `fade_out` the delay before it.
///
/// # Safety
/// `socket` must point to a valid, live [`ParticleSocket`] (or a compatible layout starting with one) safe to mutate for the call.
#[deprecated(note = "nothing is detached: use particle_socket_fade_out(socket, length, delay, flag)")]
pub unsafe fn particle_socket_detach_and_stop<T>(
    socket: *mut T,
    fade_in: f32,
    fade_out: f32,
    flag: u32,
) {
    unsafe { particle_socket_fade_out(socket, fade_in, fade_out, flag) };
}

impl ParticleSocket {
    /// Starts the fade-out of every effect on this socket with no delay and no fade length, and detaches nothing: an effect that sets its own vanish times fades by those, and effects marked to ignore fades are skipped.
    #[inline]
    pub fn fade_out(&mut self) {
        unsafe { particle_socket_fade_out(self as *mut Self, 0.0, 0.0, 0) };
    }

    /// Starts the fade-out of every effect on this socket and detaches nothing: each effect waits `delay`, then fades over `length`, both counted down once per effect update; with `flag` 0 an effect that sets its own vanish times keeps those and effects marked to ignore fades are skipped.
    #[inline]
    pub fn fade_out_with(&mut self, length: f32, delay: f32, flag: i32) {
        unsafe { particle_socket_fade_out(self as *mut Self, length, delay, flag as u32) };
    }

    /// Starts the fade-out of every effect on this socket, as [`Self::fade_out`] does.
    #[deprecated(note = "nothing is detached: use fade_out()")]
    #[inline]
    pub fn detach_and_stop(&mut self) {
        self.fade_out();
    }

    /// Starts the fade-out of every effect on this socket, as [`Self::fade_out_with`] does; `fade_in` is the fade length and `fade_out` the delay before it.
    #[deprecated(note = "nothing is detached: use fade_out_with(length, delay, flag)")]
    #[inline]
    pub fn detach_and_stop_with(&mut self, fade_in: f32, fade_out: f32, flag: i32) {
        self.fade_out_with(fade_in, fade_out, flag);
    }

    /// True when the socket has a controller with at least one effect on its list.
    #[inline]
    pub fn is_active(&self) -> bool {
        unsafe { ParticleSocket_IsActive(from_ref(self).cast_mut()).get() }
    }

    /// Starts the fade-out of the effects on this socket: each waits `delay`, then fades over `duration`, both counted down once per effect update; an effect that sets its own vanish times keeps those, and effects marked to ignore fades are skipped.
    #[inline]
    pub fn fade_out_effects(&mut self, duration: f32, delay: f32) {
        unsafe { ParticleSocket_FadeOutEffects(self, duration, delay) }
    }

    /// Immediately kills and unlinks every non-persistent effect attached to this socket.
    #[inline]
    #[allow(deprecated)]
    pub fn destroy_effects(&mut self) {
        // SAFETY: `self` is a live `ParticleSocket`, exclusively borrowed for the call.
        unsafe { ParticleSocket_DestroyEffects(self) };
    }

    /// Immediately kills and unlinks non-persistent effects on this socket carrying `tag`.
    #[inline]
    #[allow(deprecated)]
    pub fn destroy_effects_by_tag(&mut self, tag: i32) {
        // SAFETY: `self` is a live `ParticleSocket`, exclusively borrowed for the call.
        unsafe { ParticleSocket_DestroyEffectsByTag(self, tag) };
    }

    /// Whether this socket has any active effect carrying `tag`.
    #[inline]
    #[allow(deprecated)]
    pub fn has_tagged_effect(&self, tag: i32) -> bool {
        // SAFETY: `self` is a live `ParticleSocket` and the callee locks and only reads its effect list.
        unsafe { ParticleSocket_HasTaggedEffect(from_ref(self).cast_mut(), tag) }.get()
    }

    /// Starts fading out effects on this socket carrying `tag` over `length` after `delay`.
    #[inline]
    #[allow(deprecated)]
    pub fn fade_out_tagged(&mut self, tag: i32, length: f32, delay: f32) {
        // SAFETY: `self` is a live `ParticleSocket`, exclusively borrowed for the call.
        unsafe { ParticleSocket_FadeOutTagged(self, tag, length, delay) };
    }

    /// Tints the socket's effects: where they are drawn their colour and alpha are multiplied by `color` (RGBA, 1.0 keeps a channel); does nothing while the socket has no controller.
    #[inline]
    pub fn set_color(&mut self, color: cVec4) {
        #[allow(deprecated)]
        unsafe {
            ParticleSocket_SetColor(self, color.x, color.y, color.z, color.w)
        }
    }

    /// The controller of this socket, once the first emit into it created one.
    pub fn controller_mut(&mut self) -> Option<&mut ControllerBase> {
        // SAFETY: the engine sets the controller on the first emit and clears it only in the
        // socket's dtor; until then it lives in the engine's controller pool.
        unsafe { self.controller.as_mut() }
            .map(|controller| &mut controller.base)
            .filter(|controller| controller.initialized != 0)
    }

    /// Destroys and unlinks every effect attached to this socket, including persistent effects.
    #[inline]
    #[allow(deprecated)]
    pub fn destroy_all_effects(&mut self) {
        unsafe { ParticleSocket_DestroyAllEffects(self) };
    }

    /// Resets this socket's effect controller when one is attached.
    #[inline]
    #[allow(deprecated)]
    pub fn reset_controller(&mut self) {
        unsafe { ParticleSocket_ResetController(self) };
    }

    /// Allocates and initializes an effect controller for this socket from the controller pool when none exists yet.
    #[inline]
    #[allow(deprecated)]
    pub fn create_controller(&mut self) -> bool {
        unsafe { ParticleSocket_CreateController(self) }.get()
    }

    /// Number of active effects currently attached to this socket, or zero without a controller.
    #[inline]
    #[allow(deprecated)]
    pub fn effect_count(&self) -> i32 {
        // SAFETY: `self` is a live `ParticleSocket` and the callee only reads its controller pointer and count.
        unsafe { ParticleSocket_GetEffectCount(from_ref(self).cast_mut()) }
    }

    /// Releases this socket's effect controller back to the pool and clears its handle.
    #[inline]
    #[allow(deprecated)]
    pub fn destroy(&mut self) {
        unsafe { ParticleSocket_dtor(self) };
    }
}

/// Immediately kills all active effects owned by the sub-screen effect manager.
#[with_unchecked]
#[allow(deprecated)]
pub fn kill_all_subscreen_effects(_scene: &mut Scene<'_>) {
    // SAFETY: caller upholds the scene-thread invariant for mutating the sub-screen effect manager.
    unsafe { EspManager_KillAllSubScreenEffects() };
}

impl ControllerBase {
    #[inline]
    pub fn destroy(&mut self) {
        #[allow(deprecated)]
        unsafe {
            Effect_ControllerBase_DestroyAllEffects(self)
        }
    }

    /// Puts `esp` at the head of this controller's effect list under the list's lock and counts it; it is not taken off a list it is already on.
    #[inline]
    pub fn add_to_effect_chain(&mut self, esp: &mut cEspBase) {
        #[allow(deprecated)]
        unsafe {
            Effect_ControllerBase_AddEffect(self, esp)
        }
    }

    /// Runs `f` on every effect on this controller's list, head first, with the list's lock held.
    pub fn for_each_effect(&mut self, mut f: impl FnMut(&mut cEspBase)) {
        self.lock.enter();
        let mut next = self.effects;
        // SAFETY: while the lock is held the list holds live effects of the esp manager.
        while let Some(effect) = unsafe { next.as_mut() } {
            next = effect.next_effect;
            f(effect);
        }
        self.lock.leave();
    }
}

impl cEspBase {
    #[inline]
    pub fn vFree(&mut self, mode: u64) {
        unsafe {
            ((*self.vt).vFree)(self, mode as u32);
        }
    }

    #[inline]
    pub fn vOnDestroy(&mut self) {
        unsafe { ((*self.vt).vOnKill)(self) }
    }

    #[inline]
    pub fn vRender(&mut self) {
        unsafe { ((*self.vt).vRender)(self) }
    }

    #[inline]
    pub fn vTick(&mut self) {
        unsafe { ((*self.vt).vTick)(self) }
    }

    /// Leaves this effect to the esp manager to kill: it runs the kill on its next tick and frees the effect afterwards. Unlike
    /// [`Self::vOnDestroy`] it does not race with the frame being drawn.
    pub fn mark_killed(&mut self) {
        self.state_flags |= EspStateFlags::KILL;
    }

    /// Whether this effect lives on when its controller is destroyed.
    pub fn outlives_controller(&self) -> bool {
        self.part_flags0.contains(EspPartFlags0::OUTLIVES_CONTROLLER)
    }

    /// Whether this is an emitter that keeps emitting through a fade.
    pub fn ignores_fade(&self) -> bool {
        self.emit_flags.contains(EspEmitFlags::EMITTER_IGNORES_FADE)
            && self.state_flags.contains(EspStateFlags::EMITTER)
    }
}
