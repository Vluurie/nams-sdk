//! Core UI types: layer types, the part and controller helpers behind the views, the UI lists
//! and the token-gated UI manager functions.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    marker::PhantomData,
    ptr::{NonNull, null_mut},
    slice,
};

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_clear2BDieFilter, Pl0000_clearUINoiseFilter, Pl0000_set2BDieFilterLv0,
    Pl0000_set2BDieFilterLv1, Pl0000_set2BDieFilterLv2, Pl0000_set2BDieFilterLv3,
    Pl0000_setUINoiseFilterLv0, Pl0000_setUINoiseFilterLv1, Pl0000_setUINoiseFilterLv2,
    Pl0000_setUINoiseFilterLv3, Pl0000_setUINoiseFilterMax, UI_File_Reader_Load,
    UI_File_Reader_LoadMessageData, UI_File_Reader_LoadTextureAtlas, UI_File_Reader_Sync,
    UI_Resource_RegisterUIEntry, UICtrlImplPool_FreeCompleted, UICurrentList_DestroyAllWorks,
    UICurrentList_FreeCompleted, UIManager_SetGroupEnabled, UIReadRequest_Begin,
    UIReadRequest_Commit, UIReadRequest_IsPending, cUIParts_PropagateSortLayer,
    cUIParts_SetCustomTextureUV, cUIWork_Destroy,
};
use crate::{
    CCharArrayExt,
    bindings::{
        Hw::Graphics::cTexture,
        UI::{
            Layer::{
                UILayerFlags, cUILayer9Grid, cUILayerImage, cUILayerLocator, cUILayerMask,
                cUILayerMessage, cUILayerString, cUILayerText,
            },
            Reader, UIAppWorkBase, UICtrlImplList, UICtrlImplState, UIDHeader, UIGroupMask,
            UIReadFlags, UIReadPlatform, UIRenderExecuteState, UIResourceRegistryEntry, UIWorkList,
            VisibilityFlags, cUIControllLists, cUICtrl, cUICtrlImpl, cUIParts, cUIWork,
            cUIWorkBase, cUIWorkExecList,
        },
        hap::CoreLanguage,
        sys::UIClassCtorInfo,
    },
    c_char, c_str, game_globals,
    gameext::threads::{CanTouchUi, Scene},
};

use super::handle::{PartMut, PartRef, UIHandle, UiMut, UiRef};

/// Strength of the screen noise filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoiseLevel {
    L0,
    L1,
    L2,
    L3,
    Max,
}

/// Strength of the player death filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DieFilterLevel {
    L0,
    L1,
    L2,
    L3,
}

/// Sets the screen noise filter.
#[allow(deprecated)]
pub fn set_ui_noise_filter(_scene: &mut Scene<'_>, level: NoiseLevel) {
    // SAFETY: the calls only change the filter state, and the token proves a task thread.
    unsafe {
        match level {
            NoiseLevel::L0 => Pl0000_setUINoiseFilterLv0(),
            NoiseLevel::L1 => Pl0000_setUINoiseFilterLv1(),
            NoiseLevel::L2 => Pl0000_setUINoiseFilterLv2(),
            NoiseLevel::L3 => Pl0000_setUINoiseFilterLv3(),
            NoiseLevel::Max => Pl0000_setUINoiseFilterMax(),
        }
    }
}

/// Clears the screen filter level, which [`set_ui_noise_filter`], `Max` included, and [`set_2b_die_filter`] share, and stops the noise sound of the current level.
#[allow(deprecated)]
pub fn clear_ui_noise_filter(_scene: &mut Scene<'_>) {
    // SAFETY: the call only changes the filter state, and the token proves a task thread.
    unsafe { Pl0000_clearUINoiseFilter() }
}

/// Sets the player death filter.
#[allow(deprecated)]
pub fn set_2b_die_filter(_scene: &mut Scene<'_>, level: DieFilterLevel) {
    // SAFETY: the calls only change the filter state, and the token proves a task thread.
    unsafe {
        match level {
            DieFilterLevel::L0 => Pl0000_set2BDieFilterLv0(),
            DieFilterLevel::L1 => Pl0000_set2BDieFilterLv1(),
            DieFilterLevel::L2 => Pl0000_set2BDieFilterLv2(),
            DieFilterLevel::L3 => Pl0000_set2BDieFilterLv3(),
        }
    }
}

/// Clears the same screen filter level as [`clear_ui_noise_filter`], without stopping the noise sound.
#[allow(deprecated)]
pub fn clear_2b_die_filter(_scene: &mut Scene<'_>) {
    // SAFETY: the call only changes the filter state, and the token proves a task thread.
    unsafe { Pl0000_clear2BDieFilter() }
}

/// The suffix of localised files and texts for the current language: none for Japanese, `_us`
/// for US and GB, `_de`, `_fr`, `_es`, `_it`, `_cn`, `_tw`, `_kr`. The language index is set
/// once when the UI system is initialised.
pub fn get_current_language_suffix() -> &'static str {
    match *game_globals().LOCALE_INDEX {
        CoreLanguage::JAPANESE => "",
        CoreLanguage::US | CoreLanguage::GB => "_us",
        CoreLanguage::DE => "_de",
        CoreLanguage::FR => "_fr",
        CoreLanguage::ES => "_es",
        CoreLanguage::IT => "_it",
        CoreLanguage::CN => "_cn",
        CoreLanguage::TW => "_tw",
        CoreLanguage::KR => "_kr",
        _ => "_us",
    }
}

