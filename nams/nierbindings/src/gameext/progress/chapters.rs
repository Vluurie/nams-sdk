//! Chapter select table and chapter jumps.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::mem::align_of;
use std::ptr::{NonNull, from_ref};
use std::slice::from_raw_parts;

use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::EWeapon;
use crate::bindings::app::QuestManager::ChapterEntry;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::ChapterSelect_JumpToPhase;
use crate::bindings::lib::Game::STA_FLAGS_BITS_0;
use crate::gameext::audio::sound::{init_bgm_env, play_background_music};
use crate::gameext::progress::save::SaveDataMut;
use crate::gameext::progress::scenestate::SceneStateSystemMut;
use crate::gameext::runtime::game_state::game_flags;
use crate::gameext::threads::Scene;
use crate::{AsCString, CCharArrayExt, CStrPtr, game_globals};

// SAFETY: `u32::MAX` (`-1`) is the empty-slot sentinel stored in `equipped_weapons`.
const EMPTY_WEAPON: EWeapon = unsafe { EWeapon::from_repr(u32::MAX) };

/// Playable character choice applied before starting a chapter jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChapterCharacter {
    /// Activates `PL/2B`.
    TwoB,
    /// Activates `PL/9S`.
    NineS,
    /// Activates `PL/A2`.
    A2,
    /// Clears the `PL` scene-state group and selects Route C.
    Auto,
}

/// Borrowed read view of one entry in the loaded chapter table.
#[derive(Clone, Copy)]
pub struct ChapterEntryRef<'t> {
    raw: NonNull<ChapterEntry>,
    _token: PhantomData<&'t ()>,
}

impl<'t> ChapterEntryRef<'t> {
    fn entry(&self) -> &'t ChapterEntry {
        // SAFETY: `raw` points into `BUF_CHAPTER_DATA`, which stays live while `Scene` is borrowed.
        unsafe { self.raw.as_ref() }
    }

    /// Zero-based chapter index stored in this entry.
    pub fn index(&self) -> u8 {
        self.entry().index
    }

    /// Major chapter number (1-based).
    pub fn major(&self) -> u8 {
        self.entry().major
    }

    /// Sub-chapter number.
    pub fn sub(&self) -> u8 {
        self.entry().sub
    }

    /// Leaf chapter number.
    pub fn leaf(&self) -> u8 {
        self.entry().leaf
    }

    /// Route selector stored on this chapter entry (`1` = B, `3` = C, else A).
    pub fn route(&self) -> u8 {
        self.entry().route
    }

    /// Bitmask of selectable playable characters (bit 0 = 2B, bit 1 = 9S, bit 2 = A2).
    pub fn characters_mask(&self) -> u32 {
        self.entry().characters
    }

    /// Phase group identifier for this chapter.
    pub fn phase(&self) -> u32 {
        i32::from(self.entry().phase) as u32
    }

    /// Subphase name of this chapter, or `None` when empty or not valid UTF-8.
    pub fn name(&self) -> Option<&'t str> {
        let text = self.entry().name.to_str().ok()?;
        (!text.is_empty()).then_some(text)
    }
}

fn loaded_chapter_entries<'t>(_scene: &'t Scene<'_>) -> &'t [ChapterEntry] {
    // SAFETY: `BUF_CHAPTER_DATA` points to the loaded chapter header when non-null.
    let Some(header) = (unsafe { game_globals().BUF_CHAPTER_DATA.as_ref() }) else {
        return &[];
    };
    let offset = header.data_offset as usize;
    if header.count == 0 || !offset.is_multiple_of(align_of::<ChapterEntry>()) {
        return &[];
    }
    // SAFETY: `header` is valid and `offset` is verified aligned to `ChapterEntry`.
    let ptr = unsafe { from_ref(header).byte_add(offset) }.cast::<ChapterEntry>();
    // SAFETY: the loaded chapter table holds `header.count` valid `ChapterEntry` items at `offset`.
    unsafe { from_raw_parts(ptr, header.count as usize) }
}

/// All entries in the loaded chapter table.
pub fn chapters<'t>(scene: &'t Scene<'_>) -> Vec<ChapterEntryRef<'t>> {
    loaded_chapter_entries(scene)
        .iter()
        .map(|entry| ChapterEntryRef {
            raw: NonNull::from(entry),
            _token: PhantomData,
        })
        .collect()
}

/// Performs a full chapter-select jump to `chapter_index` as `character`, updating `PL/*` and `Route/*`, resetting chapter save state and quest items, filtering HAP state, and starting the load transition.
#[allow(deprecated)]
pub fn chapter_select_jump(
    scene: &mut Scene<'_>,
    chapter_index: u8,
    character: ChapterCharacter,
) -> bool {
    let Some(entry) = loaded_chapter_entries(scene)
        .iter()
        .find(|entry| entry.index == chapter_index)
    else {
        return false;
    };

    let index = entry.index;
    let major = entry.major;
    let raw_route = entry.route as i8;
    let phase = i32::from(entry.phase) as u32;
    let sub_phase = entry.name.to_str().unwrap_or("").as_cstring();

    let mut route = if raw_route == -1 { 0i8 } else { raw_route };
    let mut states = SceneStateSystemMut::of(scene);
    match character {
        ChapterCharacter::TwoB => {
            states.set("PL/2B");
            if route == 2 {
                route = 0;
            }
        }
        ChapterCharacter::NineS => {
            states.set("PL/9S");
            if route == 2 {
                route = 1;
            }
        }
        ChapterCharacter::A2 => {
            states.set("PL/A2");
        }
        ChapterCharacter::Auto => {
            states.clear_group("PL");
            route = 3;
        }
    }

    match route {
        1 => {
            states.set("Route/B");
        }
        3 => {
            states.set("Route/C");
        }
        _ => {
            states.set("Route/A");
        }
    }

    let mut save = SaveDataMut::of(scene);
    if character == ChapterCharacter::TwoB && major == 1 {
        let mut player = save.player_mut();
        player.set_equipped_weapon(false, 0, EWeapon::Virtous_Contract);
        player.set_equipped_weapon(false, 1, EWeapon::Virtuos_Treaty);
        player.set_equipped_weapon(false, 2, EWeapon::Virtuos_Treaty);
        player.set_equipped_weapon(false, 3, EWeapon::Virtous_Contract);
        player.set_equipped_weapon(false, 4, EMPTY_WEAPON);
    }

    let mut extras = save.extras_mut();
    for bit in 0..4usize {
        extras.set_progress_flag(bit, false);
    }

    play_background_music(c"BGM_Chapter_Start", 0);
    init_bgm_env(scene);
    game_globals().g_MailManager.dirty = BOOL::TRUE;

    // SAFETY: `&mut Scene` ensures exclusive scene-thread access and `sub_phase` is NUL-terminated.
    let ok = unsafe {
        ChapterSelect_JumpToPhase(phase, sub_phase.as_cptr(), u32::from(index) + 1)
    }
    .get();

    if ok {
        game_flags().set_state_flags(STA_FLAGS_BITS_0::STA_PAUSE, false);
        game_globals().g_HAP_SYSTEM.skipUpdate = true;
    }

    ok
}
