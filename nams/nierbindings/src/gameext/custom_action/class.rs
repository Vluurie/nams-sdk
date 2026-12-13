use std::ffi::CStr;
use std::mem::size_of;
use std::ops::DerefMut;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{NonNull, null_mut, write_bytes};
use std::slice::from_raw_parts;
use std::str::from_utf8;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

use crate::bindings::Hw::cHeapInfo;
use crate::bindings::hap::hapArea::HapActionNode;
use crate::bindings::hap::{Action, Hap, State, VTHapAction};
use crate::bindings::lib::Archive;
use crate::game_globals;
use crate::gameext::custom_class::{ClassVTable, Storage};
use crate::gameext::scenestate::crc32_bytes;

use super::addresses::MAX_VTABLE_QWORDS;
use super::base::ActionBase;
use super::create_mixin::CreateMixin;
use super::field::ParseError;
use super::tick::Tick;

pub struct CustomActionSlots {
    pub(crate) vtable: ClassVTable<MAX_VTABLE_QWORDS>,
    pub(crate) node: Storage<HapActionNode>,
    pub(crate) mixin: Storage<CreateMixin>,
    parse_error: AtomicPtr<u8>,
    parse_error_len: AtomicUsize,
}

impl CustomActionSlots {
    /// Empty slots: no vtable, node or create mixin yet, not registered and no parse error recorded.
    pub const fn new() -> Self {
        Self {
            vtable: ClassVTable::new(),
            node: Storage::new(),
            mixin: Storage::new(),
            parse_error: AtomicPtr::new(null_mut()),
            parse_error_len: AtomicUsize::new(0),
        }
    }

    pub(crate) fn vtable_ptr(&self) -> *mut VTHapAction {
        self.vtable.get()
    }

    pub(crate) fn mark_registered(&self) {
        self.vtable.mark_registered();
    }

    pub(crate) fn is_registered(&self) -> bool {
        self.vtable.is_registered()
    }

    /// Actions are parsed by one task at a time, so the two halves are never written at once.
    pub(crate) fn set_parse_error(&self, field: Option<&'static str>) {
        let (ptr, len) = field.map_or((null_mut(), 0), |f| (f.as_ptr().cast_mut(), f.len()));
        self.parse_error_len.store(len, Ordering::Relaxed);
        self.parse_error.store(ptr, Ordering::Release);
    }

    pub(crate) fn parse_error(&self) -> Option<&'static str> {
        let ptr = self.parse_error.load(Ordering::Acquire);
        if ptr.is_null() {
            return None;
        }
        let len = self.parse_error_len.load(Ordering::Relaxed);
        from_utf8(unsafe { from_raw_parts(ptr, len) }).ok()
    }
}

impl Default for CustomActionSlots {
    fn default() -> Self {
        Self::new()
    }
}

/// The type id of an action named `name`: its CRC32. The game's own action type ids are small
/// counter values, so an id below `0x10000` is refused at compile time; rename the action.
pub const fn type_id_of(name: &CStr) -> u32 {
    let id = crc32_bytes(name.to_bytes());
    assert!(
        id >= 0x1_0000,
        "the CRC32 of this action name falls into the range of the game's own type ids; rename the action"
    );
    id
}

/// What `#[derive(CustomAction)]` generates: where the base and the fields are, how they are
/// built, read, shown and dropped.
///
/// # Safety
///
/// Only the derive implements it. The struct is `#[repr(C)]` with the base as its first field,
/// `init_fields` initialises every other field, and `drop_fields` drops exactly those.
pub unsafe trait ActionLayout: Sized + 'static {
    type Base: ActionBase;

    const NAME: &'static CStr;
    const TYPE_ID: u32;

    fn slots() -> &'static CustomActionSlots;

    /// Writes every field but the base, after the base was constructed in place.
    ///
    /// # Safety
    ///
    /// `this` points to the action with its base constructed and the other fields uninitialised.
    unsafe fn init_fields(this: *mut Self);

    fn parse_fields(&mut self, archive: &mut Archive) -> Result<(), ParseError>;

    /// Drops every field but the base.
    ///
    /// # Safety
    ///
    /// `this` points to an initialised action whose fields are not used again.
    unsafe fn drop_fields(this: *mut Self);
}

/// A HAP action of ours. Derive the layout with `#[derive(CustomAction)]` and implement the
/// hooks that need more than the base does; each hook runs after the base's own handler.
pub trait CustomAction: ActionLayout + DerefMut<Target = Action> {
    /// Runs once the action and its fields are built, before the package is read into it.
    fn on_create(&mut self) {}

    /// Runs once the base and the fields are read, before the action joins its HAP. `false`
    /// fails the parse, and the action is freed.
    fn on_parsed(&mut self) -> bool {
        true
    }

    fn on_execute(&mut self, _tick: &mut Tick<'_, '_>) {}

    fn update(&mut self, _tick: &mut Tick<'_, '_>) {}

    fn force_check_update(&mut self, _tick: &mut Tick<'_, '_>) {}

    fn on_reset(&mut self, _state: &mut State) {}

    fn on_clear(&mut self) {}

    fn on_enable(&mut self) {}

    fn on_disable(&mut self) {}

    fn on_suspend(&mut self, _suspend: bool) {}

    /// This action, when `action` is one of ours: its vtable is the copy `register` built.
    fn instance(action: &mut Action) -> Option<&mut Self> {
        if !Self::slots().vtable.owns(action.vt) {
            return None;
        }
        unsafe { (action as *mut Action).cast::<Self>().as_mut() }
    }
}

/// The field whose read failed when an action of type `A` was last parsed, by XML name.
pub fn last_parse_error<A: CustomAction>() -> Option<&'static str> {
    A::slots().parse_error()
}

pub(crate) unsafe extern "C" fn new_by_parse<A: CustomAction>(
    hap: *mut Hap,
    archive: *mut Archive,
) -> *mut Action {
    unsafe {
        let (Some(hap), Some(archive)) = (hap.as_mut(), archive.as_mut()) else {
            return null_mut();
        };
        if !A::slots().is_registered() {
            return null_mut();
        }
        let vtable = A::slots().vtable_ptr();

        let Some(block) = cHeapInfo::alloc_uninit::<A>(NonNull::from(&mut *game_globals().g_HapHeap))
        else {
            return null_mut();
        };
        let this = block.as_ptr().cast::<A>();
        write_bytes(this.cast::<u8>(), 0, size_of::<A>());
        (*this.cast::<A::Base>()).construct();
        if catch_unwind(AssertUnwindSafe(|| A::init_fields(this))).is_err() {
            ((*base_vtable::<A>()).vFree)(this.cast::<Action>(), 0);
            cHeapInfo::free(this);
            return null_mut();
        }

        let action = &mut *this;
        action.vt = vtable;
        action.hap = hap;
        let raw = this.cast::<Action>();
        let ok = catch_unwind(AssertUnwindSafe(|| {
            action.on_create();
            ((*vtable).parse)(raw, archive) && hap.add_action(&mut *this)
        }))
        .unwrap_or(false);
        if ok {
            return raw;
        }

        ((*vtable).vFree)(raw, 0);
        cHeapInfo::free(this);
        null_mut()
    }
}

pub(crate) fn base_vtable<A: CustomAction>() -> *const VTHapAction {
    A::Base::vtable_address() as *const VTHapAction
}
