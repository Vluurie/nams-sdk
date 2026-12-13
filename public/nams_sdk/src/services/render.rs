use std::error::Error;
use std::ffi::c_void;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::mem::{ManuallyDrop, MaybeUninit, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, read_unaligned};

use nierbindings::abi::Abi;
use nierbindings::bindings::Hw::Graphics::cGraphicsRenderContext;

use crate::plugin::plugin_name;

/// What the order table tells a command when it runs.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Abi)]
pub struct RenderPassInfo {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// The sort layer the command was submitted to.
    pub bucket: u8,
    /// The `sort_order` the command was registered with.
    pub pass_id: u8,
    /// The `z_order` the command was registered with.
    pub sort_key: u32,
}

impl RenderPassInfo {
    #[doc(hidden)]
    pub const fn new(bucket: u8, pass_id: u8, sort_key: u32) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            bucket,
            pass_id,
            sort_key,
        }
    }

    /// The layer the command runs on: 1 is the main scene.
    pub const fn layer(&self) -> u8 {
        self.bucket
    }

    /// The order-table slot the command runs in.
    pub const fn slot(&self) -> u8 {
        self.pass_id
    }

    /// The order the command was registered with.
    pub const fn order(&self) -> u32 {
        self.sort_key
    }
}

/// Where in a slot the command runs.
#[repr(u8)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Abi)]
pub enum PassPoint {
    /// Before the draws of the slot, right after its begin command.
    BeforeDraws = 0,
    /// After the draws of the slot, right after its end command.
    AfterDraws = 2,
}

/// A stage of the frame. The frame runs the stages in the order they are listed here.
///
/// The stages up to [`Filters`](Self::Filters) draw the 3D scene. A frame that does not draw it
/// runs none of their commands; the commands of [`ToneMap`](Self::ToneMap) and [`Ui`](Self::Ui)
/// run in every frame.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FrameStage {
    /// The depth map of the scene, drawn before anything is shaded.
    DepthPrepass,
    /// The shadow maps of all cascades.
    Shadows,
    /// The shadow resolve and the ambient occlusion built on the depth map.
    Ssao,
    /// The opaque meshes of the scene.
    OpaqueMeshes,
    /// The alpha-blended meshes of the scene.
    AlphaMeshes,
    /// Anti-aliasing and depth of field.
    AntiAliasing,
    /// Bloom and the other screen filters, and the measuring of the scene's brightness.
    Filters,
    /// Tone mapping of the scene into the back buffer.
    ToneMap,
    /// The UI.
    Ui,
}

impl FrameStage {
    const fn before(self) -> (u8, PassPoint) {
        match self {
            Self::DepthPrepass => (0x25, PassPoint::BeforeDraws),
            Self::Shadows => (0x2d, PassPoint::BeforeDraws),
            Self::Ssao => (0x46, PassPoint::BeforeDraws),
            Self::OpaqueMeshes => (0x4c, PassPoint::BeforeDraws),
            Self::AlphaMeshes => (0x55, PassPoint::BeforeDraws),
            Self::AntiAliasing => (0x58, PassPoint::AfterDraws),
            Self::Filters => (0x60, PassPoint::AfterDraws),
            Self::ToneMap => (0x63, PassPoint::AfterDraws),
            Self::Ui => (0x67, PassPoint::AfterDraws),
        }
    }

    const fn after(self) -> (u8, PassPoint) {
        match self {
            Self::DepthPrepass => (0x29, PassPoint::AfterDraws),
            Self::Shadows => (0x46, PassPoint::BeforeDraws),
            Self::Ssao => (0x46, PassPoint::AfterDraws),
            Self::OpaqueMeshes => (0x4f, PassPoint::AfterDraws),
            Self::AlphaMeshes => (0x55, PassPoint::AfterDraws),
            Self::AntiAliasing => (0x59, PassPoint::AfterDraws),
            Self::Filters => (0x61, PassPoint::AfterDraws),
            Self::ToneMap => (0x64, PassPoint::AfterDraws),
            Self::Ui => (0x6b, PassPoint::AfterDraws),
        }
    }
}

