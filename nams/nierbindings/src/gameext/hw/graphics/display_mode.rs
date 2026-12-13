use crate::bindings::Hw::{GraphicsDeviceStruct, cGraphicDeviceWinBase, eDisplayMode};
use crate::bindings::funcgen::Funcs::ApplyRequestedDisplayMode;
use crate::{game_globals, zeroed_unchecked};

impl cGraphicDeviceWinBase {
    /// The display request matching what the device currently runs.
    pub fn display_request(&self) -> GraphicsDeviceStruct {
        let mut request: GraphicsDeviceStruct = unsafe { zeroed_unchecked() };
        request.resolution_width = self.requested_width;
        request.resolution_height = self.requested_height;
        request.refreshRate = self.requested_refresh_rate;
        request.m_iMsaaLevelIndex = self.m_iMsaaLevelIndex;
        request.screenMode = self.display_mode;
        request.vsyncDisabled = self.vsync_disabled as i32;
        request
    }
}

impl GraphicsDeviceStruct {
    /// Hands this display request to the device, which rebuilds the swapchain at the next present; false when there is no graphics device or it refuses the request in its current window state, and a pending rebuild does not hold it back.
    #[allow(deprecated)]
    pub fn apply(&mut self) -> bool {
        unsafe { ApplyRequestedDisplayMode(self) }.get()
    }
}

fn device() -> Option<&'static cGraphicDeviceWinBase> {
    let graphics = unsafe { game_globals().g_GraphicsGlobals.m_pGraphics.as_ref() }?;
    let device = unsafe { graphics.m_pGraphicalDevice.as_ref() }?;
    Some(device)
}

/// A display request or window resize is waiting for the next present to rebuild the swapchain.
pub fn display_rebuild_pending() -> bool {
    device().is_some_and(|d| d.m_bAcquiredFullScreen.get() || d.resize_pending != 0)
}

/// The device's display mode is exclusive fullscreen.
pub fn exclusive_fullscreen() -> bool {
    device().is_some_and(|d| d.display_mode == eDisplayMode::DISPLAY_MODE_FULLSCREEN)
}

/// The size of the swap chain's back buffer, while the display has one.
pub fn back_buffer_size() -> Option<(i32, i32)> {
    let graphics = unsafe { game_globals().g_GraphicsGlobals.m_pGraphics.as_ref() }?;
    let display = &graphics.display.base;
    (display.width > 0 && display.height > 0).then_some((display.width, display.height))
}

/// Game thread only. Hands the engine loop a display request built from the device's current
/// values after `modify` edited it; the loop then recreates the swapchain and every
/// display-sized target on its next pass, the same path the game's screen options use. An
/// unchanged request still triggers the recreate. Refused (false) while a rebuild is still
/// pending, or while the window state makes the game refuse it; retry on a later frame.
pub fn request_display_mode(modify: impl FnOnce(&mut GraphicsDeviceStruct)) -> bool {
    let Some(device) = device() else {
        return false;
    };
    if device.m_bAcquiredFullScreen.get() || device.resize_pending != 0 {
        return false;
    }
    let mut request = device.display_request();
    modify(&mut request);
    request.apply()
}

/// Requests the display mode the device runs now once more, so the swapchain is rebuilt at the next present; false without a device, while a rebuild is pending, or when the device refuses it.
pub fn reapply_display_mode() -> bool {
    request_display_mode(|_| {})
}
