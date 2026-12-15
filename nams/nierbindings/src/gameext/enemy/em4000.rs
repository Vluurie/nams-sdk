//! Em4000 boss and core read/write views.
#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::GameGlobals;
use crate::bindings::app::Enums::AnimationState;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::EmBase::{
    Em4000, Em4000Core, Em4000CoreSubcore, Em4000Gun,
};
use crate::bindings::cModel::Entity::EntityHandle;
use crate::gameext::HashedStr;
use crate::gameext::threads::Scene;

/// Read view of a live `Em4000` boss, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct Em4000Ref<'t> {
    ptr: NonNull<Em4000>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> Em4000Ref<'t> {
    /// Resolves `handle` to a read view when it points to a live `Em4000`.
    pub fn from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self> {
        let boss = handle.behavior::<Em4000>(scene)?;
        Some(Self {
            ptr: NonNull::from(boss),
            _token: PhantomData,
        })
    }

    /// Live entity handle of this boss, if bound to an entity record.
    pub fn entity_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `Em4000` for `'t`.
        let entity = unsafe { (&*self.ptr.as_ptr()).entity_info };
        if entity.is_null() {
            return None;
        }
        // SAFETY: `entity` is non-null and lives while the behavior is alive for `'t`.
        let handle = unsafe { (*entity).handle };
        handle.is_some().then_some(handle)
    }

    /// Current health of this boss.
    pub fn health(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).get_health() }
    }

    /// Non-zero entity handles of attached cores.
    pub fn core_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the core handle array unchanged for `'t`.
        let handles: &'t [EntityHandle; 5] = unsafe { &(*self.ptr.as_ptr()).core_handles };
        handles.iter().copied().filter(|handle| handle.is_some())
    }

    /// Read views of live cores attached to this boss.
    pub fn cores(self) -> impl Iterator<Item = Em4000CoreRef<'t>> {
        self.core_handles().filter_map(|handle| {
            let core = handle.get_behavior::<Em4000Core>()?;
            Some(Em4000CoreRef {
                ptr: NonNull::from(core),
                _token: PhantomData,
            })
        })
    }

    /// Whether the intercept artillery is currently aligned with the mouth weak point.
    pub fn is_artillery_aimed_at_mouth(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000` for `'t`.
        unsafe { (*self.ptr.as_ptr()).artillery_aimed_at_mouth != 0 }
    }

    /// Entity handle of the active scripted shooting laser, if bound.
    pub fn laser_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `Em4000` for `'t`.
        let handle = unsafe { (*self.ptr.as_ptr()).handle_hap_shooting_laser };
        handle.is_some().then_some(handle)
    }
}

/// Write view of a live `Em4000` boss, valid while the `Scene` token is borrowed exclusively.
pub struct Em4000Mut<'t> {
    inner: Em4000Ref<'t>,
}

impl<'t> Em4000Mut<'t> {
    /// Resolves `handle` to a write view when it points to a live `Em4000`.
    pub fn from_handle(scene: &'t mut Scene<'_>, handle: EntityHandle) -> Option<Self> {
        Em4000Ref::from_handle(&*scene, handle).map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> Em4000Ref<'_> {
        self.inner
    }

    /// Sends a named state signal to this boss behavior.
    pub fn signal(&mut self, name: &str) {
        let _interned = HashedStr::new(name);
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `Em4000`.
        unsafe {
            self.inner.ptr.as_mut().signal(name);
        }
    }
}

