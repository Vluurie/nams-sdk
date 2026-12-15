//! Contains extension methods for inventory related things like [items] or [pluginchips]

pub mod archives;
pub mod box_rewards;
pub mod items;
pub mod pluginchips;
pub mod shop;
pub mod weapon_table;

use crate::bindings::Hw::SaveData::PlayerData;
use crate::gameext::save::save_data;

pub use items::item_manager;

/// The player data of the current save: money, item slots, weapons, pod programs, chips and archive slots.
pub fn player_data() -> &'static mut PlayerData {
    &mut save_data().player_data
}
