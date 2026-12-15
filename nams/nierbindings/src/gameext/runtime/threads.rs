//! Threads of a frame.
//!
//! ```text
//!           ┌ Update ── tasks ── Scene ⇄ Lane ×6 ┐
//! Window ───┤                                    ├── Frame ──┬─────────┬── Present
//!           └ Draw ──────────────────────────────┘           └─ Audio ─┘
//!
//! Init: before the first frame             Loader: grid loader, on its own
//! ```
//!
//! Each token names one box. NAMS hands it to the callbacks that run there, and code that may only
//! run there takes it as an argument.

use std::marker::PhantomData;

mod sealed {
    pub trait Sealed {}
}

macro_rules! token {
    ($(#[$doc:meta])* $name:ident, $safety:literal) => {
        $(#[$doc])*
        pub struct $name<'a>(PhantomData<&'a *const ()>);

        impl $name<'_> {
            /// Calls `f` with the token.
            ///
            /// # Safety
            #[doc = $safety]
            pub unsafe fn with<R>(f: impl for<'a> FnOnce(&mut $name<'a>) -> R) -> R {
                f(&mut $name(PhantomData))
            }
        }
    };
}

token!(
    /// Main loop, pumping the window messages.
    Window,
    "The caller is the main loop pumping the window messages."
);

token!(
    /// Main loop, update job: input, then the tasks. `Draw` runs alongside.
    Update,
    "The caller is the main loop inside the update job, outside any task. No other `Update` or `Scene` token is in use on any thread: an outer one may only exist when it is lent as `&mut` to the call that reaches this `with` and nothing obtained through it is held across that call. Pass the outer token down instead of nesting where the code allows it."
);

token!(
    /// A task thread (scene task among them) outside its parallel phases. `Draw` runs alongside.
    /// Tasks run one at a time, so while this token lives no other task does; it is the only
    /// token that may change UIs, which tasks alone build, re-parse and free.
    /// The scene task runs across 3 OS worker threads (not pinned to one OS thread), so never store
    /// cross-callback or re-entrancy state in `thread_local!`; use atomics or `ArcSwap` instead.
    Scene,
    "The caller is a task thread outside its parallel phases, so no other task runs while the token lives. No other `Update` or `Scene` token is in use on any thread: an outer one may only exist when it is lent as `&mut` to the call that reaches this `with` and nothing obtained through it is held across that call. Pass the outer token down instead of nesting where the code allows it."
);

token!(
    /// A gameplay worker inside a phase the scene task started.
    Lane,
    "The caller is a gameplay worker inside a phase the scene task started."
);

token!(
    /// Render dispatch worker. `Update`, the tasks and the workers run alongside.
    Draw,
    "The caller is the render dispatch worker inside its job."
);

token!(
    /// Main loop after both jobs: effect bank tick, esp gameplay tick, skinning, lights.
    Frame,
    "The caller is the main loop after both jobs and before the sort."
);

token!(
    /// Audio thread: 3D listeners and music. Runs alongside `Frame` after the bank tick.
    Audio,
    "The caller is the audio thread between its wake and its done signal."
);

token!(
    /// Main loop, sorting the render lists and presenting.
    Present,
    "The caller is the main loop during sort and present."
);

token!(
    /// Main loop during startup.
    Init,
    "The caller is the main loop during startup, before the first frame."
);

token!(
    /// Grid loader thread.
    Loader,
    "The caller is the grid loader thread."
);

/// Threads that may play effects.
#[diagnostic::on_unimplemented(
    message = "effects cannot be played in `{Self}`",
    note = "play effects from a scene callback (`&Scene`) or a lane callback (`&Lane`)"
)]
pub trait CanPlay: sealed::Sealed {}

/// Threads that may read and change entities.
#[diagnostic::on_unimplemented(
    message = "entities cannot be read or changed in `{Self}`",
    note = "touch entities from a scene callback (`&Scene`); keep the `EntityHandle` between callbacks"
)]
pub trait CanTouchEntities: sealed::Sealed {}

/// Threads that may read and change the UI works. The UI tick, UI spawning and the UI cleanup
/// are tasks, and tasks run one at a time; the render task only reads, under the list mutex.
#[diagnostic::on_unimplemented(
    message = "UI works cannot be read or changed in `{Self}`",
    note = "touch UI works from a scene callback (`&Scene`)"
)]
pub trait CanTouchUi: sealed::Sealed {}

/// Threads that may read the frame's input. The update job reads the devices and builds the
/// frame's keyboard, mouse and pad state before it runs the tasks, so the tasks and their workers
/// see a finished frame.
#[diagnostic::on_unimplemented(
    message = "the frame's input cannot be read in `{Self}`",
    note = "read input from an update callback (`&Update`), a scene callback (`&Scene`) or a lane callback (`&Lane`)"
)]
pub trait CanReadInput: sealed::Sealed {}

/// Threads that may change the frame's input. The update job and the tasks run one at a time and
/// never alongside the workers, so a change made there is seen whole by every later reader.
#[diagnostic::on_unimplemented(
    message = "the frame's input cannot be changed in `{Self}`",
    note = "change input from an update callback (`&Update`) or a scene callback (`&Scene`)"
)]
pub trait CanWriteInput: sealed::Sealed {}

impl sealed::Sealed for Update<'_> {}
impl sealed::Sealed for Scene<'_> {}
impl sealed::Sealed for Lane<'_> {}
impl CanPlay for Scene<'_> {}
impl CanPlay for Lane<'_> {}
impl CanTouchEntities for Scene<'_> {}
impl CanTouchUi for Scene<'_> {}
impl CanReadInput for Update<'_> {}
impl CanReadInput for Scene<'_> {}
impl CanReadInput for Lane<'_> {}
impl CanWriteInput for Update<'_> {}
impl CanWriteInput for Scene<'_> {}

token!(
    /// A HAP action's own execute or update hook, inside the HAP tick on the scene task. It may do
    /// what `Scene` does except read the HAP system, which is ticking the action.
    ActionTick,
    "The caller is a HAP action's execute or update hook inside the HAP tick, and no `Update` or `Scene` token is in use."
);

/// Threads that may read the HAP system. Only the scene task, outside its parallel phases and
/// outside the HAP tick, changes it, and only with `&mut Scene`.
#[diagnostic::on_unimplemented(
    message = "HAP groups, lists and actions cannot be read in `{Self}`",
    note = "read the HAP system from a scene callback (`&Scene`)"
)]
pub trait CanReadHap: CanTouchEntities {}

token!(
    /// NAMS loading a plugin: one plugin at a time, before the game starts.
    PluginLoad,
    "The caller is NAMS loading a plugin, before the game starts."
);

/// Threads that may register HAP action classes: plugin load, or the scene task with `&mut Scene`.
#[diagnostic::on_unimplemented(
    message = "HAP action classes cannot be registered in `{Self}`",
    note = "register action classes in `on_init` (`&mut PluginLoad`) or from a scene callback (`&mut Scene`)"
)]
pub trait CanRegisterActionClasses: sealed::Sealed {}

impl sealed::Sealed for PluginLoad<'_> {}
impl sealed::Sealed for ActionTick<'_> {}
impl CanReadHap for Scene<'_> {}
impl CanRegisterActionClasses for PluginLoad<'_> {}
impl CanRegisterActionClasses for Scene<'_> {}
impl CanPlay for ActionTick<'_> {}
impl CanTouchEntities for ActionTick<'_> {}
impl CanTouchUi for ActionTick<'_> {}
impl CanReadInput for ActionTick<'_> {}
impl CanWriteInput for ActionTick<'_> {}
