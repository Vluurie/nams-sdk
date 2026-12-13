//! Scene state related methods like [crc32] calculation

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    CreateSceneStateNameFromString, InsertSceneState,
    hap_DocumentSystem_rebuild_fully, hap_State_init_state_by_crc,
    hap_scene_state_SceneState_AddToActiveStates,
    hap_scene_state_SceneState_GetSceneStateCombinedByCRC, hap_scene_state_SceneState_exists_check,
    hap_scene_state_SceneStateSystem_has, hap_scene_state_SceneStateSystem_has_2,
    hap_scene_state_SceneStateSystem_rebuild, hap_scene_state_SceneStateSystem_reset,
    hap_scene_state_SceneStateSystem_set, lib_HashedString_GetActionStateStringByCrc,
};
use crate::bindings::hap::scene_state::DocumentModifiesEvent;
use crate::bindings::hap::{HashedString, SceneState, State, crc, hap_action_state};

use crate::gameext::HashedStr;
use crate::gameext::threads::Scene;
use crate::{AsCString, CStrPtr, game_globals};
use std::collections::{BTreeMap, BTreeSet};
use std::cmp::Ordering;
use std::ffi::CStr;
use std::mem::{transmute, transmute_copy, zeroed};
use std::ptr::from_mut;

/// Compile-time CRC32 lookup table (IEEE polynomial `0xEDB88320`, reflected).
const CRC32_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB88320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

/// Eight shifted copies of [`CRC32_TABLE`], so eight bytes can be folded per round with lookups
/// that do not depend on each other.
const CRC32_SLICE: [[u32; 256]; 8] = {
    let mut t = [[0u32; 256]; 8];
    let mut i = 0;
    while i < 256 {
        t[0][i] = CRC32_TABLE[i];
        i += 1;
    }
    let mut k = 1;
    while k < 8 {
        let mut i = 0;
        while i < 256 {
            let prev = t[k - 1][i];
            t[k][i] = (prev >> 8) ^ CRC32_TABLE[(prev & 0xff) as usize];
            i += 1;
        }
        k += 1;
    }
    t
};

// Standard IEEE CRC32 matching the binary hash output for every input.
/// The standard CRC32 of `text`.
pub const fn crc32(text: &str) -> u32 {
    crc32_bytes(text.as_bytes())
}

/// The standard CRC32 of `bytes`.
pub const fn crc32_bytes(bytes: &[u8]) -> u32 {
    let len = bytes.len();
    let mut c: u32 = 0xFFFFFFFF;
    let mut i = 0;

    while i + 8 <= len {
        let lo = u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) ^ c;
        let hi = u32::from_le_bytes([bytes[i + 4], bytes[i + 5], bytes[i + 6], bytes[i + 7]]);
        c = CRC32_SLICE[7][(lo & 0xff) as usize]
            ^ CRC32_SLICE[6][((lo >> 8) & 0xff) as usize]
            ^ CRC32_SLICE[5][((lo >> 16) & 0xff) as usize]
            ^ CRC32_SLICE[4][(lo >> 24) as usize]
            ^ CRC32_SLICE[3][(hi & 0xff) as usize]
            ^ CRC32_SLICE[2][((hi >> 8) & 0xff) as usize]
            ^ CRC32_SLICE[1][((hi >> 16) & 0xff) as usize]
            ^ CRC32_SLICE[0][(hi >> 24) as usize];
        i += 8;
    }

    while i < len {
        c = CRC32_TABLE[((c ^ bytes[i] as u32) & 0xff) as usize] ^ (c >> 8);
        i += 1;
    }
    !c
}
/// [`crc32`] in the typed form the scene-state / hap APIs take.
///
/// `crc` is a `c_enum!` newtype over `u32`, so there is no `From<u32>`; `new_unchecked` is the
/// idiomatic constructor (a hash is never one of the named variants anyway).
pub const fn crc32_state(text: &str) -> crc {
    unsafe { crc::from_repr(crc32(text)) }
}

