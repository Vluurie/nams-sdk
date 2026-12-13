# `nams_sdk::events`

_Generated from the comments in the source._

## `nams_sdk::events`

### `camera.rs`

Source: [camera.rs](../../../nams_sdk/src/events/camera.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `enum CameraMode` | Which camera runs. |
| `struct CameraTickConfig` | Returned by the camera-tick callback. |
| `const fn CameraTickConfig::new(camera_mode: CameraMode, freecam_mode: u32, freecam_dev_mode: bool) -> Self` | A camera-tick result: `camera_mode` picks the gameplay or the free camera, `freecam_mode` the free camera's sub-mode (`0` camera, `2` with the modes menu), and `freecam_dev_mode` keeps the debug camera flag `DBG_CAMERA_MODE` set while it is returned. |
| `const fn CameraTickConfig::camera_mode(&self) -> CameraMode` | The camera this config runs; a raw value other than 1 reads as `CameraMode::Gameplay`. |

### `character_input.rs`

Source: [character_input.rs](../../../nams_sdk/src/events/character_input.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `enum CharacterKind` | What kind of character a character-input callback is about. |
| `struct CharacterInput` | A character whose input is about to be processed this frame. |
| `struct CharacterInputResult` | Which input of a character is skipped this frame, returned by the character-input callback. Combine with `\|`. |
| `const fn CharacterInputResult::contains(self, other: Self) -> bool` | Whether every flag of `other` is set. |

### `damage.rs`

Source: [damage.rs](../../../nams_sdk/src/events/damage.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `struct DamageEvent` | Health an object lost or kept after a damage request went through its own damage function. Delivered on the main thread at the start of the next frame, before that frame's updates. |

### `death.rs`

Source: [death.rs](../../../nams_sdk/src/events/death.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `struct DeathEvent` | An object stopped being alive: it had health last frame and has none now. Delivered once per object, on the main thread at the start of a frame, before that frame's updates. |

### `enemy_damage.rs`

Source: [enemy_damage.rs](../../../nams_sdk/src/events/enemy_damage.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `struct EnemyDamageEvent` | Damage about to be applied to an enemy, handed to `set_on_enemy_damage`. |
| `fn EnemyDamageEvent::enemy(&self) -> &EmBase` | The enemy taking damage. |

### `file.rs`

Source: [file.rs](../../../nams_sdk/src/events/file.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `struct FileEvent` | A file of the file manager, lent to the file callbacks and valid only during that call. |
| `fn FileEvent::path(&self) -> Cow<'_, str>` | The path the file was requested with, in lower case. |
| `fn FileEvent::handle(&self) -> FileHandle` | The handle of the file's entry in the file manager, the one the `FileHandle` lookups take. |
| `fn FileEvent::file_type(&self) -> FileLoadType` | The load type the file's entry records (`FILE_TYPE_CORE`, `FILE_TYPE_STAGE`, `FILE_TYPE_OBJECT`, …). |
| `fn FileEvent::bytes(&self) -> &[u8]` | The file's bytes; empty for a file that was not found. |

### `footstep.rs`

Source: [footstep.rs](../../../nams_sdk/src/events/footstep.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `enum FootstepFoot` | Which foot a footstep was made with. |
| `enum FootstepKind` | What kind of footstep it was. |
| `struct FootstepEvent` | A step a playable character's motion made on the ground: one entry per step key its clip crossed, plus one per landing. Collected while the characters update and delivered at the start of the next frame, before that frame's updates. The floor it reports is the one the character stood on before the update that made the step. |
| `fn FootstepEvent::foot(&self) -> FootstepFoot` | Which foot made the step. |
| `fn FootstepEvent::kind(&self) -> FootstepKind` | What kind of step it was. |
| `fn FootstepEvent::surface(&self) -> Option<FloorSurface>` | Surface of the floor the character stood on, `None` without a floor. |
| `fn FootstepEvent::foot_position(&self) -> Option<[f32; 3]>` | World position of the foot, or of the character for a landing; `None` when the foot's bone was not found. |

### `hit.rs`

Source: [hit.rs](../../../nams_sdk/src/events/hit.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `struct HitEvent` | A hit an object took: one entry of the hits its damage extension collected during a frame, before the object decided what the hit does to it. Delivered on the main thread at the start of the next frame, before that frame's updates. |

### `player_damage.rs`

Source: [player_damage.rs](../../../nams_sdk/src/events/player_damage.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `struct PlayerDamageEvent` | Damage about to be applied to a player (`Pl0000`), handed to `set_on_player_damage`. |
| `fn PlayerDamageEvent::player(&self) -> &Pl0000` | The player taking damage. |

### `present.rs`

Source: [present.rs](../../../nams_sdk/src/events/present.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `enum GraphicsBackend` | Active graphics backend NAMS is presenting through. |
| `struct PresentFrame` | Raw presentation frame table passed across the C ABI for both D3D11 and D3D12. |
| `struct D3d11Frame` | Borrowed D3D11 objects for the active presented frame. |
| `struct D3d12Frame` | Borrowed D3D12 objects for the active presented frame. |
| `struct BackBufferView` | The back buffer and device handles of the frame being presented (D3D11 or D3D12). Lent to `set_on_after_present_draw` and `TaskApi::add_render_task` on the render thread and valid only during that call. |
| `fn BackBufferView::backend(&self) -> GraphicsBackend` | Which graphics backend owns this frame. |
| `fn BackBufferView::width(&self) -> u32` | Back buffer width in pixels. |
| `fn BackBufferView::height(&self) -> u32` | Back buffer height in pixels. |
| `fn BackBufferView::texture(&self) -> Option<&ID3D11Texture2D>` | The D3D11 back buffer texture, or `None` when running on D3D12. |
| `fn BackBufferView::d3d11(&self) -> Option<D3d11Frame<'_>>` | Borrowed D3D11 device, context, and back buffer texture, or `None` on D3D12. |
| `fn BackBufferView::d3d12(&self) -> Option<D3d12Frame<'_>>` | Borrowed D3D12 device, command queue, and back buffer resource, or `None` on D3D11. |
| `fn BackBufferView::read_rgba(&self) -> Option<TexturePreview>` | The whole frame as tightly packed RGBA, read back from the GPU on either D3D11 or D3D12; `None` when the back buffer cannot be read back. The read stalls the device, so call it only for a frame you need. |

### `shader.rs`

Source: [shader.rs](../../../nams_sdk/src/events/shader.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `enum ShaderStage` | Pipeline stage of a shader handed to `InitOptions::set_on_shader_create`. |
| `enum ShaderOverrideError` | Reason `ShaderCreate::override_bytecode` rejected replacement bytecode. |
| `struct ShaderCreateEvent` | Raw shader creation payload passed across the C ABI. |
| `struct ShaderCreate` | Shader bytecode about to be created on D3D11 or D3D12, lent to `InitOptions::set_on_shader_create` and valid only during that call. |
| `fn ShaderCreate::stage(&self) -> ShaderStage` | Pipeline stage of this shader. |
| `fn ShaderCreate::backend(&self) -> GraphicsBackend` | Active graphics backend creating this shader. |
| `fn ShaderCreate::name(&self) -> Option<&str>` | Shader name without extension when known (library and blit shaders), or `None`. |
| `fn ShaderCreate::bytecode(&self) -> &[u8]` | Bytecode handed to this callback (reflects an earlier plugin's override if any). |
| `fn ShaderCreate::source_bytecode(&self) -> &[u8]` | Initial bytecode before any plugin override. |
| `fn ShaderCreate::checksum(&self) -> Option<[u8; 16]>` | DXBC header checksum (`bytes[4..20]`) of `bytecode`, when valid DXBC. |
| `fn ShaderCreate::source_checksum(&self) -> Option<[u8; 16]>` | DXBC header checksum (`bytes[4..20]`) of `source_bytecode`. |
| `fn ShaderCreate::is_overridden(&self) -> bool` | Whether this shader has already been replaced by an earlier plugin or this callback. |
| `fn ShaderCreate::override_bytecode(&mut self, bytecode: &[u8]) -> Result<(), ShaderOverrideError>` | Validates and copies replacement bytecode into NAMS. Returns an error and leaves the shader unchanged if validation fails. |

### `update.rs`

Source: [update.rs](../../../nams_sdk/src/events/update.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `enum OnUpdateResult` | What happens with the frame, returned by the pre-update callback. |

### `wndproc.rs`

Source: [wndproc.rs](../../../nams_sdk/src/events/wndproc.rs) (re-exported from `nams_sdk::events`)

| Item | What it does |
| --- | --- |
| `struct WndprocEvent` | A window message, handed to the message callback before it is handled. |
| `const fn WndprocEvent::new(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> Self` | A message event with these values, its `size` set to this struct's size and not prevented. |
| `fn WndprocEvent::prevent_default(&mut self, result: isize)` | Swallows the message; the window procedure returns `result` instead of handling it. |
| `fn WndprocEvent::prevented(&self) -> Option<isize>` | The result set with `prevent_default`, if any. |
