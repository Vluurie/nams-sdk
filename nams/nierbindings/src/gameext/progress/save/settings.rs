//! Saved gameplay, camera, audio settings, and controller keybind views.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::bindings::BOOL;
use crate::bindings::Hw::SaveData::{BuddyCombatStyle, ControllerKeybinds, Settings};
use crate::bindings::app::Enums::Difficulty;
use crate::bindings::cModel::CharaterController::InputIndex;

/// Read view of saved gameplay, camera, and audio settings.
#[derive(Clone, Copy)]
pub struct SaveSettingsRef<'t> {
    ptr: NonNull<Settings>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveSettingsRef<'t> {
    pub(super) fn from_ptr(ptr: NonNull<Settings>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data(self) -> &'t Settings {
        // SAFETY: `self.ptr` points to live `Settings` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Selected combat difficulty.
    pub fn difficulty(self) -> Difficulty {
        self.data().difficulty
    }

    /// Selected partner AI combat style.
    pub fn partner_combat_style(self) -> BuddyCombatStyle {
        self.data().partner_combat_style
    }

    /// Whether minimap rotation follows the camera.
    pub fn minimap_rotation(self) -> bool {
        self.data().minimap_rotation.get()
    }

    /// Whether self-destruct input is enabled.
    pub fn suicide_enabled(self) -> bool {
        self.data().suicide_enabled.get()
    }

    /// Controller vibration setting value.
    pub fn vibration(self) -> i32 {
        self.data().vibration
    }

    /// Background music volume slider value.
    pub fn music_volume(self) -> u32 {
        self.data().music_volume
    }

    /// Sound effects volume slider value.
    pub fn sfx_volume(self) -> u32 {
        self.data().sfx_volume
    }

    /// Voice volume slider value.
    pub fn voice_volume(self) -> u32 {
        self.data().voice_volume
    }

    /// Audio output device mode.
    pub fn audio_output(self) -> u32 {
        self.data().audio_output
    }

    /// Voice changer effect level.
    pub fn voice_effect_level(self) -> i32 {
        self.data().voice_effect_level
    }

    /// Screen brightness setting value.
    pub fn screen_brightness(self) -> u32 {
        self.data().screen_brightness
    }

    /// Vertical camera control orientation setting.
    pub fn vertical_orientation(self) -> u32 {
        self.data().verticalOrientation
    }

    /// Horizontal camera control orientation setting.
    pub fn horizontal_orientation(self) -> u32 {
        self.data().hori_orientation
    }

    /// Vertical map control inversion setting.
    pub fn vertical_map_controls(self) -> u32 {
        self.data().verticalMapControls
    }

    /// Horizontal map control inversion setting.
    pub fn horizontal_map_controls(self) -> u32 {
        self.data().horizontalMapControls
    }

    /// Left-stick map pan orientation setting.
    pub fn left_stick_map_controls(self) -> u32 {
        self.data().leftStickMapControls
    }

    /// Standard camera follow distance slider value.
    pub fn cam_distance_standard(self) -> i32 {
        self.data().cam_distanceStandard
    }

    /// Combat camera follow distance slider value.
    pub fn cam_distance_combat(self) -> i32 {
        self.data().cam_distanceCombat
    }

    /// Vertical camera rotation speed slider value.
    pub fn vertical_rotation_speed(self) -> i32 {
        self.data().verticalRotationSpeed
    }

    /// Horizontal camera rotation speed slider value.
    pub fn horizontal_rotation_speed(self) -> i32 {
        self.data().horizontalRotationSpeed
    }

    /// Vertical camera auto-adjust speed slider value.
    pub fn vertical_auto_adjust(self) -> i32 {
        self.data().verticalAutoAdjust
    }

    /// Horizontal camera auto-adjust speed slider value.
    pub fn horizontal_auto_adjust(self) -> i32 {
        self.data().horizontalAutoAdjust
    }

    /// Free-camera enemy tracking slider value.
    pub fn free_enemy_tracking(self) -> i32 {
        self.data().freeEnemyTracking
    }

    /// Camera zoom speed slider value.
    pub fn zoom_speed(self) -> i32 {
        self.data().zoomSpeed
    }

    /// Camera pursuit speed slider value.
    pub fn pursuit_speed(self) -> i32 {
        self.data().pursuitSpeed
    }

    /// Locked-on enemy tracking slider value.
    pub fn locked_enemy_tracking(self) -> i32 {
        self.data().lockedEnemyTracking
    }

    /// Automatic camera enemy tracking value.
    pub fn camera_auto_enemy_tracking(self) -> i32 {
        self.data().camera_auto_enemy_tracking
    }

    /// Whether simulation continues while the window is unfocused.
    pub fn play_in_background(self) -> bool {
        self.data().play_in_background.get()
    }

    /// Whether audio continues while the window is unfocused.
    pub fn sound_in_background(self) -> bool {
        self.data().sound_in_background.get()
    }
}

