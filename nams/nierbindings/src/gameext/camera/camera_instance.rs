use crate::bindings::Hw::{LightAndCameraRelManager, cVec3};
use crate::bindings::Math::{Matrix4x4f, cVec4};
use crate::bindings::cModel::cModelWork::Camera::cCameraInstance;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    LightAndCameraRelManager_end_commu, LightAndCameraRelManager_start_commu,
};

impl cCameraInstance {
    /// Distance from the camera to the near clip plane in world units, one of the values the projection matrix is built from.
    pub fn near(&self) -> f32 {
        self.m_flNear
    }

    /// Distance from the camera to the far clip plane in world units, one of the values the projection matrix is built from.
    pub fn far(&self) -> f32 {
        self.m_flFar
    }

    /// The vertical field of view in radians the projection matrix is built from; the camera
    /// stores it when it commits its view.
    pub fn fov(&self) -> f32 {
        self.FOV
    }

    /// World-to-view matrix, a right-handed look-at from the eye to the target, rebuilt at every matrix update.
    pub fn view(&self) -> &Matrix4x4f {
        &self.m_View
    }

    /// Inverse of the view matrix, the camera's placement in the world; its last row is the eye position.
    pub fn view_inverse(&self) -> &Matrix4x4f {
        &self.m_ViewInverse
    }

    /// Perspective projection matrix built from the vertical field of view, the aspect ratio and the near and far planes.
    pub fn projection(&self) -> &Matrix4x4f {
        &self.m_Projection
    }

    /// The view-projection matrix of the update before the latest one, copied when that update keeps the previous matrix.
    pub fn old_view_proj(&self) -> &Matrix4x4f {
        &self.m_OldViewProjection
    }

    /// The eye position in world units, read from the last row of the inverse view matrix.
    pub fn position(&self) -> cVec4 {
        self.m_ViewInverse.w
    }

    /// The direction to the right of the view in world space, of length 1.
    pub fn right(&self) -> cVec3 {
        self.m_ViewInverse.x.into()
    }

    /// The up direction of the view in world space, of length 1.
    pub fn up(&self) -> cVec3 {
        self.m_ViewInverse.y.into()
    }

    /// The direction the view looks along in world space, of length 1.
    pub fn forward(&self) -> cVec3 {
        let back = self.m_ViewInverse.z;
        cVec3::new(-back.x, -back.y, -back.z)
    }
}

impl LightAndCameraRelManager {
    /// Starts communication sequence `kind` on this manager.
    #[allow(deprecated)]
    pub fn start_commu(&mut self, kind: i32) -> bool {
        // SAFETY: `self` is exclusively borrowed.
        unsafe { LightAndCameraRelManager_start_commu(self, kind) }
    }

    /// Ends communication sequence `kind` on this manager.
    #[allow(deprecated)]
    pub fn end_commu(&mut self, kind: i32) {
        // SAFETY: `self` is exclusively borrowed.
        unsafe { LightAndCameraRelManager_end_commu(self, kind) };
    }
}
