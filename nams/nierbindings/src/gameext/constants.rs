//! Shared numeric constants.

/// Unit float value (`1.0`).
pub const CONST_ONE: f32 = 1.0;

/// Float value `1.2`.
pub const CONST_1_2: f32 = 1.2;

/// Twenty degrees in radians (`0.34906584`).
pub const CONST_RAD_20_DEG: f32 = 0.34906584;

/// Float value `0.15`.
pub const CONST_0_15: f32 = 0.15;

/// One 60 Hz frame step in seconds (1/60 s).
pub const FRAME_STEP_60FPS: f32 = 0.016_666_668;

/// Scaling factor mapping a 24-bit unsigned integer to the unit interval.
pub const RNG_TO_UNIT: f32 = 5.960_465e-8;

/// Degrees-to-radians conversion factor (pi / 180).
pub const DEG_TO_RAD: f32 = 0.017_453_292;

/// Radians-to-degrees conversion factor (180 / pi).
pub const RAD_TO_DEG: f32 = 57.295_78;

/// 0.1 degrees in radians.
pub const RAD_0_1_DEG: f32 = 0.001_745_329_2;

/// 0.5 degrees in radians.
pub const RAD_0_5_DEG: f32 = 0.008_726_646;

/// 1 degree in radians.
pub const RAD_1_DEG: f32 = 0.017_453_292;

/// 2 degrees in radians.
pub const RAD_2_DEG: f32 = 0.034_906_585;

/// 5 degrees in radians.
pub const RAD_5_DEG: f32 = 0.087_266_46;

/// 10 degrees in radians.
pub const RAD_10_DEG: f32 = 0.174_532_92;

/// 20 degrees in radians.
pub const RAD_20_DEG: f32 = 0.349_065_84;

/// 30 degrees in radians.
#[allow(clippy::approx_constant)]
pub const RAD_30_DEG: f32 = 0.523_598_8;

/// 40 degrees in radians.
pub const RAD_40_DEG: f32 = 0.698_131_7;

/// 120 degrees in radians.
pub const RAD_120_DEG: f32 = 2.094_395_2;

/// 135 degrees in radians.
pub const RAD_135_DEG: f32 = 2.356_194_5;
