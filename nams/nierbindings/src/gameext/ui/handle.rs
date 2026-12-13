//! Handles to UIs.
//!
//! A UI (`UIAppWorkBase`) is created by id, parked, moved into the live list and freed by tasks,
//! so a pointer to one cannot be kept. A handle names a UI by its address together with its id
//! and part index, and resolves only on a thread that may touch UIs: it is looked up in the live
//! list and the parked list under their mutexes, and a UI that is gone, or whose slot holds
//! another UI, resolves to nothing. What comes back is a view that lives as long as the token
//! borrow; a reference it hands into UI memory lives only as long as the view is borrowed. A
//! write view needs the `Scene` token exclusively, so two of them cannot exist at once. A part handle adds the part's index and
//! layer id, and the chain of container parts, each with its layer id, whose linked controllers
//! lead to it.

use std::{
    marker::PhantomData,
    ptr::{NonNull, addr_eq},
};

use crate::{
    abi::Abi,
    bindings::UI::{
        Layer::{UILayerFlags, cUILayerLocator},
        UIAppWorkBase, UIDHeader, UIWorkList, cUICtrlImpl, cUIParts,
    },
    game_globals,
    gameext::threads::{CanTouchUi, Scene},
    rtti::ClassOf,
};

use super::core::{LayerType, UILayerDowncast, with_current_list, with_pending_list};

/// Containers a part can be nested in.
pub const MAX_DEPTH: usize = 3;
/// The transform unit a part's world matrix is kept in.
const WORLD_UNIT: usize = 1;

/// Names a UI across frames.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Abi)]
pub struct UIHandle {
    addr: usize,
    ui_id: u32,
    part_index: u32,
}

impl UIHandle {
    pub(crate) fn new(work: &UIAppWorkBase) -> Self {
        Self {
            addr: work as *const UIAppWorkBase as usize,
            ui_id: work.get_ui_id(),
            part_index: work.get_part_index(),
        }
    }

    /// The id the UI was created with: the resource registry index of the archive its UID file is loaded from, `u32::MAX` for a UI that loads none.
    pub const fn ui_id(&self) -> u32 {
        self.ui_id
    }

    /// The part index of the UI's UID file, the `<part_index:04x>` in `<name><part_index:04x>.uid`.
    pub const fn part_index(&self) -> u32 {
        self.part_index
    }

    /// The handle as plain numbers: the UI's address, id and part index.
    pub const fn raw(&self) -> (usize, u32, u32) {
        (self.addr, self.ui_id, self.part_index)
    }

    /// A handle from plain numbers; one that names no live UI resolves to nothing.
    pub const fn from_raw(addr: usize, ui_id: u32, part_index: u32) -> Self {
        Self {
            addr,
            ui_id,
            part_index,
        }
    }

    fn matches(&self, work: *mut UIAppWorkBase) -> bool {
        work as usize == self.addr
            && unsafe { work.as_ref() }.is_some_and(|work| {
                work.get_ui_id() == self.ui_id && work.get_part_index() == self.part_index
            })
    }

    fn find_in(&self, entries: &[*mut UIAppWorkBase]) -> Option<NonNull<UIAppWorkBase>> {
        entries
            .iter()
            .copied()
            .find(|&work| self.matches(work))
            .and_then(NonNull::new)
    }

    pub(super) fn resolve_live(&self, ui: &impl CanTouchUi) -> Option<NonNull<UIAppWorkBase>> {
        with_current_list(ui, |list| self.find_in(list.entries()))
    }

    fn resolve(&self, ui: &impl CanTouchUi) -> Option<NonNull<UIAppWorkBase>> {
        self.resolve_live(ui)
            .or_else(|| with_pending_list(ui, |list| self.find_in(list.entries())))
    }

    /// The handle of the UI at `ptr` while it is live or parked; `ptr` may point at a class built
    /// on `UIAppWorkBase`, which starts with it. Any other address finds nothing.
    pub fn find<T>(ui: &impl CanTouchUi, ptr: *const T) -> Option<Self> {
        let find = |list: &UIWorkList| list.works().find(|work| addr_eq(*work, ptr)).map(Self::new);
        with_current_list(ui, find).or_else(|| with_pending_list(ui, find))
    }