/// The suffixes a UI archive `ui/ui_<name><suffix>.dat` of the current language is looked up
/// with, in the order the UI file reader tries them: the language's own, then `_us` for the
/// European languages, then the Japanese base.
pub fn ui_file_suffixes() -> Vec<&'static str> {
    let own = get_current_language_suffix();
    let fallbacks: &[&str] = match *game_globals().LOCALE_INDEX {
        CoreLanguage::JAPANESE => &[],
        CoreLanguage::CN | CoreLanguage::TW | CoreLanguage::KR => &[""],
        _ => &["_us", ""],
    };
    let mut suffixes = vec![own];
    for fallback in fallbacks {
        if !suffixes.contains(fallback) {
            suffixes.push(fallback);
        }
    }
    suffixes
}

/// The language suffixes added texts are taken from: the current language's, then `_us` for
/// Chinese and Korean when a text is missing in their own language.
pub fn text_language_suffixes() -> Vec<&'static str> {
    let own = get_current_language_suffix();
    match *game_globals().LOCALE_INDEX {
        CoreLanguage::CN | CoreLanguage::TW | CoreLanguage::KR => vec![own, "_us"],
        _ => vec![own],
    }
}

/// The UI names and ids the resource registry holds; filled once when the UI system is
/// initialised, empty before.
pub(crate) fn resource_registry() -> &'static [UIResourceRegistryEntry] {
    let globals = game_globals();
    let Ok(count) = usize::try_from(*globals.g_UIResourceRegistryCount) else {
        return &[];
    };
    if globals.g_UIResourceRegistry.is_null() {
        return &[];
    }
    // SAFETY: the registry holds `count` entries for the life of the UI system.
    unsafe { slice::from_raw_parts(*globals.g_UIResourceRegistry, count) }
}

/// The UI constructor table mapping `(ui_id, partIndex)` pairs to class factories.
pub(crate) fn class_ctor_table() -> &'static [UIClassCtorInfo] {
    let globals = game_globals();
    let count = *globals.g_UIClassCtorCount as usize;
    if count == 0 || globals.g_pUIClassCtorTable.is_null() {
        return &[];
    }
    // SAFETY: the constructor table holds `count` entries for the life of the UI system.
    unsafe { slice::from_raw_parts(*globals.g_pUIClassCtorTable, count) }
}

/// Masks of several UI groups at once.
pub trait UIGroupMaskExt {
    /// All nine groups the loading-screen tick turns on and off, so a work ticks and renders
    /// whenever any of them is on.
    fn every() -> Self;
}

impl UIGroupMaskExt for UIGroupMask {
    fn every() -> Self {
        Self::Pause
            | Self::Event
            | Self::SoftEvent
            | Self::Hacking
            | Self::Debug
            | Self::MainScene
            | Self::DialogPause
            | Self::PauseMenuOpening
            | Self::PauseImageView
    }
}

/// The name the resource registry holds for `ui_id`, the stem of its archive and UID files;
/// `None` for an id it does not list.
pub fn ui_resource_name(ui_id: u32) -> Option<String> {
    let ui_id = i32::try_from(ui_id).ok()?;
    resource_registry()
        .iter()
        .find(|entry| entry.index == ui_id)
        .and_then(|entry| entry.name.to_str().ok())
        .map(str::to_owned)
}

/// The id the resource registry holds for the UI archive `name`; `None` for a name it does not
/// list.
pub fn ui_resource_index(name: &str) -> Option<u32> {
    resource_registry()
        .iter()
        .find(|entry| entry.name.to_str().ok() == Some(name))
        .and_then(|entry| u32::try_from(entry.index).ok())
}

/// A UID file name: `{base}{index:04x}{suffix}.uid`.
pub(crate) fn uid_filename(base: &str, index: u32, suffix: &str) -> String {
    format!("{base}{index:04x}{suffix}.uid")
}

/// The kind of layer a part draws, from the four-character tag in the part.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayerType {
    Loc,
    Img,
    NineGrid,
    Msg,
    Str,
    Txt,
    Msk,
    Unknown,
}

impl LayerType {
    /// The three-character tag of the type, such as `LOC` or `9GD`; `???` for `Unknown`.
    pub fn as_str(&self) -> &'static str {
        match self {
            LayerType::Loc => "LOC",
            LayerType::Img => "IMG",
            LayerType::NineGrid => "9GD",
            LayerType::Msg => "MSG",
            LayerType::Str => "STR",
            LayerType::Txt => "TXT",
            LayerType::Msk => "MSK",
            LayerType::Unknown => "???",
        }
    }

    /// The layer type a part's tag names, such as `LOC\0` or `IMG\0`.
    pub fn from_type_name(name: &[c_char; 4]) -> Self {
        match name.map(|c| c as u8) {
            [b'L', b'O', b'C', _] => LayerType::Loc,
            [b'I', b'M', b'G', _] => LayerType::Img,
            [b'9', b'G', b'D', _] => LayerType::NineGrid,
            [b'M', b'S', b'G', _] => LayerType::Msg,
            [b'S', b'T', b'R', _] => LayerType::Str,
            [b'T', b'X', b'T', _] => LayerType::Txt,
            [b'M', b'S', b'K', _] => LayerType::Msk,
            _ => LayerType::Unknown,
        }
    }
}

mod sealed {
    pub trait Sealed {}
}

/// A layer struct and the tag a part carries when its layer is one.
///
/// # Safety
/// `LAYER_TYPE` must be the tag of parts whose `layer` really points at a `Self`.
pub unsafe trait UILayerDowncast: sealed::Sealed + Sized {
    const LAYER_TYPE: LayerType;
}