/// Read view of a single subcore entry on an `Em4000Core`, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct Em4000SubcoreRef<'t> {
    ptr: NonNull<Em4000CoreSubcore>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> Em4000SubcoreRef<'t> {
    /// Subcore slot index.
    pub fn index(self) -> i32 {
        // SAFETY: `self.ptr` points to a live subcore entry for `'t`.
        unsafe { (*self.ptr.as_ptr()).index }
    }

    /// Attachment bone number for this subcore.
    pub fn bone_no(self) -> i32 {
        // SAFETY: `self.ptr` points to a live subcore entry for `'t`.
        unsafe { (*self.ptr.as_ptr()).bone_no }
    }

    /// Remaining hit points on this subcore.
    pub fn hp(self) -> i32 {
        // SAFETY: `self.ptr` points to a live subcore entry for `'t`.
        unsafe { (*self.ptr.as_ptr()).hp }
    }

    /// Raw broken state counter on this subcore.
    pub fn broken_state(self) -> i32 {
        // SAFETY: `self.ptr` points to a live subcore entry for `'t`.
        unsafe { (*self.ptr.as_ptr()).broken_state }
    }

    /// Whether this subcore has been broken.
    pub fn is_broken(self) -> bool {
        self.hp() <= 0 || self.broken_state() != 0
    }
}

