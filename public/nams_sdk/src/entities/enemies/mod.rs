//! Enemy and boss entity type aliases.

#![forbid(unsafe_code)]

pub mod bosses;
pub mod machines;
pub mod yorha;

use nierbindings::bindings::cModel::Behavior::EmBase::EmBase;
use nierbindings::bindings::lib::StaticArrays::EmParts;

pub use bosses::{
    Auguste, Beauvoir, Emil, Engels, Eve, Grun, GrunCore, KoshiRoshi, Marx, RedGirl, SphereBoss,
};
pub use machines::{
    GoliathBiped, GoliathFlyer, GoliathTank, MediumBiped, MediumQuadruped, MultiLegMediumModel,
    ReverseJointedGoliath, SmallBiped, SmallFlyer, SmallSphere, Stubby,
};
pub use yorha::{EnemyFlightUnit, YorhaEnemy};

/// Base class of enemy machines and bosses (`EmBase`).
pub type Enemy = EmBase;

/// Bone-attached enemy part actor (`EmParts`).
pub type EnemyPart = EmParts;
