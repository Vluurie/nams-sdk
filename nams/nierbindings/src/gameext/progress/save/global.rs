//! Global game data (`GameData.dat`) and graphics configuration (`SystemData.dat`) views.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::GameGlobals;
use crate::bindings::Hw::Graphics::GraphicsConfig;
use crate::bindings::Hw::SaveData::{LastPlayedAt, SaveSlot, SaveSlotHeaders, SaveSlotSummary};
use crate::bindings::app::Enums::WindowMode;
use crate::bindings::hap::CoreLanguage;
use crate::gameext::bytes::{msb_bit_get, msb_bit_set};
use crate::gameext::runtime::stringext::CWcharArrayExt;
use crate::gameext::threads::CanTouchEntities;
use crate::wchar_t;

use super::files::{SaveSlotSummarySnapshot, summary_to_snapshot};

/// Read view of a single save slot summary entry in global game data.
#[derive(Clone, Copy)]
pub struct SaveSlotSummaryRef<'t> {
    ptr: NonNull<SaveSlotSummary>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveSlotSummaryRef<'t> {
    fn data(self) -> &'t SaveSlotSummary {
        // SAFETY: `self.ptr` points to live `SaveSlotSummary` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Calendar date when this slot summary was last saved.
    pub fn last_played_at(self) -> LastPlayedAt {
        self.data().last_played_at
    }

    /// Total playtime in seconds recorded in this slot summary.
    pub fn played_time_seconds(self) -> u64 {
        self.data().playedTime_seconds
    }

    /// Recorded chapter index in this slot summary.
    pub fn chapter(self) -> i32 {
        self.data().chapter
    }

    /// Completed endings bitmask in this slot summary.
    pub fn endings_mask(self) -> u32 {
        self.data().endings
    }

    /// Save slot name decoded from UTF-16.
    pub fn name(self) -> String {
        self.data().name.to_string_lossy()
    }

    /// Summary flags word.
    pub fn flags(self) -> u32 {
        self.data().flags
    }

    /// Whether this summary slot contains populated save metadata.
    pub fn is_occupied(self) -> bool {
        let data = self.data();
        data.name[0] != wchar_t::TERMINATOR || data.playedTime_seconds != 0 || data.chapter != 0
    }

    /// Copies this slot summary into an owned snapshot.
    pub fn snapshot(self) -> SaveSlotSummarySnapshot {
        summary_to_snapshot(self.data())
    }
}

/// Write view of a single save slot summary entry in global game data.
pub struct SaveSlotSummaryMut<'t> {
    ptr: NonNull<SaveSlotSummary>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveSlotSummaryMut<'t> {
    fn data_mut(&mut self) -> &mut SaveSlotSummary {
        // SAFETY: `&mut self` guarantees exclusive access to live `SaveSlotSummary` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveSlotSummaryRef<'_> {
        SaveSlotSummaryRef {
            ptr: self.ptr,
            _token: PhantomData,
        }
    }

    /// Writes the save slot name as null-terminated UTF-16.
    pub fn set_name(&mut self, name: &str) {
        self.data_mut().name.set_from_str(name);
    }
}

/// Read view of global game data holding slot summaries, languages, and online counters.
#[derive(Clone, Copy)]
pub struct GameDataRef<'t> {
    ptr: NonNull<SaveSlotHeaders>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> GameDataRef<'t> {
    pub(super) fn from_ptr(ptr: NonNull<SaveSlotHeaders>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Borrows global game data for read-only inspection.
    pub fn of(_token: &'t impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` prevents concurrent scene writes.
        let ptr =
            unsafe { NonNull::new_unchecked((*GameGlobals::ptr()).SLOT_HEADERS_COPY.as_ptr()) };
        Self::from_ptr(ptr)
    }

    fn data(self) -> &'t SaveSlotHeaders {
        // SAFETY: `self.ptr` points to live `SaveSlotHeaders` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Read view of summary metadata for a save slot.
    pub fn slot(self, slot: SaveSlot) -> Option<SaveSlotSummaryRef<'t>> {
        let entry = self.data().slots.get(usize::from(slot))?;
        Some(SaveSlotSummaryRef {
            ptr: NonNull::from(entry),
            _token: PhantomData,
        })
    }

    /// Whether a global ending flag bit is set across all slots.
    pub fn has_global_ending_flag(self, bit: usize) -> bool {
        msb_bit_get(&self.data().global_ending_flags, bit)
    }

    /// Whether a DLC mount bit is active in global game data.
    pub fn is_dlc_slot_mounted(self, bit: usize) -> bool {
        msb_bit_get(&[self.data().dlc_mounted_bitfield], bit)
    }

    /// Number of times Ending K has been triggered across all saves.
    pub fn ending_k_trigger_count(self) -> u32 {
        self.data().ending_k_trigger_count
    }

    /// Selected voice language.
    pub fn voice_language(self) -> CoreLanguage {
        self.data().voice_language
    }

    /// Selected UI and subtitle text language.
    pub fn text_language(self) -> CoreLanguage {
        self.data().text_language
    }

    /// Selected keyboard layout option value.
    pub fn keyboard_layout(self) -> i32 {
        self.data().keyboard_layout
    }

    /// Online counter for prayers offered at player bodies.
    pub fn online_stat_prayed(self) -> u32 {
        self.data().online_stat_prayed
    }

    /// Online counter for uploaded player body records.
    pub fn online_stat_uploaded(self) -> u32 {
        self.data().online_stat_uploaded
    }

    /// Online counter for repaired player bodies.
    pub fn online_stat_corpse_repaired(self) -> u32 {
        self.data().online_stat_corpse_repaired
    }

    /// Online counter for combat encounters alongside repaired bodies.
    pub fn online_stat_corpse_combat(self) -> u32 {
        self.data().online_stat_corpse_combat
    }

    /// Online ranking stat counters array.
    pub fn online_ranking_stats(self) -> [u32; 5] {
        self.data().online_ranking_stats
    }

    /// Number of times all save slots have been wiped.
    pub fn save_wipe_count(self) -> u32 {
        self.data().save_wipe_count
    }
}

