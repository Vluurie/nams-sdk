//! `cObj`: what every object in the world is before it is anything specific.
//!
//! The class chain of an actor is `cModel` → `cObj` → `Behavior` → `BehaviorAppBase` → its type.
//! `cModel` is the model and its transform. `cObj` is the object layer above it: the identity the
//! world gives the object, what its layout entry made of it, and the link to its entity, which is
//! how the rest of the engine reaches it. The class descriptors hang off its vtable, so every
//! downcast to a more specific class starts here.

use nams_sdk_derive::with_unchecked;

use crate::AsCStrSafe;
use crate::bindings::Effect::ParticleSocket;
use crate::bindings::Hw::cVec3;
use crate::bindings::cModel::Behavior::BAB::Player::BehaviorStateFlags;
use crate::bindings::cModel::Behavior::EntityInfoExt;
use crate::bindings::cModel::Behavior::{Behavior, ParticleTargetInfo};
use crate::bindings::cModel::cModelWork::cMesh2InfoFlag;
use crate::bindings::funcgen::Funcs::{cObj_ApplyObjectParams, cObj_GetScaledFrametime};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    QueryBehaviorLayoutUserSlotBit, ToggleBehaviorLayoutUserSlotBit, cObj_EmitEffectSimple,
    Entity_GetAnimationManager, cObj_EmitParticle, cObj_EmitParticleAt, cObj_EmitParticleAtPos, cObj_GetEffectOwnerObjId,
    cObj_GetRoomId, cObj_HasEffectSst, cObj_IsHeavyOrBossEnemyObj, cObj_MarkSceneIdAsSaved,
    cObj_ReadSavedSceneFloatProperty, cObj_ReadSavedSceneIntProperty, cObj_RecordLayoutSaveBit,
    cObj_ReplaceSocketParticle, cObj_ReplaceSocketParticleWithTag, cObj_has_saved_id,
    cObj_lerp_turn_towards, eObj_IsAlwaysShowDamageNumberEnemy,
};
use crate::bindings::funcgen::Funcs::{
    cObj_ClearLayoutUserSlotBits, eObj_IsBgd, GetMetaParams_Dynamic, GetMetaParams_Static,
};
use crate::bindings::hap::MetaParamValues;
use crate::gameext::animations::AnimSlot;
use crate::gameext::entityhandleext;
use crate::gameext::threads::{CanPlay, Scene};
use crate::hooks::class_order_of_vtable;
use crate::{
    VTClass,
    bindings::{
        app::{EntityLayout, Enums::eObj},
        cModel::{
            Behavior::{Entity, cObj},
            Entity::EntityHandle,
            cModel,
        },
        func_ptr::{Behavior_vEmitSound, Behavior_vOnSpawn},
        funcgen::Funcs::{Entity_GetTimeScale, Entity_SetTimeScale},
    },
    CStrPtr, c_char, game_globals,
};
use std::any::TypeId;
use std::ffi::CString;
use std::{
    ffi::CStr,
    mem::{transmute, transmute_copy},
    ops::{Deref, DerefMut},
    ptr::{from_ref, with_exposed_provenance},
};

pub trait IscObjChild: VTClass + 'static {
    #[inline(always)]
    fn as_behavior(&self) -> &Behavior {
        unsafe { transmute_copy(&self) }
    }
    #[inline(always)]
    fn as_cobj(&self) -> &cObj {
        unsafe { transmute_copy(&self) }
    }

    #[inline(always)]
    fn as_behavior_mut(&mut self) -> &mut Behavior {
        unsafe { transmute_copy(&self) }
    }
    #[inline(always)]
    fn as_cobj_mut(&mut self) -> &mut cObj {
        unsafe { transmute_copy(&self) }
    }

    /// Whether a cast to `Self` has to go through the game's RTTI: only `Behavior` and `cObj`
    /// themselves are reachable without it.
    #[inline(always)]
    fn needs_downcast() -> bool {
        TypeId::of::<Self>() != TypeId::of::<Behavior>()
            && TypeId::of::<Self>() != TypeId::of::<cObj>()
    }

    /// `Some(self as E)` when this object's class is `E` or derives from it. `E` has to lie below
    /// `Self` in the class tree, or the call does not compile: `pl.downcast::<EmBase>()` is
    /// rejected, `behavior.downcast::<EmBase>()` is allowed.
    #[inline]
    fn downcast<E: IscObjChild>(&self) -> Option<&E> {
        const {
            assert!(
                derives_from(E::CLASS_ORDER, Self::CLASS_ORDER),
                "the target class does not derive from the receiver's class; cast from the common base instead"
            )
        };
        self.as_cobj().downcast::<E>()
    }

    /// Mutable [`IscObjChild::downcast`].
    #[inline]
    fn downcast_mut<E: IscObjChild>(&mut self) -> Option<&mut E> {
        const {
            assert!(
                derives_from(E::CLASS_ORDER, Self::CLASS_ORDER),
                "the target class does not derive from the receiver's class; cast from the common base instead"
            )
        };
        self.as_cobj_mut().downcast_mut::<E>()
    }
}