/// Read view of a live `Em4000Core`, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct Em4000CoreRef<'t> {
    ptr: NonNull<Em4000Core>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> Em4000CoreRef<'t> {
    /// Resolves `handle` to a read view when it points to a live `Em4000Core`.
    pub fn from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self> {
        let core = handle.behavior::<Em4000Core>(scene)?;
        Some(Self {
            ptr: NonNull::from(core),
            _token: PhantomData,
        })
    }

    /// Live entity handle of this core, if bound to an entity record.
    pub fn entity_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        let entity = unsafe { (&*self.ptr.as_ptr()).entity_info };
        if entity.is_null() {
            return None;
        }
        // SAFETY: `entity` is non-null and lives while the behavior is alive for `'t`.
        let handle = unsafe { (*entity).handle };
        handle.is_some().then_some(handle)
    }

    /// Entity handle of the owning `Em4000` boss, if bound.
    pub fn parent_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        let handle = unsafe { (&*self.ptr.as_ptr()).parent_em4000 };
        handle.is_some().then_some(handle)
    }

    /// Read view of the owning `Em4000` boss, if live.
    pub fn parent(self) -> Option<Em4000Ref<'t>> {
        let boss = self.parent_handle()?.get_behavior::<Em4000>()?;
        Some(Em4000Ref {
            ptr: NonNull::from(boss),
            _token: PhantomData,
        })
    }

    /// Attachment bone number on the parent boss.
    pub fn attach_bone_no(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).attach_bone_no }
    }

    /// Remaining hit points on the central core.
    pub fn main_core_hp(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).main_core_hp }
    }

    /// Combined positive hit points of the main core and all subcores.
    pub fn total_hp(self) -> i32 {
        let sub_sum: i32 = self
            .subcores()
            .fold(0i32, |acc, sub| acc.saturating_add(sub.hp().max(0)));
        self.main_core_hp().max(0).saturating_add(sub_sum)
    }

    /// Whether all subcores protecting the central core have been broken.
    pub fn subcores_broken(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).subcores_broken != 0 }
    }

    /// Number of active subcores currently guarding the central core.
    pub fn active_subcore_count(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).active_subcore_count }
    }

    /// Read view of subcore `index` (`0..4`).
    pub fn subcore(self, index: usize) -> Option<Em4000SubcoreRef<'t>> {
        // SAFETY: the token keeps the subcore array unchanged for `'t`.
        let sub = unsafe { (*self.ptr.as_ptr()).subcores.get(index)? };
        Some(Em4000SubcoreRef {
            ptr: NonNull::from(sub),
            _token: PhantomData,
        })
    }

    /// Read views of all four subcore slots on this core.
    pub fn subcores(self) -> impl Iterator<Item = Em4000SubcoreRef<'t>> {
        // SAFETY: the token keeps the subcore array unchanged for `'t`.
        let slice: &'t [Em4000CoreSubcore; 4] = unsafe { &(*self.ptr.as_ptr()).subcores };
        slice.iter().map(|sub| Em4000SubcoreRef {
            ptr: NonNull::from(sub),
            _token: PhantomData,
        })
    }

    /// Non-zero entity handles of defender units spawned by this core.
    pub fn defender_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the defender handle array unchanged for `'t`.
        let handles: &'t [EntityHandle; 5] = unsafe { &(*self.ptr.as_ptr()).defender_handles };
        handles.iter().copied().filter(|handle| handle.is_some())
    }

    /// Current attack pattern index on this core.
    pub fn pattern_index(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).pattern_index }
    }

    /// Remaining teardown countdown frames after core destruction begins.
    pub fn death_timer(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).death_timer }
    }

    /// Whether battle mode is active on this core.
    pub fn is_battle_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).battle_active != 0 }
    }

    /// Whether destruction teardown has completed on this core.
    pub fn is_destroyed(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).core_destroyed != 0 }
    }

    /// Whether the controlled player is actively engaged with this core.
    pub fn is_engaged_by_player(self) -> bool {
        let Some(core_handle) = self.entity_handle() else {
            return false;
        };
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `self` holds a shared `Scene` borrow for `'t`.
        let player_handle = unsafe { *(*GameGlobals::ptr()).DAT_handle_controlled_player.as_ptr() };
        let Some(player) = player_handle.get_behavior::<Pl0000>() else {
            return false;
        };
        (player.shmup_em4000_core_engaged.get() && player.shmup_em4000_core_handle == core_handle)
            || (player.flight_em4000_core_battle_active.get()
                && player.flight_em4000_core_handle == core_handle)
    }

    /// Whether this core is active, undestroyed, and currently engaged by the controlled player.
    pub fn is_defeatable(self) -> bool {
        self.is_battle_active()
            && !self.is_destroyed()
            && self.main_core_hp() > 0
            && self.is_engaged_by_player()
    }

    /// Whether this core's EMP barrier is currently active.
    pub fn is_emp_barrier_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).emp_barrier_active.get() }
    }

    /// Remaining fade timer on this core's EMP barrier.
    pub fn emp_barrier_fade_timer(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).emp_barrier_fade_timer }
    }

    /// Whether aim tracking toward the player is currently active on this core.
    pub fn is_aim_tracking_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).aim_tracking_active.get() }
    }

    /// Whether the boss health gauge is currently shown for this core.
    pub fn is_hp_gauge_shown(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).hp_gauge_shown.get() }
    }

    /// Level copied from the owning `Em4000` boss.
    pub fn parent_level(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).parent_level }
    }

    /// Remaining shots queued in the current volley on this core.
    pub fn volley_shots_remaining(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).volley_shots_remaining }
    }

    /// Active subcore quadrant index on this core.
    pub fn active_subcore_quadrant(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (*self.ptr.as_ptr()).active_subcore_quadrant }
    }

    /// Whether the target is currently inside this core's weapon firing cone.
    pub fn is_target_in_firing_cone(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).target_in_firing_cone.get() }
    }

    /// Firing range radius configured on this core weapon.
    pub fn firing_range_radius(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).firing_range_radius }
    }

    /// Whether forced firing is active on this core weapon.
    pub fn is_force_fire_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).force_fire_active.get() }
    }

    /// Remaining attack cooldown timer on this core weapon.
    pub fn attack_cooldown_timer(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `Em4000Core` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).attack_cooldown_timer }
    }
}

