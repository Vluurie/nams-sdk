use std::mem::size_of;

use nierbindings::abi::Abi;

/// Which camera runs.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
#[repr(u8)]
pub enum CameraMode {
    Gameplay = 0,
    Freecam = 1,
}

impl CameraMode {
    #[doc(hidden)]
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            1 => Self::Freecam,
            _ => Self::Gameplay,
        }
    }
}

/// Returned by the camera-tick callback.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct CameraTickConfig {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// [`CameraMode`] discriminant encoded as a raw byte.
    #[doc(hidden)]
    pub camera_mode: u8,
    /// Sub-mode of the free camera: `0` camera, `2` modes menu.
    pub freecam_mode: u32,
    /// Sets the debug camera flag `DBG_CAMERA_MODE`.
    pub freecam_dev_mode: bool,
}

impl CameraTickConfig {
    /// A camera-tick result: `camera_mode` picks the gameplay or the free camera, `freecam_mode` the
    /// free camera's sub-mode (`0` camera, `2` with the modes menu), and `freecam_dev_mode` keeps the
    /// debug camera flag `DBG_CAMERA_MODE` set while it is returned.
    pub const fn new(camera_mode: CameraMode, freecam_mode: u32, freecam_dev_mode: bool) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            camera_mode: camera_mode as u8,
            freecam_mode,
            freecam_dev_mode,
        }
    }

    /// The camera this config runs; a raw value other than 1 reads as `CameraMode::Gameplay`.
    pub const fn camera_mode(&self) -> CameraMode {
        CameraMode::from_raw(self.camera_mode)
    }
}

impl Default for CameraTickConfig {
    fn default() -> Self {
        Self::new(CameraMode::Gameplay, 0, false)
    }
}
