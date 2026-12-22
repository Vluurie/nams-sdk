use std::collections::BTreeMap;
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::null_mut;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use arc_swap::ArcSwapOption;
use crossbeam_queue::SegQueue;

use super::effects::RawBytes;
use super::{arg, shared_state};
use crate::abi::Abi;

/// A text a message layer can show once the host has put it into the message files under its
/// event name: `font_id` picks the font, `None` the one the event's siblings use.
pub struct RuntimeText {
    pub event_name: String,
    pub text: String,
    pub font_id: Option<u32>,
    /// Counts up with every queued text; the host reports the last one it put into the message
    /// files.
    pub version: u64,
}

/// A UID file container layers embed by `name`, waiting for the host to register it.
pub struct NamedUid {
    pub name: String,
    pub bytes: Vec<u8>,
    /// Counts up with every queued file; the host reports the last one it registered.
    pub version: u64,
}

/// The UID file a widget class is built from, whose bytes stay allocated and unchanged for the
/// life of the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetUid {
    pub start: usize,
    pub len: usize,
    /// The start and length of the file standing in for it on screen while one does.
    pub current: Option<(usize, usize)>,
}

impl WidgetUid {
    /// Whether `header` points into the class's file or the one standing in for it.
    fn holds(&self, header: usize) -> bool {
        let within = |(start, len): (usize, usize)| {
            start
                .checked_add(len)
                .is_some_and(|end| (start..end).contains(&header))
        };
        within((self.start, self.len)) || self.current.is_some_and(within)
    }
}

/// The UID file a mod's `ui_override` row has a UI part parse instead of the archive's own.
#[derive(Clone, Debug)]
pub struct ModOverride {
    /// The row's name, `<mod id>.<ui><part>`.
    pub row: String,
    pub bytes: Arc<[u8]>,
}

/// UID files waiting to take the place of a UI part's own, or to be taken out again, UID files
/// waiting to be registered under a name, texts waiting to enter the message files, and UI
/// archives to keep loaded or let go, each until the host tick that takes it.
pub struct UiState {
    overrides: SegQueue<(String, u32, Option<Vec<u8>>)>,
    named: SegQueue<NamedUid>,
    texts: SegQueue<RuntimeText>,
    pins: SegQueue<(String, bool)>,
    /// The files registered under a name, as the host registered them.
    registered: ArcSwapOption<BTreeMap<String, Arc<[u8]>>>,
    /// The mod override each UI part parses, by UI name and part, as the host published them.
    mod_overrides: ArcSwapOption<BTreeMap<(String, u32), ModOverride>>,
    /// The UID files widget classes are built from.
    widgets: ArcSwapOption<Vec<WidgetUid>>,
    /// Files waiting to stand in for a widget class's file on screen, or to be taken out again.
    widget_overrides: SegQueue<(usize, Option<Vec<u8>>)>,
    /// The character of each of the host's own glyphs, from the first code of
    /// [`crate::gameext::mcd::HOST_GLYPHS`] on, as the host published them.
    host_glyphs: ArcSwapOption<Vec<char>>,
    last_named: AtomicU64,
    registered_named: AtomicU64,
    last_text: AtomicU64,
    registered_text: AtomicU64,
    applied_text: AtomicU64,
}

impl UiState {
    pub(super) const fn new() -> Self {
        Self {
            overrides: SegQueue::new(),
            named: SegQueue::new(),
            texts: SegQueue::new(),
            pins: SegQueue::new(),
            registered: ArcSwapOption::const_empty(),
            mod_overrides: ArcSwapOption::const_empty(),
            widgets: ArcSwapOption::const_empty(),
            widget_overrides: SegQueue::new(),
            host_glyphs: ArcSwapOption::const_empty(),
            last_named: AtomicU64::new(0),
            registered_named: AtomicU64::new(0),
            last_text: AtomicU64::new(0),
            registered_text: AtomicU64::new(0),
            applied_text: AtomicU64::new(0),
        }
    }

