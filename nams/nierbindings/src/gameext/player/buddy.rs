//! The partner at the played character's side.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::ptr;

use crate::bindings::BOOL;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    Pl0000_PausePartnerCombatAi, Pl0000_SetPartnerCombatDisabled,
};
use crate::gameext::progress::scenestate::{
    clear_scene_state, crc32_state, has_scene_state_crc, set_scene_state,
};
use crate::gameext::threads::Scene;

/// A partner the played character can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PartnerRequest {
    /// 2B.
    TwoB,
    /// 9S.
    NineS,
    /// A2.
    A2,
    /// 9S beside 2B, 2B beside anyone else, but 9S beside A2 in phases p300 and p400 once their `60_CD_POD` sub-phase is reached.
    Auto,
}

impl PartnerRequest {
    const ALL: [Self; 4] = [Self::NineS, Self::TwoB, Self::A2, Self::Auto];

    fn scene_state(self) -> &'static str {
        match self {
            Self::TwoB => "Buddy/2B",
            Self::NineS => "Buddy/9S",
            Self::A2 => "Buddy/A2",
            Self::Auto => "Buddy/Auto",
        }
    }
}

/// Asks for `partner` beside the played character, or for none: each scene update without a partner spawns the requested one at (1, 0, -1) m in the played character's frame, turned its way, a present partner of any character stays while a request stands, and with none the present one is dropped and marked for removal; false when the request's scene state is not defined.
pub fn request_partner(_scene: &mut Scene<'_>, partner: Option<PartnerRequest>) -> bool {
    for other in PartnerRequest::ALL {
        if Some(other) != partner {
            clear_scene_state(other.scene_state());
        }
    }
    partner.is_none_or(|partner| set_scene_state(partner.scene_state()))
}

/// The partner request that stands now, 9S before 2B before A2 before `Auto` when several do, the order the spawn reads them in; `None` while none does.
pub fn requested_partner(_scene: &Scene<'_>) -> Option<PartnerRequest> {
    PartnerRequest::ALL
        .into_iter()
        .find(|request| has_scene_state_crc(crc32_state(request.scene_state())))
}

impl Pl0000 {
    /// The partner this character holds, `None` when it holds none, the partner is gone or the handle points back at this character.
    pub fn buddy(&self) -> Option<&Pl0000> {
        self.m_hBuddy
            .get_behavior::<Pl0000>()
            .filter(|buddy| !ptr::eq(*buddy, self))
    }

    /// The partner this character holds, for changes; `None` in the same cases as `buddy`.
    pub fn buddy_mut(&mut self) -> Option<&mut Pl0000> {
        if self.m_hBuddy.handle == self.get_handle().handle {
            return None;
        }
        self.m_hBuddy.get_behavior_mut::<Pl0000>()
    }

    /// Handle of the partner this character holds, empty when none; keep it across frames instead of a reference.
    pub fn buddy_handle(&self) -> EntityHandle {
        self.m_hBuddy
    }

    /// Active AI combat mode index when this character operates as a partner.
    pub fn buddy_ai_mode(&self) -> i32 {
        self.buddy_ai_mode
    }

    /// Active AI sub-state index when this character operates as a partner.
    pub fn buddy_ai_sub_state(&self) -> i32 {
        self.buddy_ai_sub_state
    }

    /// Enables or disables AI partner combat on this character and propagates to its buddy when player-controlled.
    #[allow(deprecated)]
    pub fn set_partner_combat_disabled(&mut self, disabled: bool) {
        if self.m_hBuddy.is_some() && self.m_hBuddy.handle == self.get_handle().handle {
            self.partner_combat_disabled = BOOL::from(disabled);
            return;
        }
        // SAFETY: `self` is a live `Pl0000` and `m_hBuddy` does not alias `self`.
        unsafe { Pl0000_SetPartnerCombatDisabled(self, BOOL::from(disabled)) };
    }

    /// Pauses partner combat AI for 4 seconds, forwarding to the buddy when called on a player-controlled character.
    #[allow(deprecated)]
    pub fn pause_partner_combat_ai(&mut self) {
        if self.m_hBuddy.is_some() && self.m_hBuddy.handle == self.get_handle().handle {
            return;
        }
        // SAFETY: `self` is a live `Pl0000` and `m_hBuddy` does not alias `self`.
        unsafe { Pl0000_PausePartnerCombatAi(self) };
    }
}