/// The game's `crc32_ci`: case-insensitive 31-bit CRC32 of `text`.
/// Returns 0 if `text` is 128 bytes or longer.
pub const fn crc32_ci(text: &str) -> u32 {
    let bytes = text.as_bytes();
    if bytes.len() >= 0x80 {
        return 0;
    }

    let len = bytes.len();
    let mut c: u32 = 0xFFFFFFFF;
    let mut i = 0;

    while i + 8 <= len {
        let lo = u32::from_le_bytes([
            lower(bytes[i]),
            lower(bytes[i + 1]),
            lower(bytes[i + 2]),
            lower(bytes[i + 3]),
        ]) ^ c;
        let hi = u32::from_le_bytes([
            lower(bytes[i + 4]),
            lower(bytes[i + 5]),
            lower(bytes[i + 6]),
            lower(bytes[i + 7]),
        ]);
        c = CRC32_SLICE[7][(lo & 0xff) as usize]
            ^ CRC32_SLICE[6][((lo >> 8) & 0xff) as usize]
            ^ CRC32_SLICE[5][((lo >> 16) & 0xff) as usize]
            ^ CRC32_SLICE[4][(lo >> 24) as usize]
            ^ CRC32_SLICE[3][(hi & 0xff) as usize]
            ^ CRC32_SLICE[2][((hi >> 8) & 0xff) as usize]
            ^ CRC32_SLICE[1][((hi >> 16) & 0xff) as usize]
            ^ CRC32_SLICE[0][(hi >> 24) as usize];
        i += 8;
    }

    while i < len {
        c = CRC32_TABLE[((c ^ lower(bytes[i]) as u32) & 0xff) as usize] ^ (c >> 8);
        i += 1;
    }
    !c & 0x7fffffff
}

const fn lower(b: u8) -> u8 {
    if b >= b'A' && b <= b'Z' { b + 0x20 } else { b }
}

/// The case-insensitive 31-bit CRC32 of `bytes` (ASCII letters lowered), 0 for 128 bytes or more; the byte form of `crc32_ci`.
pub fn crc32_ci_bytes(bytes: impl IntoIterator<Item = u8>) -> u32 {
    let mut c: u32 = 0xFFFFFFFF;
    for (index, byte) in bytes.into_iter().enumerate() {
        if index >= 0x7f {
            return 0;
        }
        c = CRC32_TABLE[((c ^ u32::from(lower(byte))) & 0xff) as usize] ^ (c >> 8);
    }
    !c & 0x7fffffff
}

pub trait CrcFromText {
    fn from_text(text: &str) -> Self;
    fn from_bytes(bytes: impl IntoIterator<Item = u8>) -> Self;
    fn from_numbered(prefix: &str, value: u32, width: usize) -> Self;
}

impl CrcFromText for crc {
    fn from_text(text: &str) -> Self {
        unsafe { Self::new_unchecked(crc32_ci(text)) }
    }

    fn from_bytes(bytes: impl IntoIterator<Item = u8>) -> Self {
        unsafe { Self::new_unchecked(crc32_ci_bytes(bytes)) }
    }

    fn from_numbered(prefix: &str, value: u32, width: usize) -> Self {
        Self::from_bytes(prefix.bytes().chain(decimal_digits(value, width)))
    }
}

/// The decimal digits of `value` as ASCII bytes, zero-padded on the left to at least `width` digits (at most 32).
pub fn decimal_digits(value: u32, width: usize) -> impl Iterator<Item = u8> {
    padded_digits(value, width, 10)
}

/// The lowercase hex digits of `value` as ASCII bytes, zero-padded on the left to at least `width` digits (at most 32).
pub fn hex_digits(value: u32, width: usize) -> impl Iterator<Item = u8> {
    padded_digits(value, width, 16)
}