/// Whether `class` lies in `base`'s part of the class tree. Without a place for either, nothing is
/// known, and the answer is `true`.
pub const fn derives_from(class: Option<(u32, u32)>, base: Option<(u32, u32)>) -> bool {
    match (class, base) {
        (Some((first, _)), Some((base_first, base_last))) => {
            base_first <= first && first <= base_last
        }
        _ => true,
    }
}

impl IscObjChild for cObj {}

impl<T: VTClass + 'static> IscObjChild for T
where
    T: Deref,
    T::Target: IscObjChild,
{
}

impl cObj {
    /// Turns the yaw toward `target_angle_rad` by `rate` times the time scale of the remaining angle (at most all of it), but at most `max_step` times the time scale radians; with a full step and `max_step` of π or more it sets the yaw outright.
    #[allow(deprecated)]
    pub fn lerp_turn_towards(&mut self, target_angle_rad: f32, rate: f32, max_step: f32) {
        unsafe { cObj_lerp_turn_towards(self, target_angle_rad, rate, max_step) };
    }

    /// Applies a parsed `ObjectParam.bxm` blob to this object.
    pub fn apply_object_params(&mut self, object_param_bxm: *mut ()) {
        unsafe { cObj_ApplyObjectParams(self, object_param_bxm.cast()) };
    }

    /// Sets the 3D animation blend-space coordinates on blend slot `slot`, ignoring non-finite values.
    #[allow(deprecated)]
    pub fn set_anim_blend_point(&mut self, slot: u32, blend_x: f32, blend_y: f32, blend_z: f32) {
        if !(blend_x.is_finite() && blend_y.is_finite() && blend_z.is_finite()) {
            return;
        }
        if let Some(anim_slot) = AnimSlot::from_raw(slot as i32)
            && !self.entity_info.is_null()
            && let Some(am) = unsafe { Entity_GetAnimationManager(self.entity_info).as_mut() }
        {
            am.set_blend_point(anim_slot, blend_x, blend_y, blend_z);
        }
    }

    /// Whether the model may be shown, decided from the object's state flags alone.
    pub const fn is_model_visible(&self) -> bool {
        let state = self.flag_0x5c0;
        !state.contains(BehaviorStateFlags::IS_HIDDEN)
            && !state.contains(BehaviorStateFlags::IS_CULL_CHUNK_HIDDEN)
            && !state.contains(BehaviorStateFlags::IS_SUSPEND)
            && (!state.contains(BehaviorStateFlags::VISIBILITY_MANAGED)
                || state.contains(BehaviorStateFlags::VISIBILITY_SEAMLESS_MAP))
    }

    /// Pushes a visibility decision down to the mesh work and the model info.
    pub fn apply_model_visibility(&mut self, visible: bool) {
        if !self.modelInfoExt.m_bVisible.get() {
            return;
        }
        self.cMesh2Info
            .m_Flags
            .set_flag(cMesh2InfoFlag::SKINNING_ENABLED, visible);
        self.modelInfoExt.set_visibility(visible);
    }

