//! Phase groups and subphases from `PhaseInfo.bxm`.

use std::slice::from_raw_parts;
use std::sync::OnceLock;

use crate::bindings::cModel::{PhaseJumpSettings, PhaseJumpTransitionType};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    phase_jump_starting, phase_jump_with_loadscreen, phasejump_confident,
};
use crate::bindings::lib::Game::GAME_FLAGS_BITS_1;
use crate::gameext::game_state::game_flags;
use crate::{AsCString, CCharArrayExt, CStrPtr, game_globals, zeroed_unchecked};

/// Controls whether a phase jump resets the scene with a loading screen, without one, or in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PhaseJumpMode {
    /// Full scene reset with the short loading screen and fade-out.
    #[default]
    LoadingScreen,
    /// Full scene reset without fade-out or the boot loading screen overlay.
    NoLoadingScreen,
    /// In-place phase switch without tearing down or rebuilding the active scene.
    InPlace,
}

#[derive(Debug, Clone, PartialEq, Default)]
/// Subphase identifier inside a phase group.
pub struct Subphase {
    /// Subphase label.
    pub name: String,

    /// Owning phase group id.
    pub pg: u32,
}
impl Subphase {
    /// Starts a full-reset phase jump with the short loading screen.
    pub fn phasejump(&self) {
        phase_jump(self);
    }

    /// Starts a phase jump using `mode`.
    pub fn phasejump_with_mode(&self, mode: PhaseJumpMode) {
        phase_jump_with_mode(self, mode);
    }
}

/// Starts a full-reset phase jump to `subphase` with the short loading screen.
pub fn phase_jump(subphase: &Subphase) {
    phase_jump_with_mode(subphase, PhaseJumpMode::LoadingScreen);
}

/// Starts a phase jump to `subphase` using `settings`.
pub fn phase_jump_with_settings(subphase: &Subphase, settings: &mut PhaseJumpSettings) {
    let phasegroup = subphase.pg;
    let phase = subphase.name.as_str();

    // SAFETY: `SCENE_MANAGER` is valid on the scene thread and `settings` is initialized.
    #[allow(deprecated)]
    unsafe {
        phase_jump_with_loadscreen(
            game_globals().SCENE_MANAGER.as_ptr(),
            phasegroup as _,
            phase.as_cstring().as_cptr(),
            settings,
        );
    }
}

/// Starts a phase jump to `subphase` using `mode`.
pub fn phase_jump_with_mode(subphase: &Subphase, mode: PhaseJumpMode) {
    let phasegroup = subphase.pg;
    let phase = subphase.name.as_str();

    match mode {
        PhaseJumpMode::LoadingScreen => {
            // SAFETY: `SCENE_MANAGER` is valid on the scene thread.
            #[allow(deprecated)]
            unsafe {
                phase_jump_starting(
                    game_globals().SCENE_MANAGER.as_ptr(),
                    phasegroup as _,
                    phase.as_cstring().as_cptr(),
                );
            }
        }
        PhaseJumpMode::NoLoadingScreen => {
            // SAFETY: `PhaseJumpSettings` is a plain C struct valid when zero-initialized.
            let mut settings: PhaseJumpSettings = unsafe { zeroed_unchecked() };
            settings.transitionType = PhaseJumpTransitionType::NoLoadingBoot;
            settings.useWhiteColor = 0;
            settings.fadeDuration = 0;
            settings.disableFadeTransitionOut = 1;
            settings.unused_debug_flag = 0;
            settings.fadeId = 0;
            phase_jump_with_settings(subphase, &mut settings);
        }
        PhaseJumpMode::InPlace => {
            // SAFETY: schedules a phase transition on the scene thread.
            #[allow(deprecated)]
            unsafe {
                phasejump_confident(phasegroup as _, phase.as_cstring().as_cptr());
            }
            let lock_flags = GAME_FLAGS_BITS_1::GAME_STOP_PL_ATK_S
                | GAME_FLAGS_BITS_1::GAME_STOP_PL_ATK_L
                | GAME_FLAGS_BITS_1::GAME_STOP_PL_JUMP
                | GAME_FLAGS_BITS_1::GAME_STOP_PL_GUN
                | GAME_FLAGS_BITS_1::GAME_STOP_PL_SKILL_A
                | GAME_FLAGS_BITS_1::GAME_STOP_PL_SKILL_B
                | GAME_FLAGS_BITS_1::GAME_STOP_PL_ESCAPE
                | GAME_FLAGS_BITS_1::GAME_PLAYER_FUNNEL
                | GAME_FLAGS_BITS_1::GAME_HACKING;
            game_flags().set_game_flags(lock_flags, false);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
/// Phase group and its subphases.
pub struct PhaseGroupInfo {
    /// Subphases inside this phase group.
    pub subphases: Vec<Subphase>,

    /// Phase group label (e.g. `p200`).
    pub name: String,
}

static PHASE_GROUP_CACHE: OnceLock<Vec<PhaseGroupInfo>> = OnceLock::new();

/// Every phase group of the phase table built from `PhaseInfo.bxm`, named `p` plus its id in three hex digits, with its subphases; cached at the first non-empty read, so later changes to the table are not seen, and empty before the table exists.
pub fn all_phase_groups() -> &'static [PhaseGroupInfo] {
    if let Some(cached) = PHASE_GROUP_CACHE.get() {
        return cached;
    }
    let groups = parse_phase_groups();
    if groups.is_empty() {
        return &[];
    }
    PHASE_GROUP_CACHE.get_or_init(|| groups)
}

/// Reads the phase table the game built at startup rather than re-parsing
/// `PhaseInfo.bxm`, so injected phases and subphases are included.
fn parse_phase_groups() -> Vec<PhaseGroupInfo> {
    let gg = game_globals();
    let count = *gg.g_NumPhaseData as usize;
    if gg.m_pPhaseData.is_null() || count == 0 {
        return Vec::new();
    }

    // SAFETY: `m_pPhaseData` holds `count` initialized `PhaseData` entries.
    let phases = unsafe { from_raw_parts(*gg.m_pPhaseData, count) };
    let mut groups = Vec::with_capacity(count);
    for phase in phases {
        let pg = phase.nPhase_id as u32;
        let mut subphases = Vec::new();
        if !phase.pP_subphase_data.is_null() && phase.subphase_count > 0 {
            // SAFETY: `pP_subphase_data` holds `subphase_count` initialized `SubPhaseData` entries.
            let subs = unsafe {
                from_raw_parts(phase.pP_subphase_data, phase.subphase_count as usize)
            };
            for sub in subs {
                let Ok(name) = sub.pName.to_str() else {
                    continue;
                };
                subphases.push(Subphase {
                    name: name.to_string(),
                    pg,
                });
            }
        }
        groups.push(PhaseGroupInfo {
            subphases,
            name: format!("p{pg:03x}"),
        });
    }

    groups
}

/// Finds a single subphase by its phasegroup id and name.
pub fn find_subphase(pg: u32, name: &str) -> Option<Subphase> {
    all_phase_groups()
        .iter()
        .flat_map(|g| &g.subphases)
        .find(|s| s.pg == pg && s.name == name)
        .cloned()
}
