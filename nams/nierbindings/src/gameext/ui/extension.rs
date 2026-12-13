use crate::bindings::BOOL;
use crate::bindings::UI::{
    Extend::{
        cUIEx0001, cUIEx0002, cUIEx0003, cUIEx0004, cUIEx1000, cUIEx1003, cUIEx1010, cUIEx1011,
        cUIEx1020, cUIEx1030, cUIEx1031, cUIEx5000, cUIEx9003, cUIEx9004, cUIEx9010, cUIEx9020,
        cUIEx9030, cUIExtendBase,
    },
    cUIParts,
};
use crate::bindings::funcgen::Funcs::cUIParts_GetExtensionByTypeId;
use crate::gameext::ui::core::LayerType;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(i32)]
pub enum ExtensionType {
    None = 0,
    Pie = 1,
    Tiling = 2,
    Wave = 3,
    RenderMode = 4,
    Blur = 1000,
    Punchthrough = 1003,
    GlitchBlock = 1010,
    ChromAber = 1011,
    LensDistort = 1020,
    GridNoise = 1030,
    RetroGrid = 1031,
    FloatValue = 5000,
    MultiInst = 9001,
    IconInstAlpha = 9002,
    IconInst = 9003,
    ColorInst = 9004,
    AudioVis = 9010,
    TextScramble = 9020,
    WorldDamage = 9030,
    Unknown = -1,
}

impl From<i32> for ExtensionType {
    fn from(value: i32) -> Self {
        match value {
            0 => ExtensionType::None,
            1 => ExtensionType::Pie,
            2 => ExtensionType::Tiling,
            3 => ExtensionType::Wave,
            4 => ExtensionType::RenderMode,
            1000 => ExtensionType::Blur,
            1003 => ExtensionType::Punchthrough,
            1010 => ExtensionType::GlitchBlock,
            1011 => ExtensionType::ChromAber,
            1020 => ExtensionType::LensDistort,
            1030 => ExtensionType::GridNoise,
            1031 => ExtensionType::RetroGrid,
            5000 => ExtensionType::FloatValue,
            9001 => ExtensionType::MultiInst,
            9002 => ExtensionType::IconInstAlpha,
            9003 => ExtensionType::IconInst,
            9004 => ExtensionType::ColorInst,
            9010 => ExtensionType::AudioVis,
            9020 => ExtensionType::TextScramble,
            9030 => ExtensionType::WorldDamage,
            _ => ExtensionType::Unknown,
        }
    }
}

impl ExtensionType {
    /// Every extension a layer can carry.
    pub const KNOWN: [ExtensionType; 19] = [
        ExtensionType::Pie,
        ExtensionType::Tiling,
        ExtensionType::Wave,
        ExtensionType::RenderMode,
        ExtensionType::Blur,
        ExtensionType::Punchthrough,
        ExtensionType::GlitchBlock,
        ExtensionType::ChromAber,
        ExtensionType::LensDistort,
        ExtensionType::GridNoise,
        ExtensionType::RetroGrid,
        ExtensionType::FloatValue,
        ExtensionType::MultiInst,
        ExtensionType::IconInstAlpha,
        ExtensionType::IconInst,
        ExtensionType::ColorInst,
        ExtensionType::AudioVis,
        ExtensionType::TextScramble,
        ExtensionType::WorldDamage,
    ];

    /// The type number an extension record carries for this type (1000 for Blur, 9020 for TextScramble), -1 for `Unknown`.
    pub fn id(&self) -> i32 {
        *self as i32
    }