    /// Sets or clears `IS_HIDDEN` and pushes the resulting visibility to the model.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.flag_0x5c0
            .set_flag(BehaviorStateFlags::IS_HIDDEN, hidden);
        let visible = self.is_model_visible();
        self.apply_model_visibility(visible);
    }

    /// Clears all 256 layout user slot bits.
    pub fn clear_layout_user_slot_bits(&mut self) {
        unsafe { cObj_ClearLayoutUserSlotBits(self) }
    }

    /// Entity record attached to this object, or the global fallback entry when detached.
    #[inline(always)]
    pub fn entity_or_default(&mut self) -> &mut Entity {
        if self.entity_info.is_null() {
            // SAFETY: fallback entry is initialized before scene objects run.
            unsafe { &mut *(&raw mut *game_globals().g_SceneTimeScaleInfo).cast::<Entity>() }
        } else {
            // SAFETY: null-checked above.
            unsafe { &mut *self.entity_info }
        }
    }

    /// Meta parameter table for this object's scene state identifier, if assigned.
    #[inline]
    pub fn meta_param_values(&mut self) -> Option<&mut MetaParamValues> {
        let id = self.scene_state_id;
        // SAFETY: both lookup functions handle invalid IDs by returning null.
        let ptr = if id < 0x80 {
            unsafe { GetMetaParams_Static(id) }
        } else {
            unsafe { GetMetaParams_Dynamic(id) }
        };
        unsafe { ptr.as_mut() }
    }

    /// gets local time scale or the global one as fallback
    pub fn get_time_scale(&self) -> f32 {
        unsafe {
            Entity_GetTimeScale({
                let ei = self.entity_info;
                if ei.is_null() {
                    game_globals().g_SceneTimeScaleInfo.as_ptr()
                } else {
                    &mut (*ei).ei as *mut *mut EntityInfoExt
                }
            })
        }
    }

    /// Sets the object's own time scale, the factor a hit stop sets too: 1 is normal speed and 0
    /// holds the object and every effect that runs on it. The time scale manager multiplies it
    /// with the object's base scale and its category every frame. An object without an entity
    /// info has no scale of its own and is left alone.
    pub fn set_time_scale(&mut self, scale: f32) {
        let ei = self.entity_info;
        if ei.is_null() {
            return;
        }
        unsafe { Entity_SetTimeScale(&mut (*ei).ei as *mut *mut EntityInfoExt, scale) }
    }

    /// returns [get_time_scale] * 0.016666668
    pub fn get_scaled_frametime(&self) -> f32 {
        unsafe { cObj_GetScaledFrametime(from_ref(self).cast_mut()) }
    }

    /// Plays core effect `effect_id` (an EstId of `core.eff`) on this object.
    pub fn emit_core_effect(&mut self, effect_id: i64) {
        let mut pti = ParticleTargetInfo::new();
        pti.assign_target(self.get_entity_mut(), 0xff);
        pti.emit_targeted(effect_id as i32);
    }

    /// Emits `effect_id` from this object's own effect bank using `info`, defaulting target 0 to this object when unset.
    #[allow(deprecated)]
    pub fn emit_particle(&mut self, effect_id: i32, info: &mut ParticleTargetInfo) {
        // SAFETY: `self` and `info` are live exclusive references valid for the emit call.
        unsafe { cObj_EmitParticle(self, effect_id, info) };
    }

    /// Fades out existing effects on `socket` and emits `effect_id` from this object's effect bank onto `socket`.
    #[allow(deprecated)]
    pub fn replace_socket_particle(&mut self, socket: &mut ParticleSocket, effect_id: i32) {
        // SAFETY: `self` and `socket` are live exclusive references valid for the call.
        unsafe { cObj_ReplaceSocketParticle(self, socket, effect_id) };
    }

    /// Emits `effect_no` from this object's effect bank at world `offset` using `info`.
    #[allow(deprecated)]
    pub fn emit_particle_at(
        &mut self,
        effect_no: i32,
        mut offset: cVec3,
        info: &mut ParticleTargetInfo,
    ) {
        unsafe { cObj_EmitParticleAt(self, effect_no, &mut offset, info) }
    }

    /// Emits `effect_no` from this object's effect bank at world `offset` with default target info.
    #[allow(deprecated)]
    pub fn emit_particle_at_pos(&mut self, effect_no: i32, mut offset: cVec3) {
        unsafe { cObj_EmitParticleAtPos(self, effect_no, &mut offset) }
    }

    /// Emits `effect_no` from this object's effect bank at its transform with default settings.
    #[allow(deprecated)]
    pub fn emit_effect_simple(&mut self, effect_no: i32) {
        unsafe { cObj_EmitEffectSimple(self, effect_no) }
    }

    /// Fades out existing effects on `socket` and emits effect `tag` tagged with `tag` onto `socket`.
    #[allow(deprecated)]
    pub fn replace_socket_particle_with_tag(&mut self, socket: &mut ParticleSocket, tag: i32) {
        unsafe { cObj_ReplaceSocketParticleWithTag(self, socket, tag) }
    }

    /// Whether this object's effect bank contains an effect entry matching `sst_id`.
    #[allow(deprecated)]
    pub fn has_effect_sst(&self, sst_id: i32) -> bool {
        unsafe { cObj_HasEffectSst(from_ref(self).cast_mut(), sst_id) }.get()
    }

    /// Object identifier whose effect archive owns particles emitted for this object.
    #[allow(deprecated)]
    pub fn effect_owner_obj_id(&self) -> eObj {
        unsafe { cObj_GetEffectOwnerObjId(from_ref(self).cast_mut()) }
    }

    /// Whether this object belongs to the heavy or boss enemy object set.
    #[allow(deprecated)]
    pub fn is_heavy_or_boss_enemy(&self) -> bool {
        unsafe { cObj_IsHeavyOrBossEnemyObj(from_ref(self).cast_mut()) }.get()
    }

    /// Room identifier resolved from this object's map grid cell.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn room_id(&self, _scene: &Scene<'_>) -> i32 {
        // SAFETY: `self` is a live `cObj` and `&Scene` excludes concurrent map phase changes.
        unsafe { cObj_GetRoomId(from_ref(self).cast_mut()) }
    }

    /// Reads a saved scene float property named `prop_name` for this object, or `None` when absent.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn read_saved_scene_float_property(
        &self,
        _token: &impl CanPlay,
        prop_name: &str,
    ) -> Option<f32> {
        let c_name = CString::new(prop_name).ok()?;
        let mut out = 0.0f32;
        // SAFETY: `self` is a live `cObj`, caller upholds the thread invariant, and `c_name` is NUL-terminated.
        let ok = unsafe {
            cObj_ReadSavedSceneFloatProperty(
                &mut out,
                from_ref(self).cast_mut(),
                c_name.as_cptr(),
            )
        };
        ok.then_some(out)
    }

    /// Reads a saved scene integer property named `path` for this object, or `None` when absent.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn read_saved_scene_int_property(
        &self,
        _token: &impl CanPlay,
        path: &CStr,
    ) -> Option<i32> {
        let mut out = 0i32;
        // SAFETY: `self` is a live `cObj`, caller upholds the thread invariant, and `path` is NUL-terminated.
        let ok = unsafe {
            cObj_ReadSavedSceneIntProperty(&mut out, from_ref(self).cast_mut(), path.as_cptr())
        };
        ok.then_some(out)
    }

    /// Whether this object's layout scene id is recorded in the saved layout scene id list.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn has_saved_scene_id(&self, _token: &impl CanPlay) -> bool {
        // SAFETY: `self` is a live `cObj` and caller upholds the thread invariant for reading saved layout ids.
        unsafe { cObj_has_saved_id(from_ref(self).cast_mut()) }
    }

    /// Marks this object's layout scene id as saved in the persistent scene id list.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn mark_scene_id_as_saved(&mut self, _token: &impl CanPlay) -> bool {
        // SAFETY: `self` is a live `cObj` and caller upholds the thread invariant; callee locks the save-bit mutex.
        unsafe { cObj_MarkSceneIdAsSaved(self) }
    }

    /// Records this object's layout save bit in the persistent layout scene id set.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn record_layout_save_bit(&mut self, _token: &impl CanPlay) -> bool {
        // SAFETY: `self` is a live `cObj` and caller upholds the thread invariant; callee locks the save-bit mutex.
        unsafe { cObj_RecordLayoutSaveBit(self) }
    }

    /// Sets or clears persistent layout user slot bit `slot` (`0..4`) on this object's layout entry.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn set_saved_layout_user_slot_bit(
        &mut self,
        _token: &impl CanPlay,
        slot: u32,
        value: bool,
    ) -> bool {
        // SAFETY: `self` is a live `cObj` and caller upholds the thread invariant; callee bounds-checks `slot`.
        unsafe { ToggleBehaviorLayoutUserSlotBit(self, slot, value) }
    }

    /// Whether persistent layout user slot bit `slot` (`0..4`) is set on this object's layout entry.
    #[with_unchecked]
    #[allow(deprecated)]
    pub fn query_saved_layout_user_slot_bit(&self, _token: &impl CanPlay, slot: i32) -> bool {
        // SAFETY: `self` is a live `cObj` and caller upholds the thread invariant; callee bounds-checks `slot`.
        unsafe { QueryBehaviorLayoutUserSlotBit(from_ref(self).cast_mut(), slot) }
    }

    /// Emits a sound on this player. `name` must be a null-terminated byte string (e.g. `b"pl0100_avoidance\0"`).
    /// returns the sound handle or 0
    pub fn emit_sound_simple(&self, name: impl AsCStrSafe) -> u32 {
        self.emit_sound(name, self, -1, u32::MAX, u32::MAX)
    }

    /// Emits a sound on this player. `name` must be a null-terminated byte string (e.g. `b"pl0100_avoidance\0"`).
    /// returns the sound handle or 0
    pub fn emit_sound(
        &self,
        name: impl AsCStrSafe,
        bab: &cObj,
        bone_idx: i32,
        sound_flags: u32,
        material_flags: u32,
    ) -> u32 {
        unsafe {
            transmute::<
                Behavior_vEmitSound,
                extern "C" fn(&cObj, *const i8, &cObj, i32, u32, u32) -> u32,
            >((&(*self.vt)).vEmitSound)(
                self,
                name.as_cstr(),
                bab,
                bone_idx,
                sound_flags,
                material_flags,
            )
        }
    }

    pub fn v_awake(&mut self) {
        unsafe {
            transmute::<Behavior_vOnSpawn, extern "C" fn(&cObj)>((&(*self.vt)).vOnSpawn)(self)
        }
    }

    /// `Some(self as E)` when this object's class is `E` or derives from it, decided by
    /// [`Self::is_a`]. On a receiver typed more precisely than `cObj` the trait method
    /// [`IscObjChild::downcast`] is picked instead and also checks at compile time that `E` lies
    /// below the receiver's class.
    #[inline]
    pub fn downcast<E: IscObjChild>(&self) -> Option<&E> {
        if !E::needs_downcast() {
            return Some(unsafe { transmute::<&cObj, &E>(self) });
        }
        if self.is_a::<E>() {
            Some(unsafe { transmute::<&cModel, &E>(self.deref()) })
        } else {
            None
        }
    }

    /// Whether this object's class is `E` or derives from it. Both classes' places in the
    /// inheritance tree are known: `E`'s at compile time, the object's from its vtable through the
    /// table [`resolve_bindings`](crate::hooks::resolve_bindings) built, so the test is two
    /// comparisons. An object on a vtable the bindings do not know falls back to walking the
    /// class descriptor chain.
    #[inline]
    pub fn is_a<E: IscObjChild>(&self) -> bool {
        if let Some((first, last)) = E::CLASS_ORDER {
            let vtable: usize = unsafe { *transmute_copy::<_, &usize>(&self) };
            if let Some(order) = class_order_of_vtable(vtable) {
                return first <= order && order <= last;
            }
        }
        self.is_instance_of(Self::class_node_of::<E>())
    }

    /// Class descriptor of a Rust-side class type, the target for [`Self::is_instance_of`].
    #[inline]
    pub fn class_node_of<E: IscObjChild>() -> *const *const () {
        unsafe {
            let get = *with_exposed_provenance::<unsafe extern "system" fn() -> *const *const ()>(
                E::vtable_address() + 0x18,
            );
            get()
        }
    }

    /// Class descriptor of this object's runtime class.
    #[inline]
    pub fn class_node(&self) -> *const *const () {
        unsafe {
            let vtable_ptr: usize = *transmute_copy::<_, &usize>(&self.deref());
            #[cfg(debug_assertions)]
            {
                if vtable_ptr == 0 || vtable_ptr == usize::MAX || vtable_ptr < 0x10000 {
                    return std::ptr::null();
                }
            }
            let get: usize = *((vtable_ptr + 0x18) as *const usize);
            #[cfg(debug_assertions)]
            {
                if get == 0 || get == usize::MAX || get < 0x10000 {
                    return std::ptr::null();
                }
            }
            transmute::<usize, unsafe extern "system" fn() -> *const *const ()>(get)()
        }
    }

    /// Whether this object's class is `target` or derives from it. Each class descriptor links
    /// to its parent, so this walks up the chain until it hits `target` or the root.
    #[inline]
    pub fn is_instance_of(&self, target: *const *const ()) -> bool {
        DowncastListContains_rewrite(self.class_node(), target)
    }

    ///Makes a [cObj] instance disappear instantly and without effects
    #[inline(always)]
    pub fn terminate(&mut self) {
        unsafe {
            crate::bindings::funcgen::Funcs::cObj_terminate(transmute_copy(&self));
        }
    }

    /// Whether [`terminate`](Self::terminate) already ran: the object waits to be removed and its
    /// animation manager is already freed, so it must not be updated again.
    #[inline]
    pub fn is_terminated(&self) -> bool {
        self.unload_flags & 2 != 0
    }

    ///Gets the [EntityHandle] of the [cObj]
    #[inline]
    pub const fn get_handle(&self) -> EntityHandle {
        unsafe {
            if let Some(s) = self.entity_info.as_mut() {
                s.handle
            } else {
                entityhandleext::new()
            }
        }
    }

    /// Returns the `Entity` of this `cObj`.
    #[inline]
    pub const fn get_entity(&self) -> &Entity {
        // SAFETY: `entity_info`, when non-null, points to this object's live `Entity`.
        unsafe { self.entity_info.as_ref() }.expect("cObj has null entity_info")
    }

    /// Returns a mutable reference to the `Entity` of this `cObj`.
    #[inline]
    pub fn get_entity_mut(&mut self) -> &mut Entity {
        // SAFETY: `entity_info`, when non-null, points to this object's live `Entity`.
        unsafe { self.entity_info.as_mut() }.expect("cObj has null entity_info")
    }

    /// Mutable [`Self::downcast`].
    #[inline]
    pub fn downcast_mut<E: IscObjChild>(&mut self) -> Option<&mut E> {
        if !E::needs_downcast() {
            return Some(unsafe { transmute::<&mut cObj, &mut E>(self) });
        }
        if self.is_a::<E>() {
            Some(unsafe { transmute::<&mut cModel, &mut E>(self.deref_mut()) })
        } else {
            None
        }
    }

    /// Paths of this object's `.dat` and `.dtt` below the data root, `None` for an id outside
    /// every category.
    pub const fn get_asset_paths(&self) -> Option<(ObjFilePath, ObjFilePath)> {
        match (self.objID.file_path(false), self.objID.file_path(true)) {
            (Some(dat), Some(dtt)) => Some((dat, dtt)),
            _ => None,
        }
    }

    /// The `EntityLayout` that spawned this object when it came from a layout (`scene_state_id >= 0x80`).
    pub fn entity_layout(&self) -> Option<&EntityLayout> {
        (self.scene_state_id >= 0x80)
            .then(|| EntityLayout::from_id(self.scene_state_id))
            .flatten()
    }

    /// Mutable [`EntityLayout`] when this object came from a layout (`scene_state_id >= 0x80`).
    pub fn entity_layout_mut(&mut self) -> Option<&mut EntityLayout> {
        (self.scene_state_id >= 0x80)
            .then(|| EntityLayout::from_id_mut(self.scene_state_id))
            .flatten()
    }
}

