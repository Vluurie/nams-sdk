# `nams_sdk`

_Generated from the comments in the source._

## `nams_sdk::prelude`

Source: [prelude.rs](../../../nams_sdk/src/prelude.rs)

| Item | What it does |
| --- | --- |
| `pub use nams_sdk::abi::ModInfo` | Re-exported from `nams_sdk::abi`. |
| `pub use nams_sdk::abi::graphics_backend` | Re-exported from `nams_sdk::abi`. |
| `pub use nams_sdk::abi::is_mod_loaded` | Re-exported from `nams_sdk::abi`. |
| `pub use nams_sdk::abi::is_plugin_loaded` | Re-exported from `nams_sdk::abi`. |
| `pub use nams_sdk::abi::mod_info` | Re-exported from `nams_sdk::abi`. |
| `pub use nams_sdk::abi::nams_version` | Re-exported from `nams_sdk::abi`. |
| `pub use nams_sdk::events::BackBufferView` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::CameraMode` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::CameraTickConfig` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::CanDamageEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::CharacterInput` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::CharacterInputResult` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::CharacterKind` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::D3d11Frame` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::D3d12Frame` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::DamageEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::DeathEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::EnemyDamageEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ExpModifyEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::FileEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::FootstepEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::FootstepFoot` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::FootstepKind` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::GraphicsBackend` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::HitEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ItemAcquireEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ItemAcquireResult` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ItemAcquireSource` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::MoneyChangeEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::MoneyChangeSource` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::OnUpdateResult` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::PlayerDamageEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ShaderCreate` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ShaderCreateEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ShaderOverrideError` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ShaderStage` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ShopCanTransactEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ShopMode` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ShopTransactionEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::ShopTransactionResult` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::events::WndprocEvent` | Re-exported from `nams_sdk::events`. |
| `pub use nams_sdk::plugin::InitOptions` | Re-exported from `nams_sdk::plugin`. |
| `pub use nams_sdk::plugin_config` | Re-exported from `nams_sdk`. |
| `pub use nams_sdk::rng::choose` | Re-exported from `nams_sdk::rng`. |
| `pub use nams_sdk::rng::next_rng` | Re-exported from `nams_sdk::rng`. |
| `pub use nams_sdk::rng::random_index` | Re-exported from `nams_sdk::rng`. |
| `pub use nams_sdk::rng::random_range` | Re-exported from `nams_sdk::rng`. |
| `pub use nams_sdk::rng::random_unit` | Re-exported from `nams_sdk::rng`. |
| `pub use nams_sdk::services::signals` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::AnimationStateEvent` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::CustomPlayerState` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::SaveProfileError` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::SignalEnvelope` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::SignalHandle` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::SignalTopic` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::StateAction` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::StateOverride` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::StateTransition` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::TransitionAction` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::fps_manager` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::host_services` | Re-exported from `nams_sdk::services`. |
| `pub use nams_sdk::services::time_manager` | Re-exported from `nams_sdk::services`. |
| `pub use nierbindings::gameext::input::GamepadInput` | Re-exported from `nierbindings::gameext::input`. |
| `pub use nierbindings::gameext::input::KeyboardInput` | Re-exported from `nierbindings::gameext::input`. |
| `pub use nierbindings::gameext::input::MouseInput` | Re-exported from `nierbindings::gameext::input`. |
| `pub use nierbindings::gameext::threads::Lane` | Re-exported from `nierbindings::gameext::threads`. |
| `pub use nierbindings::gameext::threads::PluginLoad` | Re-exported from `nierbindings::gameext::threads`. |
| `pub use nierbindings::gameext::threads::Present` | Re-exported from `nierbindings::gameext::threads`. |
| `pub use nierbindings::gameext::threads::Scene` | Re-exported from `nierbindings::gameext::threads`. |
| `pub use nierbindings::gameext::threads::Update` | Re-exported from `nierbindings::gameext::threads`. |

## `nams_sdk::rng`

Shared 32-bit LCG random helpers backed by an atomic state word (`Acquire`/`AcqRel`) synchronized on the active update tick.

Source: [rng.rs](../../../nams_sdk/src/rng.rs)

| Item | What it does |
| --- | --- |
| `fn next_rng() -> u32` | Advances the shared 32-bit LCG state word via atomic compare-and-swap (`Acquire`/`AcqRel`), synchronized on the active update tick, and returns the new state. |
| `fn random_unit() -> f32` | A random number in `0.0..1.0`. |
| `fn random_range(min: f32, max: f32) -> f32` | A random number in `min..max`. |
| `fn random_index(len: usize) -> Option<usize>` | A random index into something `len` long, `None` when it is empty. |
| `fn choose<T>(items: &[T]) -> Option<&T>` | A random item of `items`, `None` when it is empty. |
