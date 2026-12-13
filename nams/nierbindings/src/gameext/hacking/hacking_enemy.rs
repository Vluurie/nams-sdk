//! Hacking session state, hacking enemy views, and hacking enemy manager access.
#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::EnemyHacking::HackingEnemyManagerImplement;
use crate::bindings::GameGlobals;
use crate::bindings::app::Enums::eObj;
use crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy;
use crate::bindings::cModel::Behavior::BAB::Player::BehaviorStateFlags;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetHackingEnemyManager, HackingEnemy_disableDamage, HackingEnemy_enableDamage,
    HackingEnemy_setDieRtn, isHackingBgObjId,
};
use crate::bindings::hap::HackingState;
use crate::bindings::lib::Game::{GAME_FLAGS_BITS_1, STA_FLAGS_BITS_0};
use crate::gameext::threads::Scene;
use crate::generics::StaticArray;

const OBJ_HACKING_NON_TARGET_CORE: u32 = 0x40003;
const OBJ_HACKING_BLOCK_A: u32 = 0x40015;
const OBJ_HACKING_NON_TARGET_EMITTER: u32 = 0x40026;
const OBJ_HACKING_DAMAGE_IMMUNE: u32 = 0x40027;
const OBJ_HACKING_DEFENSE_TARGET: u32 = 0x40028;
const OBJ_HACKING_BLOCK_B: u32 = 0x4002b;
const OBJ_HACKING_BLOCK_C: u32 = 0x4002d;

/// Read view of hacking session flags and state, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct HackingSessionRef<'t> {
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> HackingSessionRef<'t> {
    /// Returns a read view of the current hacking session state.
    pub fn get(_scene: &'t Scene<'_>) -> Self {
        Self {
            _token: PhantomData,
        }
    }

    /// Current hacking state machine phase.
    pub fn state(self) -> HackingState {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        unsafe { *(*GameGlobals::ptr()).g_HackingState.as_ptr() }
    }

    /// Whether hacking gameplay is currently active.
    pub fn is_gameplay_active(self) -> bool {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        unsafe {
            (*(*GameGlobals::ptr()).g_GameFlagSets.as_ptr())
                .GAME_FLAGS_1
                .contains(GAME_FLAGS_BITS_1::GAME_HACKING)
        }
    }

    /// Whether a hacking transition is currently in progress.
    pub fn is_transitioning(self) -> bool {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        let flag = unsafe {
            (*(*GameGlobals::ptr()).g_GameFlagSets.as_ptr())
                .STA_FLAGS_0
                .contains(STA_FLAGS_BITS_0::STA_HACKING_TRANSITION)
        };
        flag || self.state() != HackingState::IDLE
    }

    /// Whether hacking gameplay is active or transitioning in or out.
    pub fn is_active_or_transitioning(self) -> bool {
        self.is_gameplay_active() || self.is_transitioning()
    }
}

/// Read view of a live `HackingEnemy` behavior, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct HackingEnemyRef<'t> {
    ptr: NonNull<HackingEnemy>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> HackingEnemyRef<'t> {
    /// Resolves `handle` to a read view when it points to a live `HackingEnemy`.
    pub fn from_handle(scene: &'t Scene<'_>, handle: EntityHandle) -> Option<Self> {
        let enemy = handle.behavior::<HackingEnemy>(scene)?;
        Some(Self {
            ptr: NonNull::from(enemy),
            _token: PhantomData,
        })
    }

    /// Live entity handle of this hacking enemy, if bound to an entity record.
    pub fn entity_handle(self) -> Option<EntityHandle> {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        let entity = unsafe { (&*self.ptr.as_ptr()).entity_info };
        if entity.is_null() {
            return None;
        }
        // SAFETY: `entity` is non-null and lives while the behavior is alive for `'t`.
        let handle = unsafe { (*entity).handle };
        (handle.handle != 0).then_some(handle)
    }

    /// Object identifier of this hacking enemy.
    pub fn obj_id(self) -> eObj {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).objID }
    }

    /// Hacking-specific hit point counter.
    pub fn hp(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).hp }
    }

    /// Base behavior health value.
    pub fn health(self) -> i32 {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (&*self.ptr.as_ptr()).health }
    }

    /// Whether this hacking enemy has finished model setup and is active.
    pub fn is_active(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe {
            (&*self.ptr.as_ptr())
                .flag_0x5c0
                .contains(BehaviorStateFlags::IS_ACTIVE)
        }
    }

    /// Whether this hacking enemy has entered its dead state.
    pub fn is_dead(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).is_dead }.get()
    }

    /// Whether hit point reduction is suppressed for this hacking enemy.
    pub fn is_hp_invulnerable(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).hp_invulnerable }.get()
    }

    /// Whether damage reception is currently disabled on this hacking enemy.
    pub fn is_damage_disabled(self) -> bool {
        // SAFETY: `self.ptr` points to a live `HackingEnemy` for `'t`.
        unsafe { (*self.ptr.as_ptr()).damage_disabled }.get()
    }

    /// Whether this object identifier is classified as a hacking background object.
    #[allow(deprecated)]
    pub fn is_bg_object(self) -> bool {
        // SAFETY: pure classification function over `eObj`.
        unsafe { isHackingBgObjId(self.obj_id()) }
    }

    /// Whether this object identifier is a destructible hacking block.
    pub fn is_block(self) -> bool {
        matches!(
            u32::from(self.obj_id()),
            OBJ_HACKING_BLOCK_A | OBJ_HACKING_BLOCK_B | OBJ_HACKING_BLOCK_C
        )
    }

    /// Whether this object identifier is a defense target rather than a hostile enemy.
    pub fn is_defense_target(self) -> bool {
        u32::from(self.obj_id()) == OBJ_HACKING_DEFENSE_TARGET
    }

    /// Whether this hacking enemy is an active, damageable hostile target.
    pub fn is_defeatable(self) -> bool {
        let raw = u32::from(self.obj_id());
        self.is_active()
            && !self.is_dead()
            && !self.is_damage_disabled()
            && !self.is_hp_invulnerable()
            && self.hp() > 0
            && self.health() > 0
            && !self.is_bg_object()
            && !self.is_block()
            && !self.is_defense_target()
            && raw != OBJ_HACKING_NON_TARGET_CORE
            && raw != OBJ_HACKING_NON_TARGET_EMITTER
            && raw != OBJ_HACKING_DAMAGE_IMMUNE
    }
}