/// Object name prefixes, the id each one numbers from, and whether `OBJ_BASE_ARRAY` lists it;
/// the ones it does not list are added on top of it.
const OBJ_PREFIX_BASES: [(&str, u32, bool); 13] = [
    ("pl", 0x10000, true),
    ("em", 0x20000, true),
    ("wp", 0x30000, true),
    ("et", 0x40000, true),
    ("ef", 0x50000, true),
    ("es", 0x60000, true),
    ("it", 0x70000, true),
    ("db", 0x80000, false),
    ("sc", 0x90000, true),
    ("um", 0xa0000, true),
    ("bg", 0xc0000, true),
    ("bh", 0xe0000, true),
    ("ba", 0xf0000, true),
];
/// Mask selecting the prefix half of an object id.
const OBJ_PREFIX_MASK: u32 = 0xffff_0000;
/// Lowercase hexadecimal digits, as `%04x` writes them.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Path of an object's archive below the data root, `xx\xx0000.dat` or `.dtt`, kept with its
/// terminating nul so it can be handed on as a C string without copying.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ObjFilePath([u8; 14]);

impl ObjFilePath {
    /// The 13 path bytes followed by their nul.
    pub const fn as_bytes_with_nul(&self) -> &[u8; 14] {
        &self.0
    }

