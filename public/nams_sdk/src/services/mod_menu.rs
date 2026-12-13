use std::ffi::c_void;
use std::mem::{size_of, transmute};
use std::panic::catch_unwind;
use std::ptr::null;

use nierbindings::abi::Abi;
use nierbindings::gameext::ui::core::get_current_language_suffix;

use crate::plugin::plugin_name;

const LANGUAGES: usize = 9;
const JP: usize = 0;
const US: usize = 1;
const FR: usize = 2;
const IT: usize = 3;
const DE: usize = 4;
const ES: usize = 5;
const KR: usize = 6;
const CN: usize = 7;
const TW: usize = 8;

/// A text of the mod menu in the game's languages; English stands in for a language without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModMenuText([&'static str; LANGUAGES]);

impl ModMenuText {
    /// `english` in every language until another is given.
    pub const fn new(english: &'static str) -> Self {
        let mut texts = [""; LANGUAGES];
        texts[US] = english;
        Self(texts)
    }

    /// The Japanese text.
    pub const fn jp(self, text: &'static str) -> Self {
        self.with(JP, text)
    }

    /// The French text.
    pub const fn fr(self, text: &'static str) -> Self {
        self.with(FR, text)
    }

    /// The Italian text.
    pub const fn it(self, text: &'static str) -> Self {
        self.with(IT, text)
    }

    /// The German text.
    pub const fn de(self, text: &'static str) -> Self {
        self.with(DE, text)
    }

    /// The Spanish text.
    pub const fn es(self, text: &'static str) -> Self {
        self.with(ES, text)
    }

    /// The Korean text.
    pub const fn kr(self, text: &'static str) -> Self {
        self.with(KR, text)
    }

    /// The Simplified Chinese text.
    pub const fn cn(self, text: &'static str) -> Self {
        self.with(CN, text)
    }

    /// The Traditional Chinese text.
    pub const fn tw(self, text: &'static str) -> Self {
        self.with(TW, text)
    }

    /// The text in the language the game shows.
    pub fn text(&self) -> &'static str {
        let shown = match get_current_language_suffix() {
            "" => JP,
            "_fr" => FR,
            "_it" => IT,
            "_de" => DE,
            "_es" => ES,
            "_kr" => KR,
            "_cn" => CN,
            "_tw" => TW,
            _ => US,
        };
        match self.0[shown] {
            "" => self.0[US],
            text => text,
        }
    }

    const fn with(mut self, language: usize, text: &'static str) -> Self {
        self.0[language] = text;
        self
    }

    fn desc(&self) -> ModMenuTextDesc {
        let mut desc = ModMenuTextDesc {
            texts: [null(); LANGUAGES],
            lens: [0; LANGUAGES],
        };
        for (index, text) in self.0.iter().enumerate() {
            desc.texts[index] = text.as_ptr();
            desc.lens[index] = text.len();
        }
        desc
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Switch { get: fn() -> bool, set: fn(bool) },
    Button { run: fn() },
    Stepper {
        get: fn() -> f32,
        set: fn(f32),
        steps: &'static [f32],
    },
    Slider {
        get: fn() -> f32,
        set: fn(f32),
        min: f32,
        max: f32,
        step: f32,
    },
    Choice {
        get: fn() -> usize,
        set: fn(usize),
        labels: &'static [ModMenuText],
    },
}

#[derive(Clone, Copy)]
struct Entry {
    name: ModMenuText,
    info: Option<ModMenuText>,
    unit: &'static str,
    kind: Kind,
}

impl Entry {
    fn desc(&self, choices: &[ModMenuTextDesc]) -> ModMenuEntryDesc {
        let mut desc = ModMenuEntryDesc {
            size: size_of::<ModMenuEntryDesc>() as u32,
            kind: ModMenuEntryDesc::BUTTON,
            name: self.name.desc(),
            info: self.info.unwrap_or(ModMenuText::new("")).desc(),
            get: null(),
            set: null(),
            steps: null(),
            step_count: 0,
            read_switch,
            write_switch,
            read_number,
            write_number,
            run: run_button,
            min: 0.0,
            max: 1.0,
            step: 0.1,
            unit: self.unit.as_ptr(),
            unit_len: self.unit.len(),
            choices: null(),
            choice_count: 0,
            read_choice,
            write_choice,
        };
        match self.kind {
            Kind::Switch { get, set } => {
                desc.kind = ModMenuEntryDesc::SWITCH;
                desc.get = get as *const c_void;
                desc.set = set as *const c_void;
            }
            Kind::Button { run } => desc.set = run as *const c_void,
            Kind::Stepper { get, set, steps } => {
                desc.kind = ModMenuEntryDesc::STEPPER;
                desc.get = get as *const c_void;
                desc.set = set as *const c_void;
                desc.steps = steps.as_ptr();
                desc.step_count = steps.len();
            }
            Kind::Slider {
                get,
                set,
                min,
                max,
                step,
            } => {
                desc.kind = ModMenuEntryDesc::SLIDER;
                desc.get = get as *const c_void;
                desc.set = set as *const c_void;
                desc.min = min;
                desc.max = max;
                desc.step = step;
            }
            Kind::Choice { get, set, .. } => {
                desc.kind = ModMenuEntryDesc::CHOICE;
                desc.get = get as *const c_void;
                desc.set = set as *const c_void;
                desc.choices = choices.as_ptr();
                desc.choice_count = choices.len();
            }
        }
        desc
    }
}