    /// Whether the UI is live or parked.
    pub fn is_alive(&self, ui: &impl CanTouchUi) -> bool {
        self.resolve(ui).is_some()
    }

    /// A read view of the UI while it is live or parked.
    pub fn get<'t>(&self, ui: &'t impl CanTouchUi) -> Option<UiRef<'t>> {
        self.resolve(ui).map(|ptr| UiRef {
            ptr,
            handle: *self,
            _token: PhantomData,
        })
    }

    /// A write view of the UI while it is live; a parked UI is still being built.
    pub fn get_mut<'t>(&self, scene: &'t mut Scene<'_>) -> Option<UiMut<'t>> {
        self.resolve_live(scene).map(|ptr| UiMut {
            inner: UiRef {
                ptr,
                handle: *self,
                _token: PhantomData,
            },
        })
    }
}

impl UIAppWorkBase {
    /// A read view of a UI reached through another UI's view, such as one it embeds.
    pub fn view(&self) -> UiRef<'_> {
        UiRef {
            ptr: NonNull::from(self),
            handle: UIHandle::new(self),
            _token: PhantomData,
        }
    }

    /// A write view of a UI reached through another UI's write view, such as one it embeds.
    pub fn view_mut(&mut self) -> UiMut<'_> {
        let handle = UIHandle::new(self);
        UiMut {
            inner: UiRef {
                ptr: NonNull::from(self),
                handle,
                _token: PhantomData,
            },
        }
    }
}

/// A container part between a UI and a part: its index and the layer id it had.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Container {
    index: u32,
    layer_id: u32,
}

/// The container parts leading to a part, outermost first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Path {
    containers: [Container; MAX_DEPTH],
    depth: u8,
}

impl Path {
    const ROOT: Self = Self {
        containers: [Container {
            index: 0,
            layer_id: 0,
        }; MAX_DEPTH],
        depth: 0,
    };

    fn containers(&self) -> &[Container] {
        &self.containers[..self.depth as usize]
    }

    fn push(mut self, container: Container) -> Option<Self> {
        let slot = self.containers.get_mut(self.depth as usize)?;
        *slot = container;
        self.depth += 1;
        Some(self)
    }
}

/// Names a part of a UI across frames; minted from a [`PartRef`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UIPartHandle {
    ui: UIHandle,
    path: Path,
    index: u32,
    layer_id: u32,
}

impl UIPartHandle {
    /// The handle of the UI the part belongs to.
    pub const fn ui(&self) -> UIHandle {
        self.ui
    }

    /// The indices of the container parts whose linked controllers lead to this part,
    /// outermost first.
    pub fn containers(&self) -> impl Iterator<Item = u32> + '_ {
        self.path
            .containers()
            .iter()
            .map(|container| container.index)
    }

    /// The index of the part in the controller its containers lead to.
    pub const fn index(&self) -> u32 {
        self.index
    }

    /// The layer id the part had when the handle was made; the handle resolves only while the part at its index still has it.
    pub const fn layer_id(&self) -> u32 {
        self.layer_id
    }

    /// The container parts between the UI and this part as `(index, layer id)`, outermost first.
    pub fn container_path(&self) -> Vec<(u32, u32)> {
        self.path
            .containers()
            .iter()
            .map(|container| (container.index, container.layer_id))
            .collect()
    }

    /// A handle from plain numbers; `None` past [`MAX_DEPTH`] containers. One that names no
    /// reachable part resolves to nothing.
    pub fn from_raw(
        ui: UIHandle,
        containers: &[(u32, u32)],
        index: u32,
        layer_id: u32,
    ) -> Option<Self> {
        let mut path = Path::ROOT;
        for &(index, layer_id) in containers {
            path = path.push(Container { index, layer_id })?;
        }
        Some(Self {
            ui,
            path,
            index,
            layer_id,
        })
    }

    fn resolve(
        &self,
        work: NonNull<UIAppWorkBase>,
    ) -> Option<(NonNull<cUICtrlImpl>, NonNull<cUIParts>)> {
        let mut ctrl = unsafe { ctrl_of(work) }?;
        for container in self.path.containers() {
            let part = unsafe { part_of(ctrl, container.index, container.layer_id) }?;
            ctrl = unsafe { linked_ctrl_of(part) }?;
        }
        let part = unsafe { part_of(ctrl, self.index, self.layer_id) }?;
        Some((ctrl, part))
    }

    /// Whether the part is reachable: its UI is alive, its controllers are parsed and every
    /// container part above it still has the layer id it had.
    pub fn is_alive(&self, ui: &impl CanTouchUi) -> bool {
        self.ui
            .resolve(ui)
            .is_some_and(|work| self.resolve(work).is_some())
    }

    /// A read view of the part while it is reachable.
    pub fn get<'t>(&self, ui: &'t impl CanTouchUi) -> Option<PartRef<'t>> {
        let (ctrl, ptr) = self.resolve(self.ui.resolve(ui)?)?;
        Some(PartRef {
            ptr,
            ctrl,
            handle: *self,
            _token: PhantomData,
        })
    }

    /// A write view of the part while its UI is live.
    pub fn get_mut<'t>(&self, scene: &'t mut Scene<'_>) -> Option<PartMut<'t>> {
        let (ctrl, ptr) = self.resolve(self.ui.resolve_live(scene)?)?;
        Some(PartMut {
            inner: PartRef {
                ptr,
                ctrl,
                handle: *self,
                _token: PhantomData,
            },
        })
    }
}

