use crate::bindings::app::QuestId;
use crate::gameext::quest::scene_names::quest_name_from_id;
use crate::gameext::scenestate::{
    active_scene_state_for_name, scene_state_defined, set_scene_state,
};

/// Make a quest available by activating its `REQ` scene state. Returns `true` if
/// the quest already has an active state or its `REQ` was set; `false` if the id
/// is invalid or no `REQ` state is defined for it.
pub fn request_quest_state(quest_id: Option<&mut QuestId>) -> bool {
    let Some(quest_id) = quest_id else {
        return false;
    };

    let raw: i32 = unsafe { std::mem::transmute_copy(quest_id) };
    if raw == -1 {
        return false;
    }

    let name = quest_name_from_id(raw);

    if active_scene_state_for_name(&name).is_some() {
        return true;
    }

    let req = format!("{name}/REQ");
    if !scene_state_defined(&req) {
        return false;
    }

    set_scene_state(&req)
}