    /// Queues `bytes` to be registered as the UID named `name`, which container layers embed;
    /// returns its version, which [`Self::registered_uid_version`] reaches once it is registered.
    pub fn register_uid(&self, name: &str, bytes: Vec<u8>) -> u64 {
        let version = self.last_named.fetch_add(1, Ordering::Relaxed) + 1;
        self.named.push(NamedUid {
            name: name.to_owned(),
            bytes,
            version,
        });
        version
    }

    /// The next file waiting to be registered under a name.
    pub fn take_named_uid(&self) -> Option<NamedUid> {
        self.named.pop()
    }

    /// The host registered the file of `version`, or refused it.
    pub fn mark_uid_registered(&self, version: u64) {
        self.registered_named.fetch_max(version, Ordering::Relaxed);
    }

    /// The version of the last file registered under a name.
    pub fn registered_uid_version(&self) -> u64 {
        self.registered_named.load(Ordering::Relaxed)
    }

    /// Records `bytes` as the file the host registered under `name`.
    pub fn publish_registered_uid(&self, name: &str, bytes: &[u8]) {
        let bytes: Arc<[u8]> = Arc::from(bytes);
        self.registered.rcu(|current| {
            let mut files = current.as_deref().cloned().unwrap_or_default();
            files.insert(name.to_owned(), bytes.clone());
            Some(Arc::new(files))
        });
    }

    /// The file the host registered under `name`, if it registered one.
    pub fn registered_uid(&self, name: &str) -> Option<Arc<[u8]>> {
        self.registered.load().as_ref()?.get(name).cloned()
    }

    /// Records `overrides` as the mod overrides the UI parts parse, replacing the ones before.
    pub fn publish_mod_overrides(&self, overrides: BTreeMap<(String, u32), ModOverride>) {
        self.mod_overrides.store(Some(Arc::new(overrides)));
    }

    /// The mod override part `part` of the UI named `ui` parses, if a mod has one.
    pub fn mod_override(&self, ui: &str, part: u32) -> Option<ModOverride> {
        self.mod_overrides
            .load()
            .as_ref()?
            .get(&(ui.to_owned(), part))
            .cloned()
    }

    /// Records the `len` bytes at `start` as the UID file of a widget class; the caller keeps
    /// them allocated and unchanged for the life of the process.
    pub fn publish_widget_uid(&self, start: usize, len: usize) {
        self.widgets.rcu(|current| {
            let mut widgets = current.as_deref().cloned().unwrap_or_default();
            if !widgets.iter().any(|widget| widget.start == start) {
                widgets.push(WidgetUid {
                    start,
                    len,
                    current: None,
                });
            }
            Some(Arc::new(widgets))
        });
    }

    /// Records the file standing in for the widget class file at `start` on screen, or none.
    pub fn publish_widget_current(&self, start: usize, current: Option<(usize, usize)>) {
        self.widgets.rcu(|widgets| {
            let mut widgets = widgets.as_deref().cloned().unwrap_or_default();
            if let Some(widget) = widgets.iter_mut().find(|widget| widget.start == start) {
                widget.current = current;
            }
            Some(Arc::new(widgets))
        });
    }

    /// The widget class file `header` points into, or whose stand-in it points into.
    pub fn widget_uid(&self, header: usize) -> Option<WidgetUid> {
        self.widgets
            .load()
            .as_ref()?
            .iter()
            .find(|widget| widget.holds(header))
            .copied()
    }

    /// Queues `bytes` to stand in for the widget class file at `start` in the widgets on screen
    /// built from it; `None` gives them back the class's file.
    pub fn set_widget_override(&self, start: usize, bytes: Option<Vec<u8>>) {
        self.widget_overrides.push((start, bytes));
    }

    /// The next file waiting to stand in for a widget class's file, or to be taken out again.
    pub fn take_widget_override(&self) -> Option<(usize, Option<Vec<u8>>)> {
        self.widget_overrides.pop()
    }