/// A UI, readable while the token is borrowed.
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct UiRef<'t> {
    ptr: NonNull<UIAppWorkBase>,
    handle: UIHandle,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> UiRef<'t> {
    pub(super) fn work(&self) -> &UIAppWorkBase {
        unsafe { self.ptr.as_ref() }
    }

    pub(super) fn ctrl(&self) -> Option<NonNull<cUICtrlImpl>> {
        unsafe { ctrl_of(self.ptr) }
    }

    /// The handle naming this UI across frames.
    pub const fn handle(&self) -> UIHandle {
        self.handle
    }

    /// The id the UI was created with: the resource registry index of the archive its UID file is loaded from, `u32::MAX` for a UI that loads none.
    pub const fn ui_id(&self) -> u32 {
        self.handle.ui_id
    }

    /// The part index of the UI's UID file, the `<part_index:04x>` in `<name><part_index:04x>.uid`.
    pub const fn part_index(&self) -> u32 {
        self.handle.part_index
    }

    /// Whether the UI has finished loading and its cleanup has not started; only then does the UI tick call its update.
    pub fn is_active(&self) -> bool {
        self.work().is_active()
    }

    /// Whether the UI draws this frame: it is active, the drawn groups are all groups or share
    /// one with it, it is enabled, and its controller has parsed its parts.
    pub fn is_drawn(&self) -> bool {
        let work = self.work();
        let groups = *game_globals().g_UIRenderGroupMask;
        work.is_active()
            && work.isEnabled.get()
            && (groups.is_empty() || (groups & work.renderGroupMask).any())
            && self.is_parsed()
    }

    /// The UI file name, `{name}{part_index:04x}.uid`.
    pub fn name(&self) -> Option<String> {
        self.work().get_ui_name()
    }

    /// The name of the UI archive the UI was created from, as the resource registry names it.
    pub fn archive_name(&self) -> Option<String> {
        self.work().get_ui_base_name()
    }

    /// The name of the UI's class, such as `UICoreMenuItemBg`, found by its vtable; `<unknown>` for a vtable the class table does not list.
    pub fn class_name(&self) -> &'static str {
        self.work().class_name()
    }

    /// Whether the controller has parsed its parts.
    pub fn is_parsed(&self) -> bool {
        self.ctrl().is_some()
    }

    /// The number of parts of the UI's controller, 0 until it is parsed.
    pub fn parts_count(&self) -> u32 {
        self.ctrl().map_or(0, parts_count)
    }

    /// The part at `index` of the UI's controller.
    pub fn part(&self, index: u32) -> Option<PartRef<'t>> {
        PartRef::new(self.handle, self.ctrl()?, Path::ROOT, index)
    }

    /// The parts of the UI's controller in index order, none until it is parsed.
    pub fn parts(self) -> impl Iterator<Item = PartRef<'t>> {
        (0..self.parts_count()).filter_map(move |index| self.part(index))
    }

    /// Every texture hash the UI and its embedded UIs use, sorted, each once.
    pub fn texture_hashes(&self) -> Vec<u32> {
        let mut hashes = Vec::new();
        for part in self.parts() {
            part.collect_texture_hashes(&mut hashes);
        }
        hashes.sort_unstable();
        hashes.dedup();
        hashes
    }
}