macro_rules! layer_downcast {
    ($($layer:ty => $tag:expr),* $(,)?) => {
        $(
            impl sealed::Sealed for $layer {}
            // SAFETY: the tag is the one the engine writes for this layer struct.
            unsafe impl UILayerDowncast for $layer {
                const LAYER_TYPE: LayerType = $tag;
            }
        )*
    };
}

layer_downcast! {
    cUILayerImage => LayerType::Img,
    cUILayer9Grid => LayerType::NineGrid,
    cUILayerMask => LayerType::Msk,
    cUILayerLocator => LayerType::Loc,
    cUILayerMessage => LayerType::Msg,
    cUILayerString => LayerType::Str,
    cUILayerText => LayerType::Txt,
}

impl cUIParts {
    /// The part's layer as `T` when the part's tag names `T`.
    ///
    /// # Safety
    /// `self.layer` must be null or point to a live layer of the type the part's tag names.
    unsafe fn layer_ptr_as<T: UILayerDowncast>(&self) -> Option<NonNull<T>> {
        if self.get_layer_type() != T::LAYER_TYPE {
            return None;
        }
        NonNull::new(self.layer.cast::<T>())
    }

    pub(crate) fn layer_as<T: UILayerDowncast>(&self) -> Option<&T> {
        // SAFETY: a part's layer is written by the engine together with its tag.
        let ptr = unsafe { self.layer_ptr_as::<T>() }?;
        // SAFETY: a non-null layer lives as long as its part.
        Some(unsafe { ptr.as_ref() })
    }

    /// The part's layer as `T`, writable, when the part's tag names `T`; `None` otherwise or when the part has no layer.
    pub fn layer_as_mut<T: UILayerDowncast>(&mut self) -> Option<&mut T> {
        // SAFETY: a part's layer is written by the engine together with its tag.
        let mut ptr = unsafe { self.layer_ptr_as::<T>() }?;
        // SAFETY: a non-null layer lives as long as its part, and `self` is borrowed exclusively.
        Some(unsafe { ptr.as_mut() })
    }

    #[allow(deprecated)]
    pub(crate) fn set_sort_layer_recursive(&mut self, layer: u8) {
        // SAFETY: `self` is a live part.
        unsafe { cUIParts_PropagateSortLayer(self, layer) }
    }

    /// Binds a custom texture and normalized UV rectangle onto an image or nine-grid part.
    #[allow(deprecated)]
    pub fn set_custom_texture_uv(
        &mut self,
        texture: &mut cTexture,
        mut uv_min: [f32; 2],
        mut uv_max: [f32; 2],
    ) -> bool {
        // SAFETY: `self`, `texture`, and the two 2-float UV slices are valid for the call.
        unsafe {
            cUIParts_SetCustomTextureUV(self, texture, uv_min.as_mut_ptr(), uv_max.as_mut_ptr())
        }
        .get()
    }

    /// Detaches any custom texture bound to an image or nine-grid part.
    #[allow(deprecated)]
    pub fn clear_custom_texture(&mut self) -> bool {
        let mut uv_min = [0.0f32; 2];
        let mut uv_max = [0.0f32; 2];
        // SAFETY: `self` is a live part; a null texture detaches the custom texture pointer.
        unsafe {
            cUIParts_SetCustomTextureUV(self, null_mut(), uv_min.as_mut_ptr(), uv_max.as_mut_ptr())
        }
        .get()
    }

    /// Whether an image or nine-grid part currently points at `texture`.
    pub fn uses_texture(&self, texture: *const cTexture) -> bool {
        if texture.is_null() {
            return false;
        }
        match self.get_layer_type() {
            LayerType::Img => self
                .layer_as::<cUILayerImage>()
                .is_some_and(|img| img.texture_raw().cast_const() == texture),
            LayerType::NineGrid => self
                .layer_as::<cUILayer9Grid>()
                .is_some_and(|grid| grid.texture_raw().cast_const() == texture),
            _ => false,
        }
    }

    pub(crate) fn get_layer_type(&self) -> LayerType {
        LayerType::from_type_name(&self.layerTypeName)
    }

    pub(crate) fn is_visible(&self) -> bool {
        self.layerFlags.contains(UILayerFlags::Visible)
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        self.layerFlags.set_flag(UILayerFlags::Visible, visible);
    }

    /// The texture hash of an image or nine-grid part.
    pub(crate) fn get_texture_hash(&self) -> Option<u32> {
        match self.get_layer_type() {
            LayerType::Img => self.layer_as::<cUILayerImage>().map(|img| img.textureHash),
            LayerType::NineGrid => self
                .layer_as::<cUILayer9Grid>()
                .map(|grid| grid.textureHash),
            _ => None,
        }
    }

    /// The sprite id of an image or nine-grid part.
    pub(crate) fn get_sprite_id(&self) -> Option<u32> {
        match self.get_layer_type() {
            LayerType::Img => self.layer_as::<cUILayerImage>().map(|img| img.spriteId),
            LayerType::NineGrid => self.layer_as::<cUILayer9Grid>().map(|grid| grid.spriteId),
            _ => None,
        }
    }

    /// The size of an image or mask part; zero for the rest.
    pub(crate) fn get_size(&self) -> (f32, f32) {
        match self.get_layer_type() {
            LayerType::Img => self
                .layer_as::<cUILayerImage>()
                .map_or((0.0, 0.0), |img| (img.width, img.height)),
            LayerType::Msk => self.layer_as::<cUILayerMask>().map_or((0.0, 0.0), |mask| {
                (mask.width_copy as f32, mask.height_copy as f32)
            }),
            _ => (0.0, 0.0),
        }
    }

