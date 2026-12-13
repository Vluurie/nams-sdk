use std::ffi::c_void;
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null, null_mut};

use nierbindings::abi::Abi;

use crate::plugin::plugin_name;

const EVERY_LANGUAGE: &str = "all";
const KEY_SEPARATOR: char = '/';

/// Where the row that opens a settings page is added in the options menu, in the order the tiles
/// are shown; each value is the menu's own id of the category.
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum SettingsCategory {
    /// Below the rows of Language.
    Language = 0,
    /// Below the rows of Game.
    Game = 1,
    /// Below the rows of Camera.
    Camera = 2,
    /// Below the rows of Screen.
    Screen = 3,
    /// Below the rows of Screen (NAMS).
    NamsScreen = 7,
    /// Below the rows of Sound.
    Sound = 4,
    /// Below the rows of Other.
    Other = 5,
    /// Below the rows of the NAMS tile.
    Nams = 6,
}

/// A text shown in every language, with replacements for single languages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuText {
    every: String,
    languages: Vec<(String, String)>,
}

impl MenuText {
    /// `text` in every language.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            every: text.into(),
            languages: Vec::new(),
        }
    }

    /// Shows `text` in `language` instead: `jp`, `us`, `fr`, `it`, `de`, `es`, `kr`, `cn` or `tw`.
    pub fn with(mut self, language: impl Into<String>, text: impl Into<String>) -> Self {
        self.languages.push((language.into(), text.into()));
        self
    }
}

impl From<&str> for MenuText {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<String> for MenuText {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

struct Binding {
    get: Box<dyn Fn() -> i32 + Send + Sync>,
    set: Box<dyn Fn(i32) + Send + Sync>,
}

enum Value {
    Toggle,
    List(Vec<MenuText>),
    Slider(u32),
}

enum Row {
    Value {
        key: String,
        name: MenuText,
        help: MenuText,
        value: Value,
        binding: Binding,
    },
    Page(SettingsPage),
}

/// A page of rows in the options menu, opened from a row of its own.
pub struct SettingsPage {
    key: String,
    name: MenuText,
    help: MenuText,
    rows: Vec<Row>,
}

impl SettingsPage {
    /// A page without rows; the row that opens it shows `name`, and `help` while it is selected.
    /// `key` tells the plugin's pages apart.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<MenuText>,
        help: impl Into<MenuText>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            help: help.into(),
            rows: Vec::new(),
        }
    }

    /// Adds an On/Off row. `get` gives the value the row shows; `set` gets the value the player
    /// picked, on the frame after.
    pub fn toggle(
        self,
        key: impl Into<String>,
        name: impl Into<MenuText>,
        help: impl Into<MenuText>,
        get: impl Fn() -> bool + Send + Sync + 'static,
        set: impl Fn(bool) + Send + Sync + 'static,
    ) -> Self {
        let binding = Binding {
            get: Box::new(move || i32::from(get())),
            set: Box::new(move |value| set(value != 0)),
        };
        self.value(key, name, help, Value::Toggle, binding)
    }

    /// Adds a row that picks one of `labels`; `get` and `set` take the index of the label.
    pub fn list<L: Into<MenuText>>(
        self,
        key: impl Into<String>,
        name: impl Into<MenuText>,
        help: impl Into<MenuText>,
        labels: impl IntoIterator<Item = L>,
        get: impl Fn() -> usize + Send + Sync + 'static,
        set: impl Fn(usize) + Send + Sync + 'static,
    ) -> Self {
        let binding = Binding {
            get: Box::new(move || i32::try_from(get()).unwrap_or(i32::MAX)),
            set: Box::new(move |value| set(usize::try_from(value).unwrap_or(0))),
        };
        let labels = labels.into_iter().map(Into::into).collect();
        self.value(key, name, help, Value::List(labels), binding)
    }

    /// Adds a slider with the steps 0 to `steps`; `get` and `set` take the step.
    pub fn slider(
        self,
        key: impl Into<String>,
        name: impl Into<MenuText>,
        help: impl Into<MenuText>,
        steps: u32,
        get: impl Fn() -> u32 + Send + Sync + 'static,
        set: impl Fn(u32) + Send + Sync + 'static,
    ) -> Self {
        let binding = Binding {
            get: Box::new(move || i32::try_from(get()).unwrap_or(i32::MAX)),
            set: Box::new(move |value| set(u32::try_from(value).unwrap_or(0))),
        };
        self.value(key, name, help, Value::Slider(steps), binding)
    }

    /// Adds a row that opens `page`.
    pub fn page(mut self, page: SettingsPage) -> Self {
        self.rows.push(Row::Page(page));
        self
    }

