mod options;
mod startup;

pub use options::InitOptions;
#[doc(hidden)]
pub use startup::register_plugin;

pub(crate) use startup::{init_plugin_logging, plugin_name, plugin_startup, try_registration};

/// Declares the plugin: its name, its state and the callbacks it registers.
///
/// ```ignore
/// use nams_sdk::{OnUpdateResult, plugin_config};
/// use nierbindings::gameext::threads::{PluginLoad, Scene};
///
/// plugin_config!(env!("CARGO_PKG_NAME"), |options| {
///     options.set_on_init(init);
///     options.set_pre_update(update);
/// });
///
/// fn init(_load: &mut PluginLoad) {}
///
/// fn update(scene: &mut Scene) -> OnUpdateResult {
///     OnUpdateResult::Normal
/// }
/// ```
///
/// With a state type, `plugin_config!(name, MyState, |options| ..)` adds
/// `get_plugin_state() -> &'static MyState` to the crate root. `MyState` implements
/// `Default`, `Send` and `Sync`. Callbacks can run on several threads at once and re-enter the
/// plugin, and a lock held across such a re-entry never opens again, so change the state
/// through atomics or [`ArcSwap`](crate::arc_swap::ArcSwap) instead of a lock.
///
/// ```ignore
/// use std::sync::atomic::{AtomicU32, Ordering};
///
/// use nams_sdk::{OnUpdateResult, plugin_config};
/// use nierbindings::gameext::threads::Scene;
///
/// #[derive(Default)]
/// struct State {
///     frames: AtomicU32,
/// }
///
/// plugin_config!(env!("CARGO_PKG_NAME"), State, |options| {
///     options.set_pre_update(update);
/// });
///
/// fn update(_scene: &mut Scene) -> OnUpdateResult {
///     get_plugin_state().frames.fetch_add(1, Ordering::Relaxed);
///     OnUpdateResult::Normal
/// }
/// ```
#[macro_export]
macro_rules! plugin_config {
    (@register $name:expr, $handler:expr) => {
        $crate::ctor::declarative::ctor!(
            #[ctor(unsafe, anonymous)]
            fn register_plugin() {
                $crate::plugin::register_plugin($name, env!("CARGO_PKG_VERSION"), $handler);
            }
        );
    };

    ($name:expr, $state:ty, $handler:expr) => {
        $crate::plugin_config!(@register $name, $handler);

        static PLUGIN_STATE: ::std::sync::LazyLock<$state> =
            ::std::sync::LazyLock::new(::core::default::Default::default);

        /// The plugin state, shared by every callback.
        pub fn get_plugin_state() -> &'static $state {
            &PLUGIN_STATE
        }
    };

    ($name:expr, $handler:expr) => {
        $crate::plugin_config!($name, (), $handler);
    };
}
