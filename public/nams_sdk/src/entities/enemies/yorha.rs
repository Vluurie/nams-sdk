//! Hostile YoRHa android and enemy flight unit type aliases.

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::EmBase::{Em1050, Em1090};

/// Hostile YoRHa androids (`Em1050`, `eObj::em1050`..`em1074`).
pub type YorhaEnemy = Em1050;

/// Enemy Flight Unit (`Em1090`, `eObj::em1090`).
pub type EnemyFlightUnit = Em1090;
