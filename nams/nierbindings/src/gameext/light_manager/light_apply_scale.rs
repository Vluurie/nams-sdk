//! How strongly a light falls on each layer of the scene.

use crate::bindings::Hw::Texture::cLightApplyScale;
use crate::bindings::funcgen::Funcs::cLightApplyScale_ctor;
use std::mem::MaybeUninit;

impl cLightApplyScale {
    /// An apply-scale record with only its vtable set; the six scales are left uninitialised, so set all of them before reading.
    pub fn new() -> Self {
        let mut instance = MaybeUninit::<Self>::uninit();
        unsafe {
            (*cLightApplyScale_ctor)(instance.as_mut_ptr());
            instance.assume_init()
        }
    }

    pub fn layer0(&self) -> f32 {
        self.m_scale[0]
    }

    pub fn set_layer0(&mut self, scale: f32) {
        self.m_scale[0] = scale;
    }

    pub fn layer1(&self) -> f32 {
        self.m_scale[1]
    }

    pub fn set_layer1(&mut self, scale: f32) {
        self.m_scale[1] = scale;
    }

    pub fn layer2(&self) -> f32 {
        self.m_scale[2]
    }

    pub fn set_layer2(&mut self, scale: f32) {
        self.m_scale[2] = scale;
    }

    pub fn layer3(&self) -> f32 {
        self.m_scale[3]
    }

    pub fn set_layer3(&mut self, scale: f32) {
        self.m_scale[3] = scale;
    }

    pub fn layer4(&self) -> f32 {
        self.m_scale[4]
    }

    pub fn set_layer4(&mut self, scale: f32) {
        self.m_scale[4] = scale;
    }

    pub fn layer5(&self) -> f32 {
        self.m_scale[5]
    }

    pub fn set_layer5(&mut self, scale: f32) {
        self.m_scale[5] = scale;
    }

    pub fn scales(&self) -> [f32; 6] {
        self.m_scale
    }

    pub fn set_scales(&mut self, scales: [f32; 6]) {
        self.m_scale = scales;
    }

    pub fn scales_mut(&mut self) -> &mut [f32; 6] {
        &mut self.m_scale
    }

    /// Same value as `layer0()`: the scales are counted from 1 here.
    pub fn scale1(&self) -> f32 {
        self.m_scale[0]
    }
    /// Same as `set_layer0()`: the scales are counted from 1 here.
    pub fn set_scale1(&mut self, scale: f32) {
        self.m_scale[0] = scale;
    }
    /// Same value as `layer1()`: the scales are counted from 1 here.
    pub fn scale2(&self) -> f32 {
        self.m_scale[1]
    }
    /// Same as `set_layer1()`: the scales are counted from 1 here.
    pub fn set_scale2(&mut self, scale: f32) {
        self.m_scale[1] = scale;
    }
    /// Same value as `layer2()`: the scales are counted from 1 here.
    pub fn scale3(&self) -> f32 {
        self.m_scale[2]
    }
    /// Same as `set_layer2()`: the scales are counted from 1 here.
    pub fn set_scale3(&mut self, scale: f32) {
        self.m_scale[2] = scale;
    }
    /// Same value as `layer3()`: the scales are counted from 1 here.
    pub fn scale4(&self) -> f32 {
        self.m_scale[3]
    }
    /// Same as `set_layer3()`: the scales are counted from 1 here.
    pub fn set_scale4(&mut self, scale: f32) {
        self.m_scale[3] = scale;
    }
    /// Same value as `layer4()`: the scales are counted from 1 here.
    pub fn scale5(&self) -> f32 {
        self.m_scale[4]
    }
    /// Same as `set_layer4()`: the scales are counted from 1 here.
    pub fn set_scale5(&mut self, scale: f32) {
        self.m_scale[4] = scale;
    }
    /// Same value as `layer5()`: the scales are counted from 1 here.
    pub fn scale6(&self) -> f32 {
        self.m_scale[5]
    }
    /// Same as `set_layer5()`: the scales are counted from 1 here.
    pub fn set_scale6(&mut self, scale: f32) {
        self.m_scale[5] = scale;
    }
}

impl Default for cLightApplyScale {
    fn default() -> Self {
        Self::new()
    }
}