/// A UI, writable while the `Scene` token is borrowed exclusively.
#[repr(C)]
#[derive(Abi)]
pub struct UiMut<'t> {
    inner: UiRef<'t>,
}

impl UiMut<'_> {
    pub(super) fn work_mut(&mut self) -> &mut UIAppWorkBase {
        unsafe { self.inner.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> UiRef<'_> {
        self.inner
    }

    /// The part at `index` of the UI's controller, writable.
    pub fn part_mut(&mut self, index: u32) -> Option<PartMut<'_>> {
        self.inner.part(index).map(|inner| PartMut { inner })
    }
}

/// A part, readable while the token is borrowed.
#[derive(Clone, Copy)]
pub struct PartRef<'t> {
    ptr: NonNull<cUIParts>,
    ctrl: NonNull<cUICtrlImpl>,
    handle: UIPartHandle,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> PartRef<'t> {
    fn new(ui: UIHandle, ctrl: NonNull<cUICtrlImpl>, path: Path, index: u32) -> Option<Self> {
        let ptr = unsafe { part_at(ctrl, index) }?;
        let layer_id = unsafe { ptr.as_ref() }.layerId;
        Some(Self {
            ptr,
            ctrl,
            handle: UIPartHandle {
                ui,
                path,
                index,
                layer_id,
            },
            _token: PhantomData,
        })
    }

    pub(super) fn part(&self) -> &cUIParts {
        unsafe { self.ptr.as_ref() }
    }

    fn sibling(&self, index: u32) -> Option<PartRef<'t>> {
        PartRef::new(self.handle.ui, self.ctrl, self.handle.path, index)
    }

    /// A handle naming this part across frames.
    pub const fn handle(&self) -> UIPartHandle {
        self.handle
    }

    /// The part's index in its controller.
    pub const fn index(&self) -> u32 {
        self.handle.index
    }

    /// The id the id table of the part's UID file gives it, 0 when the table lists it under none.
    pub const fn layer_id(&self) -> u32 {
        self.handle.layer_id
    }

    /// The kind of layer the part draws, from the tag its layer was created with.
    pub fn layer_type(&self) -> LayerType {
        self.part().get_layer_type()
    }

    /// Whether the part's own visible flag is set; drawing skips a part without it together with every part below it.
    pub fn is_visible(&self) -> bool {
        self.part().is_visible()
    }

    /// Whether the part draws in its controller: it and every part above it are visible, since
    /// drawing skips a hidden part together with all parts below it. A parent chain longer than
    /// the part count is a cycle and draws nothing.
    pub fn is_drawn(&self) -> bool {
        let limit = parts_count(self.ctrl);
        let mut steps = 0;
        let mut current = Some(*self);
        while let Some(part) = current {
            steps += 1;
            if steps > limit || !part.is_visible() {
                return false;
            }
            current = part.parent();
        }
        true
    }

    /// The extra offset (x, y, z) each transform update adds to the part's translation on top of the layout and runtime translations.
    pub fn position(&self) -> (f32, f32, f32) {
        self.part().get_position()
    }

    pub fn size(&self) -> (f32, f32) {
        self.part().get_size()
    }

    /// The texture hash an image or nine-grid part's layer holds, taken from its UID file when the part is created; `None` for other parts.
    pub fn texture_hash(&self) -> Option<u32> {
        self.part().get_texture_hash()
    }

    /// The sprite id an image or nine-grid part's layer holds, taken from its UID file when the part is created; `None` for other parts.
    pub fn sprite_id(&self) -> Option<u32> {
        self.part().get_sprite_id()
    }

    /// The parent part inside the same controller.
    pub fn parent(&self) -> Option<PartRef<'t>> {
        self.sibling(u32::try_from(self.part().parentIndex).ok()?)
    }

    /// Nesting depth below the controller's root parts; a parent chain longer than the part
    /// count is a cycle and counts as depth 0.
    pub fn depth(&self) -> u32 {
        let limit = parts_count(self.ctrl);
        let mut depth = 0;
        let mut current = self.parent();
        while let Some(part) = current {
            depth += 1;
            if depth > limit {
                return 0;
            }
            current = part.parent();
        }
        depth
    }

    /// Children inside the same controller; a sibling chain longer than the part count is a
    /// cycle and counts as none.
    pub fn children(self) -> impl Iterator<Item = PartRef<'t>> {
        let limit = parts_count(self.ctrl) as usize;
        std::iter::successors(self.at(self.part().firstChild), |part| {
            part.at(part.part().nextSibling)
        })
        .take(limit)
    }

    /// The part of this controller at `ptr`, found through the index it records for itself.
    fn at(&self, ptr: *const cUIParts) -> Option<PartRef<'t>> {
        let index = u32::try_from(unsafe { ptr.as_ref() }?.entryIndex).ok()?;
        let part = self.sibling(index)?;
        (part.ptr.as_ptr().cast_const() == ptr).then_some(part)
    }

    /// The number of parts [`Self::children`] yields.
    pub fn children_count(&self) -> usize {
        self.children().count()
    }

    /// The UID name a container part embeds, without extension.
    pub fn loc_uid_name(&self) -> Option<String> {
        self.part().get_loc_uid_name().map(str::to_owned)
    }

    /// The part index of the UID file `<name><part_index:04x>.uid` a container part embeds, `None` for other parts.
    pub fn loc_part_index(&self) -> Option<u32> {
        self.part().get_loc_part_index()
    }

    /// The UID file a container part embeds, with the language suffix.
    pub fn loc_uid_filename(&self) -> Option<String> {
        self.part().get_loc_uid_filename()
    }

    fn linked_ctrl(&self) -> Option<NonNull<cUICtrlImpl>> {
        unsafe { linked_ctrl_of(self.ptr) }
    }

    /// Parts of the controller a container part links, when it is parsed.
    pub fn embedded_parts_count(&self) -> u32 {
        self.linked_ctrl().map_or(0, parts_count)
    }

    /// The part at `index` of the controller a container part links; `None` past
    /// [`MAX_DEPTH`] containers.
    pub fn embedded_part(&self, index: u32) -> Option<PartRef<'t>> {
        let path = self.handle.path.push(Container {
            index: self.handle.index,
            layer_id: self.handle.layer_id,
        })?;
        PartRef::new(self.handle.ui, self.linked_ctrl()?, path, index)
    }

    /// The parts of the controller a container part links, in index order; none for other parts, an unparsed controller or past [`MAX_DEPTH`] containers.
    pub fn embedded_parts(self) -> impl Iterator<Item = PartRef<'t>> {
        (0..self.embedded_parts_count()).filter_map(move |index| self.embedded_part(index))
    }

    fn collect_texture_hashes(&self, hashes: &mut Vec<u32>) {
        hashes.extend(self.texture_hash());
        for part in self.embedded_parts() {
            part.collect_texture_hashes(hashes);
        }
    }

    /// The UID file the part was parsed from and samples its tracks from; null for a part not
    /// parsed from one.
    pub fn uid_header(&self) -> *const UIDHeader {
        self.part().uidHeader
    }

    /// The index of the layer entry in that UID file the part was parsed from.
    pub fn entry_index(&self) -> Option<u32> {
        u32::try_from(self.part().entryIndex).ok()
    }

    /// Where the part's local x and y axes and its origin land in UI space, as the last transform
    /// update left them: the x and y rows of the 2D part of its world matrix, and its world
    /// position.
    pub fn world_axes(&self) -> ([[f32; 2]; 2], [f32; 2]) {
        let world = &self.part().transform_unit_arr_2[WORLD_UNIT].transform;
        (
            [[world.x.x, world.x.y], [world.y.x, world.y.y]],
            [world.w.x, world.w.y],
        )
    }

    /// The x and y rows of the 2D part of the matrix the part's local transform is taken into:
    /// its parent part's world matrix, or its controller's for a root part, with the parent's
    /// rotation or scale left out where the part ignores them.
    pub fn parent_axes(&self) -> [[f32; 2]; 2] {
        let parent = match self.parent() {
            Some(parent) => parent.world_axes().0,
            None => {
                let world = &unsafe { self.ctrl.as_ref() }.transform_unit.transform;
                [[world.x.x, world.x.y], [world.y.x, world.y.y]]
            }
        };
        let part = self.part();
        let rotation = !part.has_layer_flag(UILayerFlags::IgnoreParentRotation);
        let scale = !part.has_layer_flag(UILayerFlags::IgnoreParentScale);
        if rotation && scale {
            return parent;
        }
        let [x, y] = parent;
        let angle = if rotation { x[1].atan2(x[0]) } else { 0.0 };
        let (scale_x, scale_y) = if scale {
            (x[0].hypot(x[1]), y[0].hypot(y[1]))
        } else {
            (1.0, 1.0)
        };
        let (sin, cos) = angle.sin_cos();
        [
            [scale_x * cos, scale_x * sin],
            [-scale_y * sin, scale_y * cos],
        ]
    }
}

