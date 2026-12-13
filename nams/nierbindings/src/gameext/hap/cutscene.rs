//! Cutscene actions: `PhaseEventAction`, the HAP action that loads and plays a cutscene.

#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::hap_PhaseEventAction_stop;
use crate::bindings::hap::PhaseEventAction;
use crate::gameext::threads::Scene;

use super::action::{ActionHandle, ActionMut};
use super::system::HapSystem;

impl ActionMut<'_> {
    /// Runs the `STOP` command of a cutscene action: the playing event is stopped and its skip is
    /// requested, as when a list sends the command. `false` unless the action is a cutscene
    /// action that plays or is paused. Consumes the view, since the command sets and signals the
    /// action's state.
    #[allow(deprecated)]
    pub fn stop_cutscene(self) -> bool {
        let Some(cutscene) = self.class_ptr::<PhaseEventAction>() else {
            return false;
        };
        // SAFETY: the action is live and of that class, and `&mut Scene` is held; no reference
        // into HAP memory exists during the call.
        unsafe { hap_PhaseEventAction_stop(cutscene.as_ptr()) }
    }
}

/// Sends `STOP` to every cutscene action that plays or is paused, and returns how many took it.
pub fn skip_cutscenes(scene: &mut Scene<'_>) -> usize {
    let cutscenes: Vec<u32> = HapSystem::get(&*scene)
        .actions()
        .filter(|action| action.downcast::<PhaseEventAction>().is_some())
        .map(|action| action.id())
        .collect();
    cutscenes
        .into_iter()
        .filter(|&id| {
            ActionHandle::new(id)
                .get_mut(scene)
                .is_some_and(ActionMut::stop_cutscene)
        })
        .count()
}
