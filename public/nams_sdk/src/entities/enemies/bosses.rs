//! Boss entity type aliases verified against Unit Data (`EmList.bxm` and `ui_pause_us.dat`).

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::EmBase::{
    Em1000, Em1010, Em1100, Em2100, Em3000, Em4000, Em4000Core, Em5000, Em7000, Em8000, Em8800,
};

/// Marx (`Em1000`, `PAUSE_ENEMY_0300`).
pub type Marx = Em1000;

/// Emil (`Em1010`, `PAUSE_ENEMY_0400`).
pub type Emil = Em1010;

/// Engels (`Em1100`, `PAUSE_ENEMY_0310`).
pub type Engels = Em1100;

/// Auguste (`Em2100`, `PAUSE_ENEMY_0270`).
pub type Auguste = Em2100;

/// Beauvoir / Simone (`Em3000`, `PAUSE_ENEMY_0290` / `PAUSE_ENEMY_0290_US`).
pub type Beauvoir = Em3000;

/// Grün (`Em4000`, `PAUSE_ENEMY_0320`).
pub type Grun = Em4000;

/// Destructible core attached to Grün (`Em4000Core`).
pub type GrunCore = Em4000Core;

/// Eve (`Em5000`, `PAUSE_ENEMY_0330`).
pub type Eve = Em5000;

/// Red Girl (`Em7000`, `PAUSE_ENEMY_0350`).
pub type RedGirl = Em7000;

/// So-Shi / Boku-Shi / Ko-Shi / Ro-Shi (`Em8000`, `PAUSE_ENEMY_0210`..`0250`).
pub type KoshiRoshi = Em8000;

/// Hegel (`PAUSE_ENEMY_0260`) and Emil Clones (`PAUSE_ENEMY_0401`) (`Em8800`).
pub type SphereBoss = Em8800;
