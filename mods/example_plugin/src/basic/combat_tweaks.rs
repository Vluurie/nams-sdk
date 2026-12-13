//! Gameplay combat tweaks: pre-hit damage scaling, post-hit damage meter, heal-on-kill, and slow
//! motion on enemy kills.
//!
//! Demonstrates:
//! - Modifying incoming damage **before** HP is reduced (`set_on_player_damage`, `set_on_enemy_damage`).
//! - Reading final applied HP lost **after** damage (`set_on_damage_dealt`) for a damage meter or
//!   kill counter (`event.applied`, `event.health_before`, `event.health_after`, `KILLING_BLOW`).
//! - Reacting to deaths (`set_on_death`) and resolving an `EntityHandle` safely to a `Player` (`Pl0000`).
//! - Triggering slow motion through `SloMoMut::of(scene)` on the scene thread.
//!
//! How to try it:
//! - Register these callbacks in `plugin_config!`.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use nams_sdk::entities::Player;
use nams_sdk::events::{
    DamageEvent, DeathEvent, EnemyDamageEvent, OnUpdateResult, PlayerDamageEvent,
};
use nams_sdk::tracing::info;
use nierbindings::gameext::runtime::slow_motion::SloMoMut;
use nierbindings::gameext::threads::Scene;

static TRIGGER_KILL_SLOMO: AtomicBool = AtomicBool::new(false);
static TOTAL_PLAYER_DAMAGE: AtomicU64 = AtomicU64::new(0);
static KILL_COUNT: AtomicU32 = AtomicU32::new(0);

/// Runs right before damage reduces a player's HP. Return the adjusted damage (`0` negates the hit).
pub fn on_player_damage(event: &PlayerDamageEvent) -> i32 {
    if event.damage <= 0 {
        return event.damage;
    }
    // Halve incoming hits while keeping at least 1 damage on non-zero hits.
    (event.damage / 2).max(1)
}

/// Runs when an `EmBase` enemy is about to take damage. Return the adjusted damage.
pub fn on_enemy_damage(event: &EnemyDamageEvent) -> i32 {
    // Check `IS_PLAYER_ORIGIN` so we only boost attacks coming from a playable character.
    if event.flags & EnemyDamageEvent::IS_PLAYER_ORIGIN != 0 {
        return event.damage.saturating_add(event.damage / 4);
    }
    event.damage
}

/// Runs after damage has been applied to a player or `EmBase` enemy, reporting the exact HP lost
/// (`event.applied == event.health_before - event.health_after`).
///
/// Use this for damage meters, DPS displays, and kill counters.
pub fn on_damage_dealt(event: &DamageEvent) {
    let from_player = event.flags & DamageEvent::CAUSE_IS_PLAYER != 0;
    let hit_player = event.flags & DamageEvent::TARGET_IS_PLAYER != 0;
    if !from_player || hit_player || event.applied <= 0 {
        return;
    }

    let total = TOTAL_PLAYER_DAMAGE.fetch_add(event.applied as u64, Ordering::Relaxed)
        + event.applied as u64;
    let killing_blow = event.flags & DamageEvent::KILLING_BLOW != 0;
    let kills = if killing_blow {
        KILL_COUNT.fetch_add(1, Ordering::Relaxed) + 1
    } else {
        KILL_COUNT.load(Ordering::Relaxed)
    };
    info!(
        "dealt {} HP ({} -> {}) to obj {:#x} | total: {} HP, kills: {}",
        event.applied, event.health_before, event.health_after, event.target_obj, total, kills
    );
}

/// Runs once at the start of a frame when an actor with health drops to 0 HP.
pub fn on_death(event: &DeathEvent) {
    let killed_by_player = event.flags & DeathEvent::KILLER_IS_PLAYER != 0;
    let player_died = event.flags & DeathEvent::DYING_IS_PLAYER != 0;
    if !killed_by_player || player_died {
        return;
    }

    // Resolve `event.killer` via `get_behavior_mut::<Player>()` (`Pl0000`): checks RTTI safely.
    if let Some(player) = event.killer.get_behavior_mut::<Player>() {
        let heal_amount = (player.get_max_health() / 10).max(1);
        player.heal(heal_amount);
        info!(
            "healed player for {heal_amount} HP on kill (obj {:#x})",
            event.dying_obj
        );
    }

    // `on_death` does not receive a `&mut Scene` token, so defer slow motion to `on_pre_update`.
    TRIGGER_KILL_SLOMO.store(true, Ordering::Relaxed);
}

/// Runs on the scene thread with `&mut Scene`, where `SloMoMut::of(scene)` is allowed.
pub fn on_pre_update(scene: &mut Scene) -> OnUpdateResult {
    if TRIGGER_KILL_SLOMO.swap(false, Ordering::Relaxed) {
        // Brief finisher slow motion: 35% speed for 18 frames (~0.3s at 60 fps).
        SloMoMut::of(scene).start_finish_slow(0.35, 18);
    }
    OnUpdateResult::Normal
}