    /// Queues `bytes` to be parsed in place of part `part` of the UI named `name` from the next
    /// time that part is created; `None` takes the file out again.
    pub fn set_override(&self, name: &str, part: u32, bytes: Option<Vec<u8>>) {
        self.overrides.push((name.to_owned(), part, bytes));
    }

    /// The next file waiting to stand in for a UI part, or to be taken out again.
    pub fn take_override(&self) -> Option<(String, u32, Option<Vec<u8>>)> {
        self.overrides.pop()
    }

    /// Queues `text` to be shown by message layers that load the event named `event_name`, in
    /// the current language; returns its version, which [`Self::applied_text_version`] reaches
    /// once the text is in the message files.
    pub fn set_text(&self, event_name: &str, text: &str, font_id: Option<u32>) -> u64 {
        let version = self.last_text.fetch_add(1, Ordering::Relaxed) + 1;
        self.texts.push(RuntimeText {
            event_name: event_name.to_owned(),
            text: text.to_owned(),
            font_id,
            version,
        });
        version
    }

    /// The next text waiting to enter the message files.
    pub fn take_text(&self) -> Option<RuntimeText> {
        self.texts.pop()
    }

    /// The host took the text of `version` into its rows.
    pub fn mark_text_registered(&self, version: u64) {
        self.registered_text.fetch_max(version, Ordering::Relaxed);
    }

    /// Whether a plugin handed the host a runtime text since the start, which the message files
    /// then have to take in.
    pub fn has_runtime_texts(&self) -> bool {
        self.registered_text.load(Ordering::Relaxed) > 0
    }

    /// The host rebuilt the message files from its rows; every text registered so far is in.
    pub fn mark_texts_applied(&self) {
        let registered = self.registered_text.load(Ordering::Relaxed);
        self.applied_text.fetch_max(registered, Ordering::Relaxed);
    }

    /// The version of the last text that is in the message files.
    pub fn applied_text_version(&self) -> u64 {
        self.applied_text.load(Ordering::Relaxed)
    }

    /// Queues the UI archive named `name` to be kept loaded in every scene, or let go again.
    pub fn pin_archive(&self, name: &str, pinned: bool) {
        self.pins.push((name.to_owned(), pinned));
    }

    /// The next archive waiting to be kept loaded or let go.
    pub fn take_pin(&self) -> Option<(String, bool)> {
        self.pins.pop()
    }

    /// The host's own glyphs now show `chars`, one per code from the first host glyph code on.
    pub fn publish_host_glyphs(&self, chars: Vec<char>) {
        self.host_glyphs.store(Some(Arc::new(chars)));
    }

    /// The character the host's own glyph `code` shows.
    pub fn host_glyph(&self, code: u16) -> Option<char> {
        if !crate::gameext::mcd::HOST_GLYPHS.contains(&code) {
            return None;
        }
        let index = usize::from(code - crate::gameext::mcd::HOST_GLYPHS.start);
        self.host_glyphs.load().as_deref()?.get(index).copied()
    }
}