    pub(crate) fn get_position(&self) -> (f32, f32, f32) {
        (self.posX, self.posY, self.posZ)
    }

    pub(crate) fn set_position(&mut self, x: f32, y: f32, z: f32) {
        self.posX = x;
        self.posY = y;
        self.posZ = z;
    }

    /// The controller a container part links, parsed or not.
    pub(crate) fn get_linked_impl(&self) -> Option<&cUICtrlImpl> {
        let loc = self.layer_as::<cUILayerLocator>()?;
        // SAFETY: a container's controller pointer is null or a controller the layer owns.
        unsafe { loc._impl.as_ref() }
    }

    /// The controller a container part links, parsed or not, writable; `None` for other parts or when it links none.
    pub fn get_linked_impl_mut(&mut self) -> Option<&mut cUICtrlImpl> {
        let loc = self.layer_as_mut::<cUILayerLocator>()?;
        // SAFETY: a container's controller pointer is null or a controller the layer owns, and
        // `self` is borrowed exclusively.
        unsafe { loc._impl.as_mut() }
    }

    /// The UID name a container part embeds, without extension.
    pub(crate) fn get_loc_uid_name(&self) -> Option<&str> {
        self.layer_as::<cUILayerLocator>()?.uidName.to_str().ok()
    }

    pub(crate) fn get_loc_part_index(&self) -> Option<u32> {
        self.layer_as::<cUILayerLocator>()
            .map(|loc| u32::from(loc.partIndex))
    }

    /// The UID file a container part embeds, with the language suffix.
    pub(crate) fn get_loc_uid_filename(&self) -> Option<String> {
        let loc = self.layer_as::<cUILayerLocator>()?;
        let base = loc.uidName.to_str().ok()?;
        Some(uid_filename(
            base,
            u32::from(loc.partIndex),
            get_current_language_suffix(),
        ))
    }
}

impl cUICtrlImpl {
    /// Whether the controller has parsed its layout.
    pub fn is_setup_done(&self) -> bool {
        self.state == UICtrlImplState::PARSED
    }

    /// The parts of a parsed controller; empty before the parse.
    pub fn parts(&self) -> &[cUIParts] {
        if !self.is_setup_done() || self.partsArray.is_null() {
            return &[];
        }
        let Ok(len) = usize::try_from(self.uiPartsCount) else {
            return &[];
        };
        // SAFETY: a parsed controller owns `uiPartsCount` parts at `partsArray`.
        unsafe { slice::from_raw_parts(self.partsArray, len) }
    }

    /// Adds the UID file every part of the controller was parsed from, and those of the
    /// controllers its container parts link, however deep; null for a part not parsed from one.
    pub fn uid_headers(&self, out: &mut Vec<*const UIDHeader>) {
        for root in self.iter_parts().filter(|part| part.is_root()) {
            root.visit_tree(|part, _| {
                out.push(part.uidHeader);
                if let Some(linked) = part.get_linked_impl() {
                    linked.uid_headers(out);
                }
            });
        }
    }

    pub(crate) fn parts_mut(&mut self) -> &mut [cUIParts] {
        if !self.is_setup_done() || self.partsArray.is_null() {
            return &mut [];
        }
        let Ok(len) = usize::try_from(self.uiPartsCount) else {
            return &mut [];
        };
        // SAFETY: a parsed controller owns `uiPartsCount` parts at `partsArray`, and `self` is
        // borrowed exclusively.
        unsafe { slice::from_raw_parts_mut(self.partsArray, len) }
    }

    pub(crate) fn get_parts_count(&self) -> usize {
        self.parts().len()
    }

    /// The part at `index`, writable; `None` past the last part or before the parse.
    pub fn get_part_mut(&mut self, index: usize) -> Option<&mut cUIParts> {
        self.parts_mut().get_mut(index)
    }

    pub(crate) fn iter_parts(&self) -> impl Iterator<Item = &cUIParts> {
        self.parts().iter()
    }

    pub(crate) fn iter_parts_mut(&mut self) -> impl Iterator<Item = &mut cUIParts> {
        self.parts_mut().iter_mut()
    }

    /// The first part carrying `layer_id`, writable; `layer_id` 0 finds the first part without an id, and `None` comes when no part carries it or before the parse.
    pub fn find_part_by_layer_id_mut(&mut self, layer_id: u32) -> Option<&mut cUIParts> {
        self.parts_mut()
            .iter_mut()
            .find(|part| part.layerId == layer_id)
    }

    /// The parsed controller of the container part at `layer_id`.
    pub fn child_ctrl_impl(&mut self, layer_id: u32) -> Option<&mut cUICtrlImpl> {
        self.find_part_by_layer_id_mut(layer_id)?
            .get_linked_impl_mut()
            .filter(|child| child.is_setup_done())
    }
}

impl cUICtrl {
    pub(crate) fn get_impl(&self) -> Option<&cUICtrlImpl> {
        // SAFETY: the controller pointer is null or a controller the engine owns.
        unsafe { self._impl.as_ref() }
    }

    pub(crate) fn get_impl_mut(&mut self) -> Option<&mut cUICtrlImpl> {
        // SAFETY: the controller pointer is null or a controller the engine owns, and `self` is
        // borrowed exclusively.
        unsafe { self._impl.as_mut() }
    }
}

impl cUIWork {
    pub(crate) fn is_active(&self) -> bool {
        self.state == UIRenderExecuteState::ACTIVE
    }

