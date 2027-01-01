//! Shared numeric constants.

/// Unit float value (`1.0`).
pub const CONST_ONE: f32 = 1.0;

/// Negative unit float value (`-1.0`).
pub const CONST_NEG_ONE: f32 = -1.0;

/// Float value `1.2`.
pub const CONST_1_2: f32 = 1.2;

/// Twenty degrees in radians (`0.34906584`).
pub const CONST_RAD_20_DEG: f32 = 0.34906584;

/// Float value `0.15`.
pub const CONST_0_15: f32 = 0.15;

/// Float value `0.5`.
pub const CONST_HALF: f32 = 0.5;

/// Float value `2.0`.
pub const CONST_TWO: f32 = 2.0;

/// Float value `10.0`.
pub const CONST_TEN: f32 = 10.0;

/// Float value `30.0`.
pub const CONST_30: f32 = 30.0;

/// Float value `75.0`.
pub const CONST_75: f32 = 75.0;

/// Float value `-75.0`.
pub const CONST_NEG_75: f32 = -75.0;

/// Default display refresh rate in Hz (`60.0`).
pub const DEFAULT_REFRESH_RATE_60: f32 = 60.0;

/// Numerator converting movie frame counts to 60 fps (`60000.0`).
pub const MOVIE_FRAME_RATE_NUMERATOR_60: f32 = 60000.0;

/// Float value `0.001`.
pub const CONST_0_001: f32 = 0.001;

/// Float value `-0.001`.
pub const CONST_NEG_0_001: f32 = -0.001;

/// Float value `0.01`.
pub const CONST_0_01: f32 = 0.01;

/// Float value `0.03`.
pub const CONST_0_03: f32 = 0.03;

/// Float value `-0.03`.
pub const CONST_NEG_0_03: f32 = -0.03;

/// Float value `0.1`.
pub const CONST_0_1: f32 = 0.1;

/// Float value `0.2`.
pub const CONST_0_2: f32 = 0.2;

/// Byte channel maximum (`255.0`).
pub const CONST_255: f32 = 255.0;

/// Inverse byte channel scale (`1.0 / 255.0`).
pub const CONST_INV_255: f32 = 1.0 / 255.0;

/// NTSC 60 Hz frame step in seconds (`1001 / 60000`).
pub const NTSC_FRAME_STEP: f32 = 0.016_683_351;

/// Two NTSC 60 Hz frame steps in seconds (`1001 / 30000`).
pub const NTSC_TWO_FRAME_STEP: f32 = 0.033_366_702;

/// Half NTSC frame rate (`29.97`).
pub const NTSC_FPS_HALF: f32 = 29.97;

/// Audio sync negative speed bias factor (`1.8991`).
pub const AUDIO_SYNC_NEG_BIAS: f32 = 1.8991;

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

/// 50 degrees in radians.
pub const RAD_50_DEG: f32 = 0.872_664_63;

/// 0.01 degrees in radians.
pub const DEG_TO_RAD_0_01: f32 = 0.000_174_532_94;

/// 120 degrees in radians.
pub const RAD_120_DEG: f32 = 2.094_395_2;

/// 135 degrees in radians.
pub const RAD_135_DEG: f32 = 2.356_194_5;