fn padded_digits(value: u32, width: usize, radix: u32) -> impl Iterator<Item = u8> {
    let mut digits = [0u8; 32];
    let mut rest = value;
    let mut count = 0;
    for slot in digits.iter_mut().rev() {
        if rest == 0 && count > 0 && count >= width {
            break;
        }
        let digit = (rest % radix) as u8;
        *slot = if digit < 10 { b'0' + digit } else { b'a' + digit - 10 };
        rest /= radix;
        count += 1;
    }
    digits.into_iter().skip(32 - count)
}

/// Re-reads the `SceneState` document into `all_scene_states` and re-evaluates
/// the group tokens.
pub fn rebuild_scene_states() {
    unsafe {
        let mut event: DocumentModifiesEvent = zeroed();
        hap_scene_state_SceneStateSystem_rebuild(
            game_globals().g_StateObject_SceneState.as_ptr(),
            &mut event,
        );
    }
}

/// Notifies every document listener, so all injected records are re-read.
pub fn rebuild_all_documents() {
    unsafe {
        hap_DocumentSystem_rebuild_fully(game_globals().g_HapDocumentModifies.as_ptr());
    }
}

/// Activate the scene state named `state`. Returns whether it was set.
pub fn set_scene_state(state: &str) -> bool {
    let Some(mut hashedstr) = HashedStr::new(state).map(HashedStr::into_handle) else {
        return false;
    };
    // SAFETY: `g_StateObject_SceneState` is static and `hashedstr` is a valid handle.
    unsafe {
        hap_scene_state_SceneStateSystem_set(
            game_globals().g_StateObject_SceneState.as_ptr(),
            from_mut(&mut hashedstr),
        )
    }
}

/// Deactivate (reset) the scene state named `state`.
pub fn clear_scene_state(state: &str) {
    let Some(mut hashedstr) = HashedStr::new(state).map(HashedStr::into_handle) else {
        return;
    };
    // SAFETY: `g_StateObject_SceneState` is static and `hashedstr` is a valid handle.
    unsafe {
        hap_scene_state_SceneStateSystem_reset(
            game_globals().g_StateObject_SceneState.as_ptr(),
            from_mut(&mut hashedstr).cast(),
        );
    }
}

/// Directly activates a scene state by finding it in all_scene_states by name+state
/// and inserting it into active_scene_states.
pub fn activate_scene_state(name: &str, state: &str) -> bool {
    let name_crc: u32 = crc32(name);
    let state_crc: u32 = crc32(state);
    unsafe {
        let system = &mut *game_globals().g_StateObject_SceneState;
        let all = &mut system.category.all_scene_states;
        let active = &mut system.category.active_scene_states as *mut _;

        for s in &mut *all {
            let s_name_crc: u32 = s.name.get_crc();
            let s_state_crc: u32 = s.state.get_crc();
            if s_name_crc == name_crc && s_state_crc == state_crc {
                hap_scene_state_SceneState_AddToActiveStates(&mut *active, s);
                return true;
            }
        }
    }
    false
}

/// True if a scene state with this name is currently **active** (in the active
/// set). Matches by hashed key. Use [`scene_state_defined`] to test whether it
/// merely exists as a definition.
pub fn has_scene_state(state: &str) -> bool {
    let Some(mut hashedstr) = HashedStr::new(state).map(HashedStr::into_handle) else {
        return false;
    };
    // SAFETY: `g_StateObject_SceneState` is static and `hashedstr` is a valid handle.
    unsafe {
        hap_scene_state_SceneStateSystem_has_2(
            game_globals().g_StateObject_SceneState.as_ptr(),
            from_mut(&mut hashedstr),
        )
    }
}

/// Whether the active scene states hold one whose combined name `name/state` has the crc `state`, found by a binary search over the active list.
pub fn has_scene_state_crc(state: crc) -> bool {
    unsafe {
        hap_scene_state_SceneStateSystem_has(game_globals().g_StateObject_SceneState.as_ptr(), state)
    }
}

