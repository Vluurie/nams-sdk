use nierbindings::abi::Abi;

/// The effect rules and kept numbers that mods declare in their TOML files.
///
/// Effect rules (`[effect.<name>]`) change a value under a fixed path such as
/// `player.flashlight.needs_charge` while their source is active: an equipped weapon, an
/// owned item, a scenario flag that is on. A kept number is a scenario variable bound to a
/// path; it lives in the save file and goes up and down.
///
/// A mod that runs the flashlight on charge declares:
///
/// ```toml
/// [[scenario_variable]]
/// name = "var_flashlight_charge"
/// value = 0
/// max = 300
/// path = "player.flashlight.charge"
///
/// [[scenario_flag]]
/// name = "flag_dark_night"
///
/// [scenario_flag.effect.needs_charge]
/// path = "player.flashlight.needs_charge"
/// op = "set"
/// value = 1
/// ```
///
/// A plugin then drains the charge while the light is on:
///
/// ```no_run
/// use nams_sdk::services::host_services;
///
/// fn drain_flashlight(seconds: f64) -> Option<f32> {
///     let effects = &host_services().effects;
///     if !effects.flag("player.flashlight.needs_charge") {
///         return None;
///     }
///     effects.add_resource("player.flashlight.charge", -seconds);
///     let left = effects.resource("player.flashlight.charge")? as f32;
///     let full = effects.resource_max("player.flashlight.charge")? as f32;
///     Some(left / full)
/// }
/// ```
#[repr(C)]
#[derive(Clone, Abi)]
pub struct EffectsApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub flag: extern "C" fn(path: *const u8, path_len: usize) -> bool,
    #[doc(hidden)]
    pub number: extern "C" fn(path: *const u8, path_len: usize, base: f32) -> f32,
    #[doc(hidden)]
    pub resource: extern "C" fn(path: *const u8, path_len: usize, out: *mut i32) -> bool,
    #[doc(hidden)]
    pub resource_max: extern "C" fn(path: *const u8, path_len: usize, out: *mut i64) -> bool,
    #[doc(hidden)]
    pub add_resource: extern "C" fn(path: *const u8, path_len: usize, amount: f64) -> bool,
    #[doc(hidden)]
    pub set_resource: extern "C" fn(path: *const u8, path_len: usize, value: f64) -> bool,
}

impl EffectsApi {
    /// Whether an active rule switches `path` on, i.e. sets or adds a value other than `0`.
    pub fn flag(&self, path: &str) -> bool {
        (self.flag)(path.as_ptr(), path.len())
    }

    /// `base` with every active rule for `path` applied: all `mul` rules, then all `add`
    /// rules, and the last `set` rule replaces the result. Returns `base` unchanged when no
    /// rule is active or `path` is unknown.
    pub fn number(&self, path: &str, base: f32) -> f32 {
        (self.number)(path.as_ptr(), path.len(), base)
    }

    /// The kept number bound to `path`, or `None` when no scenario variable is bound to it.
    pub fn resource(&self, path: &str) -> Option<i32> {
        let mut out = 0;
        (self.resource)(path.as_ptr(), path.len(), &mut out).then_some(out)
    }

    /// The `max` of the kept number bound to `path`, or `None` when it has no `max` or no
    /// scenario variable is bound to it.
    pub fn resource_max(&self, path: &str) -> Option<i64> {
        let mut out = 0;
        (self.resource_max)(path.as_ptr(), path.len(), &mut out).then_some(out)
    }

    /// Adds `amount` to the kept number bound to `path`, capped at its `max`. A negative
    /// `amount` subtracts. Returns `false` when no scenario variable is bound to `path`.
    pub fn add_resource(&self, path: &str, amount: f64) -> bool {
        (self.add_resource)(path.as_ptr(), path.len(), amount)
    }

    /// Sets the kept number bound to `path` to `value`, capped at its `max`. Returns `false`
    /// when no scenario variable is bound to `path`.
    pub fn set_resource(&self, path: &str, value: f64) -> bool {
        (self.set_resource)(path.as_ptr(), path.len(), value)
    }
}
