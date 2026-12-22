use super::payloads::*;
use super::{HAP_SIGNAL_WILDCARD, SignalTopic};

pub const QUEST_STATE_CHANGED: SignalTopic<QuestStateSignal> =
    SignalTopic::new("quest.state_changed");
pub const SCENE_STATE_SET: SignalTopic<SceneStateSignal> = SignalTopic::new("scene_state.set");
pub const SCENE_STATE_CLEARED: SignalTopic<SceneStateSignal> =
    SignalTopic::new("scene_state.cleared");
pub const SCENARIO_FLAG_CHANGED: SignalTopic<ScenarioFlagSignal> =
    SignalTopic::new("scenario.flag_changed");
pub const SCENARIO_VAR_CHANGED: SignalTopic<ScenarioVarSignal> =
    SignalTopic::new("scenario.var_changed");
pub const HAP_SIGNAL: SignalTopic<HapSignalEvent> = SignalTopic::new(HAP_SIGNAL_WILDCARD);
pub const ACCESS_POINT_UNLOCKED: SignalTopic<AccessPointSignal> =
    SignalTopic::new("access_point.unlocked");
pub const FAST_TRAVEL_STARTED: SignalTopic<AccessPointSignal> =
    SignalTopic::new("world.fast_travel_started");
pub const ENDING_UNLOCKED: SignalTopic<EndingSignal> = SignalTopic::new("ending.unlocked");
pub const ACHIEVEMENT_UNLOCKED: SignalTopic<AchievementSignal> =
    SignalTopic::new("achievement.unlocked");

pub const NEW_GAME: SignalTopic<SessionLaunchSignal> = SignalTopic::new("game.new_game");
pub const CONTINUE_GAME: SignalTopic<SessionLaunchSignal> = SignalTopic::new("game.continue");
pub const BACK_TO_TITLE: SignalTopic<BackToTitleSignal> = SignalTopic::new("game.back_to_title");
pub const SAVE_DELETED: SignalTopic<SaveSlotSignal> = SignalTopic::new("game.save_deleted");
pub const PAUSE_CHANGED: SignalTopic<PauseSignal> = SignalTopic::new("game.pause_changed");
pub const DIFFICULTY_CHANGED: SignalTopic<DifficultyChangedSignal> =
    SignalTopic::new("game.difficulty_changed");
pub const SHOP_STOCK_LOADED: SignalTopic<ShopStockSignal> = SignalTopic::new("shop.stock_loaded");
pub const LANGUAGE_CHANGED: SignalTopic<LanguageChangedSignal> =
    SignalTopic::new("game.language_changed");
