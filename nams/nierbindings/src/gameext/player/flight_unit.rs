//! Flight units and the flight form of the character riding one.

use crate::bindings::BOOL;
use crate::bindings::Hw::{SaveData::EPod, cVec3};
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Behavior::BAB::{BehaviorAppBase, BehaviorFlightUnit, Pl0000::Pl0000};
use crate::bindings::cModel::Behavior::Funnel::BehaviorPodLaser;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorFlightUnit_ResetPitchBank, BehaviorFlightUnit_ResetRollBank,
    BehaviorFlightUnit_SetPodShow, BehaviorFlightUnit_SetRider,
    BehaviorFlightUnit_changeBodyColorBlackToWhite, BehaviorFlightUnit_offMissilePod,
    BehaviorFlightUnit_setBodyColorBlack, BehaviorFlightUnit_setBodyColorWhite,
    Pl0000_ApplyKnockbackFromPosition, Pl0000_IsFlightSuitAnimDone, Pl0000_SetFlightModeFighter,
    Pl0000_SetFlightModeRobot, Pl0000_SpawnFlightUnitBullet, Pl0000_SpawnFlightUnitBurstMissile,
    Pl0000_SpawnFlightUnitMissile, Pl0000_offFlightUnitMissilePod,
};
use crate::bindings::lib::StaticArrays::FlightMissile;

/// Form of a flight unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightForm {
    /// Fighter form.
    Fighter,
    /// Robot form.
    Robot,
}

/// One banking axis of a flight unit, moved a tenth of the way to its target each tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BankAxis {
    /// Bone id the angle is applied to, `None` when it goes to the unit's model transform.
    pub bone: Option<i32>,
    /// Angle in radians the axis moves toward; exactly 0 skips the axis, so the last applied angle stays.
    pub target: f32,
    /// Smoothed angle in radians applied this tick.
    pub current: f32,
}

/// Weapon a flight unit fires with the equipped pod.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightWeapon {
    /// Two guns firing bullets.
    Guns,
    /// Two laser beams.
    Lasers,
    /// Lock-on missile volley.
    Missiles,
}

/// Colour scheme of a flight unit's body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyColor {
    /// White body with the 2B meshes.
    White,
    /// Black body with the 9S meshes.
    Black,
}

fn bank_axis(bone_id: i32, target: f32, current: f32) -> Option<BankAxis> {
    (bone_id > -2).then_some(BankAxis {
        bone: (bone_id != -1).then_some(bone_id),
        target,
        current,
    })
}

impl Pl0000 {
    /// Form of the ridden flight unit; a character without a flight unit also reads as `Robot`.
    pub fn flight_form(&self) -> FlightForm {
        if self.flight_mode_fighter.get() {
            FlightForm::Fighter
        } else {
            FlightForm::Robot
        }
    }

    /// Form a queued animated change goes to, honoured only toward the form the unit is not in; a request stays set until the transformation state is left.
    pub fn pending_flight_form(&self) -> Option<FlightForm> {
        let (requested, form) = match self.flight_form() {
            FlightForm::Robot => (self.flight_mode_fighter_requested, FlightForm::Fighter),
            FlightForm::Fighter => (self.flight_mode_robot_requested, FlightForm::Robot),
        };
        requested.get().then_some(form)
    }

    /// Drops both queued flight form requests, so a change that has not started does not start.
    pub fn cancel_flight_form_request(&mut self) {
        self.flight_mode_fighter_requested = BOOL::FALSE;
        self.flight_mode_robot_requested = BOOL::FALSE;
    }

    /// Queues an animated change to `form`, honoured only while the unit is in the other form; false without a flight unit.
    #[allow(deprecated)]
    pub fn request_flight_form(&mut self, form: FlightForm) -> bool {
        if self.flight_unit().is_none() {
            return false;
        }
        // SAFETY: `self` is a live `Pl0000` with a flight unit.
        unsafe {
            match form {
                FlightForm::Fighter => Pl0000_SetFlightModeFighter(self, BOOL::FALSE),
                FlightForm::Robot => Pl0000_SetFlightModeRobot(self, BOOL::FALSE),
            }
        }
        true
    }

    /// Switches the flight unit to `form` at once, skipping the transformation, and enters `AnimationState::TowerShootingState`; false without a flight unit.
    #[allow(deprecated)]
    pub fn set_flight_form_now(&mut self, form: FlightForm) -> bool {
        if self.flight_unit().is_none() {
            return false;
        }
        // SAFETY: `self` is a live `Pl0000` with a flight unit.
        unsafe {
            match form {
                FlightForm::Fighter => Pl0000_SetFlightModeFighter(self, BOOL::TRUE),
                FlightForm::Robot => Pl0000_SetFlightModeRobot(self, BOOL::TRUE),
            }
        }
        true
    }

