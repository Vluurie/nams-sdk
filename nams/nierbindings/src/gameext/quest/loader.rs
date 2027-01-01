use std::collections::HashMap;

use crate::{
    bindings::app::{Loader, QuestId, QuestManager::QuestLoadState},
    bindings::funcgen::Funcs::{
        app_quest_Loader_LoadQuests, app_quest_Loader_does_quest_exist, app_quest_Loader_mounted,
        app_quest_Loader_request, app_quest_Loader_terminate,
    },
    game_globals,
};

/// Per-quest snapshot pulled from the game's quest-file loader.
#[derive(Debug)]
pub struct LoadedQuestData {
    pub quest_id: i32,
    pub quest_load_state: QuestLoadState,
    pub last_quest_state: QuestLoadState,
}

impl Loader {
    /// The shared quest-file loader.
    pub fn global() -> &'static mut Loader {
        &mut game_globals().g_Quest_File_Loader
    }

    /// Snapshot every quest currently tracked by the quest-file loader, keyed by
    /// quest id.
    pub fn get_all_loaded_data() -> HashMap<i32, LoadedQuestData> {
        Self::global()
            .loadedQuests
            .into_iter()
            .map(|q| {
                (
                    q.a,
                    LoadedQuestData {
                        quest_id: q.a,
                        quest_load_state: q.b.quest_state,
                        last_quest_state: q.b.previous_quest_state,
                    },
                )
            })
            .collect()
    }

    /// Load state currently tracked for `quest_id`, or `None` if not in the list.
    pub fn load_state(&self, quest_id: i32) -> Option<QuestLoadState> {
        self.loadedQuests
            .into_iter()
            .find(|q| q.a == quest_id)
            .map(|q| q.b.quest_state)
    }

    /// Whether the loader is tracking `quest_id` in any state.
    pub fn is_loaded(&self, quest_id: i32) -> bool {
        self.load_state(quest_id).is_some()
    }

    /// Whether `quest_id`'s `.dat` is fully loaded and post-processed.
    pub fn is_ready(&self, quest_id: i32) -> bool {
        self.load_state(quest_id) == Some(QuestLoadState::READY)
    }

    /// Whether `quest_id` is declared in the loaded quest documents.
    #[allow(deprecated)]
    pub fn does_quest_exist(&mut self, quest_id: QuestId) -> bool {
        // SAFETY: `self` is a valid quest loader.
        unsafe { app_quest_Loader_does_quest_exist(self, quest_id) }
    }

    /// Whether `quest_id` is currently mounted by this loader.
    #[allow(deprecated)]
    pub fn is_mounted(&mut self, quest_id: QuestId) -> bool {
        // SAFETY: `self` is a valid quest loader.
        unsafe { app_quest_Loader_mounted(self, quest_id) }
    }

    /// Request `quest_id` to be mounted: adds it to the loaded list and activates
    /// its `REQ` scene state (or revives it if it was queued for cleanup), driving
    /// the game's full HAP load pipeline. `false` if the id is invalid.
    pub fn request(&mut self, quest_id: i32) -> bool {
        // SAFETY: `self` is a valid quest loader.
        unsafe { app_quest_Loader_request(self, quest_id) }
    }

    /// Mark `quest_id` for cleanup (unmount). A main quest also marks every
    /// sub-quest sharing its major id. `false` if it was not loaded.
    pub fn terminate(&mut self, quest_id: i32) -> bool {
        // SAFETY: `self` is a valid quest loader.
        unsafe { app_quest_Loader_terminate(self, quest_id) }
    }

    /// Advance the loader's per-quest state machine one step: loads pending
    /// `.dat`s, runs post-processing, and frees quests queued for cleanup.
    pub fn pump(&mut self) {
        unsafe { app_quest_Loader_LoadQuests(self) }
    }
}
