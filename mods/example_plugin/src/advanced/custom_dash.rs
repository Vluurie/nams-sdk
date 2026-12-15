//! In-place `AnimationState::Dash` override with a live Mod Menu toggle and state observer.
//!
//! To play custom animations instead of `"0050"`/`"0051"`, drop `.mot` and `_seq.bxm` files into
//! `nams/mods/<your_mod>/animations/` (e.g. `my_dash.mot` + `my_dash_0_seq.bxm`) and pass
//! `c"my_dash"` to `play_animation_once`.

use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, Ordering};

use nams_sdk::services::{ModMenuCard, ModMenuText, host_services};
use nams_sdk::tracing::info;
use nams_sdk::{AnimationStateEvent, StateAction, StateOverride};
use nierbindings::bindings::Animation::Motion::MotionNodeFlags;
use nierbindings::bindings::app::Enums::AnimationState;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::gameext::animations::AnimSlot;
use nierbindings::gameext::mathext::AngleExt;
use nierbindings::gameext::threads::Lane;

const CARD_TITLE: ModMenuText = ModMenuText::new("Custom Dash Example");
const CARD_SUBTITLE: ModMenuText = ModMenuText::new("Fast directional burst dash override");
const TOGGLE_LABEL: ModMenuText = ModMenuText::new("Enable Custom Dash");

const STICK_FACE_THRESHOLD: f32 = 100.0;
const SPRINT_CANCEL_STICK: f32 = 900.0;
const CANCEL_SEQ_FLAG: u32 = 0x10;
const DASH_GRAVITY: f32 = 0.004;
const DASH_INVINCIBLE_FRAMES: f32 = 18.0;

static ENABLED: AtomicBool = AtomicBool::new(true);

pub fn register() {
    host_services().player_states.override_state(
        StateOverride::new(AnimationState::Dash)
            .on_enter(on_enter)
            .update(on_update)
            .on_exit(on_exit),
    );

    let card = ModMenuCard::new(CARD_TITLE)
        .subtitle(CARD_SUBTITLE)
        .switch(
            TOGGLE_LABEL,
            || ENABLED.load(Ordering::Relaxed),
            |on| ENABLED.store(on, Ordering::Relaxed),
        );
    host_services().mod_menu.add(card);
}

pub fn on_animation_state(_lane: &mut Lane, pl: &mut Pl0000, event: &AnimationStateEvent) {
    if !pl.is_player_controlled() || !event.state_changed() {
        return;
    }
    if event.to() == AnimationState::Dash || event.from() == AnimationState::Dash {
        info!("dash state transition: {:?} -> {:?}", event.from(), event.to());
    }
}

fn should_override(pl: &Pl0000) -> bool {
    ENABLED.load(Ordering::Relaxed)
        && pl.is_player_controlled()
        && !pl.flight_orbit_boss_active.get()
}

fn start_burst(pl: &mut Pl0000) {
    let mut vel = pl.velocity();
    vel.y = 0.0;
    pl.set_velocity(vel);

    if pl.controller.move_magnitude > STICK_FACE_THRESHOLD {
        let mut yaw = pl.controller.move_yaw;
        if pl.controller.move_direction_reversed() {
            yaw = (yaw + PI).normalize_angle();
        }
        pl.set_rot(yaw);
    }

    pl.play_animation_once(
        c"0050",
        Some(AnimSlot::PRIMARY),
        0.04,
        MotionNodeFlags::None,
        1.0,
        -1.0,
        1.35,
    );
    pl.set_uninteractable_timer(DASH_INVINCIBLE_FRAMES);
    pl.set_sub_state(1);
}

fn on_enter(_lane: &mut Lane, pl: &mut Pl0000, _from: AnimationState) {
    if !should_override(pl) {
        return;
    }
    start_burst(pl);
}

fn on_update(_lane: &mut Lane, pl: &mut Pl0000) -> StateAction {
    if !should_override(pl) {
        return StateAction::RunOriginal;
    }

    pl.set_gravity_this_frame(DASH_GRAVITY);

    match pl.sub_state() {
        0 => {
            start_burst(pl);
            StateAction::Handled
        }
        1 => {
            pl.tick_anim_with_root_motion(1.35, 1.8, 1.0, 1.0);
            if pl.check_anim_done(AnimSlot::PRIMARY) {
                pl.play_animation_once(
                    c"0051",
                    Some(AnimSlot::PRIMARY),
                    0.04,
                    MotionNodeFlags::None,
                    1.0,
                    -1.0,
                    1.25,
                );
                pl.set_sub_state(2);
            }
            StateAction::Handled
        }
        2 => {
            pl.tick_anim_with_root_motion(1.25, 1.4, 1.0, 1.0);
            if (pl.seq_flags_0() & CANCEL_SEQ_FLAG) != 0
                && pl.controller.move_magnitude > SPRINT_CANCEL_STICK
            {
                return StateAction::transition(AnimationState::Sprint);
            }
            if pl.check_anim_done(AnimSlot::PRIMARY) {
                pl.set_keep_weapon_stance_on_neutral(true);
                return StateAction::GoNeutral;
            }
            StateAction::Handled
        }
        _ => StateAction::GoNeutral,
    }
}

fn on_exit(_lane: &mut Lane, pl: &mut Pl0000, to: AnimationState) {
    if should_override(pl) {
        info!("custom dash ended -> {to:?}");
    }
}
