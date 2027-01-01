# `nierbindings::gameext::textures`

_Generated from the comments in the source._

## `nierbindings::gameext::textures::texture_dds_dump`

Full-resolution readback of a loaded texture into an injection-ready `.dds` byte stream: native format, every mip and array slice, DX10 header.

Source: [texture_dds_dump.rs](../../../../nams/nierbindings/src/gameext/textures/texture_dds_dump.rs)

| Item | What it does |
| --- | --- |
| `fn texture_to_dds(device: &ID3D11Device, context: &ID3D11DeviceContext, texture: &ID3D11Texture2D) -> Result<Vec<u8>, String>` | Copies `texture` back from the GPU into `.dds` file bytes with a DX10 header, every array slice with all its mips in the texture's own DXGI format; stalls until the copy is done, and fails for multisampled textures and for formats other than BC1 to BC7, 32-bit RGBA/BGRA and single-channel 8-bit. |

## `nierbindings::gameext::textures::texture_dds_encode`

Source: [texture_dds_encode.rs](../../../../nams/nierbindings/src/gameext/textures/texture_dds_encode.rs)

| Item | What it does |
| --- | --- |
| `struct Description` |  |
| `fn layout(width: u32, height: u32, format: u32) -> Result<(u32, u32), String>` | The row pitch in bytes and the row count of one `width` x `height` image in DXGI `format`, rows of 4x4 blocks for BC formats; an error for an unsupported format, a zero side or a side above 16384. |
| `fn encode(description: Description, subresources: &[Vec<u8>]) -> Result<Vec<u8>, String>` | Builds `.dds` file bytes with a DX10 header from `subresources`, all mips of the first array slice first; an error when the mip or slice counts are invalid, a cube is not square or not a multiple of 6 slices, or a subresource is not exactly its tightly packed size. |

## `nierbindings::gameext::textures::texture_hash`

Special K texture checksum: the crc32c over a texture's top mip that texture injection keys replacement files by. Must stay bit-identical to the injection hasher, otherwise a hash reported here would name a file the injection never looks for.

Source: [texture_hash.rs](../../../../nams/nierbindings/src/gameext/textures/texture_hash.rs)

| Item | What it does |
| --- | --- |
| `fn special_k_bytes(data: &[u8], width: u32, height: u32, row_pitch: u32, format: u32) -> Option<u32>` | The Special K checksum of the mip held in `data`, the same value `special_k` computes from a pointer; `None` when `data` is shorter than the mip or a size overflows. |
| `unsafe fn special_k(data: *const c_void, width: u32, height: u32, row_pitch: u32, format: u32) -> u32` | Checksum of the mip at `data`. `row_pitch` is the mapped pitch, which is padded for a staging copy, so the rows are walked one at a time whenever it differs from the packed stride. Safety: `data` must be readable for the full mip described by the other arguments. |

## `nierbindings::gameext::textures::texture_preview`

Small RGBA preview of a loaded texture.

Source: [texture_preview.rs](../../../../nams/nierbindings/src/gameext/textures/texture_preview.rs)

| Item | What it does |
| --- | --- |
| `type PreviewDone` |  |
| `type DdsDone` |  |
| `struct TextureDescription` |  |
| `struct TextureSource` |  |
| `fn TextureSource::new(description: TextureDescription, identity: usize, reader: impl FnOnce(u32, PreviewDone) + Send + 'static, exporter: impl FnOnce(DdsDone) + Send + 'static) -> Self` | A source for a texture of `description`: `Self::queue` hands its target size and callback to `reader`, `Self::queue_dds` its callback to `exporter`. |
| `fn TextureSource::queue(self, target: u32, done: impl FnOnce(Option<TexturePreview>) + Send + 'static)` | Starts the preview read of this source with `target` and `done`; a Direct3D 11 source reads on the render thread the smallest mip whose longest side is still at least `target` pixels (else the top mip) and calls `done` there, with `None` for an unsupported format or a failed read. |
| `fn TextureSource::queue_dds(self, done: impl FnOnce(Result<Vec<u8>, String>) + Send + 'static)` | Starts the `.dds` export of this source; `done` gets the file bytes or the error text, and a Direct3D 11 source exports on the render thread through `texture_to_dds`. |
| `fn TextureSource::d3d11(texture: ID3D11Texture2D) -> Self` | A source over a Direct3D 11 texture whose previews and exports run on the render thread; its identity is the texture's interface address. |
| `fn cTexture::preview_source(&self) -> Option<TextureSource>` | A preview source for this texture: over its Direct3D 11 texture when it has one, otherwise what the active host backend returns for its views; `None` when neither gives one. |
| `fn cTextureResourceManager::preview_source_by_id(id: u32) -> Option<TextureSource>` | The preview source of the texture registered under `id`; `None` while the texture manager is not running, for id 0, or when nothing is registered under `id`. |
| `struct TexturePreview` | Decoded preview, ready to be handed to a UI as raw pixels. |
| `fn is_supported(format: u32) -> bool` | Whether a preview can be produced for this DXGI format. |
| `enum HdrDecodeMode` | How to decode HDR swap-chain formats in `decode_bytes_hdr` and `full_hdr`. |
| `fn decode_bytes_hdr(data: &[u8], row_pitch: u32, width: u32, height: u32, format: u32, mode: HdrDecodeMode) -> Option<TexturePreview>` | Decodes one mip with explicit HDR transfer handling while leaving `decode_bytes` unchanged. |
| `fn decode_bytes(data: &[u8], row_pitch: u32, width: u32, height: u32, format: u32) -> Option<TexturePreview>` | Decodes one mip held in `data`, rows `row_pitch` bytes apart, into tightly packed RGBA; `None` for a zero side or one above 16384, a format other than BC1, BC2, BC3, 8-bit RGBA/BGRA, R10G10B10A2, RGBA16F, R8 or A8, a pitch below the row size, or too little data. |
| `fn preview(device: &ID3D11Device, context: &ID3D11DeviceContext, texture: &ID3D11Texture2D, target: u32) -> Option<TexturePreview>` | A preview of `texture` no larger than roughly `target` pixels on its longest side. |
| `fn TexturePreview::queue(texture: ID3D11Texture2D, target: u32, done: impl FnOnce(Option<Self>) + Send + 'static)` | Queues a `preview` of `texture` on the render queue, from any thread; `done` gets it on the render thread once it is read back. |
| `fn full_hdr(device: &ID3D11Device, context: &ID3D11DeviceContext, texture: &ID3D11Texture2D, mode: HdrDecodeMode) -> Option<TexturePreview>` | The whole top mip at full resolution, decoded according to `mode`. |
| `fn full(device: &ID3D11Device, context: &ID3D11DeviceContext, texture: &ID3D11Texture2D) -> Option<TexturePreview>` | The whole top mip at full resolution. |

## `nierbindings::gameext::textures::texture_source`

Which file a loaded texture came from.

Source: [texture_source.rs](../../../../nams/nierbindings/src/gameext/textures/texture_source.rs)

| Item | What it does |
| --- | --- |
| `struct TextureSource` | Where a texture is stored on disk. |
| `fn spawn_files(behavior: &Behavior) -> Vec<String>` | Names of every sub file in the archives an object was spawned from. |
| `fn texture_source(behavior: &Behavior, texture_id: u32) -> Option<TextureSource>` | The bank and position `texture_id` is stored at, searching the archives `behavior` was spawned from. `None` when the object carries no archive or no bank claims the id. |
