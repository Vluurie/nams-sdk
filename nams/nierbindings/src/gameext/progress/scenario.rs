//! Scenario flags and variables: the named switches and numbers the story keeps. The names are
//! declared in the hap's documents, scripts read and write them by name, and changed values are
//! saved.

use std::collections::HashSet;

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{ScenarioFlags_set, lib_tr_Variant_GetIntPtr};
use crate::bindings::lib::variants::Variant;
use crate::game_globals;
use crate::gameext::HashedStr;
use crate::gameext::phasegroups::all_phase_groups;
use crate::gameext::scenestate::{crc32, crc32_ci};

/// The name of the subphase in `all_phase_groups` whose name has `id` as its case-insensitive 31-bit crc, `None` when none has.
pub fn subphase_name_for_id(id: i32) -> Option<String> {
    all_phase_groups()
        .iter()
        .flat_map(|g| &g.subphases)
        .find(|s| crc32_ci(&s.name) as i32 == id)
        .map(|s| s.name.clone())
}

impl Variant {
    /// The number this variant holds, converted to an int first if it holds
    /// another type. `None` when it holds nothing convertible.
    pub fn int_mut(&mut self) -> Option<&mut i32> {
        #[allow(deprecated)]
        unsafe {
            lib_tr_Variant_GetIntPtr(self).as_mut()
        }
    }
}

/// Reads a scenario flag declared in the game's (or a mod's) `ScenarioFlag`
/// document. `None` when no flag of that name exists.
pub fn scenario_flag(name: &str) -> Option<bool> {
    let target = crc32(name);
    let flags = &game_globals().g_ScenarioFlags;
    for i in 0..flags.len() {
        let pair = flags.get(i)?;
        if pair.a.get_crc() == target {
            return Some(pair.b);
        }
    }
    None
}

/// Every scenario flag once, with the value scripts read.
///
/// `ScenarioFlags::set` inserts a new entry in front of the older ones of the same name instead
/// of overwriting them, so a flag the story set several times is in the table several times.
/// Readers such as `MiscState::setvar` and the condition `Eval` take the first entry of a name.
pub fn scenario_flags() -> Vec<(String, bool)> {
    let flags = &game_globals().g_ScenarioFlags;
    let mut seen = HashSet::new();
    (0..flags.len())
        .filter_map(|i| flags.get(i))
        .filter(|pair| seen.insert(pair.a.get_crc()))
        .map(|pair| (pair.a.to_string(), pair.b))
        .collect()
}

/// A 64-bit hash of the scenario flags and variables, built from their counts, each flag's name crc and value and each variable's name crc and int value, in table order.
pub fn scenario_fingerprint() -> u64 {
    let flags = &game_globals().g_ScenarioFlags;
    let variables = &mut game_globals().g_hap_VariantMap;
    let mut fp = (flags.len() as u64) << 32 | variables.len() as u64;
    for i in 0..flags.len() {
        if let Some(pair) = flags.get(i) {
            fp = fp
                .rotate_left(5)
                .wrapping_add(pair.a.get_crc() as u64 * 2 + pair.b as u64);
        }
    }
    for i in 0..variables.len() {
        let crc = variables[i].a.get_crc() as u64;
        let value = variables[i].b.int_mut().map_or(0, |v| *v as u32 as u64);
        fp = fp.rotate_left(7).wrapping_add(crc ^ (value << 32));
    }
    fp
}

/// Every scenario variable whose value reads as an int, with its name and that value, in table order.
pub fn scenario_vars() -> Vec<(String, i32)> {
    let variables = &mut game_globals().g_hap_VariantMap;
    (0..variables.len())
        .filter_map(|i| {
            let name = variables[i].a.to_string();
            variables[i].b.int_mut().map(|v| (name, *v))
        })
        .collect()
}

/// Switches a scenario flag on or off. Returns `false` when no flag of that
/// name exists — the game only knows the flags its documents declare.
#[allow(deprecated)]
pub fn set_scenario_flag(name: &str, value: bool) -> bool {
    let target = crc32(name);
    let flags = &mut *game_globals().g_ScenarioFlags;
    if !(0..flags.len()).any(|i| flags[i].a.get_crc() == target) {
        return false;
    }
    let Some(mut hashed) = HashedStr::new(name).map(HashedStr::into_handle) else {
        return false;
    };
    let mut flag = value;
    unsafe { ScenarioFlags_set(flags, &mut hashed, &mut flag) };
    true
}

fn scenario_var_mut(name: &str) -> Option<&'static mut i32> {
    let target = crc32(name);
    let variables = &mut game_globals().g_hap_VariantMap;
    let len = variables.len();
    let index = (0..len).find(|&i| variables[i].a.get_crc() == target)?;
    variables[index].b.int_mut()
}

/// Reads a scenario variable. `None` when no variable of that name exists.
pub fn scenario_var(name: &str) -> Option<i32> {
    scenario_var_mut(name).map(|v| *v)
}

/// Writes a scenario variable. Returns `false` when no variable of that name
/// exists.
pub fn set_scenario_var(name: &str, value: i32) -> bool {
    match scenario_var_mut(name) {
        Some(slot) => {
            *slot = value;
            true
        }
        None => false,
    }
}

/// Adds to a scenario variable, like the `var_add` a script would call.
pub fn add_scenario_var(name: &str, delta: i32) -> bool {
    match scenario_var_mut(name) {
        Some(slot) => {
            *slot = slot.saturating_add(delta);
            true
        }
        None => false,
    }
}