/// When in the frame a command runs.
///
/// [`Before`](Self::Before) and [`After`](Self::After) name a [`FrameStage`]. For a moment no
/// stage names, [`Slot`](Self::Slot) takes a slot of the order table directly. Slots run in
/// ascending order; inside a slot a command at [`PassPoint::BeforeDraws`] runs after the slot's
/// own begin work and before its draws, and one at [`PassPoint::AfterDraws`] after its own end
/// work. What the slots of the main scene hold:
///
/// | slots | what runs |
/// |---|---|
/// | 0x04 | the scene targets are cleared |
/// | 0x05..0x10 | the views drawn ahead of the scene, one slot each from 0x06 |
/// | 0x1c..0x20 | the communication screen: its meshes at 0x1d, its alpha meshes at 0x1e |
/// | 0x21, 0x22 | the albedo captures for indirect light |
/// | 0x23..0x29 | [`FrameStage::DepthPrepass`]: meshes at 0x26..0x28 |
/// | 0x2a | occlusion meshes into the depth map |
/// | 0x2b | light culling, at the end |
/// | 0x2c | sign textures |
/// | 0x2d..0x45 | [`FrameStage::Shadows`]: six slots per cascade from 0x2e, casters in the second |
/// | 0x46 | [`FrameStage::Ssao`], at the end |
/// | 0x47, 0x48 | subsurface skin |
/// | 0x49..0x4f | [`FrameStage::OpaqueMeshes`]: light inputs bound at 0x4b, meshes at 0x4c..0x4f |
/// | 0x51 | volumetric light is blurred and added |
/// | 0x52 | velocity meshes |
/// | 0x54 | meshes, then the scene copy and motion blur at the end |
/// | 0x55 | [`FrameStage::AlphaMeshes`] |
/// | 0x58 | meshes, then a scene copy at the end |
/// | 0x59 | [`FrameStage::AntiAliasing`], at the begin |
/// | 0x61 | [`FrameStage::Filters`], at the begin |
/// | 0x64 | [`FrameStage::ToneMap`], at the begin |
/// | 0x68 | cutscene primitives |
/// | 0x69..0x6b | [`FrameStage::Ui`]: the composite into the back buffer at the end of 0x6b |
/// | 0x70 | the frame is finished, at the end |
///
/// A frame leaves out the slots it has no use for, and every command in them with it:
/// 0x05..0x62 when it does not draw the 3D scene, 0x2e..0x45 while shadows are off, 0x2a
/// without ambient occlusion, 0x47 and 0x48 without subsurface skin, 0x52 when neither motion
/// blur nor DLSS needs the velocity, 0x68 outside a cutscene. The points
/// [`Before`](Self::Before) and [`After`](Self::After) resolve to are in slots that run whenever
/// their stage does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassAt {
    /// Right before the stage's draws or work. For the stages that draw meshes
    /// ([`DepthPrepass`](FrameStage::DepthPrepass), [`OpaqueMeshes`](FrameStage::OpaqueMeshes),
    /// [`AlphaMeshes`](FrameStage::AlphaMeshes)) the targets and draw state those meshes use are
    /// bound by then.
    Before(FrameStage),
    /// After everything the stage does.
    After(FrameStage),
    /// At `point` of the slot, which must not be above [`RenderApi::LAST_SLOT`].
    Slot(u8, PassPoint),
}

impl PassAt {
    /// The order-table slot and the point in it this resolves to.
    pub const fn slot(self) -> (u8, PassPoint) {
        match self {
            Self::Before(stage) => stage.before(),
            Self::After(stage) => stage.after(),
            Self::Slot(slot, point) => (slot, point),
        }
    }
}

/// Why a command was not registered.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderPassError {
    /// The slot is above 0x7f, the last slot of the order table.
    SlotOutOfRange,
    /// The order is 0x100000 or more.
    OrderOutOfRange,
    /// The plugin already holds 64 commands.
    TooManyPasses,
}

impl Display for RenderPassError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(match self {
            Self::SlotOutOfRange => "the slot is above 0x7f",
            Self::OrderOutOfRange => "the order is 0x100000 or more",
            Self::TooManyPasses => "the plugin already holds 64 render commands",
        })
    }
}

impl Error for RenderPassError {}

/// A registered command. Dropping it stops the command; commands of the frames already built
/// still run.
#[must_use = "dropping a RenderPass unregisters it; call keep() to leave it registered"]
#[derive(Debug)]
pub struct RenderPass {
    id: u32,
    unregister: extern "C" fn(owner: *const u8, owner_len: usize, id: u32) -> bool,
}

impl RenderPass {
    /// The id NAMS gave the command.
    pub const fn id(&self) -> u32 {
        self.id
    }

    /// Leaves the command registered for as long as the plugin is loaded.
    pub fn keep(self) {
        let _ = ManuallyDrop::new(self);
    }
}

impl Drop for RenderPass {
    fn drop(&mut self) {
        let owner = plugin_name();
        (self.unregister)(owner.as_ptr(), owner.len(), self.id);
    }
}

/// A command in the frame's order table.
pub type RenderPassCallback = extern "C" fn(
    context: *mut cGraphicsRenderContext,
    info: *const RenderPassInfo,
    user: *mut c_void,
);

/// Commands in the frame's order table.
///
/// The frame is a list of commands sorted by slot. Every slot has a begin command, the model
/// draws, and an end command. A plugin registers its own command for a slot and NAMS submits it
/// every frame until the plugin unregisters it. The callback runs on the render thread with the
/// game's render context.
///
/// Commands with the same slot, point and `z_order` run in registration order, after the game's
/// own commands of that slot. Plugins that need a fixed order among themselves use `z_order`.
/// The game restores no state between commands: a command that changes render targets, blend,
/// depth, rasterizer state or shaders puts them back before it returns, and it binds through the
/// game's render context, which caches the bound state and skips a bind it believes is current.
/// A plugin holds at most 64 commands at a time. A panic inside the callback ends the process.
#[repr(C)]
#[derive(Clone, Abi)]
pub struct RenderApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub register_render_pass: extern "C" fn(
        owner: *const u8,
        owner_len: usize,
        sort_order: u8,
        prim_type: u8,
        z_order: u32,
        callback: RenderPassCallback,
        release: extern "C" fn(user: *mut c_void),
        user: *mut c_void,
    ) -> u32,
    #[doc(hidden)]
    pub unregister_render_pass: extern "C" fn(owner: *const u8, owner_len: usize, id: u32) -> bool,
}

