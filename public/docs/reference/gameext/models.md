# `nierbindings::gameext::models`

_Generated from the comments in the source._

## `nierbindings::gameext::models::lod`

Levels of detail.

Source: [lod.rs](../../../../nams/nierbindings/src/gameext/models/lod.rs)

| Item | What it does |
| --- | --- |
| `struct LodEntry` | One LOD of a model, with the state of both switches. |
| `fn lod_entries(info: &mut cMesh2Info) -> Vec<LodEntry>` | Every LOD this model has, with the state of both switches. |
| `fn set_lod_name_enabled(info: &mut cMesh2Info, lod_name_index: i32, enabled: bool)` | Shows or hides every LOD carrying `lod_name_index`. Sticks until changed again. |
| `fn set_lod_level_visible(info: &mut cMesh2Info, lod_level: i32, visible: bool)` | Shows or hides `lod_level` on every camera of this model. Re-apply each frame to keep it. |

## `nierbindings::gameext::models::mesh_textures`

Texture identity of a model's meshes: the ids its materials reference, the D3D textures they resolve to, and the Special K checksum of their pixels.

Source: [mesh_textures.rs](../../../../nams/nierbindings/src/gameext/models/mesh_textures.rs)

| Item | What it does |
| --- | --- |
| `const MATERIAL_TEXTURE_SLOTS` | Texture slots a material draw record carries. |
| `struct MeshTexture` | One texture a mesh's material references. |
| `fn meshes(model: &cMesh2Info) -> &[cMesh2]` | Meshes of `model`. |
| `fn cMesh2Info::material_records(&self) -> &[cMaterialDrawRecord]` | Material draw records of this model, one per material. |
| `fn cMaterialDrawRecord::shader_name(&self) -> String` | Shader the material is drawn with, e.g. `pbs00_XXXXX`. Empty when unnamed. |
| `fn cMaterialDrawRecord::material_name(&self) -> String` | The material's name as stored in the model's WMB file; empty when the record has no material or the name decodes neither as UTF-8 nor as Shift JIS. |
| `fn cMaterialDrawRecord::casts_shadow(&self) -> bool` | Whether the material casts a shadow; ObjectParam `ShadowCast` sets it at spawn. |
| `fn cMaterialDrawRecord::set_casts_shadow(&mut self, on: bool)` | Lets the material cast a shadow or not, the bit ObjectParam `ShadowCast` writes. |
| `fn cMaterialDrawRecord::used_texture_slots(&self) -> impl Iterator<Item = (usize, &cMaterialTextureSlot)>` | Slots that reference a texture; a zero id means the slot is unused. |
| `fn cTexture::d3d_texture(&self) -> Option<ID3D11Texture2D>` | The D3D texture behind this holder, once it has been uploaded. |
| `fn d3d11_available() -> bool` | False when the graphics device exists but holds no Direct3D 11 device, true otherwise, including before the graphics device is created. |
| `fn game_device() -> Option<(ID3D11Device, ID3D11DeviceContext)>` | The device and context the game renders with. |
| `fn describe(texture: &ID3D11Texture2D) -> D3D11_TEXTURE2D_DESC` | Description of an uploaded texture. |
| `fn special_k_hash(device: &ID3D11Device, context: &ID3D11DeviceContext, texture: &ID3D11Texture2D) -> Option<u32>` | Special K checksum of the texture's top mip, the key texture injection replaces by. |
| `fn material_records_of_mesh(model: &cMesh2Info, mesh_index: usize) -> Vec<&cMaterialDrawRecord>` | Material records the mesh at `mesh_index` is drawn with. The link lives in the model's WMB: each LOD record names, per batch, the mesh group it belongs to and the material it uses, so the records are picked by those indices instead of taking the whole model's set. `mesh_index` is also the mesh group index: `cMesh2_arr` is the array `wmbGroupedMesh::m_uMeshGroupIndex` points into, which is how `SubmitLodMeshesForRender` finds a batch's mesh. Falls back to every record when the WMB is unavailable or names no material for the mesh. |
| `fn textures_of<'a>(records: impl IntoIterator<Item = &'a cMaterialDrawRecord>) -> Vec<MeshTexture>` | Every texture the given material records reference, with the id and the uploaded size. |

## `nierbindings::gameext::models::model_manager`

The model manager's model data store: a node pool, a red-black tree over the loaded nodes keyed by WMB pointer, and the list of loaded nodes. `cModelManager::rw_lock` guards all of it.

Source: [model_manager.rs](../../../../nams/nierbindings/src/gameext/models/model_manager.rs)

| Item | What it does |
| --- | --- |
| `fn cModelManager::global() -> Option<&'static mut cModelManager>` | The model manager, `None` before it is allocated and after it is destroyed. |
| `fn CModelDataList::find(&mut self, wmb: *const ()) -> Option<&mut cModelData>` | The loaded entry for `wmb`; the caller holds the manager's lock. |
| `fn CModelDataList::acquire_node(&mut self) -> Option<&'static mut cModelDataNode>` | A node off the free stack with its data constructed, or None when the pool is used up. The node's storage is the manager's pool, so it outlives every borrow of the list. |
| `fn CModelDataList::node_index(&self, node: &cModelDataNode) -> i32` | Index of `node` in the pool, -1 when it is not a pool node. |
| `fn CModelDataList::free_node(&mut self, node: &mut cModelDataNode) -> bool` | Returns `node` to the free stack; its draw buffers are released with it. |
| `fn CModelDataList::link_loaded(&mut self, node: &mut cModelDataNode, wmb: *mut ())` | Files a loaded node under `wmb`: the loaded list, the tree and the loaded callback. |
| `fn cModelData::load_from_wmb(&mut self, manager: &mut cModelManager, wmb: *mut (), model_id: i32) -> bool` | Parses `wmb` into this entry; `model_id` is its pool index. |
