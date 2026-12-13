use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::cModelWork::Camera::cCameraGame;
use crate::bindings::hap::{ActionUpdateContext, ActionUpdateResult};
use crate::game_globals;
use crate::gameext::get_player;
use crate::gameext::hap::list::ListHandle;
use crate::gameext::sys::{scaled_frametime, scene_time_scale};
use crate::gameext::threads::ActionTick;

/// One call of an action's execute or update hook: the HAP's update context and the hook's token.
/// Whatever is borrowed from it stays inside the hook.
pub struct Tick<'t, 's> {
    ctx: &'t mut ActionUpdateContext,
    token: &'t mut ActionTick<'s>,
}

impl<'t, 's> Tick<'t, 's> {
    pub(crate) fn new(ctx: &'t mut ActionUpdateContext, token: &'t mut ActionTick<'s>) -> Self {
        Self { ctx, token }
    }

    /// The frame time scaled by the scene time scale.
    pub fn dt(&self) -> f32 {
        scaled_frametime()
    }

    /// The scene's time scale, 1 when neither a scene time-scale entry nor the time-scale manager exists.
    pub fn time_scale(&self) -> f32 {
        scene_time_scale()
    }

    /// Whether the HAP runs this update to re-check its conditions.
    pub fn force_check(&self) -> bool {
        self.ctx.force_check
    }

    /// The list that runs the action.
    pub fn list(&self) -> Option<ListHandle> {
        let list = self.ctx.hap;
        (!list.is_null()).then(|| ListHandle::new(unsafe { (&raw const (*list).id).read() }))
    }

    /// The result this update hands back to the list run: `NONE` unless a handler that ran earlier in this update, the base action's included, set another.
    pub fn result(&self) -> ActionUpdateResult {
        self.ctx.result
    }

    /// Sets the result this update hands back to the list run; for an action the list has just started, `NONE` and `SKIP` let it start its next action in the same update, `WAIT`, `LOCK` and `RESET` stop it there.
    pub fn set_result(&mut self, result: ActionUpdateResult) {
        self.ctx.result = result;
    }

    /// The hook's token, for entities, effects, UI and input; the HAP system cannot be read here.
    pub fn token(&mut self) -> &mut ActionTick<'s> {
        self.token
    }

    /// The `Pl0000` behind the camera's cached entity handle, `None` when that entity is not a `Pl0000`.
    pub fn player(&self) -> Option<&Pl0000> {
        get_player().map(|player| &*player)
    }

    /// The `Pl0000` behind the camera's cached entity handle, writable, `None` when that entity is not a `Pl0000`.
    pub fn player_mut(&mut self) -> Option<&mut Pl0000> {
        get_player()
    }

    /// The camera global, borrowed for the hook only.
    pub fn camera(&self) -> &cCameraGame {
        &game_globals().cCameraGame
    }
}