/// Write view of saved gameplay, camera, and audio settings.
pub struct SaveSettingsMut<'t> {
    ptr: NonNull<Settings>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveSettingsMut<'t> {
    pub(super) fn from_ptr(ptr: NonNull<Settings>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut Settings {
        // SAFETY: `&mut self` guarantees exclusive access to live `Settings` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveSettingsRef<'_> {
        SaveSettingsRef::from_ptr(self.ptr)
    }

    /// Sets the selected combat difficulty.
    pub fn set_difficulty(&mut self, difficulty: Difficulty) {
        self.data_mut().difficulty = difficulty;
    }

    /// Sets the selected partner AI combat style.
    pub fn set_partner_combat_style(&mut self, style: BuddyCombatStyle) {
        self.data_mut().partner_combat_style = style;
    }

    /// Sets whether minimap rotation follows the camera.
    pub fn set_minimap_rotation(&mut self, enabled: bool) {
        self.data_mut().minimap_rotation = BOOL::from(enabled);
    }

    /// Enables or disables self-destruct input.
    pub fn set_suicide_enabled(&mut self, enabled: bool) {
        self.data_mut().suicide_enabled = BOOL::from(enabled);
    }

    /// Sets the controller vibration setting value.
    pub fn set_vibration(&mut self, value: i32) {
        self.data_mut().vibration = value;
    }

    /// Sets the background music volume slider value.
    pub fn set_music_volume(&mut self, value: u32) {
        self.data_mut().music_volume = value;
    }

    /// Sets the sound effects volume slider value.
    pub fn set_sfx_volume(&mut self, value: u32) {
        self.data_mut().sfx_volume = value;
    }

    /// Sets the voice volume slider value.
    pub fn set_voice_volume(&mut self, value: u32) {
        self.data_mut().voice_volume = value;
    }

    /// Sets the audio output device mode.
    pub fn set_audio_output(&mut self, mode: u32) {
        self.data_mut().audio_output = mode;
    }

    /// Sets the voice changer effect level.
    pub fn set_voice_effect_level(&mut self, level: i32) {
        self.data_mut().voice_effect_level = level;
    }

    /// Sets the screen brightness setting value.
    pub fn set_screen_brightness(&mut self, value: u32) {
        self.data_mut().screen_brightness = value;
    }

    /// Sets the vertical camera control orientation setting.
    pub fn set_vertical_orientation(&mut self, value: u32) {
        self.data_mut().verticalOrientation = value;
    }

    /// Sets the horizontal camera control orientation setting.
    pub fn set_horizontal_orientation(&mut self, value: u32) {
        self.data_mut().hori_orientation = value;
    }

    /// Sets the vertical map control inversion setting.
    pub fn set_vertical_map_controls(&mut self, value: u32) {
        self.data_mut().verticalMapControls = value;
    }

    /// Sets the horizontal map control inversion setting.
    pub fn set_horizontal_map_controls(&mut self, value: u32) {
        self.data_mut().horizontalMapControls = value;
    }

    /// Sets the left-stick map pan orientation setting.
    pub fn set_left_stick_map_controls(&mut self, value: u32) {
        self.data_mut().leftStickMapControls = value;
    }

    /// Sets the standard camera follow distance slider value.
    pub fn set_cam_distance_standard(&mut self, value: i32) {
        self.data_mut().cam_distanceStandard = value;
    }

    /// Sets the combat camera follow distance slider value.
    pub fn set_cam_distance_combat(&mut self, value: i32) {
        self.data_mut().cam_distanceCombat = value;
    }

    /// Sets the vertical camera rotation speed slider value.
    pub fn set_vertical_rotation_speed(&mut self, value: i32) {
        self.data_mut().verticalRotationSpeed = value;
    }

    /// Sets the horizontal camera rotation speed slider value.
    pub fn set_horizontal_rotation_speed(&mut self, value: i32) {
        self.data_mut().horizontalRotationSpeed = value;
    }

    /// Sets the vertical camera auto-adjust speed slider value.
    pub fn set_vertical_auto_adjust(&mut self, value: i32) {
        self.data_mut().verticalAutoAdjust = value;
    }

    /// Sets the horizontal camera auto-adjust speed slider value.
    pub fn set_horizontal_auto_adjust(&mut self, value: i32) {
        self.data_mut().horizontalAutoAdjust = value;
    }

    /// Sets the free-camera enemy tracking slider value.
    pub fn set_free_enemy_tracking(&mut self, value: i32) {
        self.data_mut().freeEnemyTracking = value;
    }

    /// Sets the camera zoom speed slider value.
    pub fn set_zoom_speed(&mut self, value: i32) {
        self.data_mut().zoomSpeed = value;
    }

    /// Sets the camera pursuit speed slider value.
    pub fn set_pursuit_speed(&mut self, value: i32) {
        self.data_mut().pursuitSpeed = value;
    }

    /// Sets the locked-on enemy tracking slider value.
    pub fn set_locked_enemy_tracking(&mut self, value: i32) {
        self.data_mut().lockedEnemyTracking = value;
    }

    /// Sets the automatic camera enemy tracking value.
    pub fn set_camera_auto_enemy_tracking(&mut self, value: i32) {
        self.data_mut().camera_auto_enemy_tracking = value;
    }

    /// Sets whether simulation continues while the window is unfocused.
    pub fn set_play_in_background(&mut self, enabled: bool) {
        self.data_mut().play_in_background = BOOL::from(enabled);
    }

    /// Sets whether audio continues while the window is unfocused.
    pub fn set_sound_in_background(&mut self, enabled: bool) {
        self.data_mut().sound_in_background = BOOL::from(enabled);
    }
}

