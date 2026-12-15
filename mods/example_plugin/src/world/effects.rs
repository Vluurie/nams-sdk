//! Visual particle effects via `nierbindings::gameext::effects`.
//!
//! Covers bank lookup (`GlobalBank`, `ObjectBank`, `RoomBank`, `PhaseBank`, `MapBank`,
//! `EventBank`), managed attachment (`HangOn`), mod `.est` names (`EffectName`), modified
//! copies (`Variant`), and direct socket control (`Playback`).

use std::num::NonZeroU16;
use std::sync::Arc;

use nams_sdk::arc_swap::ArcSwapOption;
use nams_sdk::tracing::{info, warn};
use nierbindings::bindings::Effect::EffectContainerId;
use nierbindings::bindings::Hw::cVec3;
use nierbindings::bindings::Math::cVec4;
use nierbindings::bindings::app::Enums::eObj;
use nierbindings::bindings::cModel::Behavior::Entity;
use nierbindings::bindings::cModel::Entity::EntityHandle;
use nierbindings::gameext::effects::bank::{
    Bank, EventBank, GlobalBank, MapBank, ObjectBank, PhaseBank, RoomBank,
};
use nierbindings::gameext::effects::{
    Attach, EffectError, EffectName, HangOn, HungEffect, ModEffectHandle, Place, Playback, Variant,
};
use nierbindings::gameext::get_player;

/// Core bank explosion effect (`effect/core.eff`, `001.est`).
const EXPLOSION_CORE: i32 = 1;
/// Core bank glow effect (`effect/core.eff`, `226.est`).
const GLOW_CORE: i32 = 0xe2;
/// Upper frame limit applied to the world-space explosion variant.
const MAX_BURST_FRAMES: NonZeroU16 = NonZeroU16::new(180).unwrap();

/// Keeps a persistent hung aura alive until faded out or cleared on scene cleanup.
static PLAYER_AURA: ArcSwapOption<HungEffect> = ArcSwapOption::const_empty();
/// Cached world-space explosion variant installed once into `GlobalBank::Edit`.
static WORLD_EXPLOSION: ArcSwapOption<ModEffectHandle> = ArcSwapOption::const_empty();

/// Demonstrates addressing each bank kind and inspecting effect numbers on disk.
pub fn log_bank_examples() {
    let core_glow = GlobalBank::Core.effect(GLOW_CORE);
    let enemy_fx = ObjectBank::new(eObj::em1000).effect(0);
    let room_fx = RoomBank::new(0x200).map(|bank| bank.effect(0));
    let room_sst = RoomBank::new(0x200).zip(RoomBank::sst_no(0)).map(|(bank, no)| bank.effect(no));
    let phase_fx = PhaseBank::new(0xf00).map(|bank| bank.effect(0));
    let map_fx = MapBank::new(0x100).map(|bank| bank.effect(0));
    let event_fx = EventBank::phase_event(0x100, 0x000).map(|bank| bank.effect(0));
    let named_core = EffectContainerId::named("core");

    if let Ok(numbers) = GlobalBank::Core.effect_numbers() {
        info!(
            "core bank has {} effects (example glow={}, enemy={}, room={}, sst={}, phase={}, map={}, event={}, named={})",
            numbers.len(),
            core_glow.no(),
            enemy_fx.no(),
            room_fx.is_some(),
            room_sst.is_some(),
            phase_fx.is_some(),
            map_fx.is_some(),
            event_fx.is_some(),
            named_core.is_some(),
        );
    }
}

/// Plays a one-shot `GlobalBank::Core` effect on `entity`.
pub fn play_core_once(entity: EntityHandle) {
    let effect = GlobalBank::Core.effect(GLOW_CORE);
    entity.play_once(&effect, Attach::entity().lifted(1.2));
}

/// Plays a tinted, scaled `GlobalBank::Core` effect on `entity` for `seconds` with a `fade`.
pub fn play_core_timed(entity: EntityHandle, seconds: f32, fade: f32) {
    let effect = GlobalBank::Core.effect(GLOW_CORE);
    let attach = Attach::entity()
        .lifted(1.0)
        .scale(1.25)
        .color(cVec4::new(0.2, 0.85, 1.0, 1.0));
    entity.play_for(&effect, attach, seconds, fade);
}

