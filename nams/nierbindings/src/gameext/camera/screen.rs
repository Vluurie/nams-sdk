//! A world position on the screen.
//!
//! The camera's view-projection takes a point in the world to clip space, and the screen size takes
//! it on to pixels. A point behind the camera has no place on the screen.

use crate::bindings::cModel::Behavior::Behavior;
use crate::game_globals;

/// Minimum supported display aspect ratio (5:4).
pub const MIN_ASPECT_RATIO_5_TO_4: f32 = 1.25;

fn vertical_letterbox() -> (f32, f32) {
    let (w, h) = match unsafe { game_globals().g_GraphicsGlobals.m_pGraphics.as_ref() } {
        Some(graphics) => (
            graphics.display.base.width as f32,
            graphics.display.base.height as f32,
        ),
        None => (0.0, 0.0),
    };
    let inner = (w / h) * h * 0.8;
    ((h - inner) * 0.5, inner)
}

/// Top black-bar margin in pixels for narrow displays.
pub fn side_black_margin() -> f32 {
    vertical_letterbox().0
}

/// Bottom edge of the active vertical region in pixels for narrow displays.
pub fn screen_active_bottom() -> f32 {
    let (margin, inner) = vertical_letterbox();
    margin + inner
}

fn world_to_clip(world_pos: [f32; 3], view_proj: [[f32; 4]; 4]) -> [f32; 3] {
    let [x, y, z] = world_pos;
    [
        x * view_proj[0][0] + y * view_proj[1][0] + z * view_proj[2][0] + view_proj[3][0],
        x * view_proj[0][1] + y * view_proj[1][1] + z * view_proj[2][1] + view_proj[3][1],
        x * view_proj[0][2] + y * view_proj[1][2] + z * view_proj[2][2] + view_proj[3][2],
    ]
}

fn clip_to_screen(clip_pos: [f32; 3], screen_dim: [f32; 2]) -> [f32; 2] {
    if clip_pos[2] < 0.0 {
        return [f32::INFINITY, f32::INFINITY];
    }

    [
        (clip_pos[0] / clip_pos[2] + 1.0) / 2.0 * screen_dim[0],
        (-clip_pos[1] / clip_pos[2] + 1.0) / 2.0 * screen_dim[1],
    ]
}

/// Projection of a [`Behavior`]'s position onto the screen.
pub trait W2S {
    /// The screen position in pixels for a screen of `screen_dim` (width, height) and the
    /// view-projection matrix `view_proj`. `None` when the position is behind the camera, more
    /// than 100 px left of or above the screen, or more than 150 px right of or below it.
    fn try_world_to_screen_150(
        &self,
        screen_dim: [i32; 2],
        view_proj: [[f32; 4]; 4],
    ) -> Option<[f32; 2]>;
}

impl W2S for Behavior {
    fn try_world_to_screen_150(
        &self,
        win_size: [i32; 2],
        view_proj: [[f32; 4]; 4],
    ) -> Option<[f32; 2]> {
        let pos = clip_to_screen(
            world_to_clip(self.get_pos().to_float_arr(), view_proj),
            [win_size[0] as _, win_size[1] as _],
        );
        if pos[0] < win_size[0] as f32 + 150.0
            && pos[0] > -100.0
            && pos[1] < win_size[1] as f32 + 150.0
            && pos[1] > -100.0
        {
            Some(pos)
        } else {
            None
        }
    }
}