/// A part, writable while the `Scene` token is borrowed exclusively.
pub struct PartMut<'t> {
    inner: PartRef<'t>,
}

impl PartMut<'_> {
    pub(super) fn part_mut(&mut self) -> &mut cUIParts {
        unsafe { self.inner.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> PartRef<'_> {
        self.inner
    }

    /// Sets or clears the part's own visible flag; drawing skips a part without it together with every part below it.
    pub fn set_visible(&mut self, visible: bool) {
        self.part_mut().set_visible(visible);
    }

    /// The part's layer as `T` when the part's tag names `T`.
    pub fn layer_mut<T: UILayerDowncast>(&mut self) -> Option<&mut T> {
        self.part_mut().layer_as_mut::<T>()
    }

    /// Sets the extra offset each transform update adds to the part's translation on top of the layout and runtime translations.
    pub fn set_position(&mut self, x: f32, y: f32, z: f32) {
        self.part_mut().set_position(x, y, z);
    }

    /// Gives `layer` as sort layer to this part, every part below it, and every part of the parsed controllers that container parts among them link.
    pub fn set_sort_layer_recursive(&mut self, layer: u8) {
        self.part_mut().set_sort_layer_recursive(layer);
    }

    /// The part at `index` of the controller a container part links, writable.
    pub fn embedded_part_mut(&mut self, index: u32) -> Option<PartMut<'_>> {
        self.inner
            .embedded_part(index)
            .map(|inner| PartMut { inner })
    }
}