/// True if any active scene state's combined name (`"name/state"`) starts
/// with `prefix`. Useful for quest-scoped predicates like `"q450/"`.
pub fn has_scene_state_with_prefix(prefix: &str) -> bool {
    let system = &game_globals().g_StateObject_SceneState;
    let active = &system.category.active_scene_states;
    for i in 0..active.len() {
        if let Some(state) = active.get(i)
            && state.get_combined_name_as_string().starts_with(prefix)
        {
            return true;
        }
    }
    false
}

/// True if an active scene state's combined name (`"name/state"`) is exactly
/// `name`. Distinct from [`has_scene_state`], which matches by hashed key.
pub fn has_scene_state_exact(name: &str) -> bool {
    let system = &game_globals().g_StateObject_SceneState;
    let active = &system.category.active_scene_states;
    for i in 0..active.len() {
        if let Some(state) = active.get(i)
            && state.get_combined_name_as_string() == name
        {
            return true;
        }
    }
    false
}

/// True if a scene state with this name is *defined* in `all_scene_states`
/// (whether or not it is currently active). Use [`has_scene_state`] to test for
/// the active set instead.
pub fn scene_state_defined(name: &str) -> bool {
    let Some(mut hashed) = HashedStr::new(name).map(HashedStr::into_handle) else {
        return false;
    };
    let found = unsafe {
        hap_scene_state_SceneState_exists_check(
            &mut hashed,
            &mut game_globals()
                .g_StateObject_SceneState
                .category
                .all_scene_states,
        )
    };
    !found.is_null()
}

/// True if an active scene state matches `combined_crc` (the CRC of the combined
/// `"name/state"`). The CRC variant of [`has_scene_state`].
pub fn has_scene_state_by_crc(combined_crc: crc) -> bool {
    unsafe {
        let mut crc_to_pass = combined_crc;
        let sssssss = &mut game_globals().g_StateObject_SceneState;

        let found_scene_state = hap_scene_state_SceneState_GetSceneStateCombinedByCRC(
            &mut sssssss.category.active_scene_states,
            &mut crc_to_pass,
        );

        let end_ptr = sssssss
            .category
            .active_scene_states
            .p_items
            .add(sssssss.category.active_scene_states.count);

        found_scene_state != end_ptr
    }
}

/// Find the active scene state whose `name` hashes to the same CRC as `name`
/// and return its `state` string (e.g. `"DONE"`, `"RUN_3"`). Returns `None` if
/// no active state matches.
pub fn active_scene_state_for_name(name: &str) -> Option<String> {
    with_active_scene_state(crc32(name), |state| state.state.to_string())
}

/// Like [`active_scene_state_for_name`] but returns the matched state's CRC
/// instead of its string. `None` if no active state matches or its string is
/// empty.
pub fn active_scene_state_crc_for_name(name: &str) -> Option<u32> {
    with_active_scene_state(crc32(name), |state| {
        (!state.state.to_string().is_empty()).then(|| state.state.get_crc())
    })
    .flatten()
}

/// Runs `read` on the first active scene state whose name hashes to `name_crc`. The active
/// states move whenever one is set or cleared, so the state is only lent for the call.
pub fn with_active_scene_state<R>(name_crc: u32, read: impl FnOnce(&SceneState) -> R) -> Option<R> {
    let active = &game_globals().g_StateObject_SceneState.category.active_scene_states;
    (0..active.len())
        .filter_map(|i| active.get(i))
        .find(|state| state.name.get_crc() == name_crc)
        .map(read)
}

/// A scene state: its name and the state it is in, e.g. `q020` and `RUN_1`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SceneStateEntry {
    pub name: String,
    pub state: String,
}

/// Every active scene state.
pub fn active_scene_states() -> Vec<SceneStateEntry> {
    entries(game_globals().g_StateObject_SceneState.category.active_scene_states.as_slice())
}

