use crate::bindings::app::QuestId;
use crate::gameext::HashedStr;
use crate::gameext::scenestate::{
    scene_state_defined, set_scene_state, with_active_scene_state,
};

/// Make a quest available by activating its `REQ` scene state. Returns `true` if
/// the quest already has an active state or its `REQ` was set; `false` if the id
/// is invalid or no `REQ` state is defined for it.
pub fn request_quest_state(quest_id: Option<&mut QuestId>) -> bool {
    let Some(quest_id) = quest_id else {
        return false;
    };

    if u32::from(*quest_id) == u32::MAX {
        return false;
    }

    let quest_name = HashedStr::from_quest_id(*quest_id);
    let name_crc = quest_name.as_ref().map_or(0, |s| u32::from(s.crc()));
    if with_active_scene_state(name_crc, |_| ()).is_some() {
        return true;
    }

    let name = quest_name
        .as_ref()
        .and_then(HashedStr::to_str)
        .unwrap_or("");
    let req = format!("{name}/REQ");
    if !scene_state_defined(&req) {
        return false;
    }

    set_scene_state(&req)
}
