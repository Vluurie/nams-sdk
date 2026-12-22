//! HAP snapshots.

use crate::bindings::Hw::cVec3;
use crate::bindings::app::EntityLayout;
use crate::bindings::app::Enums::eObj;
use crate::bindings::hap::{HapActionAttributes, HapAttributes, HapGroupFlags, LayoutState};
use crate::gameext::world::loaded_rooms::room_no_from_grid_nr;
use crate::gameext::phasegroups::Subphase;
use crate::gameext::scenestate::{SceneStateEntry, action_state_text, active_scene_states};
use crate::gameext::threads::CanReadHap;
use crate::gameext::{ControlledBehaviorRef, can_read_player_data};
use crate::{NAMSToString, game_globals};

use super::action::ActionRef;
use super::conditions::ActionConditions;
use super::container::ContainerId;
use super::group::GroupRef;
use super::list::ListRef;
use super::system::HapSystem;
use super::token::{TokenMatch, TokenMode};

/// The world context, groups, lists, actions, layouts and active scene states at one moment.
#[derive(Clone, Debug, Default)]
pub struct HapSnapshot {
    /// The world in which the snapshot was taken.
    pub world: WorldContext,
    pub groups: Vec<GroupSnapshot>,
    pub lists: Vec<ListSnapshot>,
    pub layouts: Vec<LayoutSnapshot>,
    pub scene_states: Vec<SceneStateEntry>,
}

/// The current phase, registered HAP grids and player location.
#[derive(Clone, Debug, Default)]
pub struct WorldContext {
    /// The current phase group and subphase name, when a phase group is set.
    pub phase: Option<Subphase>,
    /// Grid ids registered with HAP.
    pub loaded_grids: Vec<u32>,
    /// The player's position when the player is available.
    pub player_position: Option<cVec3>,
    /// The room containing the player when their position maps to a room.
    pub room: Option<u32>,
}

impl WorldContext {
    /// Copies the world context on the scene thread.
    pub fn take(scene: &impl CanReadHap) -> Self {
        let current = &game_globals().currentGlobalePhase;
        let phase = u32::try_from(current.phaseGroup).ok().map(|pg| Subphase {
            pg,
            name: current.subPhase.to_string(),
        });
        let loaded_grids = game_globals()
            .HapGroupGrid
            .entries()
            .iter()
            .filter_map(|entry| u32::try_from(entry.gridID).ok())
            .collect();
        let player_position = if can_read_player_data() {
            ControlledBehaviorRef::get(scene).map(ControlledBehaviorRef::position)
        } else {
            None
        };
        let room = player_position.and_then(|position| {
            let room = room_no_from_grid_nr(position.get_grid_nr() as i32);
            (room > 0).then_some(room as u32)
        });
        Self { phase, loaded_grids, player_position, room }
    }
}

#[derive(Clone, Debug)]
pub struct GroupSnapshot {
    pub id: u32,
    pub name: String,
    pub owner: String,
    pub parent: Option<u32>,
    pub on: bool,
    pub flags: HapGroupFlags,
    pub token_mode: TokenMode,
    /// Each token category's answer for the group's tokens, by category name.
    pub tokens: Vec<(String, TokenMatch)>,
}

#[derive(Clone, Debug)]
pub struct ListSnapshot {
    pub id: u32,
    pub name: String,
    pub owner: String,
    pub group: Option<u32>,
    pub on: bool,
    pub attribute: HapAttributes,
    pub actions: Vec<ActionSnapshot>,
}

#[derive(Clone, Debug)]
pub struct ActionSnapshot {
    pub id: u32,
    pub name: String,
    pub class: Option<String>,
    pub state: Option<String>,
    pub state_value: i32,
    pub on: bool,
    pub attribute: HapActionAttributes,
    /// The conditions it carries, when its class carries any.
    pub conditions: Option<ActionConditions>,
}

#[derive(Clone, Debug)]
pub struct LayoutSnapshot {
    /// The id a puid names it by.
    pub id: u32,
    pub object: eObj,
    pub alias: String,
    pub position: cVec3,
    pub state: LayoutState,
    /// The action that sets it, when that action is in an active list.
    pub active_action: Option<u32>,
    pub list: Option<u32>,
}