    /// Whether the flight unit's primary animation has finished; without a flight unit it reports the character's own primary animation.
    #[allow(deprecated)]
    pub fn is_flight_suit_anim_done(&mut self) -> bool {
        // SAFETY: `self` is a live `Pl0000`.
        unsafe { Pl0000_IsFlightSuitAnimDone(self) }.get()
    }

    /// Weapon the flight unit fires with the equipped pod, `None` for an index outside the three pods; a second fire path fires guns for every pod but the laser and missile pods.
    pub fn flight_weapon(&self) -> Option<FlightWeapon> {
        match self.pod_index {
            EPod::POD_A => Some(FlightWeapon::Guns),
            EPod::POD_B => Some(FlightWeapon::Lasers),
            EPod::POD_C => Some(FlightWeapon::Missiles),
            _ => None,
        }
    }

    /// Seconds until flight-unit gun `gun` (0 or 1) may fire again, counted down by the time scale; gun 0 alone reloads to a sixtieth of a second in animation state 0x75.
    pub fn flight_gun_cooldown_secs(&self, gun: usize) -> Option<f32> {
        match gun {
            0 => Some(self.flight_gun0_cooldown_timer),
            1 => Some(self.flight_gun1_cooldown_timer),
            _ => None,
        }
    }

    /// Frames at 60 fps between two shots of a flight-unit gun.
    pub fn flight_shot_interval_frames(&self) -> f32 {
        self.flight_shot_interval
    }

    /// Sets the frames at 60 fps between two shots of a flight-unit gun, clamped at zero; a gun already reloading keeps its current wait.
    pub fn set_flight_shot_interval_frames(&mut self, frames: f32) {
        self.flight_shot_interval = frames.max(0.0);
    }

    /// Seconds a newly fired flight-unit gun bullet lives, counted down by the time scale.
    pub fn flight_shot_lifetime_secs(&self) -> f32 {
        self.flight_shot_lifetime
    }

    /// Sets the seconds a newly fired flight-unit gun bullet lives, clamped at zero; bullets already flying keep theirs.
    pub fn set_flight_shot_lifetime_secs(&mut self, secs: f32) {
        self.flight_shot_lifetime = secs.max(0.0);
    }

    /// Fires one flight-unit gun bullet from `spawn_pos` along `aim_dir`, or along `muzzle_dir` or a direction of its own where the current flight state overrides it; the shooting-camera and tower paths fire through a sibling spawn.
    #[allow(deprecated)]
    pub fn spawn_flight_unit_bullet(
        &mut self,
        mut aim_dir: cVec3,
        mut spawn_pos: cVec3,
        mut muzzle_dir: cVec3,
    ) {
        // SAFETY: `self` is a live `Pl0000` and the three vectors are locals that outlive the call.
        unsafe { Pl0000_SpawnFlightUnitBullet(self, &mut aim_dir, &mut spawn_pos, &mut muzzle_dir) }
    }

    /// Launches one flight-unit missile, its launcher and spread picked by `index`, homing on lock target `index` modulo the lock count when `index` is 0 to 9; does nothing without a flight unit.
    #[allow(deprecated)]
    pub fn spawn_flight_unit_missile(&mut self, index: i32) {
        // SAFETY: `self` is a live `Pl0000`; the call returns early without a flight unit.
        unsafe { Pl0000_SpawnFlightUnitMissile(self, index) }
    }

    /// Fires missile `index` (0 to 31) of a flight-unit missile burst laid out by `pattern` 0 to 3; does nothing for another pattern or without a flight unit.
    #[allow(deprecated)]
    pub fn spawn_flight_unit_burst_missile(&mut self, pattern: i32, index: i32) {
        if !(0..=3).contains(&pattern) {
            return;
        }
        // SAFETY: `self` is a live `Pl0000`; the call returns early without a flight unit.
        unsafe { Pl0000_SpawnFlightUnitBurstMissile(self, pattern, index) }
    }

    /// Switches off the flight unit's missile pod and sets a character flag of unknown use that the next flight unit spawned on the character clears; does nothing without a flight unit.
    #[allow(deprecated)]
    pub fn off_flight_unit_missile_pod(&mut self) {
        // SAFETY: `self` is a live `Pl0000`; the call does nothing without a flight unit.
        unsafe { Pl0000_offFlightUnitMissilePod(self) }
    }

    /// Pushes the active flight unit away from `origin` with strength `force`; returns false when an input is not finite and does nothing without a flight unit.
    #[allow(deprecated)]
    pub fn apply_flight_knockback_from(&mut self, origin: cVec3, force: f32) -> bool {
        if !(origin.is_finite() && force.is_finite()) {
            return false;
        }
        let mut pos = cVec4::new(origin.x, origin.y, origin.z, 1.0);
        // SAFETY: `self` is a live `Pl0000` and `pos` is a local vector; the callee returns early without a flight unit.
        unsafe { Pl0000_ApplyKnockbackFromPosition(self, &mut pos, force) };
        true
    }
}

