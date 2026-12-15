//! Contains methods for math like [Hw::cVec3] or [Math::Matrix4x4f] related things

use std::mem::transmute;
use std::ptr::from_ref;

use crate::{
    bindings::{
        Fw::cBoundingBox,
        Hw::{self, cVec3},
        Math::{self, Matrix4x4f, cVec4},
        cModel::cModelWork::Camera::EulerOrder,
        funcgen::Funcs::{
            self, Hw_cVec3_CalculateNormalizedVectorAngleRadians, Hw_cVec4_RotateByViewangles,
            createRotationMatrixFromAxisAngle,
            Matrix4x4f_BuildRotationX, Matrix4x4f_BuildRotationY, Matrix4x4f_FromCameraPTU,
            Matrix4x4f_Identity, Matrix4x4f_TransformFirstRowByMatrix,
            Matrix4x4f_Transpose, NormalizeAngle,
            cBoundingBox_overlapsOther,
            cVec4_RotateByDegrees, cVec4_Scale,
        },
    },
    zeroed_unchecked,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Hw_cVec4_TransformCoord, LerpAngle, Matrix4x4f_RotationTowards, RotateVectorAboutAxis,
    SquaredEuclidianDistance, _Matrix4x4f_SetTranslation, cVec4_RotateAboutX,
    cVec4_TransformDirection,
};

/// Extension trait for angle normalization on f32.
pub trait AngleExt {
    /// Wraps an angle to [-PI, PI] using the game's NormalizeAngle function.
    fn normalize_angle(self) -> f32;

    /// Turns this angle towards `target` the shorter way round: by `rate` (at most 1) of the
    /// difference, but by no more than `max_step` radians, and wraps the result to [-PI, PI].
    fn lerp_angle(self, target: f32, rate: f32, max_step: f32) -> f32;
}

impl AngleExt for f32 {
    #[inline]
    fn normalize_angle(self) -> f32 {
        unsafe { NormalizeAngle(self) }
    }

    #[allow(deprecated)]
    fn lerp_angle(self, target: f32, rate: f32, max_step: f32) -> f32 {
        unsafe { LerpAngle(self, target, rate, max_step) }
    }
}

/// The cosine of `x` radians, computed by the C runtime `cosf` linked into NieR:Automata, so the bits match its own results.
#[allow(deprecated)]
pub fn cosf(x: f32) -> f32 {
    unsafe { Funcs::cosf(x) }
}

/// The game's `__libm_sse2_sincosf_`: `(sin, cos)`.
pub fn sincosf(angle: f32) -> (f32, f32) {
    let packed = unsafe { Funcs::__libm_sse2_sincosf_(angle) }.to_bits();
    (
        f32::from_bits(packed as u32),
        f32::from_bits((packed >> 32) as u32),
    )
}

pub use super::crt_math::atan2f;

/// Rounds `x` up to the next whole number; NaN and values of magnitude 2^31 or more come back unchanged, and a negative fraction above -1 gives +0.0.
pub fn game_ceil(x: f32) -> f32 {
    if x.is_nan() || x.abs() >= 2147483648.0 {
        return x;
    }
    let t = x as i32;
    if t == i32::MIN || t as f32 == x {
        return x;
    }
    (t + if x.is_sign_negative() { 0 } else { 1 }) as f32
}

impl Hw::cVec3 {
    ///Converts the vector into a float array
    pub fn to_float_arr(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    /// Adds another vector's xyz components in-place.
    #[inline]
    pub fn add_assign(&mut self, rhs: &cVec3) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }

    /// Adds a cVec4's xyz components in-place (ignores w).
    #[inline]
    pub fn add_assign_vec4(&mut self, rhs: &cVec4) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }

    /// Angle in radians between this vector and `other`. Both vectors are
    /// normalized internally, so their lengths do not matter.
    #[allow(deprecated)]
    pub fn angle_between(&mut self, other: &mut cVec3) -> f32 {
        unsafe { Hw_cVec3_CalculateNormalizedVectorAngleRadians(self, other) }
    }

    /// The squared distance between the xyz of both vectors.
    #[allow(deprecated)]
    pub fn squared_distance_to(&self, other: &cVec3) -> f32 {
        unsafe {
            SquaredEuclidianDistance(
                (self as *const cVec3).cast_mut(),
                (other as *const cVec3).cast_mut(),
            )
        }
    }

    /// The dot product of the xyz of both vectors.
    pub fn dot(&self, other: &cVec3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Length in the ground plane, ignoring y.
    pub fn length_xz(&self) -> f32 {
        (self.x * self.x + self.z * self.z).sqrt()
    }

    /// The yaw that faces along this vector in the ground plane.
    pub fn yaw(&self) -> f32 {
        self.x.atan2(self.z)
    }

    /// This local offset (x right, y up, z forward) turned by `yaw`.
    pub fn rotated_yaw(&self, yaw: f32) -> cVec3 {
        let (sin, cos) = yaw.sin_cos();
        cVec3::new(
            self.x * cos + self.z * sin,
            self.y,
            self.z * cos - self.x * sin,
        )
    }
}

