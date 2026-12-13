use std::cell::Cell;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::{offset_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};

use super::handle::UiMut;
use crate::abi::Abi;
use crate::bindings::UI::UIGroupMask;

/// A UI you draw and drive yourself.
///
/// Your struct holds the data, [`Widget::layout`] gives the parts, [`Widget::tick`] runs every
/// frame and pushes the data into the parts. Show it with [`UiApi::show`]; the handle you get
/// back lets you change the data from anywhere and close the UI again.
///
/// ```ignore
/// struct Gauge {
///     fill: f32,
/// }
///
/// impl Widget for Gauge {
///     fn name(&self) -> &str {
///         "battery_gauge"
///     }
///
///     fn layout(&self) -> Vec<u8> {
///         let mut b = UidBuilder::new();
///         let root = b.add_container(-1, 0.0);
///         // b.add_image(root, ..);
///         b.build()
///     }
///
///     fn tick(&mut self, ui: &mut UiMut<'_>) -> Tick {
///         if let Some(mut bar) = ui.part_by_layer_id_mut(2) {
///             bar.set_scale(self.fill, 1.0);
///         }
///         Tick::Keep
///     }
/// }
///
/// let gauge = host_services().ui.show(Gauge { fill: 0.5 }).unwrap();
/// gauge.update(|g| g.fill = 0.3);
/// gauge.close();
/// ```
pub trait Widget: Send + 'static {
    /// Shown in logs and the UI editor.
    fn name(&self) -> &str;

    /// The parts of this UI, built with `UidBuilder`. Read once when the widget is shown.
    fn layout(&self) -> Vec<u8>;

    /// Draw order among UIs in the same bucket; higher is on top.
    fn z_order(&self) -> i32 {
        100
    }

    /// Draw order between groups of UIs; a higher bucket is on top of every lower one.
    fn render_bucket(&self) -> u32 {
        0
    }

    /// The UI groups the widget draws in. While a group is on, as during hacking, only UIs in an
    /// active group draw; with no groups the widget draws only while every group is off.
    fn render_groups(&self) -> UIGroupMask {
        // SAFETY: zero is the mask of no group.
        unsafe { UIGroupMask::from_repr(0) }
    }

    /// Called once when the parts exist, before the first [`Widget::tick`]. Set texts, textures
    /// and start animations here. Return `false` to be called again next frame instead.
    fn load(&mut self, ui: &mut UiMut<'_>) -> bool {
        let _ = ui;
        true
    }

    /// Called every frame. Return [`Tick::Close`] to close the UI; the widget is dropped
    /// afterwards. A panic in here closes the UI too.
    ///
    /// A widget is dropped only once the UI's parts are destroyed or the UI is freed, so a
    /// texture a part points at may be released from `Drop`, as long as frames already queued
    /// are let finish with it.
    fn tick(&mut self, ui: &mut UiMut<'_>) -> Tick;
}

/// What a widget asks for after its tick.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tick {
    Keep,
    Close,
}

/// The UI was closed; the change did not run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closed;

/// Your access to a widget after [`UiApi::show`]. Copy it freely.
pub struct Handle<W> {
    api: &'static UiApi,
    instance_id: u32,
    _widget: PhantomData<fn() -> W>,
}

impl<W> Clone for Handle<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for Handle<W> {}

impl<W: Widget> Handle<W> {
    /// Changes the widget's data. `f` runs right before the widget's next tick, on the same
    /// thread as the tick; a panic in `f` closes the UI.
    pub fn update<F: FnOnce(&mut W) + Send + 'static>(&self, f: F) -> Result<(), Closed> {
        let context = Box::into_raw(Box::new(f)).cast::<c_void>();
        let queued = (self.api.update)(
            self.instance_id,
            context,
            run_update::<W, F>,
            drop_update::<F>,
        );
        if queued {
            return Ok(());
        }
        // SAFETY: the host did not take the box.
        drop(unsafe { Box::from_raw(context.cast::<F>()) });
        Err(Closed)
    }

    /// Whether the UI is still on screen.
    pub fn is_open(&self) -> bool {
        (self.api.is_open)(self.instance_id)
    }

    /// Closes the UI and drops the widget.
    pub fn close(&self) {
        (self.api.close)(self.instance_id);
    }
}

/// Custom UIs built from [`Widget`]s, as the host offers them.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct UiApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub register_class: extern "C" fn(desc: *const UiClassDesc) -> u32,
    #[doc(hidden)]
    pub show:
        extern "C" fn(class_id: u32, state: *mut c_void, vtable: *const UiWidgetVTable) -> u32,
    #[doc(hidden)]
    pub update: extern "C" fn(
        instance_id: u32,
        context: *mut c_void,
        run: extern "C" fn(context: *mut c_void, state: *mut c_void) -> u32,
        drop: extern "C" fn(context: *mut c_void),
    ) -> bool,
    #[doc(hidden)]
    pub is_open: extern "C" fn(instance_id: u32) -> bool,
    #[doc(hidden)]
    pub close: extern "C" fn(instance_id: u32),
}