/// Write view of global game data holding slot summaries, languages, and online counters.
pub struct GameDataMut<'t> {
    ptr: NonNull<SaveSlotHeaders>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> GameDataMut<'t> {
    /// Borrows global game data for exclusive mutation.
    pub fn of(_token: &'t mut impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` guarantees exclusive access.
        let ptr =
            unsafe { NonNull::new_unchecked((*GameGlobals::ptr()).SLOT_HEADERS_COPY.as_ptr()) };
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut SaveSlotHeaders {
        // SAFETY: `&mut self` guarantees exclusive access to live `SaveSlotHeaders` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> GameDataRef<'_> {
        GameDataRef::from_ptr(self.ptr)
    }

    /// Read view of summary metadata for a save slot.
    pub fn slot(&self, slot: SaveSlot) -> Option<SaveSlotSummaryRef<'_>> {
        self.as_ref().slot(slot)
    }

    /// Write view of summary metadata for a save slot.
    pub fn slot_mut(&mut self, slot: SaveSlot) -> Option<SaveSlotSummaryMut<'_>> {
        let entry = self.data_mut().slots.get_mut(usize::from(slot))?;
        Some(SaveSlotSummaryMut {
            ptr: NonNull::from(entry),
            _token: PhantomData,
        })
    }

    /// Sets or clears a global ending flag bit across all slots.
    pub fn set_global_ending_flag(&mut self, bit: usize, enabled: bool) -> bool {
        msb_bit_set(&mut self.data_mut().global_ending_flags, bit, enabled)
    }

    /// Sets or clears a DLC mount bit in global game data.
    pub fn set_dlc_slot_mounted(&mut self, bit: usize, mounted: bool) -> bool {
        let mut words = [self.data_mut().dlc_mounted_bitfield];
        let ok = msb_bit_set(&mut words, bit, mounted);
        self.data_mut().dlc_mounted_bitfield = words[0];
        ok
    }

    /// Sets the global Ending K trigger count.
    pub fn set_ending_k_trigger_count(&mut self, count: u32) {
        self.data_mut().ending_k_trigger_count = count;
    }

    /// Sets the selected voice language.
    pub fn set_voice_language(&mut self, language: CoreLanguage) {
        self.data_mut().voice_language = language;
    }

    /// Sets the selected UI and subtitle text language.
    pub fn set_text_language(&mut self, language: CoreLanguage) {
        self.data_mut().text_language = language;
    }

    /// Sets the selected keyboard layout option value.
    pub fn set_keyboard_layout(&mut self, layout: i32) {
        self.data_mut().keyboard_layout = layout;
    }
}

