//! Machine enemy entity type aliases verified against Unit Data (`EmList.bxm` and `ui_pause_us.dat`).

#![forbid(unsafe_code)]

use nierbindings::bindings::cModel::Behavior::EmBase::{
    Em0000, Em0010, Em0020, Em0030, Em0040, Em0050, Em0060, Em0080, Em0110, Em0120, Em2001,
};

/// Small Stubby (`Em0000`, `PAUSE_ENEMY_0000`).
pub type Stubby = Em0000;

/// Medium Biped (`Em0010`, `PAUSE_ENEMY_0010`).
pub type MediumBiped = Em0010;

/// Multi-leg Medium Model (`Em0020`, `PAUSE_ENEMY_0030`).
pub type MultiLegMediumModel = Em0020;

/// Small Flyer (`Em0030`, `PAUSE_ENEMY_0040`).
pub type SmallFlyer = Em0030;

/// Goliath Biped (`Em0040`, `PAUSE_ENEMY_0060`).
pub type GoliathBiped = Em0040;

/// Small Biped (`Em0050`, `PAUSE_ENEMY_0070`).
pub type SmallBiped = Em0050;

/// Medium Quadruped (`Em0060`, `PAUSE_ENEMY_0090`).
pub type MediumQuadruped = Em0060;

/// Reverse-jointed Goliath (`Em0080`, `PAUSE_ENEMY_0100`).
pub type ReverseJointedGoliath = Em0080;

/// Goliath Tank (`Em0110`, `PAUSE_ENEMY_0190`).
pub type GoliathTank = Em0110;

/// Goliath Flyer (`Em0120`, `PAUSE_ENEMY_0200`).
pub type GoliathFlyer = Em0120;

/// Small Sphere (`Em2001`, `PAUSE_ENEMY_0130`).
pub type SmallSphere = Em2001;
