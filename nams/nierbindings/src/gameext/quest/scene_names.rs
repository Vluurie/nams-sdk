/// Scene-state name for a top-level quest state, e.g. `quest_state_name(120, "FIN")`
/// → `"q120/FIN"`. Feed the result to [`has_scene_state`](crate::gameext::scenestate::has_scene_state).
pub fn quest_state_name(quest_id: i32, suffix: &str) -> String {
    format!("q{quest_id:03}/{suffix}")
}

/// Scene-state name for a sub-task of a quest stage, e.g.
/// `quest_sub_state_name(120, 1, 2, "REQ")` → `"q120_1_2/REQ"`.
pub fn quest_sub_state_name(quest_id: i32, step: i32, sub: i32, suffix: &str) -> String {
    format!("q{quest_id:03}_{step}_{sub}/{suffix}")
}

/// Base scene-state name encoded in a raw `QuestId`: `"INVALID_QUESTID"` for
/// `-1`, otherwise `"q%03x"` (`q` + the 0xfff bitfield) plus a `"_%x"` suffix
/// for sub-quests.
pub fn quest_name_from_id(raw_id: i32) -> String {
    if raw_id == -1 {
        return "INVALID_QUESTID".to_string();
    }
    let major = (raw_id >> 0xc) & 0xfff;
    if (raw_id >> 8) & 1 != 0 {
        let sub = raw_id & 0xff;
        format!("q{major:03x}_{sub:x}")
    } else {
        format!("q{major:03x}")
    }
}