impl Math::cVec4 {
    /// Reinterprets this cVec4 as a &cVec3 (same memory, no copy).
    #[inline]
    pub fn as_vec3(&self) -> &cVec3 {
        unsafe { transmute(self) }
    }

    /// Scales this vector by a scalar, writing into `out`.
    pub fn scale_into(&mut self, out: &mut cVec4, scalar: f32) {
        unsafe {
            cVec4_Scale(out, self, scalar);
        }
    }

    /// Rotates this vector in-place by an angle (reinterprets xyz as cVec3 source).
    pub fn rotate_by_degrees_inplace(&mut self, angle: f32) {
        unsafe {
            let src = self as *mut cVec4 as *mut cVec3;
            cVec4_RotateByDegrees(self, src, angle);
        }
    }

    /// Rotates this vector in-place from world space into the orientation given
    /// by a camera view-angle triple (pitch/yaw/roll), so e.g. a forward unit
    /// vector becomes the camera's look direction.
    pub fn rotate_by_viewangles_inplace(&mut self, viewangles: &mut cVec3) {
        unsafe {
            let this: *mut cVec4 = self;
            Hw_cVec4_RotateByViewangles(this, this, viewangles.into());
        }
    }

    /// Rotates this vector in-place about `axis` by `angle` radians.
    #[allow(deprecated)]
    pub fn rotate_about_axis_inplace(&mut self, axis: &mut cVec4, angle: f32) {
        unsafe {
            let this: *mut cVec4 = self;
            RotateVectorAboutAxis(this, this, axis, angle);
        }
    }

    /// Turns this vector in-place about the x axis by `angle` radians; w becomes 0.
    #[allow(deprecated)]
    pub fn rotate_about_x_inplace(&mut self, angle: f32) {
        unsafe {
            let this: *mut cVec4 = self;
            cVec4_RotateAboutX(this, this, angle);
        }
    }

    /// Transforms this vector in-place by a matrix (reinterprets xyz as cVec3 source).
    #[allow(deprecated)]
    pub fn transform_inplace(&mut self, matrix: &mut Matrix4x4f) {
        unsafe {
            let src = self as *mut cVec4 as *mut cVec3;
            cVec4_TransformDirection(self, src, matrix);
        }
    }

    /// The xyz of this point moved by all four rows of `matrix`, divided by the w that results.
    #[allow(deprecated)]
    pub fn transform_coord(&self, matrix: &Matrix4x4f) -> cVec4 {
        let mut out: cVec4 = unsafe { zeroed_unchecked() };
        unsafe {
            Hw_cVec4_TransformCoord(
                &mut out,
                (self as *const cVec4).cast_mut(),
                (matrix as *const Matrix4x4f).cast_mut(),
            );
        }
        out
    }

    /// The xyz of this vector turned by the rotation rows of `matrix`, without its translation.
    #[allow(deprecated)]
    pub fn transformed_by(&self, matrix: &Matrix4x4f) -> cVec4 {
        let mut out: cVec4 = unsafe { zeroed_unchecked() };
        unsafe {
            cVec4_TransformDirection(
                &mut out,
                (self as *const cVec4).cast_mut().cast::<cVec3>(),
                (matrix as *const Matrix4x4f).cast_mut(),
            );
        }
        out
    }
}

impl Math::Matrix4x4f {
    /// The identity matrix.
    pub fn identity() -> Self {
        let mut out: Self = unsafe { zeroed_unchecked() };
        unsafe { Matrix4x4f_Identity(&mut out) };
        out
    }