/// Every defined scene state, active or not.
pub fn defined_scene_states() -> Vec<SceneStateEntry> {
    entries(game_globals().g_StateObject_SceneState.category.all_scene_states.as_slice())
}

fn entries(states: &[SceneState]) -> Vec<SceneStateEntry> {
    states
        .iter()
        .map(|state| {
            let combined = state.get_combined_name_as_string();
            match combined.split_once('/') {
                Some((name, state)) => SceneStateEntry {
                    name: name.to_string(),
                    state: state.to_string(),
                },
                None => SceneStateEntry {
                    name: combined,
                    state: String::new(),
                },
            }
        })
        .collect()
}

impl From<HashedString> for State {
    fn from(value: HashedString) -> Self {
        let mut result: State = unsafe { transmute([0u8; size_of::<State>()]) };
        result.crc = unsafe { transmute_copy(&value.get_crc()) };
        result.state_key = value;
        result.state_value = 0;
        result
    }
}

impl State {
    /// Builds a zeroed [`State`] and initialises it from a raw CRC via the
    /// engine's `hap_State_init_state_by_crc`. The inner [`HashedString`]
    /// releases its refcount automatically on drop.
    pub fn from_crc(crc: u32) -> Self {
        unsafe {
            let mut state: State = zeroed();
            hap_State_init_state_by_crc(&mut state, transmute_copy(&crc));
            state
        }
    }
}

impl SceneState {
    /// Creates and inserts a custom [`SceneState`] into the global Scene State System.
    ///
    /// ```no_run
    /// use nierbindings::bindings::hap::SceneState;
    ///
    /// if SceneState::new("MyQuest", "EXIST").is_some() {
    ///     println!("Scene state successfully created and inserted.");
    /// } else {
    ///     println!("Failed to create scene state.");
    /// }
    /// ```
    #[allow(clippy::new_ret_no_self)]
    pub fn new(name: &str, state: &str) -> Option<()> {
        unsafe {
            let mut scene_state: SceneState = zeroed();
            let scene_state_opt =
                CreateSceneStateNameFromString(&mut scene_state, name.as_cstring().as_cptr());
            if let Some(scene_state) = scene_state_opt.as_mut() {
                scene_state.name = HashedStr::new(name)?.into_handle();
                scene_state.state = HashedStr::new(state)?.into_handle();
                let combined = format!("{}/{}", name, state);
                scene_state.name_state_combined = HashedStr::new(&combined)?.into_handle();
                let system = &mut game_globals().g_StateObject_SceneState;
                InsertSceneState(&mut system.category.all_scene_states, scene_state);
                system.category.all_scene_states.sort_by(|a, b| {
                    // sorting for the binary search after inserting used in hap::scene_state::SceneState::FindSceneStateBinarySearch
                    let a_name_crc = if !a.name.inner.is_null() {
                        a.name.get_crc()
                    } else {
                        0
                    };
                    let b_name_crc = if !b.name.inner.is_null() {
                        b.name.get_crc()
                    } else {
                        0
                    };

                    if a_name_crc != b_name_crc {
                        if a_name_crc < b_name_crc {
                            Ordering::Less
                        } else {
                            Ordering::Greater
                        }
                    } else {
                        let a_state_crc = if !a.state.inner.is_null() {
                            a.state.get_crc()
                        } else {
                            0
                        };
                        let b_state_crc = if !b.state.inner.is_null() {
                            b.state.get_crc()
                        } else {
                            0
                        };
                        if a_state_crc < b_state_crc {
                            Ordering::Less
                        } else if a_state_crc > b_state_crc {
                            Ordering::Greater
                        } else {
                            Ordering::Equal
                        }
                    }
                });
                Some(())
            } else {
                None
            }
        }
    }