impl HapSnapshot {
    /// Copies the world context, every loaded group, every active list with its actions, every layout built in memory and the active scene states; an empty owner of a group, or of a list that has a group, becomes that group's container name, or `core` when the container has none.
    pub fn take(hap: &impl CanReadHap) -> Self {
        let system = HapSystem::get(hap);
        Self {
            world: WorldContext::take(hap),
            groups: system.groups().map(GroupSnapshot::of).collect(),
            lists: system
                .lists()
                .map(|list| ListSnapshot::of(list, system))
                .collect(),
            layouts: system
                .loaded_layouts()
                .map(|layout| LayoutSnapshot::of(layout, system))
                .collect(),
            scene_states: active_scene_states(),
        }
    }

    /// The groups, lists and layouts of `container`, and the active scene states named after it.
    pub fn take_of(hap: &impl CanReadHap, container: ContainerId) -> Self {
        let system = HapSystem::get(hap);
        let name = container.root_name().or_else(|| {
            system
                .groups_of(container)
                .find_map(GroupRef::root_group_name)
        });
        Self {
            world: WorldContext::take(hap),
            groups: system
                .groups_of(container)
                .map(GroupSnapshot::of)
                .collect(),
            lists: system
                .lists_of(container)
                .map(|list| ListSnapshot::of(list, system))
                .collect(),
            layouts: system
                .layouts_of(container)
                .map(|layout| LayoutSnapshot::of(layout, system))
                .collect(),
            scene_states: active_scene_states()
                .into_iter()
                .filter(|entry| name.as_deref() == Some(entry.name.as_str()))
                .collect(),
        }
    }
}

impl GroupSnapshot {
    fn of(group: GroupRef<'_>) -> Self {
        let mut owner = group.owner();
        if owner.is_empty() {
            owner = group
                .container()
                .root_name()
                .or_else(|| group.root_group_name())
                .unwrap_or_else(|| String::from("core"));
        }
        Self {
            id: group.id(),
            name: group.name(),
            owner,
            parent: group.parent().map(|parent| parent.id()),
            on: group.is_on(),
            flags: group.flags(),
            token_mode: group.token_mode(),
            tokens: group
                .token_matches()
                .map(|(category, found)| {
                    let name = category
                        .name()
                        .unwrap_or_else(|| format!("{:#x}", u32::from(category.crc())));
                    (name, found)
                })
                .collect(),
        }
    }
}

impl ListSnapshot {
    fn of<'t>(list: ListRef<'t>, system: HapSystem<'t>) -> Self {
        let mut owner = list.owner();
        if owner.is_empty()
            && let Some(group) = list.group()
        {
            owner = group
                .container()
                .root_name()
                .or_else(|| group.root_group_name())
                .unwrap_or_else(|| String::from("core"));
        }
        Self {
            id: list.id(),
            name: list.name(),
            owner,
            group: list.group().map(|group| group.id()),
            on: list.is_on(),
            attribute: list.attribute(),
            actions: list
                .actions()
                .map(|action| ActionSnapshot::of(action, system))
                .collect(),
        }
    }
}

impl ActionSnapshot {
    fn of<'t>(action: ActionRef<'t>, system: HapSystem<'t>) -> Self {
        let state = action.state();
        Self {
            id: action.id(),
            name: action.name(),
            class: action.class().and_then(|class| class.name()),
            state: action_state_text(state.key),
            state_value: state.value,
            on: action.is_on(),
            attribute: action.attribute(),
            conditions: system.conditions(action),
        }
    }
}

impl LayoutSnapshot {
    fn of(layout: &EntityLayout, system: HapSystem<'_>) -> Self {
        let owner = system.active_owner(layout);
        Self {
            id: layout.id(),
            object: layout.objId,
            alias: layout.alias.to_string(),
            position: layout.position,
            state: layout.state(),
            active_action: owner.map(|action| action.id()),
            list: owner.and_then(|action| action.list()).map(|list| list.id()),
        }
    }
}
