use crate::bindings::Fw::RaytraceParam;
use std::mem::transmute;

impl RaytraceParam {
    /// A parameter block with every byte 0.
    pub fn new() -> Self {
        let result: Self = unsafe { transmute([0u8; size_of::<Self>()]) };
        result
    }
}

impl Default for RaytraceParam {
    fn default() -> Self {
        Self::new()
    }
}