    /// The translation of the matrix: the first three values of its fourth row.
    pub fn translation(&self) -> cVec3 {
        cVec3::new(self.w.x, self.w.y, self.w.z)
    }

    /// The camera matrix at `position` looking at `target` with `up`.
    pub fn from_camera_ptu(position: &cVec3, target: &cVec3, up: &cVec3) -> Self {
        let mut out: Self = unsafe { zeroed_unchecked() };
        unsafe {
            Matrix4x4f_FromCameraPTU(
                &mut out,
                (position as *const cVec3).cast_mut(),
                (target as *const cVec3).cast_mut(),
                (up as *const cVec3).cast_mut(),
            )
        };
        out
    }

    /// The rotation that turns `from` towards `to` by `rate` of the angle between them, at most
    /// `max_angle` radians. Where the two point opposite ways, `fallback_from` stands in for
    /// `from` to find the axis. The identity when they already agree or the turn is too small.
    #[allow(deprecated)]
    pub fn rotation_towards(
        from: &cVec4,
        to: &cVec4,
        fallback_from: &cVec4,
        rate: f32,
        max_angle: f32,
    ) -> Self {
        let mut out: Self = unsafe { zeroed_unchecked() };
        unsafe {
            Matrix4x4f_RotationTowards(
                &mut out,
                (from as *const cVec4).cast_mut(),
                (to as *const cVec4).cast_mut(),
                (fallback_from as *const cVec4).cast_mut(),
                rate,
                max_angle,
            );
        }
        out
    }

    /// The rotation about the x axis by `angle` radians.
    pub fn rotation_x(angle: f32) -> Self {
        let mut out: Self = unsafe { zeroed_unchecked() };
        unsafe { Matrix4x4f_BuildRotationX(&mut out, angle) };
        out
    }

    /// Creates a rotation matrix from a float angle.
    pub fn from_angle(angle: f32) -> Self {
        unsafe {
            let mut mat: Self = std::mem::zeroed();
            Matrix4x4f_BuildRotationY(&mut mat, angle);
            mat
        }
    }

    /// The rotation of the euler angles `euler_radians`, turned in `order`; row `w` is
    /// `(0, 0, 0, 1)`.
    pub fn from_euler(euler_radians: &cVec3, order: EulerOrder) -> Self {
        let mut euler = *euler_radians;
        unsafe {
            let mut mat: Self = zeroed_unchecked();
            createRotationMatrixFromAxisAngle(&mut mat, &mut euler, order);
            mat
        }
    }

    /// Sets `self` to the product `self × other`, all 4 rows: a transform local to `other` becomes
    /// one in the space `other` places it in.
    pub fn rotate_inplace(&mut self, other: &Matrix4x4f) {
        // SAFETY: `self` is writable and `other` is only read.
        unsafe {
            let self_ptr = self as *mut Matrix4x4f;
            Matrix4x4f_TransformFirstRowByMatrix(self, self_ptr, from_ref(other).cast_mut());
        }
    }

    /// The product `self × rot`, all 4 rows.
    pub fn with_first_row_transformed(&self, rot: &Matrix4x4f) -> Matrix4x4f {
        // SAFETY: `out` is writable and `self`/`rot` are only read.
        unsafe {
            let mut out: Matrix4x4f = zeroed_unchecked();
            Matrix4x4f_TransformFirstRowByMatrix(
                &mut out,
                from_ref(self).cast_mut(),
                from_ref(rot).cast_mut(),
            );
            out
        }
    }

    ///Converts the Matrix into a 2D float array
    pub fn to_float_arr(&self) -> [[f32; 4]; 4] {
        unsafe { std::mem::transmute_copy(self) }
    }

    /// Swaps the rows and columns of this matrix in place.
    pub fn transpose_inplace(&mut self) {
        let this: *mut Matrix4x4f = self;
        unsafe { Funcs::Matrix4x4f_Transpose(this, this) }
    }

    /// This matrix with rows and columns swapped; `self` is left unchanged.
    pub fn transposed(&mut self) -> Matrix4x4f {
        let mut out: Matrix4x4f = unsafe { zeroed_unchecked() };
        unsafe { Funcs::Matrix4x4f_Transpose(&mut out, self) };
        out
    }

    /// The four rows of the transposed matrix, which are the four columns of this one.
    pub fn transposed_rows(&self) -> [cVec4; 4] {
        let mut src = *self;
        let mut out: Matrix4x4f = unsafe { zeroed_unchecked() };
        unsafe { Matrix4x4f_Transpose(&mut out, &mut src) };
        [out.x, out.y, out.z, out.w]
    }