    pub(crate) fn get_ui_id(&self) -> u32 {
        self.ui_id
    }

    pub(crate) fn get_part_index(&self) -> u32 {
        self.partIndex
    }

    /// Marks a UI done, or starts its cleanup when it is loading or active; the tick frees it
    /// afterwards.
    ///
    /// # Safety
    /// `work` must be a live UI in the current list.
    #[allow(deprecated)]
    pub unsafe fn destroy_raw(work: NonNull<cUIWork>) {
        // SAFETY: the caller passes a live UI.
        unsafe { cUIWork_Destroy(work.as_ptr()) }
    }
}

impl cUIWorkBase {
    pub(crate) fn get_controller_mut(&mut self) -> &mut cUICtrl {
        &mut self.controller
    }

    /// The UI's controller, parsed or not; `None` while it has none.
    pub fn get_ctrl_impl(&self) -> Option<&cUICtrlImpl> {
        self.controller.get_impl()
    }

    pub(crate) fn get_ctrl_impl_mut(&mut self) -> Option<&mut cUICtrlImpl> {
        self.controller.get_impl_mut()
    }
}

impl UIAppWorkBase {
    /// A handle naming this UI across frames.
    pub fn handle(&self) -> UIHandle {
        UIHandle::new(self)
    }

    /// The UI's base name from the resource registry, the entry whose index is the UI id. The
    /// registry is filled once when the UI system is initialised.
    pub(crate) fn get_ui_base_name(&self) -> Option<String> {
        let ui_id = i32::try_from(self.get_ui_id()).ok()?;
        resource_registry()
            .iter()
            .find(|entry| entry.index == ui_id)
            .and_then(|entry| entry.name.to_str().ok())
            .map(str::to_owned)
    }

    /// The UI file name, `{name}{part_index:04x}.uid`, without a language suffix.
    pub(crate) fn get_ui_name(&self) -> Option<String> {
        Some(uid_filename(
            &self.get_ui_base_name()?,
            self.get_part_index(),
            "",
        ))
    }
}

impl UIWorkList {
    /// The entries while the list is allocated and its count fits its capacity.
    pub fn entries(&self) -> &[*mut UIAppWorkBase] {
        if self.entries.is_null() || self.count > self.capacity {
            return &[];
        }
        let Ok(len) = usize::try_from(self.count) else {
            return &[];
        };
        // SAFETY: an allocated list owns `capacity` slots at `entries`, of which `count` are set.
        unsafe { slice::from_raw_parts(self.entries, len) }
    }

    fn entries_mut(&mut self) -> &mut [*mut UIAppWorkBase] {
        if self.entries.is_null() || self.count > self.capacity {
            return &mut [];
        }
        let Ok(len) = usize::try_from(self.count) else {
            return &mut [];
        };
        // SAFETY: an allocated list owns `capacity` slots at `entries`, of which `count` are set,
        // and `self` is borrowed exclusively.
        unsafe { slice::from_raw_parts_mut(self.entries, len) }
    }

    /// The UIs in list order, null entries skipped.
    pub fn works(&self) -> impl Iterator<Item = &UIAppWorkBase> {
        // SAFETY: a non-null entry of a UI list is a UI the UI heap owns.
        self.entries()
            .iter()
            .filter_map(|work| unsafe { work.as_ref() })
    }

    /// Appends `work`; `false` when the list is full or not allocated.
    ///
    /// # Safety
    /// The list's mutex must be held, and `work` must be a UI the UI heap owns, in no list yet,
    /// alive until the tick frees it or it is removed again.
    #[must_use]
    pub unsafe fn push(&mut self, work: *mut UIAppWorkBase) -> bool {
        if self.entries.is_null() || self.count >= self.capacity {
            return false;
        }
        let Ok(index) = usize::try_from(self.count) else {
            return false;
        };
        // SAFETY: `index` is below the capacity of an allocated list.
        unsafe { *self.entries.add(index) = work };
        self.count += 1;
        true
    }

    /// Takes the oldest entry and shifts the rest down; the UI is not freed.
    pub(crate) fn pop_front(&mut self) -> Option<*mut UIAppWorkBase> {
        let entries = self.entries_mut();
        let first = *entries.first()?;
        entries.copy_within(1.., 0);
        *entries.last_mut()? = null_mut();
        self.count -= 1;
        Some(first)
    }

    /// Removes `work` when it is in the list and shifts the rest down; the UI is not freed.
    pub fn remove(&mut self, work: *mut UIAppWorkBase) {
        let entries = self.entries_mut();
        let Some(index) = entries.iter().position(|entry| *entry == work) else {
            return;
        };
        entries.copy_within(index + 1.., index);
        if let Some(last) = entries.last_mut() {
            *last = null_mut();
        }
        self.count -= 1;
    }
}

impl UICtrlImplList {
    /// The entries while the pool is allocated and its count fits its capacity.
    pub fn entries(&self) -> &[*mut cUICtrlImpl] {
        if self.entries.is_null() || self.count > self.capacity {
            return &[];
        }
        let Ok(len) = usize::try_from(self.count) else {
            return &[];
        };
        // SAFETY: an allocated pool owns `capacity` slots at `entries`, of which `count` are set.
        unsafe { slice::from_raw_parts(self.entries, len) }
    }

    /// The pooled controllers in pool order, null entries skipped: every UI's own controller;
    /// the controllers of embedded UIs hang off their container parts instead.
    pub fn ctrls(&self) -> impl Iterator<Item = &cUICtrlImpl> {
        // SAFETY: a non-null entry of the pool is a controller the UI heap owns.
        self.entries()
            .iter()
            .filter_map(|ctrl| unsafe { ctrl.as_ref() })
    }
}