/// Read view of the saved controller button-to-input mapping table.
#[derive(Clone, Copy)]
pub struct SaveKeybindsRef<'t> {
    ptr: NonNull<ControllerKeybinds>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> SaveKeybindsRef<'t> {
    pub(super) fn from_ptr(ptr: NonNull<ControllerKeybinds>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data(self) -> &'t ControllerKeybinds {
        // SAFETY: `self.ptr` points to live `ControllerKeybinds` for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Logical input bound to a physical controller button index, or `None` if unbound.
    pub fn binding(self, button: usize) -> Option<InputIndex> {
        let raw = *self.data().controller_keybinds.get(button)?;
        if raw < 0 {
            return None;
        }
        // SAFETY: `InputIndex` accepts any underlying integer representation.
        Some(unsafe { InputIndex::new_unchecked(raw) })
    }
}

/// Write view of the saved controller button-to-input mapping table.
pub struct SaveKeybindsMut<'t> {
    ptr: NonNull<ControllerKeybinds>,
    _token: PhantomData<(&'t mut (), *const ())>,
}

impl<'t> SaveKeybindsMut<'t> {
    pub(super) fn from_ptr(ptr: NonNull<ControllerKeybinds>) -> Self {
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn data_mut(&mut self) -> &mut ControllerKeybinds {
        // SAFETY: `&mut self` guarantees exclusive access to live `ControllerKeybinds` for `'t`.
        unsafe { self.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> SaveKeybindsRef<'_> {
        SaveKeybindsRef::from_ptr(self.ptr)
    }

    /// Binds a physical controller button index to a logical input.
    pub fn set_binding(&mut self, button: usize, input: InputIndex) -> bool {
        let Some(entry) = self.data_mut().controller_keybinds.get_mut(button) else {
            return false;
        };
        *entry = i32::from(input);
        true
    }

    /// Clears the binding for a physical controller button index.
    pub fn clear_binding(&mut self, button: usize) -> bool {
        let Some(entry) = self.data_mut().controller_keybinds.get_mut(button) else {
            return false;
        };
        *entry = -1;
        true
    }
}