    /// The right-handed view matrix (world to camera) of a camera at the xyz of `eye` looking at the xyz of `target`, with `up` as the up direction.
    pub fn look_at_rh(eye: &mut cVec4, target: &mut cVec4, up: &mut cVec3) -> Matrix4x4f {
        let mut out: Matrix4x4f = unsafe { zeroed_unchecked() };
        unsafe { Funcs::Matrix4x4f_LookAtRH(&mut out, eye, target, up) };
        out
    }

    /// A right-handed perspective projection with vertical field of view `fov_y` in radians and `aspect` as width over height, mapping depth to 0 at `near_z` and 1 at `far_z`.
    pub fn perspective_projection(fov_y: f32, aspect: f32, near_z: f32, far_z: f32) -> Matrix4x4f {
        let mut out: Matrix4x4f = unsafe { zeroed_unchecked() };
        unsafe {
            Funcs::Matrix4x4f_BuildPerspectiveProjection(&mut out, fov_y, aspect, near_z, far_z)
        };
        out
    }

    /// `Matrix4x4f::Inverse`, a general 4x4 inverse; the camera feeds it `m_View`.
    pub fn inverse_projection(source: &mut Matrix4x4f) -> Matrix4x4f {
        let mut out: Matrix4x4f = unsafe { zeroed_unchecked() };
        unsafe { Funcs::Matrix4x4f_Inverse(&mut out, source) };
        out
    }

    /// A matrix that only moves by the xyz of `center`: identity rotation and fourth row `(x, y, z, 1)`.
    #[allow(deprecated)]
    pub fn from_translation(center: &mut cVec4) -> Matrix4x4f {
        let mut out: Matrix4x4f = unsafe { zeroed_unchecked() };
        unsafe { _Matrix4x4f_SetTranslation(&mut out, center) };
        out
    }
}

impl Math::cVec4 {
    /// The xyz of this vector turned by the rotation of the euler angles, in radians, held in the xyz of `viewangles`.
    pub fn rotated_by_viewangles(&mut self, viewangles: &mut cVec4) -> cVec4 {
        let mut out: cVec4 = unsafe { zeroed_unchecked() };
        unsafe { Hw_cVec4_RotateByViewangles(&mut out, self, viewangles) };
        out
    }
}

impl cBoundingBox {
    /// The box between `start` and `end` with its corners swapped: the max corner gets the smaller value on each axis and the min corner the larger, w of both 1.
    #[inline]
    pub const fn from_ray(start: &cVec3, end: &cVec3) -> Self {
        let mut res: cBoundingBox = unsafe { zeroed_unchecked() };
        res.m_vMax = cVec3::new(start.x.min(end.x), start.y.min(end.y), start.z.min(end.z));
        res.m_vMin = cVec3::new(start.x.max(end.x), start.y.max(end.y), start.z.max(end.z));
        res.m_vMax.float_0xc = 1.0;
        res.m_vMin.float_0xc = 1.0;
        res
    }

    /// Whether this box and `other` overlap on all three axes; boxes that only touch count as overlapping.
    #[inline]
    pub fn overlaps(&self, other: &Self) -> bool {
        // SAFETY: both bounding boxes are valid references read by the overlap check.
        unsafe {
            cBoundingBox_overlapsOther(from_ref(self).cast_mut(), from_ref(other).cast_mut()).get()
        }
    }

    /// The four corners of the box's xz rectangle with y set to 0: (max x, max z), (max x, min z), (min x, max z), (min x, min z).
    pub const fn corners_horizontal(&self) -> [cVec3; 4] {
        [
            cVec3::new(self.m_vMax.x, 0.0, self.m_vMax.z),
            cVec3::new(self.m_vMax.x, 0.0, self.m_vMin.z),
            cVec3::new(self.m_vMin.x, 0.0, self.m_vMax.z),
            cVec3::new(self.m_vMin.x, 0.0, self.m_vMin.z),
        ]
    }