impl UiApi {
    /// Shows `widget` from the next frame on. `None` when the host could not take it.
    pub fn show<W: Widget>(&'static self, widget: W) -> Option<Handle<W>> {
        let name = widget.name().to_owned();
        let layout = widget.layout();
        let desc = UiClassDesc {
            size: size_of::<UiClassDesc>() as u32,
            z_order: widget.z_order(),
            render_bucket: widget.render_bucket(),
            name: name.as_ptr(),
            name_len: name.len(),
            layout: layout.as_ptr(),
            layout_len: layout.len(),
            render_groups: u32::from(widget.render_groups()),
            _reserved: 0,
        };
        let class_id = (self.register_class)(&desc);
        if class_id == 0 {
            return None;
        }
        let state = Box::into_raw(Box::new(widget)).cast::<c_void>();
        let instance_id = (self.show)(class_id, state, &VTableFor::<W>::TABLE);
        if instance_id == 0 {
            // SAFETY: the host did not take the box.
            drop(unsafe { Box::from_raw(state.cast::<W>()) });
            return None;
        }
        Some(Handle {
            api: self,
            instance_id,
            _widget: PhantomData,
        })
    }
}

/// A widget class as it crosses to the host; the host answers the same id for the same class.
#[doc(hidden)]
#[repr(C)]
#[derive(Abi)]
pub struct UiClassDesc {
    pub size: u32,
    pub z_order: i32,
    pub render_bucket: u32,
    pub name: *const u8,
    pub name_len: usize,
    pub layout: *const u8,
    pub layout_len: usize,
    pub render_groups: u32,
    pub _reserved: u32,
}

impl UiClassDesc {
    pub const FIRST_SIZE: usize = offset_of!(UiClassDesc, _reserved) + size_of::<u32>();
}

/// A widget's behaviour as the host calls it. `ui` is a `*mut UiMut`, valid for the call only.
#[doc(hidden)]
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct UiWidgetVTable {
    pub size: u32,
    /// 0 loaded, 1 again next frame, 2 close.
    pub load: Option<extern "C" fn(state: *mut c_void, ui: *mut c_void) -> u32>,
    /// 0 keep, 1 close.
    pub tick: Option<extern "C" fn(state: *mut c_void, ui: *mut c_void) -> u32>,
    pub drop: Option<extern "C" fn(state: *mut c_void)>,
}

impl UiWidgetVTable {
    pub const FIRST_SIZE: usize = offset_of!(UiWidgetVTable, drop) + size_of::<usize>();
}

struct VTableFor<W>(PhantomData<W>);

impl<W: Widget> VTableFor<W> {
    const TABLE: UiWidgetVTable = UiWidgetVTable {
        size: size_of::<UiWidgetVTable>() as u32,
        load: Some(load_widget::<W>),
        tick: Some(tick_widget::<W>),
        drop: Some(drop_widget::<W>),
    };
}

thread_local! {
    static CATCHING_PANIC: Cell<u32> = const { Cell::new(0) };
}

struct CatchGuard;

impl CatchGuard {
    fn enter() -> Self {
        CATCHING_PANIC.with(|depth| depth.set(depth.get().saturating_add(1)));
        Self
    }
}

impl Drop for CatchGuard {
    fn drop(&mut self) {
        CATCHING_PANIC.with(|depth| depth.set(depth.get().saturating_sub(1)));
    }
}

/// Whether the current thread is inside a widget `catch_unwind` boundary.
#[doc(hidden)]
pub fn is_catching_panic() -> bool {
    CATCHING_PANIC.with(|depth| depth.get() > 0)
}

fn catch_widget<R>(f: impl FnOnce() -> R) -> std::thread::Result<R> {
    let _guard = CatchGuard::enter();
    catch_unwind(AssertUnwindSafe(f))
}

extern "C" fn load_widget<W: Widget>(state: *mut c_void, ui: *mut c_void) -> u32 {
    if state.is_null() || ui.is_null() {
        return 2;
    }
    // SAFETY: the host passes the box `show` handed over and a view valid for the call.
    let (widget, ui) = unsafe { (&mut *state.cast::<W>(), &mut *ui.cast::<UiMut<'_>>()) };
    match catch_widget(|| widget.load(ui)) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(_) => 2,
    }
}

extern "C" fn tick_widget<W: Widget>(state: *mut c_void, ui: *mut c_void) -> u32 {
    if state.is_null() || ui.is_null() {
        return 1;
    }
    // SAFETY: see `load_widget`.
    let (widget, ui) = unsafe { (&mut *state.cast::<W>(), &mut *ui.cast::<UiMut<'_>>()) };
    match catch_widget(|| widget.tick(ui)) {
        Ok(Tick::Keep) => 0,
        Ok(Tick::Close) | Err(_) => 1,
    }
}

extern "C" fn drop_widget<W: Widget>(state: *mut c_void) {
    if state.is_null() {
        return;
    }
    // SAFETY: the host gives the box back exactly once.
    let widget = unsafe { Box::from_raw(state.cast::<W>()) };
    let _ = catch_widget(|| drop(widget));
}

extern "C" fn run_update<W: Widget, F: FnOnce(&mut W)>(
    context: *mut c_void,
    state: *mut c_void,
) -> u32 {
    if context.is_null() {
        return 1;
    }
    // SAFETY: `context` is the box `update` handed over, given back exactly once.
    let f = unsafe { Box::from_raw(context.cast::<F>()) };
    if state.is_null() {
        let _ = catch_widget(|| drop(f));
        return 1;
    }
    // SAFETY: `state` is the widget's box.
    let widget = unsafe { &mut *state.cast::<W>() };
    match catch_widget(|| f(widget)) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

extern "C" fn drop_update<F>(context: *mut c_void) {
    if context.is_null() {
        return;
    }
    // SAFETY: the host gives the box back exactly once.
    let f = unsafe { Box::from_raw(context.cast::<F>()) };
    let _ = catch_widget(|| drop(f));
}
