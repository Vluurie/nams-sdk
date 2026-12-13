use crate::{
    bindings::{
        Hw::Display::cDisplayBase,
        cModel::cModelWork::cDisplayImpl,
        funcgen::Funcs::{
            GetScreenBrightnessFromSave, Hw_cDisplayImpl_dtor, IsAspectNarrowerThan5To4,
        },
    },
    gameext::hw::graphics::Freeable,
    memfree,
};

/// Whether the display's width divided by its height is below 1.25 (narrower than 5:4); also true before the display exists.
#[allow(deprecated)]
pub fn is_aspect_narrower_than_5_to_4() -> bool {
    unsafe { IsAspectNarrowerThan5To4().get() }
}

/// The colour multiplier of the brightness setting, 1.5 minus a tenth of its value (0 to 10, default 5): 1.5 down to 0.5, and 1.0 at the default.
#[allow(deprecated)]
pub fn screen_brightness_from_save() -> f32 {
    unsafe { GetScreenBrightnessFromSave() }
}

pub struct cDisplayImpl_vt {
    _vFree: extern "C" fn(&mut cDisplayImpl, flag: bool),
}

impl cDisplayImpl {
    extern "C" fn free(&mut self, flag: bool) {
        unsafe { Hw_cDisplayImpl_dtor(self) };
        if flag {
            unsafe { memfree(self, 0x88) };
        }
    }
    pub const VT: cDisplayImpl_vt = cDisplayImpl_vt { _vFree: Self::free };
}

impl Freeable for cDisplayBase {}
