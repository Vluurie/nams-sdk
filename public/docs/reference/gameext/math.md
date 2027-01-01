# `nierbindings::gameext::math`

_Generated from the comments in the source._

## `nierbindings::gameext::math::crt_math`

AMD win-libm, the math library of the C runtime.

Source: [crt_math.rs](../../../../nams/nierbindings/src/gameext/math/crt_math.rs)

| Item | What it does |
| --- | --- |
| `const fn atan2f(y: f32, x: f32) -> f32` | The angle of (`x`, `y`) in radians. Pure `f64` arithmetic, so every machine computes the same bits. |
| `fn sinf(x: f32) -> f32` | The sine of `x` radians, computed by the C runtime `sinf`. |

## `nierbindings::gameext::math::mathext`

Contains methods for math like `Hw::cVec3` or `Math::Matrix4x4f` related things

Source: [mathext.rs](../../../../nams/nierbindings/src/gameext/math/mathext.rs)

| Item | What it does |
| --- | --- |
| `trait AngleExt` | Extension trait for angle normalization on f32. |
| `fn cosf(x: f32) -> f32` | The cosine of `x` radians, computed by the C runtime `cosf` linked into NieR:Automata, so the bits match its own results. |
| `fn sincosf(angle: f32) -> (f32, f32)` | The game's `__libm_sse2_sincosf_`: `(sin, cos)`. |
| `fn quat_to_euler_nearest(mut quat: cVec4, mut ref_euler: cVec3, order: EulerOrder) -> cVec3` | Converts quaternion `quat` to euler angles in radians for `order`, choosing the representation closest to `ref_euler`. |
| `fn game_ceil(x: f32) -> f32` | Rounds `x` up to the next whole number; NaN and values of magnitude 2^31 or more come back unchanged, and a negative fraction above -1 gives +0.0. |
| `fn Hw::cVec3::to_float_arr(&self) -> [f32; 3]` | Converts the vector into a float array |
| `fn Hw::cVec3::add_assign(&mut self, rhs: &cVec3)` | Adds another vector's xyz components in-place. |
| `fn Hw::cVec3::add_assign_vec4(&mut self, rhs: &cVec4)` | Adds a cVec4's xyz components in-place (ignores w). |
| `fn Hw::cVec3::angle_between(&mut self, other: &mut cVec3) -> f32` | Angle in radians between this vector and `other`. Both vectors are normalized internally, so their lengths do not matter. |
| `fn Hw::cVec3::squared_distance_to(&self, other: &cVec3) -> f32` | The squared distance between the xyz of both vectors. |
| `fn Hw::cVec3::squared_distance_xz(&self, other: &cVec3) -> f32` | Squared horizontal distance between the XZ components of both vectors. |
| `fn Hw::cVec3::dot(&self, other: &cVec3) -> f32` | The dot product of the xyz of both vectors. |
| `fn Hw::cVec3::length_xz(&self) -> f32` | Length in the ground plane, ignoring y. |
| `fn Hw::cVec3::yaw(&self) -> f32` | The yaw that faces along this vector in the ground plane. |
| `fn Hw::cVec3::rotated_yaw(&self, yaw: f32) -> cVec3` | This local offset (x right, y up, z forward) turned by `yaw`. |
| `fn Hw::cVec3::unit_angle_between(&self, other: &Self) -> f32` | Angle in radians between two unit vectors via the clamped dot product's arccosine. |
| `fn Hw::cVec3::normalize_angles(&self) -> Self` | Wraps the x, y, and z euler angles of this vector into `[-PI, PI]`. |
| `fn Hw::cVec3::rotate_z(&self, angle_z: f32) -> Self` | Rotates this vector around the z axis by `angle_z` radians. |
| `fn Hw::cVec3::to_quaternion(&self, order: EulerOrder) -> cVec4` | Converts these euler angles in radians into a quaternion for `order`. |
| `fn Hw::cVec3::offset_toward(self, target: cVec3, distance: f32) -> Option<cVec3>` | Returns a point shifted from `self` toward `target` by `distance`, or `None` when the two points coincide. |
| `fn Math::cVec4::as_vec3(&self) -> &cVec3` | Reinterprets this cVec4 as a &cVec3 (same memory, no copy). |
| `fn Math::cVec4::scale_into(&mut self, out: &mut cVec4, scalar: f32)` | Scales this vector by a scalar, writing into `out`. |
| `fn Math::cVec4::normalize_into(&self, out: &mut cVec4)` | Writes this vector, divided by the length of its xyz, to `out`; an xyz without a length or with a NaN gives (0, 1, 0) and leaves `out.w` as it is. |
| `fn Math::cVec4::rotate_by_degrees_inplace(&mut self, angle: f32)` | Rotates this vector in-place by an angle (reinterprets xyz as cVec3 source). |
| `fn Math::cVec4::rotate_by_viewangles_inplace(&mut self, viewangles: &mut cVec3)` | Rotates this vector in-place from world space into the orientation given by a camera view-angle triple (pitch/yaw/roll), so e.g. a forward unit vector becomes the camera's look direction. |
| `fn Math::cVec4::rotate_about_axis_inplace(&mut self, axis: &mut cVec4, angle: f32)` | Rotates this vector in-place about `axis` by `angle` radians. |
| `fn Math::cVec4::rotate_about_x_inplace(&mut self, angle: f32)` | Turns this vector in-place about the x axis by `angle` radians; w becomes 0. |
| `fn Math::cVec4::transform_inplace(&mut self, matrix: &mut Matrix4x4f)` | Transforms this vector in-place by a matrix (reinterprets xyz as cVec3 source). |
| `fn Math::cVec4::transform_coord(&self, matrix: &Matrix4x4f) -> cVec4` | The xyz of this point moved by all four rows of `matrix`, divided by the w that results. |
| `fn Math::cVec4::transformed_by(&self, matrix: &Matrix4x4f) -> cVec4` | The xyz of this vector turned by the rotation rows of `matrix`, without its translation. |
| `fn Math::cVec4::quat_slerp(mut self, mut other: cVec4, t: f32) -> cVec4` | Spherically interpolates between quaternions `self` and `other` by factor `t`. |
| `fn Math::cVec4::quat_from_vectors(mut from: cVec3, mut to: cVec3) -> cVec4` | Builds a unit quaternion rotating direction `from` onto direction `to`. |
| `fn Math::cVec4::quat_mul(mut self, mut rhs: cVec4) -> cVec4` | Multiplies quaternion `self` by quaternion `rhs`. |
| `fn Math::cVec4::quat_to_euler(mut self, order: EulerOrder) -> cVec3` | Converts quaternion `self` into euler angles in radians for `order`. |
| `const fn Math::cVec4::has_nan_xyz(&self) -> bool` | Whether any of the x, y, or z components of this vector is NaN. |
| `const fn Math::cVec4::div_scalar(&self, scalar: f32) -> Self` | Divides all four components of this vector by `scalar` using multiplication by `1.0 / scalar`. |
| `const fn Math::cVec4::add_matrix_translation(&self, mat: &Matrix4x4f) -> Self` | Adds the fourth row (`w`) of `mat` to this vector component-wise. |
| `fn Math::cVec4::rotated_by_euler(&self, mut euler: cVec4, order: EulerOrder) -> Self` | Rotates this vector's xyz by `euler` angles in radians according to `order`. |
| `fn Math::cVec4::yaw_between_xz(&self, other: &Self) -> f32` | Yaw angle in radians from `other` to `self` in the XZ plane, or 0 when coincident. |
| `fn Math::Matrix4x4f::identity() -> Self` | The identity matrix. |
| `fn Math::Matrix4x4f::translation(&self) -> cVec3` | The translation of the matrix: the first three values of its fourth row. |
| `fn Math::Matrix4x4f::from_camera_ptu(position: &cVec3, target: &cVec3, up: &cVec3) -> Self` | The camera matrix at `position` looking at `target` with `up`. |
| `fn Math::Matrix4x4f::rotation_towards(from: &cVec4, to: &cVec4, fallback_from: &cVec4, rate: f32, max_angle: f32) -> Self` | The rotation that turns `from` towards `to` by `rate` of the angle between them, at most `max_angle` radians. Where the two point opposite ways, `fallback_from` stands in for `from` to find the axis. The identity when they already agree or the turn is too small. |
| `fn Math::Matrix4x4f::rotation_x(angle: f32) -> Self` | The rotation about the x axis by `angle` radians. |
| `fn Math::Matrix4x4f::from_angle(angle: f32) -> Self` | Creates a rotation matrix from a float angle. |
| `fn Math::Matrix4x4f::from_euler(euler_radians: &cVec3, order: EulerOrder) -> Self` | The rotation of the euler angles `euler_radians`, turned in `order`; row `w` is `(0, 0, 0, 1)`. |
| `fn Math::Matrix4x4f::to_euler(&self, order: EulerOrder) -> cVec3` | Decomposes the rotation of this matrix into euler angles in radians for `order`. |
| `fn Math::Matrix4x4f::rotate_inplace(&mut self, other: &Matrix4x4f)` | Sets `self` to the product `self × other`, all 4 rows: a transform local to `other` becomes one in the space `other` places it in. |
| `fn Math::Matrix4x4f::with_first_row_transformed(&self, rot: &Matrix4x4f) -> Matrix4x4f` | The product `self × rot`, all 4 rows. |
| `fn Math::Matrix4x4f::to_float_arr(&self) -> [[f32; 4]; 4]` | Converts the Matrix into a 2D float array |
| `fn Math::Matrix4x4f::transpose_inplace(&mut self)` | Swaps the rows and columns of this matrix in place. |
| `fn Math::Matrix4x4f::transposed(&mut self) -> Matrix4x4f` | This matrix with rows and columns swapped; `self` is left unchanged. |
| `fn Math::Matrix4x4f::transposed_rows(&self) -> [cVec4; 4]` | The four rows of the transposed matrix, which are the four columns of this one. |
| `fn Math::Matrix4x4f::look_at_rh(eye: &mut cVec4, target: &mut cVec4, up: &mut cVec3) -> Matrix4x4f` | The right-handed view matrix (world to camera) of a camera at the xyz of `eye` looking at the xyz of `target`, with `up` as the up direction. |
| `fn Math::Matrix4x4f::perspective_projection(fov_y: f32, aspect: f32, near_z: f32, far_z: f32) -> Matrix4x4f` | A right-handed perspective projection with vertical field of view `fov_y` in radians and `aspect` as width over height, mapping depth to 0 at `near_z` and 1 at `far_z`. |
| `fn Math::Matrix4x4f::inverse_projection(source: &mut Matrix4x4f) -> Matrix4x4f` | `Matrix4x4f::Inverse`, a general 4x4 inverse; the camera feeds it `m_View`. |
| `fn Math::Matrix4x4f::from_translation(center: &mut cVec4) -> Matrix4x4f` | A matrix that only moves by the xyz of `center`: identity rotation and fourth row `(x, y, z, 1)`. |
| `fn Math::Matrix4x4f::from_trs(mut pos: cVec3, mut rot: cVec3, mut scale: cVec3) -> Self` | Builds a transformation matrix from translation `pos`, euler rotation `rot` in radians, and `scale`. |
| `fn Math::Matrix4x4f::rotation_z(roll_radians: f32) -> Self` | Builds a rotation matrix around the z axis by `roll_radians`. |
| `fn Math::Matrix4x4f::pre_scaled(&self, mut scale: cVec3) -> Self` | Returns this matrix pre-multiplied by a diagonal scale matrix from `scale`. |
| `const fn Math::Matrix4x4f::translate_w(&mut self, delta: cVec3)` | Adds `delta` to this matrix's fourth row and sets `w.w` to 1.0. |
| `fn Math::Matrix4x4f::extract_euler_angles(&self) -> cVec3` | Extracts scale-normalized euler angles in radians from this matrix's rotation rows. |
| `fn Math::Matrix4x4f::from_axis_angle(mut axis: cVec4, angle: f32) -> Self` | Builds a rotation matrix around `axis` by `angle` radians. |
| `fn Math::cVec4::rotated_by_viewangles(&mut self, viewangles: &mut cVec4) -> cVec4` | The xyz of this vector turned by the rotation of the euler angles, in radians, held in the xyz of `viewangles`. |
| `const fn cBoundingBox::from_ray(start: &cVec3, end: &cVec3) -> Self` | The box between `start` and `end` with its corners swapped: the max corner gets the smaller value on each axis and the min corner the larger, w of both 1. |
| `fn cBoundingBox::overlaps(&self, other: &Self) -> bool` | Whether this box and `other` overlap on all three axes; boxes that only touch count as overlapping. |
| `const fn cBoundingBox::corners_horizontal(&self) -> [cVec3; 4]` | The four corners of the box's xz rectangle with y set to 0: (max x, max z), (max x, min z), (min x, max z), (min x, min z). |
| `const fn cBoundingBox::corners_horizontal_midstepped(&self) -> [cVec3; 8]` | The corners of the box's xz rectangle and the midpoints of its edges, y set to 0, in order around the outline starting at (max x, max z). |
| `struct Frustum` | Represents the 3D view volume of a camera, defined by 6 planes. |
| `fn Frustum::from_matrix(m: [[f32; 4]; 4]) -> Self` | Extracts and normalizes the 6 frustum planes from a view-projection matrix. |
| `fn Frustum::is_box_visible(&self, min_corner: &cVec3, max_corner: &cVec3) -> bool` | Checks if an Axis-Aligned Bounding Box (AABB) is visible within the frustum. |

## `nierbindings::gameext::math::transform`

Code to represent a transform, that is a collection of `position`, `rotation` and `scale`

Source: [transform.rs](../../../../nams/nierbindings/src/gameext/math/transform.rs)

| Item | What it does |
| --- | --- |
| `struct Transform` | A transform, e.g. for spawning `bindings::cModel::Behavior::Behavior`s |
| `const fn Transform::new(position: cVec3, rotation: cVec3, scale: cVec3) -> Transform` | Makes a new transform from initial values |
