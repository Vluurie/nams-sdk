use std::cmp::Reverse;

use super::{core::active_uis, handle::UIPartHandle};
use crate::{
    bindings::UI::{UIAppWorkBase, VisibilityFlags},
    gameext::threads::Scene,
};

/// A part hit by a screen position.
#[derive(Clone, Copy, Debug)]
pub struct UIPartSelection {
    pub part: UIPartHandle,
    /// Nesting depth below the controller's root parts.
    pub depth: u32,
}

impl UIAppWorkBase {
    /// The topmost visible part under the screen position, by array index.
    pub(crate) fn pick_part(&mut self, screen_x: f32, screen_y: f32) -> Option<usize> {
        let ctrl = self.get_ctrl_impl_mut()?;
        ctrl.parts_mut()
            .iter_mut()
            .enumerate()
            .rev()
            .find_map(|(index, part)| {
                (part.is_visible() && part.hit_test(screen_x, screen_y)).then_some(index)
            })
    }

    /// Every visible part under the screen position, as `(array index, depth)`, deepest first.
    pub(crate) fn pick_all_parts(&mut self, screen_x: f32, screen_y: f32) -> Vec<(usize, usize)> {
        let Some(ctrl) = self.get_ctrl_impl_mut() else {
            return Vec::new();
        };
        let mut hits: Vec<(usize, usize)> = ctrl
            .parts_mut()
            .iter_mut()
            .enumerate()
            .filter_map(|(index, part)| {
                (part.is_visible() && part.hit_test(screen_x, screen_y))
                    .then(|| (index, part.get_depth()))
            })
            .collect();
        hits.sort_by_key(|a| Reverse(a.1));
        hits
    }

    /// Whether the UI is shown and has a visible part with alpha.
    pub(crate) fn has_visible_content(&mut self) -> bool {
        if !self
            .flag_visibilty_related_0x58
            .contains(VisibilityFlags::VISIBLE)
        {
            return false;
        }
        self.get_ctrl_impl_mut().is_some_and(|ctrl| {
            ctrl.parts_mut()
                .iter_mut()
                .any(|part| part.is_visible() && part.get_global_alpha() > 0.001)
        })
    }
}

/// The topmost visible part of the topmost UI under the screen position.
pub fn pick_part_global(
    scene: &mut Scene<'_>,
    screen_x: f32,
    screen_y: f32,
) -> Option<UIPartSelection> {
    for handle in active_uis(scene).into_iter().rev() {
        let Some(work) = handle.resolve_live(scene) else {
            continue;
        };
        let index = {
            // SAFETY: `work` came out of the live list under its mutex on a task thread, and
            // `scene` is borrowed exclusively, so this is the only reference to it.
            let work = unsafe { &mut *work.as_ptr() };
            if !work.has_visible_content() {
                continue;
            }
            work.pick_part(screen_x, screen_y)
        };
        let Some(index) = index.and_then(|index| u32::try_from(index).ok()) else {
            continue;
        };
        let part = handle.get(scene)?.part(index)?;
        return Some(UIPartSelection {
            part: part.handle(),
            depth: part.depth(),
        });
    }
    None
}

/// Every visible part under the screen position across the active UIs, deepest first per UI.
pub fn pick_all_parts_global(
    scene: &mut Scene<'_>,
    screen_x: f32,
    screen_y: f32,
) -> Vec<UIPartSelection> {
    let mut selections = Vec::new();
    for handle in active_uis(scene) {
        let Some(work) = handle.resolve_live(scene) else {
            continue;
        };
        let hits = {
            // SAFETY: `work` came out of the live list under its mutex on a task thread, and
            // `scene` is borrowed exclusively, so this is the only reference to it.
            let work = unsafe { &mut *work.as_ptr() };
            if !work.has_visible_content() {
                continue;
            }
            work.pick_all_parts(screen_x, screen_y)
        };
        let Some(ui) = handle.get(scene) else {
            continue;
        };
        for (index, _) in hits {
            let Some(part) = u32::try_from(index).ok().and_then(|index| ui.part(index)) else {
                continue;
            };
            selections.push(UIPartSelection {
                part: part.handle(),
                depth: part.depth(),
            });
        }
    }
    selections
}