/// Read view of the active graphics configuration persisted in `SystemData.dat`.
#[derive(Clone, Copy)]
pub struct GraphicsConfigRef<'t> {
    ptr: NonNull<GraphicsConfig>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> GraphicsConfigRef<'t> {
    pub(super) fn from_ptr(ptr: NonNull<GraphicsConfig>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    /// Borrows the active graphics configuration for read-only inspection.
    pub fn of(_token: &'t impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` prevents concurrent scene writes.
        let ptr =
            unsafe { NonNull::new_unchecked((*GameGlobals::ptr()).g_GraphicsConfig.as_ptr()) };
        Self::from_ptr(ptr)
    }

    fn data(self) -> &'t GraphicsConfig {
        // SAFETY: `self.ptr` points to live `GraphicsConfig` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Configured display width and height in pixels.
    pub fn resolution(self) -> (u32, u32) {
        let data = self.data();
        (data.m_uWidth, data.m_uHeight)
    }

    /// Configured window presentation mode.
    pub fn window_mode(self) -> WindowMode {
        self.data().m_WindowMode
    }

    /// Effects quality tier.
    pub fn effects_quality(self) -> i32 {
        self.data().m_iEffectsQuality
    }

    /// Selected display monitor index.
    pub fn monitor_index(self) -> u32 {
        self.data().m_uGpuMonitorSelection
    }

    /// Whether vertical sync is enabled.
    pub fn vsync_enabled(self) -> bool {
        self.data().m_bVsyncEnabled != 0
    }

    /// Anti-aliasing quality option value.
    pub fn anti_aliasing(self) -> i32 {
        self.data().m_iAntiAliasing
    }

    /// Texture filtering quality tier.
    pub fn texture_quality(self) -> i32 {
        self.data().m_iTextureQuality
    }

    /// Whether motion blur is enabled.
    pub fn blur_enabled(self) -> bool {
        self.data().m_bBlurEnabled != 0
    }

    /// Shadow quality tier.
    pub fn shadow_quality(self) -> i32 {
        self.data().m_iShadowQuality
    }

    /// Whether ambient occlusion is enabled.
    pub fn ambient_occlusion_enabled(self) -> bool {
        self.data().m_bAOEnabled != 0
    }

    /// Whether upscaling is enabled.
    pub fn upscaling_enabled(self) -> bool {
        self.data().m_bUpscalingEnabled != 0
    }

    /// Minimum dynamic resolution scale percentage.
    pub fn dynamic_resolution_min(self) -> i32 {
        self.data().m_iDynamicResolutionMin
    }

    /// Global illumination quality tier.
    pub fn gi_quality(self) -> i32 {
        self.data().m_iGIQuality
    }
}

/// Write view of the active graphics configuration persisted in `SystemData.dat`.
pub struct GraphicsConfigMut<'t> {
    ptr: NonNull<GraphicsConfig>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> GraphicsConfigMut<'t> {
    /// Borrows the active graphics configuration for exclusive mutation.
    pub fn of(_token: &'t mut impl CanTouchEntities) -> Self {
        // SAFETY: `GameGlobals::ptr()` is initialized and `_token` guarantees exclusive access.
        let ptr =
            unsafe { NonNull::new_unchecked((*GameGlobals::ptr()).g_GraphicsConfig.as_ptr()) };
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut GraphicsConfig {
        // SAFETY: `&mut self` guarantees exclusive access to live `GraphicsConfig` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> GraphicsConfigRef<'_> {
        GraphicsConfigRef::from_ptr(self.ptr)
    }

    /// Sets the display width and height in pixels.
    pub fn set_resolution(&mut self, width: u32, height: u32) {
        let data = self.data_mut();
        data.m_uWidth = width;
        data.m_uHeight = height;
    }

    /// Sets the window presentation mode.
    pub fn set_window_mode(&mut self, mode: WindowMode) {
        self.data_mut().m_WindowMode = mode;
    }

    /// Sets the effects quality tier.
    pub fn set_effects_quality(&mut self, quality: i32) {
        self.data_mut().m_iEffectsQuality = quality;
    }

    /// Sets the selected display monitor index.
    pub fn set_monitor_index(&mut self, monitor: u32) {
        self.data_mut().m_uGpuMonitorSelection = monitor;
    }

    /// Enables or disables vertical sync.
    pub fn set_vsync_enabled(&mut self, enabled: bool) {
        self.data_mut().m_bVsyncEnabled = u32::from(enabled);
    }

    /// Sets the anti-aliasing quality option value.
    pub fn set_anti_aliasing(&mut self, mode: i32) {
        self.data_mut().m_iAntiAliasing = mode;
    }

    /// Sets the texture filtering quality tier.
    pub fn set_texture_quality(&mut self, quality: i32) {
        self.data_mut().m_iTextureQuality = quality;
    }

    /// Enables or disables motion blur.
    pub fn set_blur_enabled(&mut self, enabled: bool) {
        self.data_mut().m_bBlurEnabled = u32::from(enabled);
    }

    /// Sets the shadow quality tier.
    pub fn set_shadow_quality(&mut self, quality: i32) {
        self.data_mut().m_iShadowQuality = quality;
    }

    /// Enables or disables ambient occlusion.
    pub fn set_ambient_occlusion_enabled(&mut self, enabled: bool) {
        self.data_mut().m_bAOEnabled = u32::from(enabled);
    }

    /// Enables or disables upscaling.
    pub fn set_upscaling_enabled(&mut self, enabled: bool) {
        self.data_mut().m_bUpscalingEnabled = u32::from(enabled);
    }

    /// Sets the minimum dynamic resolution scale percentage.
    pub fn set_dynamic_resolution_min(&mut self, min_scale: i32) {
        self.data_mut().m_iDynamicResolutionMin = min_scale;
    }

    /// Sets the global illumination quality tier.
    pub fn set_gi_quality(&mut self, quality: i32) {
        self.data_mut().m_iGIQuality = quality;
    }
}