/// A UI list under its mutex, for the tick and for spawning.
pub struct WorkListMut<'a>(&'a mut UIWorkList);

impl WorkListMut<'_> {
    /// The number of entries, null ones included; 0 while the list is not allocated or its count exceeds its capacity.
    pub fn len(&self) -> usize {
        self.0.entries().len()
    }

    /// Whether the list has no entries, as [`Self::len`] counts them.
    pub fn is_empty(&self) -> bool {
        self.0.entries().is_empty()
    }

    /// The entries in list order, null ones included; empty while the list is not allocated or its count exceeds its capacity.
    pub fn entries(&self) -> &[*mut UIAppWorkBase] {
        self.0.entries()
    }

    /// Takes the oldest entry; the UI is not freed.
    pub fn pop_front(&mut self) -> Option<*mut UIAppWorkBase> {
        self.0.pop_front()
    }

    /// Removes `work` when it is in the list; the UI is not freed.
    pub fn remove(&mut self, work: *mut UIAppWorkBase) {
        self.0.remove(work);
    }

    /// Appends `work`; `false` when the list is full or not allocated.
    ///
    /// # Safety
    /// `work` must be a UI the UI heap owns, in no list yet, alive until the tick frees it or
    /// it is removed again.
    #[must_use]
    pub unsafe fn push(&mut self, work: *mut UIAppWorkBase) -> bool {
        // SAFETY: the list's mutex is held for the life of this wrapper; the rest is the caller's.
        unsafe { self.0.push(work) }
    }
}

macro_rules! impl_chain {
    ($list:ty, $node:ty, $next:ident) => {
        impl $list {
            /// Forgets the chain without touching its elements.
            ///
            /// # Safety
            /// No job pass may be running on the chain.
            pub unsafe fn clear(&mut self) {
                self.head = null_mut();
                self.tail = null_mut();
                self.current = null_mut();
                self.count = 0;
            }

            /// Appends `node` to the chain.
            ///
            /// # Safety
            /// `node` must outlive the chain and not be in it already, and no job pass may be
            /// running on the chain.
            pub unsafe fn push(&mut self, node: NonNull<$node>) {
                if self.head.is_null() {
                    self.head = node.as_ptr();
                    self.current = node.as_ptr();
                }
                // SAFETY: `tail` is null or a node pushed earlier, which outlives the chain.
                if let Some(tail) = unsafe { self.tail.as_mut() } {
                    tail.$next = node.as_ptr();
                }
                self.tail = node.as_ptr();
                // SAFETY: the caller passes a live node.
                unsafe { (*node.as_ptr()).$next = null_mut() };
                self.count += 1;
            }
        }
    };
}

impl_chain!(cUIWorkExecList, cUIWork, next_ui);
impl_chain!(cUIControllLists, cUICtrlImpl, next);

impl Reader {
    /// Loads the reader's files; `false` when they are not ready yet.
    #[allow(deprecated)]
    #[must_use]
    pub(crate) fn load(&mut self) -> bool {
        // SAFETY: `self` is a live reader.
        unsafe { UI_File_Reader_Load(self).get() }
    }

    /// Registers the reader's UI entry under its name; `false` when no entry was made.
    #[allow(deprecated)]
    #[must_use]
    pub(crate) fn register_entry(&mut self) -> bool {
        let this: *mut Reader = self;
        // SAFETY: `this` is a live reader; the name and info pointers are derived from it alone.
        // The first argument is not read.
        let crc = unsafe {
            UI_Resource_RegisterUIEntry(
                std::ptr::null_mut(),
                (&raw mut (*this).name).cast::<c_str>(),
                &raw mut (*this).extInfo,
            )
        };
        i32::from(crc) != 0
    }

    pub(crate) fn is_registered(&self) -> bool {
        self.flags.contains(UIReadFlags::MCD_REGISTERED)
    }

    pub(crate) fn mark_registered(&mut self) {
        self.flags |= UIReadFlags::MCD_REGISTERED;
    }

    #[allow(deprecated)]
    pub(crate) fn load_texture_atlas(&mut self) {
        // SAFETY: `self` is a live reader.
        unsafe { UI_File_Reader_LoadTextureAtlas(self) }
    }

    #[allow(deprecated)]
    pub(crate) fn load_message_data(&mut self) {
        // SAFETY: `self` is a live reader.
        unsafe { UI_File_Reader_LoadMessageData(self) }
    }
}

/// A reader of the current read request, writable while the `Scene` token is borrowed
/// exclusively.
pub struct ReaderMut<'t> {
    ptr: NonNull<Reader>,
    _token: PhantomData<&'t mut ()>,
}