/// Write view of a live `HackingEnemy` behavior, valid while the `Scene` token is borrowed exclusively.
pub struct HackingEnemyMut<'t> {
    inner: HackingEnemyRef<'t>,
}

impl<'t> HackingEnemyMut<'t> {
    /// Resolves `handle` to a write view when it points to a live `HackingEnemy`.
    pub fn from_handle(scene: &'t mut Scene<'_>, handle: EntityHandle) -> Option<Self> {
        HackingEnemyRef::from_handle(&*scene, handle).map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> HackingEnemyRef<'_> {
        self.inner
    }

    /// Zeroes hit points and triggers the hacking enemy death routine.
    #[allow(deprecated)]
    pub fn set_die_rtn(&mut self) {
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `HackingEnemy`.
        unsafe {
            let enemy = self.inner.ptr.as_ptr();
            (*enemy).hp = 0;
            (&mut *enemy).set_health(0);
            HackingEnemy_setDieRtn(enemy);
        }
    }

    /// Starts fading out damage immunity so this hacking enemy can take damage.
    #[allow(deprecated)]
    pub fn enable_damage(&mut self) {
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `HackingEnemy`.
        unsafe { HackingEnemy_enableDamage(self.inner.ptr.as_ptr()) };
    }

    /// Disables damage reception and displays the shield effect on this hacking enemy.
    #[allow(deprecated)]
    pub fn disable_damage(&mut self) {
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` is a live `HackingEnemy`.
        unsafe { HackingEnemy_disableDamage(self.inner.ptr.as_ptr()) };
    }
}

/// Read view of the hacking enemy manager, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct HackingEnemyManagerRef<'t> {
    ptr: NonNull<HackingEnemyManagerImplement>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> HackingEnemyManagerRef<'t> {
    /// Returns a read view when the hacking enemy manager is allocated.
    #[allow(deprecated)]
    pub fn get(_scene: &'t Scene<'_>) -> Option<Self> {
        // SAFETY: `&Scene` prevents concurrent mutation while querying the manager pointer.
        let ptr = NonNull::new(unsafe { GetHackingEnemyManager() })?;
        Some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    /// Whether no hostile hacking enemy has been defeated yet since the roster became empty.
    pub fn is_initial_wave(self) -> bool {
        // SAFETY: `self.ptr` points to the live manager for `'t`.
        unsafe { (*self.ptr.as_ptr()).is_initial_wave }.get()
    }

    /// Registered hostile hacking enemy handles.
    pub fn enemy_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the manager handle array unchanged for `'t`.
        let list: &'t StaticArray<EntityHandle, 256> = unsafe { &(*self.ptr.as_ptr()).enemies };
        list.into_iter().copied()
    }

    /// Registered destructible hacking block handles.
    pub fn block_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the manager handle array unchanged for `'t`.
        let list: &'t StaticArray<EntityHandle, 256> = unsafe { &(*self.ptr.as_ptr()).blocks };
        list.into_iter().copied()
    }

    /// Registered end-credits shooting target handles.
    pub fn endroll_enemy_handles(self) -> impl Iterator<Item = EntityHandle> + 't {
        // SAFETY: the token keeps the manager handle array unchanged for `'t`.
        let list: &'t StaticArray<EntityHandle, 256> =
            unsafe { &(*self.ptr.as_ptr()).endroll_enemies };
        list.into_iter().copied()
    }

    /// Live `HackingEnemy` read views currently registered in the enemy roster.
    pub fn enemies(self) -> impl Iterator<Item = HackingEnemyRef<'t>> {
        self.enemy_handles().filter_map(|handle| {
            let enemy = handle.get_behavior::<HackingEnemy>()?;
            Some(HackingEnemyRef {
                ptr: NonNull::from(enemy),
                _token: PhantomData,
            })
        })
    }
}

/// Write view of the hacking enemy manager, valid while the `Scene` token is borrowed exclusively.
pub struct HackingEnemyManagerMut<'t> {
    inner: HackingEnemyManagerRef<'t>,
}

impl<'t> HackingEnemyManagerMut<'t> {
    /// Returns a write view when the hacking enemy manager is allocated.
    pub fn get(scene: &'t mut Scene<'_>) -> Option<Self> {
        HackingEnemyManagerRef::get(&*scene).map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> HackingEnemyManagerRef<'_> {
        self.inner
    }

    /// Triggers the death routine on every active, damageable hostile enemy in the roster.
    pub fn defeat_active_enemies(&mut self) -> usize {
        let handles: Vec<EntityHandle> = self.inner.enemy_handles().collect();
        let mut defeated = 0usize;
        for handle in handles {
            let Some(enemy) = handle.get_behavior_mut::<HackingEnemy>() else {
                continue;
            };
            let mut view = HackingEnemyMut {
                inner: HackingEnemyRef {
                    ptr: NonNull::from(enemy),
                    _token: PhantomData,
                },
            };
            if view.as_ref().is_defeatable() {
                view.set_die_rtn();
                defeated += 1;
            }
        }
        defeated
    }
}
