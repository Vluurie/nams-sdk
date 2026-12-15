use std::mem::size_of;

use super::super::{
    AnimationStateObserverDesc, CustomPlayerStateDesc, PlayerStateOverrideDesc, PlayerStatesApi,
    TransitionInterceptorDesc,
};

extern "C" fn register_override(_: *const PlayerStateOverrideDesc) -> bool {
    false
}
extern "C" fn register_custom_state(_: *const CustomPlayerStateDesc) -> u32 {
    0
}
extern "C" fn register_transition(_: *const TransitionInterceptorDesc) -> bool {
    false
}
extern "C" fn register_observer(_: *const AnimationStateObserverDesc) -> bool {
    false
}

pub(in crate::services) static PLAYER_STATES: PlayerStatesApi = PlayerStatesApi {
    size: size_of::<PlayerStatesApi>() as u32,
    register_override_fn: register_override,
    register_custom_state_fn: register_custom_state,
    register_transition_fn: register_transition,
    register_observer_fn: register_observer,
};