    /// The scene state's combined name `name/state`, such as `q020/RUN_1`; `[NO HASHEDSTRING]` when it has none.
    pub fn get_combined_name_as_string(&self) -> String {
        if self.name_state_combined.inner.is_null() {
            "[NO HASHEDSTRING]".to_owned()
        } else {
            self.name_state_combined.to_string()
        }
    }
}

/// Sets only the `name` of `out_scene_state` to the interned `name_buffer`, overwriting the old name without releasing it.
///
/// # Safety
/// The hashed string pool must be initialized; `out_scene_state.name` should be empty to avoid leaking a prior handle.
pub unsafe fn create_scene_state_name_from_quest_name_buffer(
    out_scene_state: &mut SceneState,
    name_buffer: &CStr,
) {
    // SAFETY: `out_scene_state` is uniquely borrowed and `name_buffer` is NUL-terminated.
    unsafe { CreateSceneStateNameFromString(out_scene_state, name_buffer.as_cptr()) };
}

/// The text of the interned string whose crc is `crc`, else the combined name of the defined scene state with that crc; empty for 0 and `[Unknown CRC]` when neither exists.
pub fn get_string_from_crc(crc: u32) -> String {
    if crc == 0 {
        return String::new();
    }
    let state = State::from_crc(crc);
    if !state.state_key.inner.is_null() {
        return state.state_key.to_string();
    }
    if let Some(name) = defined_scene_state_name_by_combined_crc(crc) {
        return name;
    }
    "[Unknown CRC]".to_string()
}

/// Text of the hashed string whose crc is `state`, `None` when no hashed string has it.
#[allow(deprecated)]
pub fn action_state_text(state: hap_action_state) -> Option<String> {
    let text = unsafe { lib_HashedString_GetActionStateStringByCrc(state) };
    unsafe { text.as_ref() }.and_then(|text| text.to_string().ok())
}

/// A 64-bit hash of the active scene states, built from their count and the crc of each combined name, in list order.
pub fn active_scene_state_fingerprint() -> u64 {
    let system = &game_globals().g_StateObject_SceneState;
    let active = &system.category.active_scene_states;
    let mut fp: u64 = active.len() as u64;
    for i in 0..active.len() {
        let Some(state) = active.get(i) else {
            continue;
        };
        fp = fp
            .rotate_left(1)
            .wrapping_add(state.name_state_combined.get_crc() as u64);
    }
    fp
}

/// For each of `ids` that is the crc of a defined scene state's combined name, that name and whether the state is active; other ids are left out.
pub fn scene_state_tokens(_scene: &Scene<'_>, ids: &[u32]) -> BTreeMap<u32, (String, bool)> {
    let mut missing: BTreeSet<_> = ids.iter().copied().collect();
    let mut found = BTreeMap::new();
    if missing.is_empty() { return found }
    let category = &game_globals().g_StateObject_SceneState.category;
    for state in category.all_scene_states.as_slice() {
        let id = state.name_state_combined.get_crc();
        if missing.remove(&id) {
            found.insert(id, (state.get_combined_name_as_string(), false));
            if missing.is_empty() { break }
        }
    }
    if !found.is_empty() {
        for state in category.active_scene_states.as_slice() {
            if let Some((_, active)) = found.get_mut(&state.name_state_combined.get_crc()) {
                *active = true;
            }
        }
    }
    found
}

/// Mirrors `hap::scene_state::SceneStateSystem::TokenCategory::getTokenMatchStatus`:
/// a group token's id resolves against `all_scene_states` (the definitions), not the active set.
pub fn defined_scene_state_name_by_combined_crc(crc: u32) -> Option<String> {
    let system = &game_globals().g_StateObject_SceneState;
    let all = &system.category.all_scene_states;
    for i in 0..all.len() {
        let Some(state) = all.get(i) else {
            continue;
        };
        if state.name_state_combined.get_crc() == crc {
            return Some(state.get_combined_name_as_string());
        }
    }
    None
}