/// C view of [`UiState`].
#[repr(C)]
#[derive(Abi)]
pub struct UiApi {
    pub size: u32,
    /// Queues `bytes` for part `part` of the UI named `name`; null bytes take the file out again.
    pub set_override: extern "C" fn(name: *const u8, name_len: usize, part: u32, bytes: RawBytes),
    /// Queues `text` under the event named `name`; `font_id` below zero leaves the font to the
    /// event's siblings. Returns the text's version.
    pub set_text: extern "C" fn(
        name: *const u8,
        name_len: usize,
        text: *const u8,
        text_len: usize,
        font_id: i64,
    ) -> u64,
    /// The version of the last text that is in the message files.
    pub applied_text_version: extern "C" fn() -> u64,
    /// Queues the UI archive named `name` to be kept loaded, or let go again.
    pub pin_archive: extern "C" fn(name: *const u8, name_len: usize, pinned: bool),
    /// Queues `bytes` to be registered as the UID named `name`; returns the file's version.
    pub register_uid: extern "C" fn(name: *const u8, name_len: usize, bytes: RawBytes) -> u64,
    /// The version of the last file registered under a name.
    pub registered_uid_version: extern "C" fn() -> u64,
    /// Copies the file registered under the name `name` to `out` when `capacity` bytes fit it;
    /// returns the file's length, `usize::MAX` when no file is registered under the name.
    pub registered_uid:
        extern "C" fn(name: *const u8, name_len: usize, out: *mut u8, capacity: usize) -> usize,
    /// Copies the widget class file `header` points into, or whose stand-in it points into, to
    /// `out` when `capacity` bytes fit it, and writes the start of the class's file to `start`;
    /// returns the file's length, `usize::MAX` when `header` is in no widget file.
    pub widget_uid:
        extern "C" fn(header: usize, out: *mut u8, capacity: usize, start: *mut usize) -> usize,
    /// Queues `bytes` for the widgets built from the class file at `start`; null bytes give them
    /// back the class's file.
    pub set_widget_override: extern "C" fn(start: usize, bytes: RawBytes),
    /// Copies the file of the mod override part `part` of the UI named `name` parses to `out`
    /// when `capacity` bytes fit it; returns the file's length, `usize::MAX` when no mod has one.
    pub mod_override_uid: extern "C" fn(
        name: *const u8,
        name_len: usize,
        part: u32,
        out: *mut u8,
        capacity: usize,
    ) -> usize,
    /// Copies the row name of that override to `out` when `capacity` bytes fit it; returns the
    /// name's length, `usize::MAX` when no mod has one.
    pub mod_override_row: extern "C" fn(
        name: *const u8,
        name_len: usize,
        part: u32,
        out: *mut u8,
        capacity: usize,
    ) -> usize,
    /// The character the host's own glyph `code` shows; `u32::MAX` for a code that is none.
    pub host_glyph: extern "C" fn(code: u16) -> u32,
}

impl UiApi {
    pub(super) const TABLE: Self = Self {
        size: size_of::<Self>() as u32,
        set_override: set_override_impl,
        set_text: set_text_impl,
        applied_text_version: applied_text_version_impl,
        pin_archive: pin_archive_impl,
        register_uid: register_uid_impl,
        registered_uid_version: registered_uid_version_impl,
        registered_uid: registered_uid_impl,
        widget_uid: widget_uid_impl,
        set_widget_override: set_widget_override_impl,
        mod_override_uid: mod_override_uid_impl,
        mod_override_row: mod_override_row_impl,
        host_glyph: host_glyph_impl,
    };

    /// Queues `bytes` to be parsed in place of part `part` of the UI named `name` from the next
    /// time that part is created; `None` takes the file out again.
    pub fn set_override(&self, name: &str, part: u32, bytes: Option<&[u8]>) {
        (self.set_override)(
            name.as_ptr(),
            name.len(),
            part,
            bytes.map_or(RawBytes::NONE, RawBytes::of),
        )
    }

    /// Queues `text` to be shown by message layers that load the event named `event_name`, in
    /// the current language; returns its version, which [`Self::applied_text_version`] reaches
    /// once the text is in the message files.
    pub fn set_text(&self, event_name: &str, text: &str, font_id: Option<u32>) -> u64 {
        (self.set_text)(
            event_name.as_ptr(),
            event_name.len(),
            text.as_ptr(),
            text.len(),
            font_id.map_or(-1, i64::from),
        )
    }

    /// The version of the last text that is in the message files.
    pub fn applied_text_version(&self) -> u64 {
        (self.applied_text_version)()
    }

    /// Keeps the UI archive named `name` loaded in every scene from the next host tick on, so
    /// its textures, messages and UID files resolve; `false` lets it go again.
    pub fn pin_archive(&self, name: &str, pinned: bool) {
        (self.pin_archive)(name.as_ptr(), name.len(), pinned)
    }