    /// The path as text, without the nul.
    pub fn as_str(&self) -> &str {
        // ASCII by construction: a prefix from `OBJ_PREFIX_BASES`, hex digits and the extension.
        unsafe { str::from_utf8_unchecked(&self.0[..13]) }
    }

    /// The path as a C string, without copying.
    pub fn as_c_str(&self) -> &CStr {
        unsafe { CStr::from_bytes_with_nul_unchecked(&self.0) }
    }
}

impl std::fmt::Display for ObjFilePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::fmt::Debug for ObjFilePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Value of one hexadecimal digit, `None` for anything else.
const fn hex_digit(byte: u8) -> Option<u32> {
    Some(match byte {
        b'0' => 0,
        b'1' => 1,
        b'2' => 2,
        b'3' => 3,
        b'4' => 4,
        b'5' => 5,
        b'6' => 6,
        b'7' => 7,
        b'8' => 8,
        b'9' => 9,
        b'a' | b'A' => 0xa,
        b'b' | b'B' => 0xb,
        b'c' | b'C' => 0xc,
        b'd' | b'D' => 0xd,
        b'e' | b'E' => 0xe,
        b'f' | b'F' => 0xf,
        _ => return None,
    })
}

/// Id base of a two-letter prefix, matched without regard to case.
const fn prefix_base(prefix: [u8; 2]) -> Option<u32> {
    let mut index = 0;
    while index < OBJ_PREFIX_BASES.len() {
        let (name, base, _) = OBJ_PREFIX_BASES[index];
        let name = name.as_bytes();
        if name[0].eq_ignore_ascii_case(&prefix[0]) && name[1].eq_ignore_ascii_case(&prefix[1]) {
            return Some(base);
        }
        index += 1;
    }
    None
}

