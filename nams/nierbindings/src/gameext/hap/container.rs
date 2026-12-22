//! HAP containers.

use crate::bindings::GameGlobals;
use crate::bindings::app::EntityLayout;
use crate::gameext::scenestate::crc32;

use super::group::GroupRef;
use super::list::ListRef;
use super::system::HapSystem;

/// Bit 30 marks a deterministic custom string quest identifier.
pub const CUSTOM_QUEST_TAG: u32 = 0x4000_0000;

/// Hash mask keeping custom quest IDs positive, non-sub-quest, and outside unsaved ranges.
pub const CUSTOM_QUEST_HASH_MASK: u32 = 0x3FEF_FEFF;

/// Whether `id` is a tagged custom string quest identifier.
pub fn is_custom_quest_id(id: u32) -> bool {
    (id & CUSTOM_QUEST_TAG) != 0 && id != u32::MAX
}

/// Whether `name` is a namespaced custom quest stem (`<mod>__<slug>`).
pub fn is_custom_quest_stem(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 80
        && name.contains("__")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Deterministic tagged 32-bit identifier derived from a canonical custom quest stem.
pub fn custom_quest_id(stem: &str) -> u32 {
    CUSTOM_QUEST_TAG | (crc32(stem) & CUSTOM_QUEST_HASH_MASK)
}

/// What a hap file belongs to. A room, phase, quest or grid has a root group below the global
/// group, named after it; everything else is core.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContainerId {
    Core,
    Room(u32),
    Phase(u32),
    /// A quest by its number, `0x450` for `q450`.
    Quest(u32),
    /// A sub-quest by its quest's number and its own, `(0x450, 1)` for `q450_1`.
    SubQuest(u32, u32),
    Grid(u32),
}

impl ContainerId {
    /// The container of the quest with the raw `QuestId` `id`.
    pub fn of_quest(id: u32) -> Self {
        if is_custom_quest_id(id) {
            return Self::Quest(id);
        }
        let quest = (id >> 12) & 0xfff;
        if (id >> 8) & 1 != 0 {
            Self::SubQuest(quest, id & 0xff)
        } else {
            Self::Quest(quest)
        }
    }

    /// The name of the root group: `r150`, `p200`, `q450`, `q450_1`, `g00123`; none for core or custom tagged quests.
    pub fn root_name(self) -> Option<String> {
        match self {
            Self::Core => None,
            Self::Room(room) => Some(format!("r{room:03x}")),
            Self::Phase(phase) => Some(format!("p{phase:03x}")),
            Self::Quest(quest) if is_custom_quest_id(quest) => None,
            Self::Quest(quest) => Some(format!("q{quest:03x}")),
            Self::SubQuest(quest, sub) => Some(format!("q{quest:03x}_{sub:x}")),
            Self::Grid(grid) => Some(format!("g{grid:05x}")),
        }
    }

    /// The container whose root group is named `name`.
    pub fn from_root_name(name: &str) -> Option<Self> {
        if let Some((kind, number)) = name.split_at_checked(1) {
            let hex = |text: &str| u32::from_str_radix(text, 16).ok();
            let parsed = match kind {
                "r" => hex(number).map(Self::Room),
                "p" => hex(number).map(Self::Phase),
                "q" => match number.split_once('_') {
                    Some((quest, sub)) => hex(quest)
                        .zip(hex(sub))
                        .map(|(q, s)| Self::SubQuest(q, s)),
                    None => hex(number).map(Self::Quest),
                },
                "g" => hex(number).map(Self::Grid),
                _ => None,
            };
            if parsed.is_some() {
                return parsed;
            }
        }
        is_custom_quest_stem(name).then(|| Self::Quest(custom_quest_id(name)))
    }
}

impl GroupRef<'_> {
    /// The name of the top-level container group directly below the global root, if any.
    pub fn root_group_name(self) -> Option<String> {
        // SAFETY: the token keeps the global group's slot unchanged for `'t`.
        let global = unsafe { (*GameGlobals::ptr()).g_GROUP_CONSTANT.as_ptr().read() };
        let mut group = self;
        loop {
            match group.parent() {
                Some(parent) if parent.slot_id() == global => {
                    let name = group.name();
                    return (!name.is_empty()).then_some(name);
                }
                Some(parent) => group = parent,
                None => return None,
            }
        }
    }

    /// The container the group belongs to.
    pub fn container(self) -> ContainerId {
        self.root_group_name()
            .as_deref()
            .and_then(ContainerId::from_root_name)
            .unwrap_or(ContainerId::Core)
    }
}

impl<'t> HapSystem<'t> {
    /// The groups of `container`, in chain order.
    pub fn groups_of(self, container: ContainerId) -> impl Iterator<Item = GroupRef<'t>> {
        self.groups()
            .filter(move |group| group.container() == container)
    }

    /// The lists in the groups of `container`.
    pub fn lists_of(self, container: ContainerId) -> impl Iterator<Item = ListRef<'t>> {
        self.lists().filter(move |list| {
            list.group()
                .is_some_and(|group| group.container() == container)
        })
    }

    /// The layouts set by the actions in the active lists of `container`.
    pub fn layouts_of(self, container: ContainerId) -> impl Iterator<Item = &'t EntityLayout> {
        self.loaded_layouts().filter(move |layout| {
            self.active_owner(layout)
                .and_then(|action| action.list())
                .and_then(|list| self.list(list))
                .and_then(|list| list.group())
                .is_some_and(|group| group.container() == container)
        })
    }
}
