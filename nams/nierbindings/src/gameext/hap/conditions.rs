//! Conditions.

use std::ptr::from_ref;

use crate::bindings::app::EntityLayout;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    hap_MultiConditionMixin_is_ok, hap_PuidCondition_check,
};
use crate::bindings::hap::ConditionMixins::MultiConditionMixin;
use crate::bindings::hap::hap_action::HapConditional;
use crate::bindings::hap::{
    ConditionAction, ConditionAssert, ConditionBgm, ConditionBlock, ConditionCommands,
    ConditionGoto, ConditionLayout, ConditionMixin, EnemySetAction, LayoutState,
    MultiConditionBlock, PuidCondition, PuidConditionType, StatePredicate, TravelPointAction,
};
use crate::game_globals;
use crate::gameext::scenestate::action_state_text;

use super::action::{ActionHandle, ActionRef};
use super::system::HapSystem;

impl PuidCondition {
    /// Evaluates the condition, which can invoke its method or post its signal.
    #[allow(deprecated)]
    pub fn check(&self) -> bool {
        // SAFETY: the evaluator reads this live descriptor and dispatches through its PUID.
        unsafe { hap_PuidCondition_check(from_ref(self).cast_mut()) }
    }
}

impl MultiConditionMixin {
    /// Whether the list holds no condition targeting a resolved object.
    pub fn is_empty(&self) -> bool {
        self.conditions
            .as_slice()
            .iter()
            .all(|item| item.condition.puid.mixin.is_null())
    }

    /// Clears the latched pass flag on every condition in the list.
    pub fn reset(&mut self) {
        for item in &mut self.conditions {
            item.one_shot = false;
        }
    }

    /// Evaluates the condition list according to its combine mode, latching passed items.
    pub fn check(&mut self) -> bool {
        let total = self.conditions.len();
        let mode = self.type_;
        let mut passed = 0usize;
        for item in &mut self.conditions {
            if !item.one_shot {
                item.one_shot = item.condition.check();
            }
            if item.one_shot {
                passed += 1;
                if mode == HapConditional::NAND {
                    item.one_shot = false;
                }
            }
        }
        match mode {
            HapConditional::AND | HapConditional::NAND => passed == total,
            HapConditional::OR => passed != 0,
            _ => false,
        }
    }

    /// Reports whether this condition list is currently satisfied without re-evaluating items.
    #[allow(deprecated)]
    pub fn is_ok(&self) -> bool {
        // SAFETY: `is_ok` inspects the condition flags without mutating `self`.
        unsafe { hap_MultiConditionMixin_is_ok(from_ref(self).cast_mut()) }
    }
}

/// What the target of a condition reports now.
#[derive(Clone, Debug, PartialEq)]
pub enum ConditionNow {
    /// The state and value of the target action.
    State { state: Option<String>, value: i32 },
    /// The load state of the target layout.
    Layout(LayoutState),
}

/// What one condition asks.
#[derive(Clone, Debug, PartialEq)]
pub struct ConditionView {
    pub kind: PuidConditionType,
    /// The crc of the name of the class the target belongs to, 0 for no target.
    pub target_class: u32,
    pub target: u32,
    /// The state name it looks for, or the function it calls.
    pub label: Option<String>,
    pub value: i32,
    pub pred: StatePredicate,
    pub args: String,
    /// Passed already; a multi condition counts it as passed from then on (AND, OR).
    pub passed: bool,
    /// The current result for state, event, and layout checks.
    pub passes: Option<bool>,
    pub now: Option<ConditionNow>,
}

/// The conditions an action carries.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionConditions {
    /// The action's state; a block waits in `WAIT` while its conditions fail, then `DELAY`, then
    /// `DONE`.
    pub state: Option<String>,
    /// How the conditions combine; none for a single condition.
    pub combine: Option<HapConditional>,
    pub conditions: Vec<ConditionView>,
    /// The delay after the conditions pass and the seconds of it left, where the class has one.
    pub delay: Option<(f32, f32)>,
}

impl<'t> HapSystem<'t> {
    /// The conditions `action` carries, when its class carries any.
    pub fn conditions(self, action: ActionRef<'t>) -> Option<ActionConditions> {
        let found = if let Some(a) = action.downcast::<ConditionBlock>() {
            self.single(&a.condition, Some((a.delay, a.timer)))
        } else if let Some(a) = action.downcast::<ConditionAction>() {
            self.single(&a.cond, Some((a.delay, a.timer)))
        } else if let Some(a) = action.downcast::<ConditionBgm>() {
            self.single(&a.cond, Some((a.delay, a.time)))
        } else if let Some(a) = action.downcast::<ConditionGoto>() {
            self.single(&a.condition, None)
        } else if let Some(a) = action.downcast::<EnemySetAction>() {
            self.single(&a.condition, Some((a.delay, a.timer)))
        } else if let Some(a) = action.downcast::<MultiConditionBlock>() {
            self.multi(&a.condition, Some((a.delay, a.timer)))
        } else if let Some(a) = action.downcast::<ConditionCommands>() {
            self.multi(&a.condition, Some((a.delay, a.timer)))
        } else if let Some(a) = action.downcast::<ConditionAssert>() {
            self.multi(&a.condition, None)
        } else if let Some(a) = action.downcast::<ConditionLayout>() {
            self.multi(&a.condition, None)
        } else {
            let a = action.downcast::<TravelPointAction>()?;
            self.multi(&a.condition, None)
        };
        Some(ActionConditions {
            state: action_state_text(action.state().key),
            ..found
        })
    }

    fn single(self, mixin: &ConditionMixin, delay: Option<(f32, f32)>) -> ActionConditions {
        ActionConditions {
            state: None,
            combine: None,
            conditions: vec![self.condition(&mixin.condition, false)],
            delay,
        }
    }

    fn multi(self, mixin: &MultiConditionMixin, delay: Option<(f32, f32)>) -> ActionConditions {
        ActionConditions {
            state: None,
            combine: Some(mixin.type_),
            conditions: mixin
                .conditions
                .as_slice()
                .iter()
                .map(|item| self.condition(&item.condition, item.one_shot))
                .collect(),
            delay,
        }
    }

    fn condition(self, condition: &PuidCondition, passed: bool) -> ConditionView {
        let target_class = condition.puid.code();
        let action_class = u32::from(game_globals().hap_HapAction__Node.name_crc32);
        let now = if condition.type_ == PuidConditionType::ENTITY_LAYOUT_STATE {
            EntityLayout::from_id(condition.puid.id).map(|layout| ConditionNow::Layout(layout.state()))
        } else {
            (target_class == action_class)
                .then(|| self.action(ActionHandle::new(condition.puid.id)))
                .flatten()
                .map(|target| {
                    let state = target.state();
                    ConditionNow::State {
                        state: action_state_text(state.key),
                        value: state.value,
                    }
                })
        };
        ConditionView {
            kind: condition.type_,
            target_class,
            target: condition.puid.id,
            label: action_state_text(condition.state.state.crc),
            value: condition.state.state.state_value,
            pred: condition.state.pred,
            args: condition.args.to_string(),
            passed,
            passes: matches!(condition.type_,
                PuidConditionType::HAP_STATE | PuidConditionType::EVENT_STATE | PuidConditionType::ENTITY_LAYOUT_STATE
            ).then(|| condition.check()),
            now,
        }
    }
}