/// Object an six-character name stands for: a two-letter prefix matched without regard to case,
/// then four hexadecimal digits added to that prefix's id base.
const fn object_name_to_id(name: [u8; 6]) -> eObj {
    let Some(base) = prefix_base([name[0], name[1]]) else {
        return eObj::OBJ_INVALID;
    };
    let (Some(high), Some(upper), Some(lower), Some(low)) = (
        hex_digit(name[2]),
        hex_digit(name[3]),
        hex_digit(name[4]),
        hex_digit(name[5]),
    ) else {
        return eObj::OBJ_INVALID;
    };
    let suffix = high * 0x1000 + upper * 0x100 + lower * 0x10 + low;
    unsafe { eObj::from_repr(base + suffix) }
}

impl eObj {
    /// Object the first six characters of `name` stand for. Whatever follows belongs to the
    /// caller, as in a layout element's `bga200_r120_m000_`.
    pub const fn from_object_name(name: &str) -> eObj {
        let name = name.as_bytes();
        if name.len() < 6 {
            return eObj::OBJ_INVALID;
        }
        object_name_to_id([name[0], name[1], name[2], name[3], name[4], name[5]])
    }

    /// [`Self::from_object_name`] over a fixed name buffer, such as a layout element's.
    pub const fn from_object_name_buffer(name: &[c_char]) -> eObj {
        if name.len() < 6 {
            return eObj::OBJ_INVALID;
        }
        object_name_to_id([
            name[0].cast_unsigned(),
            name[1].cast_unsigned(),
            name[2].cast_unsigned(),
            name[3].cast_unsigned(),
            name[4].cast_unsigned(),
            name[5].cast_unsigned(),
        ])
    }