/// Plays an effect from a loaded object's own bank (`effect/em1000.eff`).
pub fn play_object_bank_effect(entity: EntityHandle, no: i32) {
    let effect = ObjectBank::new(eObj::em1000).effect(no);
    entity.play_once(&effect, Attach::entity());
}

/// Hangs a persistent aura on the player; dropping or calling `clear_player_aura` removes it.
pub fn enable_player_aura() {
    let Some(player) = get_player() else {
        return;
    };
    let effect = GlobalBank::Core.effect(GLOW_CORE);
    let attach = Attach::entity()
        .shifted(cVec3::new(0.0, 1.0, 0.0))
        .scale(0.8)
        .color(cVec4::new(0.95, 0.75, 0.25, 1.0));
    let hung = player.get_handle().hang(&effect, attach);
    PLAYER_AURA.store(Some(Arc::new(hung)));
}

/// Fades out and clears the persistent player aura (also call in `set_on_scene_cleanup`).
pub fn clear_player_aura(fade_seconds: f32) {
    if let Some(arc) = PLAYER_AURA.swap(None) {
        if let Ok(hung) = Arc::try_unwrap(arc) {
            hung.fade_out(fade_seconds);
        }
    }
}

/// Plays a custom `.est` file shipped in `effects/spark.est` under `<mod>:<name>`.
pub fn play_mod_effect(entity: EntityHandle) -> Result<(), EffectError> {
    let name: EffectName = "example_plugin:spark".parse()?;
    let handle = name.handle();
    entity.play_once(&handle, Attach::entity().lifted(1.0));
    Ok(())
}

/// Builds a bone-attached variant from `GlobalBank::Core` and installs it in `GlobalBank::Edit`.
pub fn provide_bone_glow(bone: u16) -> Result<ModEffectHandle, EffectError> {
    let name = EffectName::new("example_plugin", "bone_glow").ok_or_else(|| {
        EffectError::InvalidName {
            name: "example_plugin:bone_glow".to_owned(),
        }
    })?;
    Variant::of(&GlobalBank::Core.effect(GLOW_CORE))?
        .attached()
        .on_bone(bone)?
        .shifted([0.0, 0.2, 0.0])
        .provide(&name)
}

/// Prepares a world-space explosion variant once so it can play without an entity.
pub fn prepare_world_explosion() -> Option<ModEffectHandle> {
    if let Some(cached) = WORLD_EXPLOSION.load_full() {
        return Some((*cached).clone());
    }
    let name = EffectName::new("example_plugin", "world_explosion")?;
    match Variant::of(&GlobalBank::Core.effect(EXPLOSION_CORE))
        .and_then(|v| v.in_world().stopping_after(MAX_BURST_FRAMES).provide(&name))
    {
        Ok(handle) => {
            WORLD_EXPLOSION.store(Some(Arc::new(handle.clone())));
            Some(handle)
        }
        Err(err) => {
            warn!("failed to build world_explosion variant: {err:?}");
            None
        }
    }
}

/// Plays the world-space explosion variant through an owned `Playback` on the scene thread.
///
/// Store `Playback` (or `Option<Playback>`) on a behavior or scene-owned state; dropping it ends
/// everything running on that socket.
pub fn play_world_explosion(playback: &mut Playback, pos: cVec3, scale: f32) -> bool {
    let Some(explosion) = prepare_world_explosion() else {
        return false;
    };
    playback.play(&explosion, Place::World { pos }, scale)
}

/// Plays a core effect directly on an entity with live tinting and fade/stop control.
pub fn play_tinted_on_entity(playback: &mut Playback, entity: &mut Entity) -> bool {
    let effect = GlobalBank::Core.effect(GLOW_CORE);
    let place = Place::On {
        entity,
        offset: cVec3::new(0.0, 1.0, 0.0),
    };
    if playback.play(&effect, place, 1.0) {
        playback.set_color(cVec4::new(0.4, 0.9, 1.0, 1.0));
        true
    } else {
        false
    }
}

/// Fades out an active `Playback`, or stops it immediately when `fade_seconds <= 0.0`.
pub fn end_playback(playback: &mut Playback, fade_seconds: f32) {
    if !playback.is_running() {
        return;
    }
    if fade_seconds > 0.0 {
        playback.fade_out(fade_seconds);
    } else {
        playback.stop();
    }
}