/// Read view of a live `Em4000Gun`, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct Em4000GunRef<'t> {
    ptr: NonNull<Em4000Gun>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> Em4000GunRef<'t> {
    /// Resolves `handle` to a read view when it points to a live `Em4000Gun`.
    pub fn from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self> {
        let gun = handle.behavior::<Em4000Gun>(scene)?;
        Some(Self {
            ptr: NonNull::from(gun),
            _token: PhantomData,
        })
    }

    /// Live entity handle of this gun, if bound to an entity record.
    pub fn entity_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        let entity = unsafe { (&*self.ptr.as_ptr()).entity_info };
        if entity.is_null() {
            return None;
        }
        // SAFETY: `entity` is non-null and lives while the behavior is alive for `'t`.
        let handle = unsafe { (*entity).handle };
        handle.is_some().then_some(handle)
    }

    /// Entity handle of the owning `Em4000` boss, if bound.
    pub fn parent_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        let handle = unsafe { (&*self.ptr.as_ptr()).parent_em4000 };
        handle.is_some().then_some(handle)
    }

    /// Read view of the owning `Em4000` boss, if live.
    pub fn parent(self) -> Option<Em4000Ref<'t>> {
        let boss = self.parent_handle()?.get_behavior::<Em4000>()?;
        Some(Em4000Ref {
            ptr: NonNull::from(boss),
            _token: PhantomData,
        })
    }

    /// Attachment bone number on the parent boss.
    pub fn attach_bone_no(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).attach_bone_no }
    }

    /// Turret variant identifier configured on this gun.
    pub fn gun_variant(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (*self.ptr.as_ptr()).gun_variant }
    }

    /// Remaining hit points on this gun turret.
    pub fn hp(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (*self.ptr.as_ptr()).gun_hp }
    }

    /// Number of shots fired in the current volley on this gun.
    pub fn shots_fired_count(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (*self.ptr.as_ptr()).shots_fired_count }
    }

    /// Whether aim tracking toward the player is active on this gun.
    pub fn is_aim_tracking_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (*self.ptr.as_ptr()).aim_tracking_active.get() }
    }

    /// Whether the target is currently inside this gun's firing cone.
    pub fn is_target_in_firing_cone(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).target_in_firing_cone.get() }
    }

    /// Firing range radius configured on this gun.
    pub fn firing_range_radius(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).firing_range_radius }
    }

    /// Whether forced firing is active on this gun.
    pub fn is_force_fire_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).force_fire_active.get() }
    }

    /// Remaining attack cooldown timer on this gun.
    pub fn attack_cooldown_timer(self) -> f32 {
        // SAFETY: `self.ptr` points to a live `Em4000Gun` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).attack_cooldown_timer }
    }

    /// Non-zero entity handles of sub-entities bound to this gun.
    pub fn sub_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the sub-handle array unchanged for `'t`.
        let handles: &'t [EntityHandle; 4] = unsafe { &(*self.ptr.as_ptr()).sub_handles };
        handles.iter().copied().filter(|handle| handle.is_some())
    }
}

/// Write view of a live `Em4000Core`, valid while the `Scene` token is borrowed exclusively.
pub struct Em4000CoreMut<'t> {
    inner: Em4000CoreRef<'t>,
}

impl<'t> Em4000CoreMut<'t> {
    /// Resolves `handle` to a write view when it points to a live `Em4000Core`.
    pub fn from_handle(scene: &'t mut Scene<'_>, handle: EntityHandle) -> Option<Self> {
        Em4000CoreRef::from_handle(&*scene, handle).map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> Em4000CoreRef<'_> {
        self.inner
    }

    /// Breaks this core through its normal teardown path when engaged by the controlled player.
    pub fn defeat_if_engaged(&mut self) -> bool {
        if !self.inner.is_defeatable() {
            return false;
        }
        let core_handle = self.inner.entity_handle();
        let parent_handle = self.inner.parent_handle();
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `Em4000Core`.
        unsafe {
            let core = self.inner.ptr.as_mut();
            for subcore in &mut core.subcores {
                subcore.hp = 0;
            }
            core.subcores_broken = 1;
            core.active_subcore_count = 0;
            core.main_core_hp = 0;
            core.set_health(0);
        }
        if let Some(parent_handle) = parent_handle
            && Some(parent_handle) != core_handle
            && let Some(parent) = parent_handle.get_behavior_mut::<Em4000>()
        {
            let _interned = HashedStr::new("BREAK_CORE");
            parent.signal("BREAK_CORE");
        }
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `Em4000Core`.
        unsafe {
            self.inner
                .ptr
                .as_mut()
                .set_animation_state(AnimationState::Walk, 0, 0, 0);
        }
        true
    }
}