// SAFETY of the lookups below: `work` came out of a UI list under its mutex, and the token proves
// a task thread. UIs, their controllers and parked UIs are built, re-parsed and freed by tasks
// only, and tasks run one at a time, so nothing changes what they read while the token lives.
// The render task reads the live list under the same mutex and the works without one, also while
// the UI tasks themselves write them; a write view changes nothing the render
// task does not already see change mid-frame.

unsafe fn ctrl_of(work: NonNull<UIAppWorkBase>) -> Option<NonNull<cUICtrlImpl>> {
    let ctrl = NonNull::new(unsafe { (*work.as_ptr()).base.controller._impl })?;
    unsafe { ctrl.as_ref() }.is_setup_done().then_some(ctrl)
}

fn parts_count(ctrl: NonNull<cUICtrlImpl>) -> u32 {
    u32::try_from(unsafe { ctrl.as_ref() }.parts().len()).unwrap_or(0)
}

/// The part at `index`, taken from the controller's own part pointer rather than through a
/// shared slice, so a write view may write through it.
unsafe fn part_at(ctrl: NonNull<cUICtrlImpl>, index: u32) -> Option<NonNull<cUIParts>> {
    if index >= parts_count(ctrl) {
        return None;
    }
    let base = unsafe { (*ctrl.as_ptr()).partsArray };
    NonNull::new(unsafe { base.add(usize::try_from(index).ok()?) })
}

unsafe fn part_of(
    ctrl: NonNull<cUICtrlImpl>,
    index: u32,
    layer_id: u32,
) -> Option<NonNull<cUIParts>> {
    let part = unsafe { part_at(ctrl, index) }?;
    (unsafe { part.as_ref() }.layerId == layer_id).then_some(part)
}

unsafe fn linked_ctrl_of(part: NonNull<cUIParts>) -> Option<NonNull<cUICtrlImpl>> {
    let loc = unsafe { part.as_ref() }.layer_as::<cUILayerLocator>()?;
    let ctrl = NonNull::new(loc._impl)?;
    unsafe { ctrl.as_ref() }.is_setup_done().then_some(ctrl)
}