    fn value(
        mut self,
        key: impl Into<String>,
        name: impl Into<MenuText>,
        help: impl Into<MenuText>,
        value: Value,
        binding: Binding,
    ) -> Self {
        self.rows.push(Row::Value {
            key: key.into(),
            name: name.into(),
            help: help.into(),
            value,
            binding,
        });
        self
    }

    fn fits(&self) -> bool {
        let mut pages = Vec::new();
        for row in &self.rows {
            match row {
                Row::Page(page) => {
                    if pages.contains(&page.key.as_str()) || !page.fits() {
                        return false;
                    }
                    pages.push(page.key.as_str());
                }
                Row::Value { key, value, .. } => {
                    let value_fits = match value {
                        Value::Toggle => true,
                        Value::List(labels) => i32::try_from(labels.len())
                            .is_ok_and(|count| (1..=SettingsRowDesc::MAX_LABELS).contains(&count)),
                        Value::Slider(steps) => *steps > 0,
                    };
                    if key.is_empty() || !value_fits {
                        return false;
                    }
                }
            }
        }
        !self.key.is_empty() && !self.key.contains(KEY_SEPARATOR) && !self.rows.is_empty()
    }
}

/// One text of a page or row as it crosses to the host.
#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct MenuTextEntry {
    pub field: u32,
    pub language: *const u8,
    pub language_len: usize,
    pub text: *const u8,
    pub text_len: usize,
}

impl MenuTextEntry {
    pub const NAME: u32 = 0;
    pub const HELP: u32 = 1;
    pub const FIRST_LABEL: u32 = 2;
}

/// A settings page as it crosses to the host.
#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct SettingsPageDesc {
    pub size: u32,
    pub key: *const u8,
    pub key_len: usize,
    pub texts: *const MenuTextEntry,
    pub text_count: usize,
}

/// A row of a settings page as it crosses to the host.
#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct SettingsRowDesc {
    pub size: u32,
    pub kind: u32,
    pub key: *const u8,
    pub key_len: usize,
    pub texts: *const MenuTextEntry,
    pub text_count: usize,
    pub count: i32,
    pub default_step: i32,
    pub page: u32,
    pub get: extern "C" fn(context: *mut c_void) -> i32,
    pub set: extern "C" fn(context: *mut c_void, value: i32),
    pub release: extern "C" fn(context: *mut c_void),
    pub context: *mut c_void,
}

impl SettingsRowDesc {
    pub const TOGGLE: u32 = 0;
    pub const LIST: u32 = 1;
    pub const SLIDER: u32 = 2;
    pub const PAGE: u32 = 3;
    pub const MAX_LABELS: i32 = 256;
}

/// Pages of a plugin's own settings in the options menu.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct NativeMenuSettingsApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub create_page:
        extern "C" fn(owner: *const u8, owner_len: usize, page: *const SettingsPageDesc) -> u32,
    #[doc(hidden)]
    pub add_row: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        page: u32,
        row: *const SettingsRowDesc,
    ) -> bool,
    #[doc(hidden)]
    pub show_page:
        extern "C" fn(owner: *const u8, owner_len: usize, page: u32, category: u32) -> bool,
}

impl NativeMenuSettingsApi {
    /// Adds `page` to the options menu with the row that opens it in `category`, shown from the
    /// next time the options menu opens. `false`, with none of it shown, for a page key that is
    /// empty, holds a `/` or names a page the plugin added before, two sub pages of one page with
    /// the same key, an empty row key, a page without rows, a list without labels or with more
    /// than 256, a slider without steps, or while NAMS's in-game settings are switched off.
    ///
    /// The values stay the plugin's: `get` is asked whenever a row is drawn, and the plugin saves
    /// what `set` received itself.
    ///
    /// ```no_run
    /// use std::sync::atomic::{AtomicBool, Ordering};
    ///
    /// use nams_sdk::services::{SettingsCategory, SettingsPage, host_services};
    ///
    /// static FAST: AtomicBool = AtomicBool::new(false);
    ///
    /// let page = SettingsPage::new("main", "My Mod", "Settings of My Mod.").toggle(
    ///     "fast",
    ///     "Fast mode",
    ///     "Doubles the speed.",
    ///     || FAST.load(Ordering::Relaxed),
    ///     |on| FAST.store(on, Ordering::Relaxed),
    /// );
    /// host_services().native_menu_settings.add(SettingsCategory::Nams, page);
    /// ```
    pub fn add(&self, category: SettingsCategory, page: SettingsPage) -> bool {
        if !page.fits() {
            return false;
        }
        let owner = plugin_name();
        self.create(owner, "", page).is_some_and(|id| {
            (self.show_page)(owner.as_ptr(), owner.len(), id, category as u32)
        })
    }