    /// Whether this is a `bgd` object, the background class that carries layout instances.
    pub fn is_bgd(self) -> bool {
        unsafe { eObj_IsBgd(self).get() }
    }

    /// Whether this is a `pl` (player character) object id (`(raw & 0xf0000) == 0x10000`).
    pub const fn is_pl(self) -> bool {
        (self.to_repr() & 0xf0000) == 0x10000
    }

    /// Whether this object id always displays floating damage numbers regardless of distance.
    #[allow(deprecated)]
    pub fn always_shows_damage_numbers(self) -> bool {
        // SAFETY: reads only `self` and global state flags.
        unsafe { eObj_IsAlwaysShowDamageNumberEnemy(self) }.get()
    }

    /// Two-letter name prefix of this object's category, `None` for an id outside every category.
    pub const fn prefix(self) -> Option<&'static str> {
        let category = self.to_repr() & OBJ_PREFIX_MASK;
        let mut index = 0;
        while index < OBJ_PREFIX_BASES.len() {
            let (prefix, base, _) = OBJ_PREFIX_BASES[index];
            if base == category {
                return Some(prefix);
            }
            index += 1;
        }
        None
    }

    /// Whether this object's category is one added outside the built-in object categories.
    pub const fn is_added_category(self) -> bool {
        let category = self.to_repr() & OBJ_PREFIX_MASK;
        let mut index = 0;
        while index < OBJ_PREFIX_BASES.len() {
            let (_, base, vanilla) = OBJ_PREFIX_BASES[index];
            if base == category {
                return !vanilla;
            }
            index += 1;
        }
        false
    }

    /// Object `suffix` of the category named by the two-letter `prefix`, matched without regard
    /// to case, as a layout prefix entry names it.
    pub const fn from_prefix(prefix: [u8; 2], suffix: u16) -> eObj {
        match prefix_base(prefix) {
            Some(base) => unsafe { eObj::from_repr(base + suffix as u32) },
            None => eObj::OBJ_INVALID,
        }
    }

    /// Six-character name of this object, `xx0000`, followed by a nul; `None` for an id outside
    /// every category.
    pub const fn name_bytes(self) -> Option<[u8; 7]> {
        let Some(prefix) = self.prefix() else {
            return None;
        };
        let prefix = prefix.as_bytes();
        let raw = self.to_repr();
        Some([
            prefix[0],
            prefix[1],
            HEX_DIGITS[(raw >> 12 & 0xf) as usize],
            HEX_DIGITS[(raw >> 8 & 0xf) as usize],
            HEX_DIGITS[(raw >> 4 & 0xf) as usize],
            HEX_DIGITS[(raw & 0xf) as usize],
            0,
        ])
    }

    /// Path of this object's `.dat`, or with `dtt` its `.dtt`, below the data root.
    pub const fn file_path(self, dtt: bool) -> Option<ObjFilePath> {
        let Some(name) = self.name_bytes() else {
            return None;
        };
        Some(ObjFilePath([
            name[0],
            name[1],
            b'\\',
            name[0],
            name[1],
            name[2],
            name[3],
            name[4],
            name[5],
            b'.',
            b'd',
            if dtt { b't' } else { b'a' },
            b't',
            0,
        ]))
    }

    /// Six-character name of this object, `xx0000` with lowercase hex digits; the prefix reads `??` for an id outside every category.
    pub fn to_name(self) -> String {
        let raw = u32::from(self);
        let prefix = self.prefix().unwrap_or("??");

        format!("{prefix}{:04x}", raw & !OBJ_PREFIX_MASK)
    }

    /// The object id a six-character name `xx0000` stands for, the prefix in any case; `None` for another length, an unknown prefix or a character that is no hex digit.
    pub const fn from_name(name: &str) -> Option<eObj> {
        if name.len() != 6 {
            return None;
        }

        let obj_id = Self::from_object_name(name);
        if obj_id.to_repr() == eObj::OBJ_INVALID.to_repr() {
            None
        } else {
            Some(obj_id)
        }
    }
}

#[inline]
fn DowncastListContains_rewrite(mut param_1: *const *const (), param_2: *const *const ()) -> bool {
    loop {
        if param_1.is_null() {
            return false;
        }
        if param_2 == param_1 {
            break;
        }

        // SAFETY: `param_1` is non-null and points to the next entry in the class descriptor chain.
        param_1 = unsafe { (*param_1).cast::<*const ()>() };
    }
    true
}