    /// Registers `bytes` as the UID named `name` from the next host tick on, for container
    /// layers that embed that name; a name registered before gets the new file. Returns the
    /// file's version, which [`Self::registered_uid_version`] reaches once it is registered.
    pub fn register_uid(&self, name: &str, bytes: &[u8]) -> u64 {
        (self.register_uid)(name.as_ptr(), name.len(), RawBytes::of(bytes))
    }

    /// The version of the last file registered under a name.
    pub fn registered_uid_version(&self) -> u64 {
        (self.registered_uid_version)()
    }

    /// The file registered under the name `name`, as the host registered it.
    pub fn registered_uid(&self, name: &str) -> Option<Vec<u8>> {
        let mut len = (self.registered_uid)(name.as_ptr(), name.len(), null_mut(), 0);
        loop {
            if len == usize::MAX {
                return None;
            }
            let mut bytes = vec![0; len];
            let now = (self.registered_uid)(name.as_ptr(), name.len(), bytes.as_mut_ptr(), len);
            if now == len {
                return Some(bytes);
            }
            len = now;
        }
    }

    /// The widget class file `header` points into, or whose stand-in on screen it points into:
    /// the start of the class's file, which names it, and the class file's bytes.
    pub fn widget_uid(&self, header: *const u8) -> Option<(usize, Vec<u8>)> {
        let mut start = 0;
        let len = (self.widget_uid)(header as usize, null_mut(), 0, &mut start);
        if len == usize::MAX {
            return None;
        }
        let mut bytes = vec![0; len];
        let copied = (self.widget_uid)(header as usize, bytes.as_mut_ptr(), len, &mut start);
        (copied == len).then_some((start, bytes))
    }

    /// Has `bytes` stand in for the widget class file at `start` in the widgets on screen built
    /// from it from the next host tick on; `None` gives them back the class's file.
    pub fn set_widget_override(&self, start: usize, bytes: Option<&[u8]>) {
        (self.set_widget_override)(start, bytes.map_or(RawBytes::NONE, RawBytes::of))
    }

    /// The mod override part `part` of the UI named `ui` parses, if a mod has one: the row's
    /// name, `<mod id>.<ui><part>`, and the file's bytes.
    pub fn mod_override(&self, ui: &str, part: u32) -> Option<(String, Vec<u8>)> {
        let row = copied(|out, capacity| {
            (self.mod_override_row)(ui.as_ptr(), ui.len(), part, out, capacity)
        })?;
        let bytes = copied(|out, capacity| {
            (self.mod_override_uid)(ui.as_ptr(), ui.len(), part, out, capacity)
        })?;
        Some((String::from_utf8(row).ok()?, bytes))
    }

    /// The character the host's own glyph `code` shows, for reading back a text the host drew
    /// with them; `None` for a code that is none.
    pub fn host_glyph(&self, code: u16) -> Option<char> {
        char::from_u32((self.host_glyph)(code))
    }
}

/// What `copy` hands out: it copies into `out` when `capacity` bytes fit and returns the length,
/// `usize::MAX` for nothing; asked again while the length changes.
fn copied(copy: impl Fn(*mut u8, usize) -> usize) -> Option<Vec<u8>> {
    let mut len = copy(null_mut(), 0);
    loop {
        if len == usize::MAX {
            return None;
        }
        let mut bytes = vec![0; len];
        let now = copy(bytes.as_mut_ptr(), len);
        if now == len {
            return Some(bytes);
        }
        len = now;
    }
}

extern "C" fn set_override_impl(name: *const u8, name_len: usize, part: u32, bytes: RawBytes) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return;
        };
        let bytes = unsafe { bytes.read() }.map(<[u8]>::to_vec);
        shared_state().ui.set_override(name, part, bytes);
    }));
}

extern "C" fn set_text_impl(
    name: *const u8,
    name_len: usize,
    text: *const u8,
    text_len: usize,
    font_id: i64,
) -> u64 {
    catch_unwind(AssertUnwindSafe(|| {
        let (Some(name), Some(text)) = (unsafe { arg(name, name_len) }, unsafe {
            arg(text, text_len)
        }) else {
            return 0;
        };
        shared_state()
            .ui
            .set_text(name, text, u32::try_from(font_id).ok())
    }))
    .unwrap_or(0)
}