impl ReaderMut<'_> {
    fn reader_ref(&self) -> &Reader {
        // SAFETY: see `reader`; a shared view for reads.
        unsafe { self.ptr.as_ref() }
    }

    /// The name of the reader's archive, such as `title`.
    pub fn name(&self) -> String {
        self.reader_ref()
            .name
            .to_str()
            .map(str::to_owned)
            .unwrap_or_default()
    }

    /// The platform the reader reads for.
    pub fn platform(&self) -> UIReadPlatform {
        self.reader_ref().platform
    }

    /// The locale the reader reads for.
    pub fn locale(&self) -> i32 {
        self.reader_ref().locale
    }

    fn reader(&mut self) -> &mut Reader {
        // SAFETY: the pointer came out of the active reader list under the token, which keeps
        // the request alive, and this view is the only one for its lifetime.
        unsafe { self.ptr.as_mut() }
    }

    /// Loads the reader's files; `false` when they are not ready yet.
    #[must_use]
    pub fn load(&mut self) -> bool {
        self.reader().load()
    }

    /// Registers the reader's UI entry under its name; `false` when no entry was made.
    #[must_use]
    pub fn register_entry(&mut self) -> bool {
        self.reader().register_entry()
    }

    /// Whether the reader's UI entry is marked registered; the UI tick does not register a marked one again after loading the reader.
    pub fn is_registered(&mut self) -> bool {
        self.reader().is_registered()
    }

    /// Marks the reader's UI entry registered, so the UI tick does not register it again.
    pub fn mark_registered(&mut self) {
        self.reader().mark_registered();
    }

    /// Registers the texture atlas of the reader's archive, its `<name>.wta`, `<name>.wtp` and `<name>.uvd`; does nothing once it is registered.
    pub fn load_texture_atlas(&mut self) {
        self.reader().load_texture_atlas();
    }

    /// Registers the message controller of the reader's archive from its `mess<name>.mcd`, `mess<name>.wta` and `mess<name>.wtp`; does nothing once it is registered.
    pub fn load_message_data(&mut self) {
        self.reader().load_message_data();
    }
}

/// Handles of the active UIs in list order, taken under the list mutex.
pub fn active_uis(ui: &impl CanTouchUi) -> Vec<UIHandle> {
    with_current_list(ui, |list| {
        list.works()
            .filter(|work| work.is_active())
            .map(UIAppWorkBase::handle)
            .collect()
    })
}

/// The active UI with `ui_id`.
pub fn find_ui(ui: &impl CanTouchUi, ui_id: u32) -> Option<UIHandle> {
    with_current_list(ui, |list| {
        list.works()
            .find(|work| work.is_active() && work.get_ui_id() == ui_id)
            .map(UIAppWorkBase::handle)
    })
}

/// Change detector for the active set: identity, id, part index and part count of every
/// active UI in list order, read in one pass. Equal values mean the set most likely has not
/// changed.
pub fn active_fingerprint(ui: &impl CanTouchUi) -> u64 {
    with_current_list(ui, |list| {
        let mut hasher = DefaultHasher::new();
        for work in list.works().filter(|work| work.is_active()) {
            work.handle().hash(&mut hasher);
            work.get_ctrl_impl()
                .map_or(0, |ctrl| ctrl.parts().len())
                .hash(&mut hasher);
        }
        hasher.finish()
    })
}

/// Marks the UI done, or starts its cleanup when it is loading or active; the tick frees it
/// afterwards. `false` when the UI is gone.
pub fn destroy(scene: &mut Scene<'_>, ui: UIHandle) -> bool {
    let Some(work) = ui.resolve_live(scene) else {
        return false;
    };
    // SAFETY: `work` was found in the current list under its mutex on a task thread.
    unsafe { cUIWork::destroy_raw(work.cast()) };
    true
}

impl<'t> UiRef<'t> {
    /// The part of the UI's controller carrying `layer_id`.
    pub fn part_by_layer_id(&self, layer_id: u32) -> Option<PartRef<'t>> {
        self.parts().find(|part| part.layer_id() == layer_id)
    }
}

impl UiMut<'_> {
    /// The part of the UI's controller carrying `layer_id`, writable.
    pub fn part_by_layer_id_mut(&mut self, layer_id: u32) -> Option<PartMut<'_>> {
        let index = self.as_ref().part_by_layer_id(layer_id)?.index();
        self.part_mut(index)
    }

    /// Moves the root part in virtual UI space; `false` until the controller is parsed.
    pub fn set_root_translation(&mut self, x: f32, y: f32) -> bool {
        match self.part_mut(0) {
            Some(mut root) => {
                root.set_translation(x, y, 0.0);
                true
            }
            None => false,
        }
    }

    /// Raises or clears the show request the UI state machines key on.
    pub fn set_show_request(&mut self, on: bool) {
        self.work_mut()
            .flag_visibilty_related_0x58
            .set_flag(VisibilityFlags::VISIBLE, on);
    }

    /// Sets or clears every bit of `flag` in the UI's visibility flags.
    pub fn set_visibility_flag(&mut self, flag: VisibilityFlags, on: bool) {
        self.work_mut()
            .flag_visibilty_related_0x58
            .set_flag(flag, on);
    }

    /// Links the controller of the container part at `layer_id` into `child`, the controller
    /// of a work embedded in this UI.
    pub fn link_embedded_ctrl(&mut self, layer_id: u32, child: &mut cUICtrl) {
        self.work_mut()
            .base
            .controller
            .link_embedded_ctrl(layer_id, child);
    }

    /// Marks the UI done, or starts its cleanup when it is loading or active; the tick frees it
    /// afterwards.
    pub fn request_cleanup(&mut self) {
        let work = NonNull::from(self.work_mut()).cast::<cUIWork>();
        // SAFETY: the view proves a live UI on a task thread.
        unsafe { cUIWork::destroy_raw(work) };
    }
}

impl<'t> PartRef<'t> {
    /// The part carrying `layer_id` in the controller a container part links.
    pub fn embedded_part_by_layer_id(&self, layer_id: u32) -> Option<PartRef<'t>> {
        self.embedded_parts()
            .find(|part| part.layer_id() == layer_id)
    }
}

impl PartMut<'_> {
    /// The part carrying `layer_id` in the controller a container part links, writable.
    pub fn embedded_part_by_layer_id_mut(&mut self, layer_id: u32) -> Option<PartMut<'_>> {
        let index = self.as_ref().embedded_part_by_layer_id(layer_id)?.index();
        self.embedded_part_mut(index)
    }
}