    fn create(&self, owner: &str, parent: &str, page: SettingsPage) -> Option<u32> {
        let key = if parent.is_empty() {
            page.key.clone()
        } else {
            format!("{parent}{KEY_SEPARATOR}{}", page.key)
        };
        let texts = entries(&[
            (MenuTextEntry::NAME, &page.name),
            (MenuTextEntry::HELP, &page.help),
        ]);
        let desc = SettingsPageDesc {
            size: size_of::<SettingsPageDesc>() as u32,
            key: key.as_ptr(),
            key_len: key.len(),
            texts: texts.as_ptr(),
            text_count: texts.len(),
        };
        let id = (self.create_page)(owner.as_ptr(), owner.len(), &desc);
        if id == 0 {
            return None;
        }
        for row in page.rows {
            if !self.add_to(owner, &key, id, row) {
                return None;
            }
        }
        Some(id)
    }

    fn add_to(&self, owner: &str, path: &str, page: u32, row: Row) -> bool {
        match row {
            Row::Page(child) => {
                let Some(child) = self.create(owner, path, child) else {
                    return false;
                };
                let desc = SettingsRowDesc {
                    size: size_of::<SettingsRowDesc>() as u32,
                    kind: SettingsRowDesc::PAGE,
                    key: null(),
                    key_len: 0,
                    texts: null(),
                    text_count: 0,
                    count: 0,
                    default_step: 0,
                    page: child,
                    get: no_value,
                    set: no_set,
                    release: no_release,
                    context: null_mut(),
                };
                (self.add_row)(owner.as_ptr(), owner.len(), page, &desc)
            }
            Row::Value {
                key,
                name,
                help,
                value,
                binding,
            } => {
                let (kind, count, labels) = match &value {
                    Value::Toggle => (SettingsRowDesc::TOGGLE, 0, &[][..]),
                    Value::List(labels) => (SettingsRowDesc::LIST, labels.len(), &labels[..]),
                    Value::Slider(steps) => (
                        SettingsRowDesc::SLIDER,
                        usize::try_from(*steps).unwrap_or(usize::MAX),
                        &[][..],
                    ),
                };
                let mut fields = vec![(MenuTextEntry::NAME, &name), (MenuTextEntry::HELP, &help)];
                fields.extend((MenuTextEntry::FIRST_LABEL..).zip(labels));
                let texts = entries(&fields);
                let context = Box::into_raw(Box::new(binding)).cast::<c_void>();
                let desc = SettingsRowDesc {
                    size: size_of::<SettingsRowDesc>() as u32,
                    kind,
                    key: key.as_ptr(),
                    key_len: key.len(),
                    texts: texts.as_ptr(),
                    text_count: texts.len(),
                    count: i32::try_from(count).unwrap_or(i32::MAX),
                    default_step: 0,
                    page: 0,
                    get: get_value,
                    set: set_value,
                    release: release_binding,
                    context,
                };
                let added = (self.add_row)(owner.as_ptr(), owner.len(), page, &desc);
                if !added {
                    release_binding(context);
                }
                added
            }
        }
    }
}

fn entries(texts: &[(u32, &MenuText)]) -> Vec<MenuTextEntry> {
    let mut entries = Vec::new();
    for (field, text) in texts {
        entries.push(entry(*field, EVERY_LANGUAGE, &text.every));
        for (language, shown) in &text.languages {
            entries.push(entry(*field, language, shown));
        }
    }
    entries
}

fn entry(field: u32, language: &str, text: &str) -> MenuTextEntry {
    MenuTextEntry {
        field,
        language: language.as_ptr(),
        language_len: language.len(),
        text: text.as_ptr(),
        text_len: text.len(),
    }
}

extern "C" fn get_value(context: *mut c_void) -> i32 {
    if context.is_null() {
        return 0;
    }
    // SAFETY: the host passes the binding `add_row` took, until it releases it.
    let binding = unsafe { &*context.cast::<Binding>() };
    catch_unwind(AssertUnwindSafe(|| (binding.get)())).unwrap_or(0)
}

extern "C" fn set_value(context: *mut c_void, value: i32) {
    if context.is_null() {
        return;
    }
    // SAFETY: see `get_value`.
    let binding = unsafe { &*context.cast::<Binding>() };
    let _ = catch_unwind(AssertUnwindSafe(|| (binding.set)(value)));
}

extern "C" fn release_binding(context: *mut c_void) {
    if context.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `context` is the box `add_to` made, and it is released once.
        drop(unsafe { Box::from_raw(context.cast::<Binding>()) });
    }));
}

extern "C" fn no_value(_: *mut c_void) -> i32 {
    0
}

extern "C" fn no_set(_: *mut c_void, _: i32) {}

extern "C" fn no_release(_: *mut c_void) {}
