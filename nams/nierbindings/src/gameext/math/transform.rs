//! Code to represent a transform, that is a collection of `position`, `rotation` and `scale`
use crate::bindings::Hw::cVec3;

///A transform, e.g. for spawning [crate::bindings::cModel::Behavior::Behavior]s
pub struct Transform {
    ///The position of something in 3D-Space
    pub position: cVec3,

    ///The rotation as euler angles
    pub rotation: cVec3,

    ///The scale of something
    pub scale: cVec3,
}

impl Default for Transform {
    fn default() -> Transform {
        Transform {
            position: (cVec3::default()),
            rotation: (cVec3::default()),
            scale: (cVec3::new(1.0, 1.0, 1.0)),
        }
    }
}

impl Transform {
    ///Makes a new transform from initial values
    pub const fn new(position: cVec3, rotation: cVec3, scale: cVec3) -> Transform {
        Transform {
            position,
            rotation,
            scale,
        }
    }
}

impl_pod!(Transform);