impl BehaviorFlightUnit {
    /// Roll banking on the z euler angle, applied only while the unit has a rider; `None` while the axis is off.
    pub fn roll_bank(&self) -> Option<BankAxis> {
        bank_axis(self.roll_bone_id, self.roll_target, self.roll_current)
    }

    /// Sets the roll in radians the unit leans toward while the axis is on and it has a rider; exactly 0 skips the axis, so the last applied angle stays.
    pub fn set_roll_bank(&mut self, radians: f32) {
        self.roll_target = radians;
    }

    /// Pitch banking on the x euler angle, applied only while the unit has a rider; `None` while the axis is off.
    pub fn pitch_bank(&self) -> Option<BankAxis> {
        bank_axis(self.pitch_bone_id, self.pitch_target, self.pitch_current)
    }

    /// Sets the pitch in radians the nose tilts toward while the axis is on and the unit has a rider; exactly 0 skips the axis, so the last applied angle stays.
    pub fn set_pitch_bank(&mut self, radians: f32) {
        self.pitch_target = radians;
    }

    /// Yaw banking, applied only while the unit has a rider and `None` while the axis is off; without a bone it turns the whole transform matrix about the y axis.
    pub fn yaw_bank(&self) -> Option<BankAxis> {
        bank_axis(self.yaw_bone_id, self.yaw_target, self.yaw_current)
    }

    /// Sets the yaw in radians the body turns toward while the axis is on and the unit has a rider; exactly 0 skips the axis, so the last applied angle stays.
    pub fn set_yaw_bank(&mut self, radians: f32) {
        self.yaw_target = radians;
    }

    /// Switches roll banking off and zeroes its angles; on the bone it zeroes the x euler angle, not the z angle the roll is applied to, so pair it with `reset_pitch_bank`.
    #[allow(deprecated)]
    pub fn reset_roll_bank(&mut self) {
        // SAFETY: `self` is a live `BehaviorFlightUnit`.
        unsafe { BehaviorFlightUnit_ResetRollBank(self) }
    }

    /// Switches pitch banking off and zeroes its angles; on the bone it zeroes the z euler angle, not the x angle the pitch is applied to, so pair it with `reset_roll_bank`.
    #[allow(deprecated)]
    pub fn reset_pitch_bank(&mut self) {
        // SAFETY: `self` is a live `BehaviorFlightUnit`.
        unsafe { BehaviorFlightUnit_ResetPitchBank(self) }
    }

    /// Seconds left of the dash variant of the form effect, counted down by the time scale at 60 ticks per second; a dash sets it to 1.
    pub fn dash_effect_secs(&self) -> f32 {
        self.dash_effect_timer
    }

    /// Shows the dash variant of the form effect for `secs` seconds, clamped at zero; a dash also starts a second one-second timer that this leaves alone.
    pub fn show_dash_effect(&mut self, secs: f32) {
        self.dash_effect_timer = secs.max(0.0);
    }

    /// One of the unit's two laser beams, `index` 0 or 1; `None` for another index or while that laser is not spawned.
    pub fn laser(&self, index: usize) -> Option<&BehaviorPodLaser> {
        self.laser_handles
            .get(index)?
            .get_behavior::<BehaviorPodLaser>()
    }

    /// Empties the list of objects the unit's melee hits skip, so the current swing can hit them again.
    pub fn clear_attack_ignored_objects(&mut self) {
        self.ignored_objects.clear();
    }

    /// Colour scheme the unit's body shows.
    pub fn body_color(&self) -> BodyColor {
        if self.is_body_white.get() {
            BodyColor::White
        } else {
            BodyColor::Black
        }
    }

    /// Repaints the unit's body and weapon meshes in `color` at once, with no transition effect.
    #[allow(deprecated)]
    pub fn set_body_color(&mut self, color: BodyColor) {
        // SAFETY: `self` is a live `BehaviorFlightUnit`.
        unsafe {
            match color {
                BodyColor::White => BehaviorFlightUnit_setBodyColorWhite(self),
                BodyColor::Black => BehaviorFlightUnit_setBodyColorBlack(self),
            }
        }
    }

    /// Repaints the unit white with the black-to-white transition effect, whatever colour it shows now.
    #[allow(deprecated)]
    pub fn change_body_color_black_to_white(&mut self) {
        // SAFETY: `self` is a live `BehaviorFlightUnit` with its entity.
        unsafe { BehaviorFlightUnit_changeBodyColorBlackToWhite(self) }
    }

