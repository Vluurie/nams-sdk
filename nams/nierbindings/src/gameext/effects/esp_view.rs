//! Borrowed read and write views for active particle effects.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use crate::bindings::Effect::{
    EffectContainerId, EspEmitFlags, EspRuntimeFlags, EspStateFlags, cEspBase,
};
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;

/// Read view of a live particle or emitter instance.
#[derive(Clone, Copy)]
pub struct EspRef<'t> {
    esp: &'t cEspBase,
}

impl<'t> EspRef<'t> {
    /// Wraps a borrowed effect instance for reading.
    pub fn new(esp: &'t cEspBase) -> Self {
        Self { esp }
    }

    /// Effect number within its bank container.
    pub fn effect_no(self) -> i32 {
        self.esp.effect_no
    }

    /// Bank container identifier that spawned this effect.
    pub fn container(self) -> &'t EffectContainerId {
        &self.esp.container
    }

    /// Monotonic serial number assigned to this effect instance.
    pub fn serial(self) -> i32 {
        self.esp.serial
    }

    /// Optional tag identifier assigned to this effect instance.
    pub fn tag(self) -> i32 {
        self.esp.tag
    }

    /// Attached bone part identifier, or negative when unattached.
    pub fn parts_no(self) -> i16 {
        self.esp.parts_no
    }

    /// Elapsed age in ticks.
    pub fn age(self) -> f32 {
        self.esp.age
    }

    /// Configured lifetime in ticks.
    pub fn life(self) -> f32 {
        self.esp.life
    }

    /// Uniform scale multiplier of this effect.
    pub fn scale(self) -> f32 {
        self.esp.scale
    }

    /// Local or base position vector of this effect.
    pub fn position(self) -> cVec3 {
        self.esp.pos
    }

    /// Final computed world-space position of this effect.
    pub fn computed_position(self) -> cVec3 {
        self.esp.pos_computed
    }

    /// Current linear velocity vector of this effect.
    pub fn velocity(self) -> cVec3 {
        self.esp.velocity
    }

    /// Current linear acceleration vector of this effect.
    pub fn acceleration(self) -> cVec3 {
        self.esp.acceleration
    }

    /// Euler rotation angles in radians.
    pub fn rotation(self) -> cVec3 {
        self.esp.rotation
    }

    /// Angular rotation speed in radians per tick.
    pub fn rotation_speed(self) -> cVec3 {
        self.esp.rotation_speed
    }

    /// Active RGBA color of this effect.
    pub fn color(self) -> cVec4 {
        self.esp.color
    }

    /// Base RGBA color before color animation and scaling.
    pub fn base_color(self) -> cVec4 {
        self.esp.base_color
    }

    /// RGBA color multiplier applied to this effect.
    pub fn color_scale(self) -> cVec4 {
        self.esp.color_scale
    }

    /// Alpha attenuation factor from 0 to 1.
    pub fn alpha_factor(self) -> f32 {
        self.esp.alpha_factor
    }

    /// Remaining fade-out duration in ticks.
    pub fn fade_remaining(self) -> f32 {
        self.esp.fade_remaining
    }

    /// Total configured fade-out length in ticks.
    pub fn fade_length(self) -> f32 {
        self.esp.fade_length
    }

    /// State flag bitmask of this effect.
    pub fn state_flags(self) -> EspStateFlags {
        self.esp.state_flags
    }

    /// Runtime flag bitmask of this effect.
    pub fn runtime_flags(self) -> EspRuntimeFlags {
        self.esp.runtime_flags
    }

    /// Emission flag bitmask of this effect.
    pub fn emit_flags(self) -> EspEmitFlags {
        self.esp.emit_flags
    }

    /// Whether this instance is an emitter node.
    pub fn is_emitter(self) -> bool {
        self.esp.state_flags.contains(EspStateFlags::EMITTER)
    }

    /// Whether this instance is marked to be killed on the next effect tick.
    pub fn is_marked_killed(self) -> bool {
        self.esp.state_flags.contains(EspStateFlags::KILL)
    }
}

impl<'t> From<&'t cEspBase> for EspRef<'t> {
    fn from(esp: &'t cEspBase) -> Self {
        Self::new(esp)
    }
}

/// Write view of an exclusively borrowed particle or emitter instance.
pub struct EspMut<'t> {
    esp: &'t mut cEspBase,
}

impl<'t> EspMut<'t> {
    /// Wraps an exclusively borrowed effect instance for changes.
    pub fn new(esp: &'t mut cEspBase) -> Self {
        Self { esp }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> EspRef<'_> {
        EspRef { esp: self.esp }
    }

    /// Sets the local or base position vector of this effect.
    pub fn set_position(&mut self, pos: cVec3) {
        self.esp.pos = pos;
    }

    /// Sets the linear velocity vector of this effect.
    pub fn set_velocity(&mut self, velocity: cVec3) {
        self.esp.velocity = velocity;
    }

    /// Sets the linear acceleration vector of this effect.
    pub fn set_acceleration(&mut self, acceleration: cVec3) {
        self.esp.acceleration = acceleration;
    }

    /// Sets the euler rotation angles in radians.
    pub fn set_rotation(&mut self, rotation: cVec3) {
        self.esp.rotation = rotation;
    }

    /// Sets the uniform scale multiplier, clamped at zero.
    pub fn set_scale(&mut self, scale: f32) {
        self.esp.scale = scale.max(0.0);
    }

    /// Sets the active RGBA color.
    pub fn set_color(&mut self, color: cVec4) {
        self.esp.color = color;
    }

    /// Sets the RGBA color multiplier.
    pub fn set_color_scale(&mut self, color_scale: cVec4) {
        self.esp.color_scale = color_scale;
    }

    /// Sets the alpha attenuation factor, clamped to 0..=1.
    pub fn set_alpha_factor(&mut self, alpha: f32) {
        self.esp.alpha_factor = alpha.clamp(0.0, 1.0);
    }

    /// Sets the configured lifetime in ticks, clamped at zero.
    pub fn set_life(&mut self, life: f32) {
        self.esp.life = life.max(0.0);
    }

    /// Marks this effect to be killed cleanly on the next effect tick.
    pub fn mark_killed(&mut self) {
        self.esp.mark_killed();
    }
}

impl<'t> From<&'t mut cEspBase> for EspMut<'t> {
    fn from(esp: &'t mut cEspBase) -> Self {
        Self::new(esp)
    }
}