extern "C" fn run<F: Fn(&mut cGraphicsRenderContext, &RenderPassInfo)>(
    context: *mut cGraphicsRenderContext,
    info: *const RenderPassInfo,
    user: *mut c_void,
) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if context.is_null() || !context.is_aligned() || info.is_null() || user.is_null() {
            return;
        }
        let reported = unsafe { read_unaligned(info.cast::<u32>()) } as usize;
        if reported < size_of::<u32>() {
            return;
        }
        let mut copy = MaybeUninit::<RenderPassInfo>::zeroed();
        let copy_len = reported.min(size_of::<RenderPassInfo>());
        let info = unsafe {
            copy_nonoverlapping(info.cast::<u8>(), copy.as_mut_ptr().cast::<u8>(), copy_len);
            copy.assume_init()
        };
        let callback = unsafe { &*user.cast::<F>() };
        let context = unsafe { &mut *context };
        callback(context, &info);
    }));
}

extern "C" fn release<F>(user: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user.is_null() {
            return;
        }
        drop(unsafe { Box::from_raw(user.cast::<F>()) });
    }));
}

impl RenderApi {
    /// The last slot of the order table.
    pub const LAST_SLOT: u8 = 0x7f;
    /// Every order is below this.
    pub const ORDER_LIMIT: u32 = 0x10_0000;
    /// How many commands one plugin can hold at a time.
    pub const MAX_PASSES: usize = 64;

    /// Runs `callback` every frame at `at` until the returned [`RenderPass`] is dropped.
    ///
    /// ```no_run
    /// use nams_sdk::services::{FrameStage, PassAt, RenderPass, RenderPassInfo, host_services};
    /// use nierbindings::bindings::Hw::Graphics::cGraphicsRenderContext;
    ///
    /// fn init() -> Option<RenderPass> {
    ///     host_services()
    ///         .render
    ///         .add_pass(
    ///             PassAt::After(FrameStage::OpaqueMeshes),
    ///             |context: &mut cGraphicsRenderContext, info: &RenderPassInfo| {
    ///                 // on the render thread, after the opaque meshes and before the alpha meshes
    ///             },
    ///         )
    ///         .ok()
    /// }
    /// ```
    pub fn add_pass<F: Fn(&mut cGraphicsRenderContext, &RenderPassInfo) + Send + Sync + 'static>(
        &self,
        at: PassAt,
        callback: F,
    ) -> Result<RenderPass, RenderPassError> {
        self.add_pass_ordered(at, 0, callback)
    }

    /// [`add_pass`](Self::add_pass) with an order: of the commands at the same `at`, the one
    /// with the lower `order` runs first, and commands with the same order run in the order they
    /// were added.
    pub fn add_pass_ordered<
        F: Fn(&mut cGraphicsRenderContext, &RenderPassInfo) + Send + Sync + 'static,
    >(
        &self,
        at: PassAt,
        order: u32,
        callback: F,
    ) -> Result<RenderPass, RenderPassError> {
        let (slot, point) = at.slot();
        if slot > Self::LAST_SLOT {
            return Err(RenderPassError::SlotOutOfRange);
        }
        if order >= Self::ORDER_LIMIT {
            return Err(RenderPassError::OrderOutOfRange);
        }
        match self.register_render_pass(slot, point, order, callback) {
            0 => Err(RenderPassError::TooManyPasses),
            id => Ok(RenderPass {
                id,
                unregister: self.unregister_render_pass,
            }),
        }
    }

    /// The raw form of [`add_pass_ordered`](Self::add_pass_ordered): returns the id to
    /// unregister the command with, or 0 when the slot `sort_order` or `z_order` is out of range
    /// or the plugin already holds 64 commands.
    pub fn register_render_pass<
        F: Fn(&mut cGraphicsRenderContext, &RenderPassInfo) + Send + Sync + 'static,
    >(
        &self,
        sort_order: u8,
        point: PassPoint,
        z_order: u32,
        callback: F,
    ) -> u32 {
        let owner = plugin_name();
        let user = Box::into_raw(Box::new(callback)).cast::<c_void>();
        let id = (self.register_render_pass)(
            owner.as_ptr(),
            owner.len(),
            sort_order,
            point as u8,
            z_order,
            run::<F>,
            release::<F>,
            user,
        );
        if id == 0 {
            release::<F>(user);
        }
        id
    }

    /// Stops submitting the command `id`. Commands of the frames already built still run.
    /// `false` when `id` is not a command this plugin holds.
    pub fn unregister_render_pass(&self, id: u32) -> bool {
        let owner = plugin_name();
        (self.unregister_render_pass)(owner.as_ptr(), owner.len(), id)
    }
}
