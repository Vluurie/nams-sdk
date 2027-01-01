# `nierbindings::gameext::quest`

_Generated from the comments in the source._

## `nierbindings::gameext::quest::api`

Source: [api.rs](../../../../nams/nierbindings/src/gameext/quest/api.rs)

| Item | What it does |
| --- | --- |
| `fn is_complete(quest_id: u32, check_savedata: bool) -> bool` | Whether a quest counts as complete. `check_savedata` also consults saved `_DONE`/`_FIN` markers. |
| `fn is_completed_by_string(quest_id_suffix: &CStr) -> bool` | Whether a quest with the given suffix string is completed. |
| `fn is_completable(quest_id: QuestID, quest_state: QuestStateValue) -> bool` | Whether a quest can transition into `quest_state`. |
| `fn translate_save_state(quest_id: QuestID) -> QuestStateValue` | Display state a quest's saved state maps to. |
| `fn index_in_progress_info(quest_id: QuestID) -> i32` | Index of a quest in the progress table, or `-1` if absent. |
| `fn stage_conditions_met(quest_id: u32, stage: i32) -> bool` | Whether every item condition for a quest stage is currently satisfied. |
| `fn item_required_by_active_quest(item_id: u32) -> bool` | Whether any active quest still needs the given item. |
| `fn clear_rate_rounded(category: QuestCategory) -> i64` | Clear rate for a category, rounded to a whole percent. |
| `fn clear_rate_precise(category: QuestCategory) -> f32` | Clear rate for a category as a 0.0–1.0 fraction. |
| `fn statistics() -> QuestStats` | Aggregate quest counters (req / done / fin / completable / ...). |
| `fn request_state(quest_id: QuestID) -> bool` | Request a quest to advance to its next state; returns `true` if accepted. |
| `fn clear_stage_items(quest_id: u32, stage: i32)` | Remove a quest stage's required items from the player inventory. |
| `fn is_sub_quest_active(quest_id: QuestID) -> bool` | Whether sub-quest `quest_id` is currently active. |
| `fn quest_id(raw: i32) -> QuestID` | Build a `QuestID` from its raw numeric id. |
| `fn copy_info(quest_id: QuestID, out: &mut sQuestMsgInfo) -> bool` | Copies message and stage info for `quest_id` into `out`, returning whether the quest was found. |
| `fn quests_by_category(out: &mut DynamicArray<Item>, category: QuestCategory)` | Appends quests matching `category` into `out`. |
| `fn is_dlc_quest(quest_id: i32) -> bool` | Whether `quest_id` belongs to downloadable content. |
| `fn can_clear(quest_id: u32) -> bool` | Whether `quest_id` can currently be cleared. |
| `fn Condition::holds(&mut self) -> bool` | Evaluates this quest-bind condition, applying its negation flag. |

## `nierbindings::gameext::quest::loader`

Source: [loader.rs](../../../../nams/nierbindings/src/gameext/quest/loader.rs)

| Item | What it does |
| --- | --- |
| `struct LoadedQuestData` | Per-quest snapshot pulled from the game's quest-file loader. |
| `fn Loader::global() -> &'static mut Loader` | The shared quest-file loader. |
| `fn Loader::get_all_loaded_data() -> HashMap<i32, LoadedQuestData>` | Snapshot every quest currently tracked by the quest-file loader, keyed by quest id. |
| `fn Loader::load_state(&self, quest_id: i32) -> Option<QuestLoadState>` | Load state currently tracked for `quest_id`, or `None` if not in the list. |
| `fn Loader::is_loaded(&self, quest_id: i32) -> bool` | Whether the loader is tracking `quest_id` in any state. |
| `fn Loader::is_ready(&self, quest_id: i32) -> bool` | Whether `quest_id`'s `.dat` is fully loaded and post-processed. |
| `fn Loader::does_quest_exist(&mut self, quest_id: QuestId) -> bool` | Whether `quest_id` is declared in the loaded quest documents. |
| `fn Loader::is_mounted(&mut self, quest_id: QuestId) -> bool` | Whether `quest_id` is currently mounted by this loader. |
| `fn Loader::request(&mut self, quest_id: i32) -> bool` | Request `quest_id` to be mounted: adds it to the loaded list and activates its `REQ` scene state (or revives it if it was queued for cleanup), driving the game's full HAP load pipeline. `false` if the id is invalid. |
| `fn Loader::terminate(&mut self, quest_id: i32) -> bool` | Mark `quest_id` for cleanup (unmount). A main quest also marks every sub-quest sharing its major id. `false` if it was not loaded. |
| `fn Loader::pump(&mut self)` | Advance the loader's per-quest state machine one step: loads pending `.dat`s, runs post-processing, and frees quests queued for cleanup. |

## `nierbindings::gameext::quest::scene_names`

Source: [scene_names.rs](../../../../nams/nierbindings/src/gameext/quest/scene_names.rs)

| Item | What it does |
| --- | --- |
| `fn quest_state_name(quest_id: i32, suffix: &str) -> String` | Scene-state name for a top-level quest state, e.g. `quest_state_name(120, "FIN")` → `"q120/FIN"`. Feed the result to `has_scene_state`. |
| `fn quest_sub_state_name(quest_id: i32, step: i32, sub: i32, suffix: &str) -> String` | Scene-state name for a sub-task of a quest stage, e.g. `quest_sub_state_name(120, 1, 2, "REQ")` → `"q120_1_2/REQ"`. |
| `fn quest_name_from_id(raw_id: i32) -> String` | Base scene-state name encoded in a raw `QuestId`: `"INVALID_QUESTID"` for `-1`, otherwise `"q%03x"` (`q` + the 0xfff bitfield) plus a `"_%x"` suffix for sub-quests. |

## `nierbindings::gameext::quest::state_request`

Source: [state_request.rs](../../../../nams/nierbindings/src/gameext/quest/state_request.rs)

| Item | What it does |
| --- | --- |
| `fn request_quest_state(quest_id: Option<&mut QuestId>) -> bool` | Make a quest available by activating its `REQ` scene state. Returns `true` if the quest already has an active state or its `REQ` was set; `false` if the id is invalid or no `REQ` state is defined for it. |