    /// False once the missile pod was switched off, which keeps its mesh hidden; true does not show the mesh by itself, and only a newly spawned unit starts with it on.
    pub fn missile_pod_on(&self) -> bool {
        self.missile_pod_on.get()
    }

    /// Switches the missile pod off and hides its mesh for the rest of the unit's life.
    #[allow(deprecated)]
    pub fn off_missile_pod(&mut self) {
        // SAFETY: `self` is a live `BehaviorFlightUnit`.
        unsafe { BehaviorFlightUnit_offMissilePod(self) }
    }

    /// Whether the support pod is shown on the unit.
    pub fn pod_shown(&self) -> bool {
        self.pod_shown.get()
    }

    /// Shows or hides the support pod on the unit; a body repaint keeps the choice.
    #[allow(deprecated)]
    pub fn set_pod_shown(&mut self, show: bool) {
        // SAFETY: `self` is a live `BehaviorFlightUnit`.
        unsafe { BehaviorFlightUnit_SetPodShow(self, BOOL::from(show)) }
    }

    /// The character riding and owning the unit, a player or an NPC; `None` without a rider.
    pub fn rider(&self) -> Option<&BehaviorAppBase> {
        self.rider_handle.get_behavior::<BehaviorAppBase>()
    }

    /// Makes `rider`, a player or an NPC, ride and own the unit and respawns both lasers for it; `bone` is the rider bone the unit follows, `None` for the root transform as every built-in assignment uses.
    #[allow(deprecated)]
    pub fn set_rider(&mut self, rider: &BehaviorAppBase, bone: Option<u16>) {
        // SAFETY: `self` is a live unit; the call returns early for a rider without an entity.
        unsafe { BehaviorFlightUnit_SetRider(self, rider.entity_info, bone.map_or(-1, i32::from)) }
    }

    /// Bone of the rider the unit follows, `None` for the rider's root transform, which every built-in rider assignment uses.
    pub fn rider_bone_id(&self) -> Option<u16> {
        (self.rider_bone_id != -1).then_some(self.rider_bone_id as u16)
    }

    /// Whether the unit copies its transform from the rider each tick, rather than the rider being placed on the unit.
    pub fn follows_rider(&self) -> bool {
        self.follows_rider.get()
    }

    /// Whether the rider is placed on the unit's attach bone each tick; false while the unit follows the rider or the snap is switched off.
    pub fn rider_snapped(&self) -> bool {
        !self.follows_rider.get() && !self.no_rider_snap.get()
    }

    /// Whether this flight unit uses the 9S configuration variant.
    pub fn is_9s_variant(&self) -> bool {
        self.is9S.get()
    }

    /// Whether the flight unit's weapons are disabled.
    pub fn weapons_disabled(&self) -> bool {
        self.no_wep.get()
    }

    /// Enables or disables the flight unit's weapons.
    pub fn set_weapons_disabled(&mut self, disabled: bool) {
        self.no_wep = BOOL::from(disabled);
    }

    /// Whether the flight unit is parked on the ground without active flight.
    pub fn is_parked_on_ground(&self) -> bool {
        self.is_parked_on_ground.get()
    }

    /// Whether a rider is actively piloting the flight unit.
    pub fn has_active_rider(&self) -> bool {
        self.has_active_rider.get()
    }

    /// Whether the flight unit is currently grounded.
    pub fn is_grounded(&self) -> bool {
        self.is_grounded.get()
    }

    /// Whether the flight unit was in fighter form on the previous update.
    pub fn was_in_fighter_mode(&self) -> bool {
        self.was_in_fighter_mode.get()
    }

    /// World position and surface normal of the latest collision hit, or `None` when none occurred.
    pub fn collision_hit(&self) -> Option<(cVec3, cVec3)> {
        self.ex_col_hit_detected.get().then_some((
            self.ex_col_hit_result.hit_position.into(),
            self.ex_col_hit_result.hit_normal.into(),
        ))
    }
}

impl FlightMissile {
    /// Locked target entity handle for this flight missile slot, or `None` when unset.
    pub fn target_handle(&self) -> Option<EntityHandle> {
        self.target_handle.is_some().then_some(self.target_handle)
    }

    /// Lock-on slot index paired with this flight missile target.
    pub fn lock_slot(&self) -> u32 {
        self.lock_slot
    }
}

impl Pl0000 {
    /// Active primary flight-unit lock-on missile slots.
    pub fn flight_missile_locks_primary(&self) -> &[FlightMissile] {
        self.flight_missles_arr_5_1.as_slice()
    }

    /// Active secondary flight-unit lock-on missile slots.
    pub fn flight_missile_locks_secondary(&self) -> &[FlightMissile] {
        self.flight_missles_arr_5_2.as_slice()
    }
}