    /// The corners of the box's xz rectangle and the midpoints of its edges, y set to 0, in order around the outline starting at (max x, max z).
    pub const fn corners_horizontal_midstepped(&self) -> [cVec3; 8] {
        let c0 = cVec3::new(self.m_vMax.x, 0.0, self.m_vMax.z);
        let c1 = cVec3::new(self.m_vMax.x, 0.0, self.m_vMin.z);
        let c2 = cVec3::new(self.m_vMin.x, 0.0, self.m_vMax.z);
        let c3 = cVec3::new(self.m_vMin.x, 0.0, self.m_vMin.z);

        let m01 = cVec3::new(c0.x, 0.0, (c0.z + c1.z) * 0.5);
        let m02 = cVec3::new((c0.x + c2.x) * 0.5, 0.0, c0.z);
        let m13 = cVec3::new((c1.x + c3.x) * 0.5, 0.0, c1.z);
        let m23 = cVec3::new(c2.x, 0.0, (c2.z + c3.z) * 0.5);

        [c0, m01, c1, m13, c3, m23, c2, m02]
    }
}

impl_pod!(cBoundingBox);

/// Represents the 3D view volume of a camera, defined by 6 planes.
///
/// This is primarily used for **Frustum Culling**, which is a highly efficient
/// process to quickly discard objects that are not visible to the camera,
/// dramatically improving rendering performance in complex scenes.
#[derive(Clone, Copy)]
pub struct Frustum {
    planes: [cVec4; 6],
}

impl Frustum {
    /// Extracts and normalizes the 6 frustum planes from a view-projection matrix.
    pub fn from_matrix(m: [[f32; 4]; 4]) -> Self {
        let mut planes = [cVec4::default(); 6];

        // Left plane
        planes[0] = cVec4::new(
            m[0][3] + m[0][0],
            m[1][3] + m[1][0],
            m[2][3] + m[2][0],
            m[3][3] + m[3][0],
        );
        // Right plane
        planes[1] = cVec4::new(
            m[0][3] - m[0][0],
            m[1][3] - m[1][0],
            m[2][3] - m[2][0],
            m[3][3] - m[3][0],
        );
        // Bottom plane
        planes[2] = cVec4::new(
            m[0][3] + m[0][1],
            m[1][3] + m[1][1],
            m[2][3] + m[2][1],
            m[3][3] + m[3][1],
        );
        // Top plane
        planes[3] = cVec4::new(
            m[0][3] - m[0][1],
            m[1][3] - m[1][1],
            m[2][3] - m[2][1],
            m[3][3] - m[3][1],
        );
        // Near plane
        planes[4] = cVec4::new(m[0][2], m[1][2], m[2][2], m[3][2]);
        // Far plane
        planes[5] = cVec4::new(
            m[0][3] - m[0][2],
            m[1][3] - m[1][2],
            m[2][3] - m[2][2],
            m[3][3] - m[3][2],
        );

        // Normalize the plane equations
        for plane in &mut planes {
            let length = (plane.x * plane.x + plane.y * plane.y + plane.z * plane.z).sqrt();
            if length > 0.0 {
                plane.x /= length;
                plane.y /= length;
                plane.z /= length;
                plane.w /= length;
            }
        }

        Self { planes }
    }

    /// Checks if an Axis-Aligned Bounding Box (AABB) is visible within the frustum.
    ///
    /// This is a fast check that returns `false` if the box is entirely outside any single
    /// plane of the frustum. Otherwise, it's considered potentially visible and returns `true`.
    ///
    /// # Arguments
    /// * `min_corner` - The corner of the box with the minimum x, y, and z coordinates.
    /// * `max_corner` - The corner of the box with the maximum x, y, and z coordinates.
    pub fn is_box_visible(&self, min_corner: &cVec3, max_corner: &cVec3) -> bool {
        for plane in &self.planes {
            // Find the corner of the box that is furthest in the direction of the plane's normal.
            let p_vertex = cVec3::new(
                if plane.x > 0.0 {
                    max_corner.x
                } else {
                    min_corner.x
                },
                if plane.y > 0.0 {
                    max_corner.y
                } else {
                    min_corner.y
                },
                if plane.z > 0.0 {
                    max_corner.z
                } else {
                    min_corner.z
                },
            );

            // If this corner is behind the plane, the entire box is outside and thus not visible.
            let distance =
                plane.x * p_vertex.x + plane.y * p_vertex.y + plane.z * p_vertex.z + plane.w;
            if distance < 0.0 {
                return false;
            }
        }

        // The box intersects with all 6 planes, so it's visible.
        true
    }
}
