//! # Scroll move manager
//!
//! Wrappers around the engine's world-rotation service. Some interiors are built
//! as a ring the player walks around the inside of. Rather than curve gravity,
//! the engine turns the environment underneath the player and moves the player
//! back by the inverse amount, so they stay put relative to the floor while the
//! world scrolls past. This manager owns that rotation.
//!
//! ## What it holds
//!
//! A single instance is allocated with the scene. It keeps a handle to the player
//! it is rotating around, a small list of background objects that make up the
//! rotating environment, the player's position from the previous frame (the
//! difference drives how far to turn), and the accumulated rotation.
//!
//! ## Lifetime
//!
//! The manager starts disabled. Entering a rotating area binds it to the current
//! player and seeds it with the first background object; further objects are
//! added as they stream in. Leaving the area, or any transition that tears the
//! area down, resets it back to disabled and drops both the player handle and the
//! object list.
//!
//! Binding only takes effect while the manager is disabled, so a rebind has to
//! reset first. The player handle is captured once at bind time and is not
//! refreshed afterwards — if that player is replaced while the area is still
//! running, the manager is left pointing at an entity that no longer exists and
//! silently stops updating. [`Self::set_player_handle`] exists for exactly that
//! case.
//!
//! ## Who uses it
//!
//! The rotation itself is driven from the player's own update, and only while
//! that player is the controlled one. Beyond that, the enabled flag acts as an
//! engine-wide "the world is currently turning" query: movement and pathing
//! consult it before working in world space, effect and weather systems
//! counter-rotate against it so directional effects still line up, and the camera
//! reads its position and orientation instead of deriving them from the player.
//!
//! Two modes exist. Inside the areas that define a path, the environment itself
//! is turned. Outside them the geometry is left alone and only the camera basis
//! is rotated, by a fixed amount per area.
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::Entity;
use crate::bindings::cModel::Behavior::cObj;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::bindings::cModel::ScrollMoveManagerImplement;
use crate::{game_globals, zeroed_unchecked};

impl ScrollMoveManagerImplement {
    /// Active scroll move manager instance, if allocated.
    pub fn get() -> Option<&'static mut Self> {
        let ptr = *game_globals().g_pScrollMoveManager;
        // SAFETY: global points to the scene-owned scroll move manager when non-null.
        unsafe { ptr.as_mut() }
    }

    /// Per-frame update — rotates the Bunker geometry around the player.
    pub fn update(&mut self) {
        unsafe { ((*self.pVt).Update)(self) }
    }

    /// The master gate; everything bails out when this is 0.
    pub fn is_enabled(&mut self) -> bool {
        unsafe { ((*self.pVt).IsEnabled)(self) != 0 }
    }

    /// Binds the manager to a player and seeds the bg array with `bg`.
    ///
    /// No-op while already enabled — call [`Self::reset`] first to rebind.
    pub fn start(&mut self, player: &mut Entity, bg: &mut cObj) {
        unsafe { ((*self.pVt).Start)(self, player, bg) }
    }

    /// Appends a background object. Requires the manager to already be enabled.
    pub fn add_bg_object(&mut self, bg: &mut cObj) {
        unsafe { ((*self.pVt).AddBgObject)(self, bg) }
    }

    /// Clears the enable flag, the player handle and the bg array.
    pub fn reset(&mut self) {
        unsafe { ((*self.pVt).Reset)(self) }
    }

    pub fn camera_pos(&mut self) -> cVec4 {
        unsafe {
            let mut out: cVec4 = zeroed_unchecked();
            ((*self.pVt).GetCameraPos)(self, &mut out);
            out
        }
    }

    /// Matrix of the first live background object, or `None` when there is none.
    pub fn bg_matrix(&mut self) -> Option<Matrix4x4f> {
        unsafe {
            let mut out: Matrix4x4f = zeroed_unchecked();
            ((*self.pVt).GetBgMatrix)(self, &mut out)
                .get()
                .then_some(out)
        }
    }

    /// Pushes euler angles to the global camera.
    pub fn set_camera_euler(&mut self, euler: &mut cVec4) {
        unsafe { ((*self.pVt).SetCameraEuler)(self, euler) }
    }

    /// Repoint the manager at a different player entity.
    ///
    /// Only `Start` writes this, and it's unreachable once the Bunker is running, so after a
    /// player swap the cached handle is dead and the camera stops following. Written directly
    /// because `Start` would also wipe the bg array and re-rotate the geometry.
    pub fn set_player_handle(&mut self, handle: EntityHandle) {
        self.hPlayer = handle;
    }
}