    /// A short English label of the type for display, such as `Pie/Radial` or `Wave/Scanline`; `Unknown` for `Unknown`.
    pub fn name(&self) -> &'static str {
        match self {
            ExtensionType::None => "None",
            ExtensionType::Pie => "Pie/Radial",
            ExtensionType::Tiling => "Tiling",
            ExtensionType::Wave => "Wave/Scanline",
            ExtensionType::RenderMode => "RenderMode",
            ExtensionType::Blur => "Blur",
            ExtensionType::Punchthrough => "Punchthrough",
            ExtensionType::GlitchBlock => "GlitchBlock",
            ExtensionType::ChromAber => "ChromAber",
            ExtensionType::LensDistort => "LensDistort",
            ExtensionType::GridNoise => "GridNoise",
            ExtensionType::RetroGrid => "RetroGrid",
            ExtensionType::FloatValue => "FloatValue",
            ExtensionType::MultiInst => "MultiInst",
            ExtensionType::IconInstAlpha => "IconInstAlpha",
            ExtensionType::IconInst => "IconInst",
            ExtensionType::ColorInst => "ColorInst",
            ExtensionType::AudioVis => "AudioVis",
            ExtensionType::TextScramble => "TextScramble",
            ExtensionType::WorldDamage => "WorldDamage",
            ExtensionType::Unknown => "Unknown",
        }
    }

    /// True for RenderMode, MultiInst, IconInstAlpha and WorldDamage, false for every other type.
    pub fn is_runtime_only(&self) -> bool {
        matches!(
            self,
            ExtensionType::RenderMode
                | ExtensionType::MultiInst
                | ExtensionType::IconInstAlpha
                | ExtensionType::WorldDamage
        )
    }

    /// Whether the extension draws a layer of type `layer` its own way. The extension draws in
    /// the layer's place, so on any other type the layer draws as usual or not at all; Tiling
    /// draws nothing on any type.
    pub fn takes(&self, layer: LayerType) -> bool {
        match self {
            ExtensionType::None => true,
            ExtensionType::Tiling | ExtensionType::Unknown => false,
            ExtensionType::Wave | ExtensionType::ChromAber => matches!(
                layer,
                LayerType::Img | LayerType::NineGrid | LayerType::Msg | LayerType::Str
            ),
            ExtensionType::Blur => matches!(
                layer,
                LayerType::Img
                    | LayerType::NineGrid
                    | LayerType::Msg
                    | LayerType::Str
                    | LayerType::Txt
            ),
            ExtensionType::AudioVis => matches!(layer, LayerType::Img | LayerType::NineGrid),
            ExtensionType::FloatValue => layer == LayerType::Str,
            ExtensionType::TextScramble => layer == LayerType::Msg,
            ExtensionType::WorldDamage => layer == LayerType::Loc,
            ExtensionType::Pie
            | ExtensionType::RenderMode
            | ExtensionType::Punchthrough
            | ExtensionType::GlitchBlock
            | ExtensionType::LensDistort
            | ExtensionType::GridNoise
            | ExtensionType::RetroGrid
            | ExtensionType::MultiInst
            | ExtensionType::IconInstAlpha
            | ExtensionType::IconInst
            | ExtensionType::ColorInst => layer == LayerType::Img,
        }
    }
}

pub trait UIExtensionDowncast: Sized {
    const EXTENSION_TYPE: ExtensionType;

    fn init_defaults(&mut self);
}

impl UIExtensionDowncast for cUIEx0001 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::Pie;

    fn init_defaults(&mut self) {
        self.startAngle = 0.0;
        self.endAngle = 360.0;
        self.usePivot = 0;
        self.skipCustomRender = BOOL::FALSE;
        self.useAnchorBasedCalc = BOOL::FALSE;
    }
}

impl UIExtensionDowncast for cUIEx0002 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::Tiling;

    fn init_defaults(&mut self) {
        self.flag = 0;
    }
}

impl UIExtensionDowncast for cUIEx0003 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::Wave;

    fn init_defaults(&mut self) {
        self.segmentCount = 8;
        self.probability = 50;
        self.animPeriod = 0.1;
        self.amplitudeMin = 2.0;
        self.amplitudeMax = 10.0;
    }
}

impl UIExtensionDowncast for cUIEx0004 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::RenderMode;

    fn init_defaults(&mut self) {}
}

impl UIExtensionDowncast for cUIEx1000 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::Blur;

    fn init_defaults(&mut self) {
        self.useAlphaAsGaussian = false;
        self.gaussianStrength = 1.0;
    }
}

impl UIExtensionDowncast for cUIEx1003 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::Punchthrough;

    fn init_defaults(&mut self) {
        self.patternIndex = 0;
        self.reversed = BOOL::FALSE;
        self.edgeAmount = 0.0;
    }
}

impl UIExtensionDowncast for cUIEx1010 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::GlitchBlock;

    fn init_defaults(&mut self) {
        self.blockCount = 4;
        self.lifetimeFrames = 10;
        self.lifetimeRandom = 5;
    }
}

impl UIExtensionDowncast for cUIEx1011 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::ChromAber;

    fn init_defaults(&mut self) {
        self.useColorAnim2 = 0;
        self.red = 2.0;
        self.green = 0.0;
        self.blue = -2.0;
    }
}

impl UIExtensionDowncast for cUIEx1020 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::LensDistort;

    fn init_defaults(&mut self) {
        self.redDistortion = 0.0;
        self.greenDistortion = 0.0;
        self.blueDistortion = 0.0;
        self.vignette = 0;
        self.aberrationStretch = 1.0;
        self.redShiftX = 0.0;
        self.redShiftY = 0.0;
        self.greenShiftX = 0.0;
        self.greenShiftY = 0.0;
        self.blueShiftX = 0.0;
        self.blueShiftY = 0.0;
        self.monochrome = 0.0;
    }
}