extern "C" fn applied_text_version_impl() -> u64 {
    catch_unwind(AssertUnwindSafe(|| {
        shared_state().ui.applied_text_version()
    }))
    .unwrap_or(0)
}

extern "C" fn pin_archive_impl(name: *const u8, name_len: usize, pinned: bool) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return;
        };
        shared_state().ui.pin_archive(name, pinned);
    }));
}

extern "C" fn register_uid_impl(name: *const u8, name_len: usize, bytes: RawBytes) -> u64 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return 0;
        };
        let bytes = unsafe { bytes.read() }
            .map(<[u8]>::to_vec)
            .unwrap_or_default();
        shared_state().ui.register_uid(name, bytes)
    }))
    .unwrap_or(0)
}

extern "C" fn registered_uid_version_impl() -> u64 {
    catch_unwind(AssertUnwindSafe(|| {
        shared_state().ui.registered_uid_version()
    }))
    .unwrap_or(0)
}

extern "C" fn registered_uid_impl(
    name: *const u8,
    name_len: usize,
    out: *mut u8,
    capacity: usize,
) -> usize {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return usize::MAX;
        };
        let Some(bytes) = shared_state().ui.registered_uid(name) else {
            return usize::MAX;
        };
        if !out.is_null() && capacity >= bytes.len() {
            unsafe { out.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len()) };
        }
        bytes.len()
    }))
    .unwrap_or(usize::MAX)
}

extern "C" fn widget_uid_impl(
    header: usize,
    out: *mut u8,
    capacity: usize,
    start: *mut usize,
) -> usize {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(widget) = shared_state().ui.widget_uid(header) else {
            return usize::MAX;
        };
        if !start.is_null() && start.is_aligned() {
            unsafe { start.write(widget.start) };
        }
        if !out.is_null() && capacity >= widget.len {
            // SAFETY: the host published the class file's bytes, which stay allocated and unchanged
            // for the life of the process.
            unsafe { out.copy_from_nonoverlapping(widget.start as *const u8, widget.len) };
        }
        widget.len
    }))
    .unwrap_or(usize::MAX)
}

extern "C" fn set_widget_override_impl(start: usize, bytes: RawBytes) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let bytes = unsafe { bytes.read() }.map(<[u8]>::to_vec);
        shared_state().ui.set_widget_override(start, bytes);
    }));
}

/// Copies `bytes` to `out` when `capacity` bytes fit them; their length.
fn copy_to(bytes: &[u8], out: *mut u8, capacity: usize) -> usize {
    if !out.is_null() && capacity >= bytes.len() {
        unsafe { out.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len()) };
    }
    bytes.len()
}

extern "C" fn mod_override_uid_impl(
    name: *const u8,
    name_len: usize,
    part: u32,
    out: *mut u8,
    capacity: usize,
) -> usize {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return usize::MAX;
        };
        shared_state()
            .ui
            .mod_override(name, part)
            .map_or(usize::MAX, |found| copy_to(&found.bytes, out, capacity))
    }))
    .unwrap_or(usize::MAX)
}

extern "C" fn host_glyph_impl(code: u16) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        shared_state()
            .ui
            .host_glyph(code)
            .map_or(u32::MAX, u32::from)
    }))
    .unwrap_or(u32::MAX)
}

extern "C" fn mod_override_row_impl(
    name: *const u8,
    name_len: usize,
    part: u32,
    out: *mut u8,
    capacity: usize,
) -> usize {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return usize::MAX;
        };
        shared_state()
            .ui
            .mod_override(name, part)
            .map_or(usize::MAX, |found| {
                copy_to(found.row.as_bytes(), out, capacity)
            })
    }))
    .unwrap_or(usize::MAX)
}