/// The time step the controllers advanced by this tick: the frame time scaled by the current
/// speed factor, set at the top of every UI tick.
pub fn ui_delta_time(_ui: &impl CanTouchUi) -> f32 {
    *game_globals().g_UIControlDeltaTime
}

/// The UI manager counts its initialisations and is up while the count is positive.
pub fn manager_initialized(_ui: &impl CanTouchUi) -> bool {
    *game_globals().g_UIManagerInitCount > 0
}

/// Runs `f` on the live UIs under their mutex.
pub fn with_current_list<R>(_ui: &impl CanTouchUi, f: impl FnOnce(&UIWorkList) -> R) -> R {
    let gg = game_globals();
    gg.g_UICurrentListMutex.with(|| f(&gg.g_UICurrentList))
}

/// Runs `f` on the live UIs under their mutex, for the tick that moves and frees them.
pub fn with_current_list_mut<R>(_scene: &mut Scene<'_>, f: impl FnOnce(WorkListMut<'_>) -> R) -> R {
    let gg = game_globals();
    gg.g_UICurrentListMutex
        .with(|| f(WorkListMut(&mut gg.g_UICurrentList)))
}

/// Runs `f` on the UIs parked for the next tick under their mutex.
pub fn with_pending_list<R>(_ui: &impl CanTouchUi, f: impl FnOnce(&UIWorkList) -> R) -> R {
    let gg = game_globals();
    gg.g_UIPendingListMutex.with(|| f(&gg.g_UIPendingList))
}

/// Runs `f` on the UIs parked for the next tick under their mutex, for spawning and the tick.
pub fn with_pending_list_mut<R>(_scene: &mut Scene<'_>, f: impl FnOnce(WorkListMut<'_>) -> R) -> R {
    let gg = game_globals();
    gg.g_UIPendingListMutex
        .with(|| f(WorkListMut(&mut gg.g_UIPendingList)))
}

/// Runs `f` on the controller pool under its mutex.
pub fn with_ctrl_impl_pool<R>(_ui: &impl CanTouchUi, f: impl FnOnce(&UICtrlImplList) -> R) -> R {
    let gg = game_globals();
    gg.g_UICtrlImplPoolMutex.with(|| f(&gg.g_UICtrlImplPool))
}

/// Frees every live UI that has reached its done state.
pub fn free_completed_works(_scene: &mut Scene<'_>) {
    // SAFETY: the token proves a task thread, where the tick frees UIs.
    unsafe { UICurrentList_FreeCompleted() }
}

/// Starts the cleanup of every live UI and frees the ones already done.
pub fn destroy_all_works(_scene: &mut Scene<'_>) {
    // SAFETY: the token proves a task thread, where the tick frees UIs.
    unsafe { UICurrentList_DestroyAllWorks() }
}

/// Frees every controller that has been released.
pub fn free_released_ctrl_impls(_scene: &mut Scene<'_>) {
    // SAFETY: the token proves a task thread, where the tick frees controllers.
    unsafe { UICtrlImplPool_FreeCompleted() }
}

/// The readers of the current read request, in request order.
pub fn active_readers<'t>(_scene: &'t mut Scene<'_>) -> impl Iterator<Item = ReaderMut<'t>> {
    let gg = game_globals();
    let readers: &'t [*mut Reader] = match usize::try_from(*gg.g_nActiveUIReaderCount) {
        // SAFETY: the request owns `len` reader pointers at the array while it is active.
        Ok(len) if !gg.g_pActiveUIReaders.is_null() => unsafe {
            slice::from_raw_parts(*gg.g_pActiveUIReaders, len)
        },
        _ => &[],
    };
    readers
        .iter()
        .copied()
        .filter_map(NonNull::new)
        .map(|ptr| ReaderMut {
            ptr,
            _token: PhantomData,
        })
}

/// Starts a read of the UI files for `platform` and `locale`.
#[must_use]
pub fn read_request_begin(_scene: &mut Scene<'_>, platform: UIReadPlatform, locale: i32) -> bool {
    // SAFETY: the token proves a task thread, where read requests are driven.
    unsafe { UIReadRequest_Begin(platform, locale) != 0 }
}

/// Hands the request begun with [`read_request_begin`] to the UI tick, which syncs its readers and then loads them; does nothing unless a request is being built.
pub fn read_request_commit(_scene: &mut Scene<'_>) {
    // SAFETY: the token proves a task thread, where read requests are driven.
    unsafe { UIReadRequest_Commit() }
}

/// Whether a read request is in flight, from [`read_request_begin`] until the UI tick has loaded its readers.
pub fn read_request_is_pending(_ui: &impl CanTouchUi) -> bool {
    // SAFETY: a plain read of the request state.
    unsafe { UIReadRequest_IsPending() }
}

/// Syncs the readers of the current read request.
pub fn sync_readers(_scene: &mut Scene<'_>) {
    // SAFETY: the token proves a task thread, where read requests are driven.
    unsafe { UI_File_Reader_Sync() }
}

/// Sets group `group` in both the tick and the render group mask, bit `31 - group`. A group of
/// 32 or more changes nothing.
pub fn set_group_enabled(_scene: &mut Scene<'_>, group: u32, enabled: bool) {
    if group >= 32 {
        return;
    }
    // SAFETY: the token proves a task thread; the group is in range.
    unsafe { UIManager_SetGroupEnabled(group, enabled as i32) }
}