impl UIExtensionDowncast for cUIEx1030 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::GridNoise;

    fn init_defaults(&mut self) {
        self.gridX = 8;
        self.gridY = 8;
        self.colorNoise = 50;
        self.monochrome = 0.0;
    }
}

impl UIExtensionDowncast for cUIEx1031 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::RetroGrid;

    fn init_defaults(&mut self) {
        self.gridX = 4.0;
        self.gridY = 4.0;
        self.monochrome = 0;
        self.paletteIndex = 0;
        self.tone = 0.0;
        self.vShift = 0.0;
    }
}

impl UIExtensionDowncast for cUIEx5000 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::FloatValue;

    fn init_defaults(&mut self) {
        self.debugMode = 0;
        self.appearTime = 0.15;
        self.shiftAmount = 20.0;
        self.displayTime = 0.5;
        self.disappearTime = 0.15;
    }
}

impl UIExtensionDowncast for cUIEx9003 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::IconInst;

    fn init_defaults(&mut self) {}
}

impl UIExtensionDowncast for cUIEx9004 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::ColorInst;

    fn init_defaults(&mut self) {}
}

impl UIExtensionDowncast for cUIEx9010 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::AudioVis;

    fn init_defaults(&mut self) {
        self.displayCount = 16;
        self.displayInterval = 1.0;
    }
}

impl UIExtensionDowncast for cUIEx9020 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::TextScramble;

    fn init_defaults(&mut self) {
        self.updateInterval = 0.033;
        self.spawnRate = 50;
    }
}

impl UIExtensionDowncast for cUIEx9030 {
    const EXTENSION_TYPE: ExtensionType = ExtensionType::WorldDamage;

    fn init_defaults(&mut self) {}
}

impl cUIExtendBase {
    /// The extension's type number, the one a part's lookup by type matches; [`ExtensionType`] names the known numbers.
    pub fn get_type_id(&self) -> i32 {
        self.typeId
    }

    /// The extension's type, `ExtensionType::Unknown` for a type number not in the list.
    pub fn get_extension_type(&self) -> ExtensionType {
        ExtensionType::from(self.typeId)
    }

    /// The extension as `T` when its type number is `T`'s type, `None` otherwise.
    pub fn downcast<T: UIExtensionDowncast>(&self) -> Option<&T> {
        if ExtensionType::from(self.typeId) == T::EXTENSION_TYPE {
            Some(unsafe { &*(self as *const cUIExtendBase as *const T) })
        } else {
            None
        }
    }

    /// The extension as a mutable `T` when its type number is `T`'s type, `None` otherwise.
    pub fn downcast_mut<T: UIExtensionDowncast>(&mut self) -> Option<&mut T> {
        if ExtensionType::from(self.typeId) == T::EXTENSION_TYPE {
            Some(unsafe { &mut *(self as *mut cUIExtendBase as *mut T) })
        } else {
            None
        }
    }
}

impl cUIParts {
    /// Whether the part carries an extension; a part carries one at most.
    pub fn has_extension(&self) -> bool {
        !self.uiExtension.is_null()
    }

    /// The part's extension, of whatever type, `None` when it has none.
    pub fn get_extension_direct(&self) -> Option<&cUIExtendBase> {
        unsafe { self.uiExtension.as_ref() }
    }

    /// The part's extension for writing, of whatever type, `None` when it has none.
    pub fn get_extension_direct_mut(&mut self) -> Option<&mut cUIExtendBase> {
        unsafe { self.uiExtension.as_mut() }
    }

    /// The type of the part's extension, `ExtensionType::None` when it has none and `Unknown` for a type number not in the list.
    pub fn get_extension_type(&self) -> ExtensionType {
        self.get_extension_direct()
            .map(|e| e.get_extension_type())
            .unwrap_or(ExtensionType::None)
    }

    /// The part's extension when its type number is `type_id`, `None` when the part has none or one of another type.
    pub fn get_extension_by_type_id_mut(&mut self, type_id: i32) -> Option<&mut cUIExtendBase> {
        unsafe { cUIParts_GetExtensionByTypeId(self, type_id).as_mut() }
    }

    /// The part's extension as `T`, `None` when the part has none or one of another type.
    pub fn get_extension<T: UIExtensionDowncast>(&self) -> Option<&T> {
        self.get_extension_direct()?.downcast::<T>()
    }

    /// The part's extension as a mutable `T`, `None` when the part has none or one of another type.
    pub fn get_extension_mut<T: UIExtensionDowncast>(&mut self) -> Option<&mut T> {
        self.get_extension_direct_mut()?.downcast_mut::<T>()
    }
}