/// A plugin's card in the mod menu and the entries listed under it.
///
/// The host asks the `get` functions on the game thread every frame the menu is open, and calls
/// `set` and `run` there.
///
/// ```no_run
/// use std::sync::atomic::{AtomicBool, Ordering};
///
/// use nams_sdk::services::{ModMenuCard, ModMenuText, host_services};
///
/// static FAST: AtomicBool = AtomicBool::new(false);
///
/// fn fast() -> bool {
///     FAST.load(Ordering::Relaxed)
/// }
///
/// fn set_fast(on: bool) {
///     FAST.store(on, Ordering::Relaxed);
/// }
///
/// const TITLE: ModMenuText = ModMenuText::new("My Mod");
/// const FAST_MODE: ModMenuText = ModMenuText::new("Fast mode").de("Schneller Modus");
///
/// host_services()
///     .mod_menu
///     .add(ModMenuCard::new(TITLE).switch(FAST_MODE, fast, set_fast));
/// ```
pub struct ModMenuCard {
    title: ModMenuText,
    subtitle: Option<ModMenuText>,
    entries: Vec<Entry>,
}

impl ModMenuCard {
    /// A card titled `title`, without entries.
    pub fn new(title: ModMenuText) -> Self {
        Self {
            title,
            subtitle: None,
            entries: Vec::new(),
        }
    }

    /// The line under the title.
    pub fn subtitle(mut self, subtitle: ModMenuText) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    /// An entry that shows On or Off; confirm, left and right give `set` the other value.
    pub fn switch(self, name: ModMenuText, get: fn() -> bool, set: fn(bool)) -> Self {
        self.entry(name, Kind::Switch { get, set })
    }

    /// An entry that runs `run` when it is confirmed.
    pub fn button(self, name: ModMenuText, run: fn()) -> Self {
        self.entry(name, Kind::Button { run })
    }

    /// An entry that shows `get`; left and right give `set` the next lower or higher of `steps`.
    pub fn stepper(
        self,
        name: ModMenuText,
        get: fn() -> f32,
        set: fn(f32),
        steps: &'static [f32],
    ) -> Self {
        self.entry(name, Kind::Stepper { get, set, steps })
    }

    /// A slider ranging from `min` to `max` in increments of `step`.
    pub fn slider(
        self,
        name: ModMenuText,
        get: fn() -> f32,
        set: fn(f32),
        min: f32,
        max: f32,
        step: f32,
    ) -> Self {
        self.entry(
            name,
            Kind::Slider {
                get,
                set,
                min,
                max,
                step,
            },
        )
    }

    /// A choice entry cycling across `labels`.
    pub fn choice(
        self,
        name: ModMenuText,
        get: fn() -> usize,
        set: fn(usize),
        labels: &'static [ModMenuText],
    ) -> Self {
        self.entry(name, Kind::Choice { get, set, labels })
    }

    /// Unit suffix appended when formatting the last added slider or stepper value (e.g. `"x"`, `"%"`).
    pub fn unit(mut self, suffix: &'static str) -> Self {
        if let Some(entry) = self.entries.last_mut() {
            entry.unit = suffix;
        }
        self
    }

    /// The text the info box shows while the entry added last is selected.
    pub fn info(mut self, info: ModMenuText) -> Self {
        if let Some(entry) = self.entries.last_mut() {
            entry.info = Some(info);
        }
        self
    }

    fn entry(mut self, name: ModMenuText, kind: Kind) -> Self {
        self.entries.push(Entry {
            name,
            info: None,
            unit: "",
            kind,
        });
        self
    }
}

/// A text as it crosses to the host: one string per game language, empty for none.
#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct ModMenuTextDesc {
    pub texts: [*const u8; LANGUAGES],
    pub lens: [usize; LANGUAGES],
}

/// An entry as it crosses to the host; `get` and `set` are the plugin's functions, called through
/// the plugin's `read_*`, `write_*` and `run`.
#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct ModMenuEntryDesc {
    pub size: u32,
    pub kind: u32,
    pub name: ModMenuTextDesc,
    pub info: ModMenuTextDesc,
    pub get: *const c_void,
    pub set: *const c_void,
    pub steps: *const f32,
    pub step_count: usize,
    pub read_switch: extern "C" fn(get: *const c_void) -> bool,
    pub write_switch: extern "C" fn(set: *const c_void, on: bool),
    pub read_number: extern "C" fn(get: *const c_void) -> f32,
    pub write_number: extern "C" fn(set: *const c_void, value: f32),
    pub run: extern "C" fn(run: *const c_void),
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub unit: *const u8,
    pub unit_len: usize,
    pub choices: *const ModMenuTextDesc,
    pub choice_count: usize,
    pub read_choice: extern "C" fn(get: *const c_void) -> usize,
    pub write_choice: extern "C" fn(set: *const c_void, index: usize),
}

impl ModMenuEntryDesc {
    pub const SWITCH: u32 = 0;
    pub const BUTTON: u32 = 1;
    pub const STEPPER: u32 = 2;
    pub const SLIDER: u32 = 3;
    pub const CHOICE: u32 = 4;
}

/// A card as it crosses to the host.
#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct ModMenuCardDesc {
    pub size: u32,
    pub title: ModMenuTextDesc,
    pub subtitle: ModMenuTextDesc,
    pub entries: *const ModMenuEntryDesc,
    pub entry_count: usize,
}

/// The mod menu, as the host offers it.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct ModMenuApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub add:
        extern "C" fn(owner: *const u8, owner_len: usize, card: *const ModMenuCardDesc) -> bool,
}

impl ModMenuApi {
    /// Puts `card` into the mod menu as the plugin's card, from the next time the menu opens.
    /// `false` when the plugin has a card already.
    pub fn add(&self, card: ModMenuCard) -> bool {
        let choice_descs: Vec<Vec<ModMenuTextDesc>> = card
            .entries
            .iter()
            .map(|entry| match entry.kind {
                Kind::Choice { labels, .. } => labels.iter().map(ModMenuText::desc).collect(),
                _ => Vec::new(),
            })
            .collect();
        let entries: Vec<ModMenuEntryDesc> = card
            .entries
            .iter()
            .zip(&choice_descs)
            .map(|(entry, choices)| entry.desc(choices))
            .collect();
        let desc = ModMenuCardDesc {
            size: size_of::<ModMenuCardDesc>() as u32,
            title: card.title.desc(),
            subtitle: card.subtitle.unwrap_or(ModMenuText::new("")).desc(),
            entries: entries.as_ptr(),
            entry_count: entries.len(),
        };
        let owner = plugin_name();
        (self.add)(owner.as_ptr(), owner.len(), &desc)
    }
}

extern "C" fn read_switch(get: *const c_void) -> bool {
    if get.is_null() {
        return false;
    }
    // SAFETY: `get` is the `fn() -> bool` `Entry::desc` passed for a switch.
    let get = unsafe { transmute::<*const c_void, fn() -> bool>(get) };
    catch_unwind(get).unwrap_or(false)
}

extern "C" fn write_switch(set: *const c_void, on: bool) {
    if set.is_null() {
        return;
    }
    // SAFETY: `set` is the `fn(bool)` `Entry::desc` passed for a switch.
    let set = unsafe { transmute::<*const c_void, fn(bool)>(set) };
    let _ = catch_unwind(|| set(on));
}

extern "C" fn read_number(get: *const c_void) -> f32 {
    if get.is_null() {
        return 0.0;
    }
    // SAFETY: `get` is the `fn() -> f32` `Entry::desc` passed for a stepper.
    let get = unsafe { transmute::<*const c_void, fn() -> f32>(get) };
    catch_unwind(get).unwrap_or(0.0)
}

extern "C" fn write_number(set: *const c_void, value: f32) {
    if set.is_null() {
        return;
    }
    // SAFETY: `set` is the `fn(f32)` `Entry::desc` passed for a stepper.
    let set = unsafe { transmute::<*const c_void, fn(f32)>(set) };
    let _ = catch_unwind(|| set(value));
}

extern "C" fn run_button(run: *const c_void) {
    if run.is_null() {
        return;
    }
    // SAFETY: `run` is the `fn()` `Entry::desc` passed for a button.
    let run = unsafe { transmute::<*const c_void, fn()>(run) };
    let _ = catch_unwind(run);
}

extern "C" fn read_choice(get: *const c_void) -> usize {
    if get.is_null() {
        return 0;
    }
    // SAFETY: `get` is the `fn() -> usize` `Entry::desc` passed for a choice.
    let get = unsafe { transmute::<*const c_void, fn() -> usize>(get) };
    catch_unwind(get).unwrap_or(0)
}

extern "C" fn write_choice(set: *const c_void, index: usize) {
    if set.is_null() {
        return;
    }
    // SAFETY: `set` is the `fn(usize)` `Entry::desc` passed for a choice.
    let set = unsafe { transmute::<*const c_void, fn(usize)>(set) };
    let _ = catch_unwind(|| set(index));
}
