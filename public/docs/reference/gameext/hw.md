# `nierbindings::gameext::hw`

_Generated from the comments in the source._

## `nierbindings::gameext::hw`

Memory heaps, graphics devices, and movie playback.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/hw/mod.rs)

| Item | What it does |
| --- | --- |
| `const fn cHeapInfo::new() -> Self` | A heap handle with every field zero, holding no heap. |
| `fn cHeapInfo::init(&mut self, size: usize, device_type: EMemDeviceType) -> bool` | Turns this handle into a root heap of `size` bytes on `device_type` memory, destroying the heap it held first; false when `size` is 0 or the memory cannot be reserved. |
| `fn cHeapInfo::init_child_heap(&mut self, size: usize, parent: &mut Self, name: &str) -> bool` | Turns this handle into a growing child heap of `parent` for `size` bytes on the parent's memory type, destroying the heap it held first; `name` is not used, and false comes back when `size` is 0, `parent` holds no heap or the memory cannot be reserved. |
| `fn cHeapInfo::init_child_heap_ex(&mut self, parent: &mut Self, region_count: i32, size: usize, disable_coalesce: u32) -> bool` | disable_coalesce != 0 makes a fixed pool: `size` cut into `region_count` slots that hold one allocation each, never growing. |
| `fn cHeapInfo::init_fixed_pool(&mut self, parent: &mut Self, slot_count: u32, slot_size: usize, slot_align: usize) -> bool` | A fixed pool of `slot_count` slots carved out of `parent`, each holding one allocation of up to `slot_size` bytes at `slot_align` (0: the parent's default alignment); false when `parent` has no heap. |
| `fn cHeapInfo::destroy(&mut self)` | Tears down this heap and its child heaps except the newest one; the memory stays mapped. |
| `fn cHeapInfo::alloc(&mut self, size: usize, align: i64) -> *mut ()` | Allocation from the heap; falls back to m_pFallbackInfo once. align 0 uses the heap's defaultAlignment. |
| `fn cHeapInfo::alloc_array<T>(&mut self, count: usize) -> *mut T` | Uninitialised storage for `count` values of `T` at the heap's default alignment; null when the heap is exhausted. |
| `unsafe fn cHeapInfo::alloc_raw(heap: NonNull<Self>, size: usize, align: usize) -> Option<NonNull<u8>>` | `size` zeroed bytes from `heap` at `align`, 0 for its default alignment; None when it and its fallback are full. Reaches the heap through its address alone. Every heap takes its own lock around taking and linking the block. Safety: `heap` points to a live heap, and the caller serialises allocations from it as that heap requires. |
| `unsafe fn cHeapInfo::alloc_uninit<T>(heap: NonNull<Self>) -> Option<NonNull<MaybeUninit<T>>>` | Room for one `T` from `heap`, aligned for it and uninitialised; None when the heap is full. Safety: As `Self::alloc_raw`. |
| `unsafe fn cHeapInfo::free<T>(user_ptr: *mut T)` | Frees a pointer returned by the game's allocate() — the owning heap is found via the node backpointer at userPtr-8. Safety: `user_ptr` must denote a currently live allocation returned by the engine allocator and must not have been freed already. |
| `unsafe fn cHeapInfo::of_allocation(user_ptr: *mut ()) -> Option<*mut Self>` | Returns the owning `cHeapInfo` of a live allocation. Safety: `user_ptr` must point to a currently valid allocation produced by the engine allocator. |
| `unsafe fn cHeapInfo::alloc_size(&mut self, user_ptr: *mut ()) -> u64` | Returns requestedSize for a live allocation; the engine returns 0 for a block that is no longer marked in use. Safety: `user_ptr` must have been returned by the engine allocator for this heap; once the block is recycled the backpointer slot at userPtr-8 may hold arbitrary payload bytes. |
| `unsafe fn cHeapInfo::next_request(&mut self, current: *mut ()) -> *mut ()` | Iterate live allocations: null returns the newest userPtr, else the one allocated before `current`. Safety: A non-null `current` must be a live allocation of this heap (the engine reads its backpointer at current-8). |
| `fn cHeapInfo::live_alloc_count(&self) -> i32` | How many blocks of this heap are allocated and not yet freed, 0 when the handle holds no heap. |
| `fn cHeapInfo::default_alignment(&self) -> i64` | The alignment in bytes an allocation asking for alignment 0 gets: 16 on work memory, 32 on the other memory types, 0 when the handle holds no heap. |
| `fn cHeapInfo::largest_free_block(&mut self) -> u64` | 0 under NAMS: heaps keep no fixed free room to report, they grow as they fill, so this does not decide whether an allocation can still succeed. |
| `fn cHeapInfo::per_slot_budget(&mut self, num_slots: i32) -> i64` | (largest_free_block / num_slots) - defaultAlignment - 0x50: the per-slot size used for the map grid and cutscene child heaps; with `largest_free_block` at 0 under NAMS this is -(defaultAlignment + 0x50), and those children grow anyway. |
| `fn cHeapInfo::parent(&self) -> Option<&Self>` | The heap this one is a child of, `None` for a root heap or an empty handle. |
| `fn cHeapInfo::fallback(&self) -> Option<&Self>` | The heap an allocation retries on once when this heap cannot serve it, `None` when there is none. |
| `fn cHeapInfo::load_file_ex(&mut self, mode: u8, file_name: &str) -> FileHandle` | The engine uses mode 2 for map DAT/DTT loads. |

## `nierbindings::gameext::hw::graphics`

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/mod.rs)

| Item | What it does |
| --- | --- |
| `fn FadeManager::active_count() -> i32` | Fades running right now. |
| `fn FadeManager::start(fade_id: i32, sort_layer: i32, start_color: i32, end_color: i32, duration: u32, name: &CStr, param: u32) -> i32` | Starts a fade from `start_color` to `end_color` (0xAARRGGBB) over `duration` frames of 1/60 s (1/30 s while the global timestep mode is 1) and returns its id; `fade_id` 0 takes a fresh id, an id already fading restarts with the new values, -1 comes back while the fade manager is off or full, and bit 0 of `param` keeps the end colour after the fade ends instead of removing it. |
| `fn FadeManager::is_done(fade_id: i32) -> bool` | Whether the fade `fade_id` has reached its end colour or no longer exists; false while it still runs and while the fade manager is off. |
| `fn FadeManager::finish(fade_id: i32)` | Ends the fade `fade_id`, which is removed at the next fade tick; does nothing for an unknown id or while the fade manager is off. |
| `trait Freeable` |  |
| `trait FreeableU32` |  |

## `nierbindings::gameext::hw::graphics::bloom`

Source: [bloom.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/bloom.rs)

| Item | What it does |
| --- | --- |
| `enum BlurAxis` | Direction a separable blur pass runs in. The two share one weight buffer and differ only in which offset buffer they bind. |
| `fn cGraphicsRenderContext::render_bloom_chain(&mut self, source: &mut cTargetTexture, dest: &mut cTargetTexture)` | Downsamples `source` one bloom chain step into `dest`. |
| `fn FilterGlobalWork::bloom_sampler(&mut self) -> &mut cSamplerStateHandle` | The sampler every bloom pass sources through. |
| `fn FilterGlobalWork::bind_bloom_kernel(&mut self, ctx: &mut cGraphicsRenderContext, level: usize, axis: BlurAxis)` | Binds the gaussian kernel of `level` for a pass along `axis`. Both buffers are skipped individually when the slot holds none, matching the game's own guards. |
| `fn bind_blur_kernel(ctx: &mut cGraphicsRenderContext, offsets: *mut (), weights: *mut ())` | Binds an arbitrary pair of tap offset and gaussian weight buffers as the blur kernel, for callers that supply their own instead of the game's. |
| `fn blur_pass_with_bound_kernel(ctx: &mut cGraphicsRenderContext, axis: BlurAxis, source: &mut cTargetTexture, target: &mut cTargetTexture)` | One separable blur pass without binding a kernel, for callers that bound their own beforehand. |
| `fn blur_pass(ctx: &mut cGraphicsRenderContext, level: usize, axis: BlurAxis, source: &mut cTargetTexture, target: &mut cTargetTexture)` | One separable blur pass: binds the kernel for `level`/`axis` and the target for that axis, then draws the full screen quad from `source` into `target`. The blur shader itself is bound by the caller. |

## `nierbindings::gameext::hw::graphics::compute_buffer`

Source: [compute_buffer.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/compute_buffer.rs)

| Item | What it does |
| --- | --- |
| `const CUBE_SLOT_STRIDE` |  |
| `const CUBE_OUTPUT_STRIDE` |  |
| `fn cComputeBufferSetDesc::structured_srv(element_stride: u32, element_count: u32) -> Self` | Describes an immutable structured buffer of `element_count` elements of `element_stride` bytes that shaders read through a shader resource view, every other setting zero. |
| `fn cComputeBufferHandle::recreate(&mut self, initial_data: *mut (), heap: &mut cHeapInfo, desc: &mut cComputeBufferSetDesc) -> bool` | Destroys the buffer this handle owns and creates a new one as `desc` describes, filled from `initial_data`; false, with the handle left empty, without graphics, when an immutable buffer gets no data, for an unsupported view setting, or when creation fails. |
| `fn cSelectCubeTexManager::get() -> &'static mut Self` | The global manager of the cube map selection compute pass, which writes one output entry per screen pixel. |
| `fn cSelectCubeTexManager::next_input_ring(&mut self) -> &mut cComputeBufferHandle` | The input ring buffer the next cube map slot upload replaces; panics when the ring index is past the three rings. |
| `fn cSelectCubeTexManager::upload_cube_map_slots(&mut self, slots: *mut EnlightenCubeMapSlot)` | The game's upload: slot count comes from `m_aCubeMapCounts`m_iQualityLevel``. |
| `fn cSelectCubeTexManager::init_buffers(&mut self, blob: *mut (), size: u32, slot_count: u32) -> bool` | Creates the compute shader, three zeroed input rings of `slot_count` slots and one output entry per screen pixel. |

## `nierbindings::gameext::hw::graphics::constant_buffer`

Source: [constant_buffer.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/constant_buffer.rs)

| Item | What it does |
| --- | --- |
| `fn cConstantBufferSlot::create_with_data<T>(&mut self, data: &mut T, heap: &mut cHeapInfo) -> bool` | A new buffer of `size_of::<T>()` bytes initialised from `data`. |
| `fn cConstantBufferSlot::free_owned(&mut self)` | Frees the buffer when the slot owns it, then clears the slot. |
| `fn cConstantBufferSlot::release_handle(&mut self)` | Same as `Self::free_owned`. |
| `trait ConstantBufferSlotExt` |  |

## `nierbindings::gameext::hw::graphics::depth_surface`

Source: [depth_surface.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/depth_surface.rs)

| Item | What it does |
| --- | --- |
| `fn DepthSurfaceContainer::create_fixed_size(&mut self, width: u32, height: u32, msaa_index: i32, stencil_format: bool, stencil_mode: u32) -> bool` | Creates a depth surface of `width` by `height` with the sample count of `msaa_index` and puts it into the holder, which then owns it; a surface the holder owned before is freed first. `stencil_format` picks the combined depth stencil format over the depth only one, `stencil_mode` is kept on the surface for later binds. False when the device refuses the surface; the holder is then empty. |
| `fn DepthSurfaceContainer::surface(&mut self) -> Option<&mut cDepthSurfaceImpl>` | The held surface, `None` while the holder is empty. |

## `nierbindings::gameext::hw::graphics::display`

Source: [display.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/display.rs)

| Item | What it does |
| --- | --- |
| `fn is_aspect_narrower_than_5_to_4() -> bool` | Whether the display's width divided by its height is below 1.25 (narrower than 5:4); also true before the display exists. |
| `fn screen_brightness_from_save() -> f32` | The colour multiplier of the brightness setting, 1.5 minus a tenth of its value (0 to 10, default 5): 1.5 down to 0.5, and 1.0 at the default. |
| `struct cDisplayImpl_vt` |  |

## `nierbindings::gameext::hw::graphics::display_mode`

Source: [display_mode.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/display_mode.rs)

| Item | What it does |
| --- | --- |
| `fn cGraphicDeviceWinBase::display_request(&self) -> GraphicsDeviceStruct` | The display request matching what the device currently runs. |
| `fn GraphicsDeviceStruct::apply(&mut self) -> bool` | Hands this display request to the device, which rebuilds the swapchain at the next present; false when there is no graphics device or it refuses the request in its current window state, and a pending rebuild does not hold it back. |
| `fn display_rebuild_pending() -> bool` | A display request or window resize is waiting for the next present to rebuild the swapchain. |
| `fn exclusive_fullscreen() -> bool` | The device's display mode is exclusive fullscreen. |
| `fn back_buffer_size() -> Option<(i32, i32)>` | The size of the swap chain's back buffer, while the display has one. |
| `fn request_display_mode(modify: impl FnOnce(&mut GraphicsDeviceStruct)) -> bool` | Game thread only. Hands the engine loop a display request built from the device's current values after `modify` edited it; the loop then recreates the swapchain and every display-sized target on its next pass, the same path the game's screen options use. An unchanged request still triggers the recreate. Refused (false) while a rebuild is still pending, or while the window state makes the game refuse it; retry on a later frame. |
| `fn reapply_display_mode() -> bool` | Requests the display mode the device runs now once more, so the swapchain is rebuilt at the next present; false without a device, while a rebuild is pending, or when the device refuses it. |

## `nierbindings::gameext::hw::graphics::dx11_compute_context_1`

`cComputeContextDx11`, the Direct3D 11 compute context built on `cComputeContextWinBase`, holds the device context compute work is recorded on and is owned by the compute context manager.

Source: [dx11_compute_context_1.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/dx11_compute_context_1.rs)

| Item | What it does |
| --- | --- |
| `fn active_display_target() -> Option<&'static cRenderTargetImpl>` | The render target of the display the frame is presented on, `None` before the display has one. |
| `fn as_unordered_access_view(view: &ID3D11View) -> ID3D11UnorderedAccessView` | The view as an unordered access view, `None` for no view or a view of another kind. |
| `fn cRenderTargetImpl::own_texture(&self) -> Option<&'static cTextureImpl>` | The texture the target created for itself, `None` for a target without one. |
| `fn cComputeContextDx11::release_device_context(&mut self)` | Releases the device context and clears the pointer to it. |
| `fn cComputeContextDx11::forget_device_context(&mut self)` | Clears the pointer to the device context without releasing it. |
| `fn cComputeContextDx11::set_base_vtable(&mut self)` | Points the object at the `cComputeContextWinBase` vtable, as the destructor chain does before the memory is freed. |
| `fn cComputeContextDx11::free_memory(&mut self)` | Gives the object's memory back to the heap. Nothing may touch the object afterwards. |
| `fn cComputeContextDx11::clear_unordered_access_view_uint(&mut self, view: &ID3D11UnorderedAccessView, values: &[u32; 4])` | Fills every element of `view` with `values`. |
| `fn cComputeContextDx11::map_read(&mut self, buffer: &ID3D11Buffer) -> Option<*mut c_void>` | Maps subresource 0 of `buffer` for reading, without flags. `None` when the map fails. |
| `fn cComputeContextDx11::unmap(&mut self, buffer: &ID3D11Buffer)` | Unmaps subresource 0 of `buffer`. |
| `fn cComputeContextDx11::cs_set_constant_buffer(&mut self, slot: u32, buffer: &ID3D11Buffer)` | Binds `buffer` to compute constant buffer slot `slot`; `None` unbinds the slot. |

## `nierbindings::gameext::hw::graphics::dx11_compute_context_2`

`cComputeContextDx11`, the compute side of the D3D11 immediate context, built on `cComputeContextWinBase` and held by the compute context manager.

Source: [dx11_compute_context_2.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/dx11_compute_context_2.rs)

| Item | What it does |
| --- | --- |
| `const KEEP_UAV_COUNT` | Initial count of an unordered access view bind that keeps the counter the view already has. |
| `fn cComputeContextDx11::cs_set_shader_resource(&mut self, slot: u32, view: &ID3D11ShaderResourceView)` | Binds `view` to compute slot `slot`; `None` unbinds the slot. |
| `fn cComputeContextDx11::cs_set_unordered_access_view(&mut self, slot: u32, view: &ID3D11UnorderedAccessView, initial_count: u32)` | Binds `view` to compute slot `slot` with `initial_count`; `None` unbinds the slot. |
| `fn cComputeContextDx11::cs_set_shader(&mut self, shader: &ID3D11ComputeShader)` | Sets the compute shader without class instances; `None` unbinds it. |
| `fn cComputeContextDx11::update_subresource(&mut self, buffer: &ID3D11Buffer, data: *mut (), row_pitch: u32)` | Overwrites the whole of `buffer` from `data`, subresource 0, depth pitch 0. |
| `fn cComputeContextDx11::dispatch(&mut self, x: u32, y: u32, z: u32)` | Runs the bound compute shader with `x` × `y` × `z` thread groups; does nothing without a device context. |
| `fn cComputeContextDx11::dispatch_indirect(&mut self, args: &ID3D11Buffer, offset: u32)` | Dispatches with the group counts read from `args` at byte `offset`. |
| `fn cComputeContextDx11::copy_buffer(&mut self, dst: &ID3D11Buffer, src: &ID3D11Buffer)` | Copies the whole of `src` into `dst` on the GPU; does nothing without a device context. |
| `fn cComputeContextDx11::copy_structure_count(&mut self, dst: &ID3D11Buffer, dst_offset: u32, src: &ID3D11UnorderedAccessView)` | Writes the hidden counter of `src` into `dst` at byte `dst_offset`. |
| `fn cComputeContextDx11::flush(&mut self)` | Sends the commands queued on the device context to the GPU; does nothing without one. |
| `fn cComputeContextRecord::uav_resource(&self) -> Option<&'static cIndirectArgsBuffer>` | The indirect argument buffer of a record tagged 2. |
| `fn cComputeDispatchParams::fence(&self) -> Option<&'static mut cComputeDispatchFence>` | The fence a dispatch with these parameters marks busy once it is issued, `None` when there is none. |
| `fn cComputeDispatchIndirectParams::fence(&self) -> Option<&'static mut cComputeDispatchFence>` | The fence an indirect dispatch with these parameters marks busy once it is issued, `None` when there is none. |
| `fn cComputeDispatchIndirectParams::args(&self) -> Option<&'static cIndirectArgsBuffer>` | The indirect argument buffer the group counts are read from. |
| `fn cComputeDispatchFence::set_busy(&mut self)` | Sets the busy word to 1, then the second word to 0, each with a locked exchange. |

## `nierbindings::gameext::hw::graphics::dx11_device_1`

The DirectX 11 graphics device `cGraphicDeviceDx11`, its device level resources `cGraphicDeviceResources` and the buffer, view, shader and blit blocks they allocate from the work heap.

Source: [dx11_device_1.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/dx11_device_1.rs)

| Item | What it does |
| --- | --- |
| `fn cGraphicDeviceDx11::destruct(&mut self)` | Runs the destructor; the storage stays allocated. |
| `fn cGraphicDeviceDx11::free_storage(&mut self)` | Gives the storage of a destructed device back to its heap. The device is not usable afterwards. |
| `fn cGraphicDeviceDx11::free_gpu_array(&mut self)` | Tears down every card of the card list, last one first, and gives the list back to the heap it came from. |
| `fn PrivateVideoCardArray::monitor(&self, index: i32) -> Option<&cDXGIOutput>` | Output `index` of this card, `None` for an index outside its list. |
| `fn nier_save_dir() -> Option<CString>` | The save folder, ending in a separator; `None` when it cannot be resolved. |
| `fn write_private_profile_struct<T>(section: &CStr, key: &CStr, value: &T, size: u32, file: &CStr) -> bool` | Writes the first `size` bytes of `value` with a checksum into `key` of `section` of the ini file `file`. False when the write fails or `size` exceeds `T`. |
| `fn texture2d_desc(texture: &ID3D11Texture2D) -> D3D11_TEXTURE2D_DESC` | The description `texture` was created with. |
| `fn cGraphicDeviceResources::alloc_buffer_wrapper(&self) -> Option<&'static mut cD3DBufferWrapper>` | A buffer block from the work heap with no buffer, format or views; `None` when the heap is full. |
| `fn cGraphicDeviceResources::alloc_texture_views(&self) -> Option<&'static mut cTextureViews>` | A texture views block from the work heap holding no view; `None` when the heap is full. |
| `fn cGraphicDeviceResources::create_d3d_buffer(&self, desc: &D3D11_BUFFER_DESC, initial_data: Option<&D3D11_SUBRESOURCE_DATA>, out: &mut ID3D11Buffer) -> bool` | Creates a buffer into `out`. False when the device refuses it or there is no device. |
| `fn cGraphicDeviceResources::create_d3d_shader_resource_view(&self, texture: &ID3D11Texture2D, desc: &D3D11_SHADER_RESOURCE_VIEW_DESC, out: &mut ID3D11ShaderResourceView) -> bool` | Creates a shader resource view of `texture` into `out`. False when the device refuses it or there is no device. |
| `fn cGraphicDeviceResources::create_d3d_compute_shader(&self, bytecode: &[u8], out: &mut ID3D11ComputeShader) -> bool` | Creates a compute shader from `bytecode` into `out`, without class linkage. False when the device refuses it or there is no device. |
| `fn cGraphicDeviceResources::create_texture_with_srv(&mut self, texture: &mut cTextureImpl, config: &mut GraphicsVBConfig) -> bool` | Creates the texture and shader resource view `config` describes into `texture`. |
| `fn cGraphicDeviceResources::create_texture_resource(&mut self, texture: &mut cTextureImpl, desc: &mut TextureDesc) -> bool` | Creates the texture and the views `desc` asks for into `texture`. |
| `fn cGraphicDeviceResources::create_vertex_buffer_resource(&mut self, buffer: &mut cVertexBufferImpl, source: &mut cVertexBufferResourceDesc) -> bool` | Creates the vertex buffer of `buffer` from `source`. |
| `fn cGraphicDeviceResources::create_vertex_buffer_with_data(&mut self, buffer: &mut cVertexBufferImpl, vertex_data: *mut (), layout: &mut cVertexLayoutImpl, stream: u32, vertex_count: u32) -> bool` | Creates an immutable vertex buffer for `buffer` holding `vertex_count` vertices of stream `stream` of `layout`, filled from `vertex_data`. |
| `fn cGraphicDeviceResources::create_rw_buffer(&mut self, buffer: &mut cIndexBufferImpl, desc: &mut cRwBufferDesc) -> bool` | Creates an index buffer with the shader resource and unordered access views `desc` asks for into `buffer`. |
| `fn cGraphicDeviceResources::create_input_layout(&mut self, layout: &mut cVertexLayoutImpl, elements: &mut [cVertexElementDesc], vertex_shader: &mut cShaderObject) -> bool` | Creates the device input layout of `layout` from `elements`, matched against the input signature of `vertex_shader`. |
| `fn cGraphicDeviceResources::create_vertex_shader(&mut self, shader: &mut cShaderObject, desc: &mut cShaderBytecodeDesc) -> bool` | Creates the vertex shader `desc` holds the bytecode of into `shader`. |
| `fn cGraphicDeviceResources::create_pixel_shader(&mut self, shader: &mut cShaderObject, bytecode: *mut (), byte_size: u64) -> bool` | Creates the pixel shader of the `byte_size` bytes at `bytecode` into `shader`. |
| `fn cGraphicDeviceResources::init_blit_resources(&mut self, blit: &mut cGfxBlitResources, blobs: &mut cBlitShaderBlobs) -> bool` | Creates the quad, shaders, input layout and constant buffer of `blit` from `blobs`. |
| `fn cGraphicDeviceResources::build_content_texture_from_dds(&mut self, texture: &mut cTextureImpl, request: &mut TextureLoadRequest) -> i32` | Builds `texture` from the DDS image of `request`; 1 on success, 0 otherwise. |
| `fn cGfxBlitResources::release(&mut self)` | Releases every device object of the set. |
| `fn cD3DBufferWrapper::release(&mut self)` | Releases the buffer and its views and gives the block back to its heap. |
| `fn cTextureViews::destroy(&mut self)` | Releases every view and the texture and gives the block back to its heap. |

## `nierbindings::gameext::hw::graphics::dx11_device_2`

The state objects, queries and secondary display targets `cGraphicDeviceDx11` creates through its `cGraphicDeviceResources`, and the video cards it enumerated at start-up.

Source: [dx11_device_2.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/dx11_device_2.rs)

| Item | What it does |
| --- | --- |
| `fn cGraphicDeviceDx11::video_cards(&self) -> &[PrivateVideoCardArray]` | Every enumerated video card; empty before the enumeration. |
| `fn cGraphicDeviceDx11::video_cards_mut(&mut self) -> &mut [PrivateVideoCardArray]` | Every enumerated video card, writable; empty before the enumeration. |
| `fn cGraphicDeviceResources::alloc_device_object_slot<T: Interface>(&self) -> Option<&'static mut Option<T>>` | An empty eight byte block from the work heap that holds one device object; `None` when the heap is full. |
| `fn cGraphicDeviceResources::create_d3d_rasterizer_state(&self, desc: &D3D11_RASTERIZER_DESC, out: &mut ID3D11RasterizerState) -> bool` | Creates a rasterizer state into `out`. False when the device refuses it or there is no device. |
| `fn cGraphicDeviceResources::create_d3d_depth_stencil_state(&self, desc: &D3D11_DEPTH_STENCIL_DESC, out: &mut ID3D11DepthStencilState) -> bool` | Creates a depth stencil state into `out`. False when the device refuses it or there is no device. |
| `fn cGraphicDeviceResources::create_d3d_query(&self, desc: &D3D11_QUERY_DESC, out: &mut ID3D11Query) -> bool` | Creates a query into `out`. False when the device refuses it or there is no device. |
| `fn cGraphicDeviceResources::create_constant_buffer_storage(&mut self, buffer: &mut cConstantBufferImpl, byte_size: u32, slice_count: i32) -> bool` | Creates the device buffer of `buffer` with room for `slice_count` slices of `byte_size` bytes, rounded up to 16. |
| `fn cGraphicDeviceResources::create_indirect_args_buffer(&mut self, buffer: &mut cIndirectArgsBuffer, heap: &mut cHeapInfo, desc: &mut cIndirectArgsDesc) -> bool` | Creates the buffer and views of `buffer` from `desc`. |
| `fn cGraphicDeviceResources::create_blend_state(&mut self, state: &mut cBlendStateImpl, desc: &mut cBlendStateDesc) -> bool` | Creates the device blend state of `state` from `desc`. |
| `fn cGraphicDeviceResources::create_sampler_state(&mut self, state: &mut cSamplerStateImpl, desc: &mut cSamplerStateDesc) -> bool` | Creates the device sampler state of `state` from `desc`. |
| `fn cGraphicDeviceResources::create_offscreen_render_target(&mut self, target: &mut cSecondaryDisplayTarget, hwnd: HWND, size: &mut cOffscreenTargetSize) -> bool` | Builds a new swap chain and render target container for `target` on `hwnd` at `size`. The container it replaces is left to the caller. |
| `fn free_device_object_slot<T: Interface>(slot: &'static mut Option<T>)` | Releases the device object in `slot` and gives the block back to its heap. |
| `fn d3d11_cull_mode(index: u32) -> Option<D3D11_CULL_MODE>` | The D3D11 cull mode for a cull mode index; `None` outside the table. |
| `fn d3d11_comparison_func(index: u32) -> Option<D3D11_COMPARISON_FUNC>` | The D3D11 comparison function for a comparison index; `None` outside the table. |
| `fn d3d11_stencil_op(index: u32) -> Option<D3D11_STENCIL_OP>` | The D3D11 stencil operation for a stencil operation index, read from the comparison table like the depth stencil state creation does; `None` outside the table. |
| `fn cRasterizeStateImpl::attach_device_state(&mut self, desc: &cRasterizerStateDesc, state: &'static mut ID3D11RasterizerState)` | Keeps a copy of `desc` as the cache key and takes `state`, which then belongs to this object. |
| `fn cDepthStencilStateImpl::attach_device_state(&mut self, desc: &cDepthStencilStateDesc, state: &'static mut ID3D11DepthStencilState)` | Keeps a copy of `desc` as the cache key and takes `state`, which then belongs to this object. |
| `fn cOcclusionQueryImpl::attach_device_query(&mut self, query: &'static mut ID3D11Query)` | Takes `query`, which then belongs to this object. |
| `fn cSecondaryDisplayTarget::target_container(&self) -> Option<&'static mut RenderTargetImplContainer>` | The swap chain and render target the target presents through, `None` before they exist. |
| `fn cSecondaryDisplayTarget::window_desc(&self) -> Option<&'static cSecondaryWindowDesc>` | The window the target presents into, `None` without one. |
| `fn RenderTargetImplContainer::present_swap_chain(&self)` | Presents the swap chain, synchronised to the vertical blank unless vsync is off. Nothing without a swap chain. |
| `fn destroy_render_target_container(container: &'static mut RenderTargetImplContainer)` | Releases the swap chain and render target of `container` and gives the container back to its heap. |

## `nierbindings::gameext::hw::graphics::dx11_graphic_context_1`

`cGraphicContextDx11`, the D3D11 immediate context the render passes draw through, built on `cGraphicContextWinBase` and created by the graphics device together with the D3D11 device.

Source: [dx11_graphic_context_1.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/dx11_graphic_context_1.rs)

| Item | What it does |
| --- | --- |
| `fn set_cached_com<T: Interface>(slot: &mut Option<T>, value: Option<&T>)` | Points `slot` at `value` the way the context's binding caches do: no reference is taken for `value` and none is released for what `slot` held. The holder of the object keeps it alive. |
| `fn com_alias<T: Interface>(object: &T) -> T` | A second handle to `object` that took no reference. Dropping it releases one reference. |
| `fn view_resource(view: &ID3D11View) -> Option<ID3D11Resource>` | The resource behind `view`, holding the reference the view adds for it. `None` for a view without one. |
| `fn cGraphicContextDx11::set_dx11_vtable(&mut self)` | Points the object at the `cGraphicContextDx11` vtable. |
| `fn cGraphicContextDx11::set_win_base_vtable(&mut self)` | Points the object at the `cGraphicContextWinBase` vtable, as the destructor chain does before the memory is freed. |
| `fn cGraphicContextDx11::free_memory(&mut self)` | Gives the object's memory back to the heap. Nothing may touch the object afterwards. |
| `fn cGraphicContextDx11::depth_target(&self) -> Option<&'static cDepthSurfaceImpl>` | The depth surface bound last, `None` before one was bound. |
| `fn cGraphicContextDx11::blit_texture_to_render_target(&mut self, texture: &mut cRenderTargetImpl, rt_index: i32, rect: &mut cResolveRect, use_alt_ps: u8) -> i32` | Draws `texture` into bound target `rt_index` through the blit shaders, for a copy between formats. |
| `fn cGraphicContextDx11::d3d_map(&self, resource: Option<&ID3D11Resource>, map_type: D3D11_MAP) -> Option<(*mut (), u32)>` | Maps subresource 0 of `resource` with `map_type` and no flags: the data pointer and the row pitch. `None` when the map fails or the context has no device context. |
| `fn cGraphicContextDx11::d3d_unmap(&self, resource: Option<&ID3D11Resource>)` | Unmaps subresource 0 of `resource`. |
| `fn cGraphicContextDx11::d3d_om_set_render_targets(&self, views: Option<&[Option<ID3D11RenderTargetView>]>, depth: Option<&ID3D11DepthStencilView>)` | Binds `views` as the colour targets and `depth` as the depth target. `None` binds no colour target. |
| `fn cGraphicContextDx11::d3d_clear_render_target_view(&self, view: &ID3D11RenderTargetView, color: &[f32; 4])` | Fills the whole of `view` with the RGBA `color`; does nothing without a device context. |
| `fn cGraphicContextDx11::d3d_clear_depth_stencil_view(&self, view: Option<&ID3D11DepthStencilView>, flags: u32, depth: f32, stencil: u8)` | Clears `view` to `depth` and `stencil`, the D3D11 clear `flags` choosing which (1 depth, 2 stencil); does nothing without a device context. |
| `fn cGraphicContextDx11::d3d_resolve_subresource(&self, dst: Option<&ID3D11Resource>, src: Option<&ID3D11Resource>, format: DXGI_FORMAT)` | Resolves subresource 0 of the multisampled `src` into subresource 0 of `dst`. |
| `fn cGraphicContextDx11::d3d_copy_subresource_region(&self, dst: Option<&ID3D11Resource>, src: Option<&ID3D11Resource>, src_box: Option<&D3D11_BOX>)` | Copies `src_box` of subresource 0 of `src`, or all of it for `None`, to the origin of subresource 0 of `dst`. |
| `fn cGraphicContextDx11::d3d_set_viewport(&self, viewport: D3D11_VIEWPORT)` | Sets `viewport` as the only viewport. |
| `fn cGraphicContextDx11::d3d_set_scissor_rect(&self, rect: RECT)` | Sets `rect` as the only scissor rectangle. |
| `fn cBoundRenderTarget::target(&self) -> Option<&'static cRenderTargetImpl>` | The target bound to the slot, `None` for an empty slot. |
| `fn cBoundRenderTarget::resolve_target(&self) -> Option<&'static cRenderTargetImpl>` | The target the slot is resolved into when it is rebound, `None` for none. |
| `fn cRenderTargetBinding::color_target(&self, slot: usize) -> Option<&'static cRenderTargetImpl>` | The colour target of slot `slot`, `None` for an empty slot or one past the fourth. |
| `fn cRenderTargetBinding::depth_surface(&self) -> Option<&'static cDepthSurfaceImpl>` | The depth surface of the binding, `None` for none. |
| `fn cDisplayImpl::active_target_mut(&mut self) -> Option<&mut cRenderTargetImpl>` | The render target of the display's swap chain, `None` before the display has one. |
| `fn cDepthSurfaceImpl::surface_views(&self) -> Option<&'static cDepthSurfaceViews>` | The depth texture and its depth-stencil view, `None` before they are created. |
| `fn cVertexBufferImpl::buffer_wrapper(&self) -> Option<&'static cD3DBufferWrapper>` | The device buffer holder, `None` before the buffer is created. |
| `fn cIndexBufferImpl::buffer_wrapper(&self) -> Option<&'static cD3DBufferWrapper>` | The device buffer holder, `None` before the buffer is created. |

## `nierbindings::gameext::hw::graphics::dx11_graphic_context_2`

D3D11 graphics context.

Source: [dx11_graphic_context_2.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/dx11_graphic_context_2.rs)

| Item | What it does |
| --- | --- |
| `fn com_raw<T: Interface>(object: &Option<T>) -> *mut ()` | Address of a device object as the bind tables store it, null for none. Takes no reference. |
| `fn primitive_topology_entry(prim_type: u32) -> Option<u32>` | Topology entry `prim_type` of the primitive table, `None` past its end. |
| `fn patch_topology_entry(control_points: u32) -> Option<u32>` | Patch list topology entry for `control_points`, `None` past the end of the table. |
| `fn cConstantBufferImpl::device_buffer(&self) -> Option<&'static Option<ID3D11Buffer>>` | The device buffer, `None` while the buffer has no storage for it. |
| `fn cBlendStateImpl::device_state(&self) -> Option<&'static Option<ID3D11BlendState>>` | The device blend state, `None` while the state has no storage for it. |
| `fn cRasterizeStateImpl::device_state(&self) -> Option<&'static Option<ID3D11RasterizerState>>` | The device rasterizer state, `None` while the state has no storage for it. |
| `fn cDepthStencilStateImpl::device_state(&self) -> Option<&'static Option<ID3D11DepthStencilState>>` | The device depth stencil state, `None` while the state has no storage for it. |
| `fn cSamplerStateImpl::device_state(&self) -> Option<*mut ()>` | Address of the device sampler state, `None` while the state has no storage for it. |
| `fn cOcclusionQueryImpl::device_query(&self) -> Option<&'static Option<ID3D11Query>>` | The device query, `None` while the query has no storage for it. |
| `fn cComputeBufferSet::resources(&self) -> Option<&'static cComputeBufferResources>` | The device objects of the set, `None` before they are created. |
| `fn cComputeBufferSet::take_cpu_copy_dirty(&mut self) -> bool` | Clears a pending CPU copy upload. True when this call cleared it. |
| `fn cComputeContextRecord::buffer_set(&self) -> Option<&'static cComputeBufferSet>` | The buffer set of a record tagged 1. |
| `fn cComputeContextRecord::vertex_buffer(&self) -> Option<&'static cVertexBufferImpl>` | The vertex buffer of a record tagged 3. |
| `fn cComputeContextRecord::index_buffer(&self) -> Option<&'static cIndexBufferImpl>` | The index buffer of a record tagged 4. |
| `fn cComputeContextRecord::texture(&self) -> Option<&'static cTextureImpl>` | The texture of a record tagged 5. |
| `fn cIndirectArgsBuffer::views(&self) -> Option<&'static cIndirectArgsViews>` | The device views of the buffer, `None` before they are created. |
| `fn cTextureImpl::texture_views(&self) -> Option<&'static cTextureViews>` | The device texture and its views, `None` before they are created. |
| `fn cRenderTargetImpl::target_views(&self) -> Option<&'static cRenderTargetViews>` | The device textures and views of the target, `None` before they are created. |
| `fn cGraphicContextDx11::ia_set_primitive_topology(&mut self, topology: u32)` | Sets how the next draws assemble their vertices, `topology` being a `D3D_PRIMITIVE_TOPOLOGY` value (4 is a triangle list); does nothing without a device context. |
| `fn cGraphicContextDx11::draw(&mut self, vertex_count: u32, start_vertex: u32)` | Draws `vertex_count` vertices of the bound vertex buffers from `start_vertex` on; does nothing without a device context. |
| `fn cGraphicContextDx11::draw_indexed(&mut self, index_count: u32, start_index: u32, base_vertex: i32)` | Draws `index_count` indices of the bound index buffer from `start_index` on, `base_vertex` added to each; does nothing without a device context. |
| `fn cGraphicContextDx11::draw_instanced(&mut self, vertex_count: u32, instance_count: u32, start_vertex: u32, start_instance: u32)` | Draws `instance_count` instances, numbered from `start_instance`, of `vertex_count` vertices from `start_vertex` on; does nothing without a device context. |
| `fn cGraphicContextDx11::draw_indexed_instanced(&mut self, index_count: u32, instance_count: u32, start_index: u32, base_vertex: i32, start_instance: u32)` | Draws `instance_count` instances, numbered from `start_instance`, of `index_count` indices from `start_index` on, `base_vertex` added to each index; does nothing without a device context. |
| `fn cGraphicContextDx11::draw_instanced_indirect(&mut self, args: &Option<ID3D11Buffer>, offset: u32)` | Draws with the counts read from `args` at byte `offset`. |
| `fn cGraphicContextDx11::draw_indexed_instanced_indirect(&mut self, args: &Option<ID3D11Buffer>, offset: u32)` | Draws indexed with the counts read from `args` at byte `offset`. |
| `fn cGraphicContextDx11::write_discard(&mut self, buffer: &ID3D11Buffer, data: &[u8]) -> bool` | Replaces the whole contents of `buffer` with `data`. False when the buffer cannot be mapped. |
| `fn cGraphicContextDx11::upload_cpu_copy(&mut self, resources: &cComputeBufferResources, row_pitch: u32)` | Uploads the CPU copy of a compute buffer into its device buffer. |
| `fn cGraphicContextDx11::om_set_render_targets_and_uavs(&mut self, rtvs: &[Option<ID3D11RenderTargetView>], dsv: &Option<ID3D11DepthStencilView>, uav_start: u32, uav_count: u32, uavs: &[Option<ID3D11UnorderedAccessView>; 8], initial_counts: &[u32; 8])` | Binds the colour views, the depth view and the unordered access views from `uav_start` up to `uav_count`. |
| `fn cGraphicContextDx11::clear_uav_uint(&mut self, view: &Option<ID3D11UnorderedAccessView>, values: [u32; 4])` | Fills every element of `view` with `values`; does nothing without a device context. |
| `fn cGraphicContextDx11::om_set_blend_state(&mut self, state: &Option<ID3D11BlendState>, sample_mask: u32)` | Binds `state` with the stored blend factor. |
| `fn cGraphicContextDx11::rs_set_state(&mut self, state: &Option<ID3D11RasterizerState>)` | Binds `state` as the rasterizer state, `None` restoring the Direct3D 11 default; does nothing without a device context. |
| `fn cGraphicContextDx11::om_set_depth_stencil_state(&mut self, state: &Option<ID3D11DepthStencilState>, stencil_ref: u32)` | Binds `state` as the depth-stencil state with stencil reference `stencil_ref`, `None` restoring the Direct3D 11 default; does nothing without a device context. |
| `fn cGraphicContextDx11::begin_query(&mut self, query: &ID3D11Query)` | Starts collecting the data of `query` on the GPU; does nothing without a device context. |
| `fn cGraphicContextDx11::end_query(&mut self, query: &ID3D11Query)` | Stops collecting the data of `query`, which becomes readable once the GPU gets there; does nothing without a device context. |
| `fn cGraphicContextDx11::flush(&mut self)` | Sends the commands queued on the device context to the GPU; does nothing without one. |

## `nierbindings::gameext::hw::graphics::graphics_context`

Source: [graphics_context.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/graphics_context.rs)

| Item | What it does |
| --- | --- |
| `enum ShaderStage` | Shader stage a binding applies to. The device context tables are indexed by this, not by a D3D11 stage enum. |
| `const CB_TABLE_FILTER` | Constant buffer table the render passes bind through. The graphics code passes this as the second word of the binding triple. |
| `const CB_TABLE_CAMERA` | Constant buffer table the camera parameter buffer is bound through: the per frame camera bind passes it as the second word for slot 13 on the vertex and the pixel stage. |
| `fn cGraphicContextDx11::set_constant_buffer(&mut self, stage: ShaderStage, table: u32, slot: u32, buffer: *mut ())` | Binds a constant buffer into `table`/`slot` of `stage`. Does nothing for a null buffer, matching how the game guards every one of these calls. |
| `fn cGraphicContextDx11::clear_texture_srv(&mut self, stage: ShaderStage, slot: u32)` | Releases whatever shader resource view sits in `slot` of `stage`, so the texture can be bound as a render target in the next pass. |
| `fn cGraphicContextDx11::set_vertex_buffer(&mut self, slot: u32, handle: &cVertexBufferHandle) -> Option<u32>` | Binds a vertex buffer into `slot`. Returns the buffer's vertex count when the device accepted it, which the render context tracks for the draw. |
| `fn cGraphicContextDx11::set_input_layout(&mut self, handle: &cVertexLayoutHandle)` | Binds the input layout a vertex buffer pair was authored for. |

## `nierbindings::gameext::hw::graphics::graphics_device`

Source: [graphics_device.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/graphics_device.rs)

| Item | What it does |
| --- | --- |
| `fn cGraphicDeviceWinBase::init(&mut self, ctx: &mut Option<&mut cGraphicContextDx11>, display: &mut cDisplayImpl, window_handle: HWND, ais: &mut cGraphicsInitConfig) -> bool` | This calls D3D11CreateDevice. The context is an out-parameter the callee fills in. |
| `fn cGraphicDeviceWinBase::create_buffer<T: Sized>(&mut self, const_buffer: &mut cConstantBufferImpl, initial_data: &mut T, size: u64) -> bool` | Creates a constant buffer initialized from `initial_data` of `size` bytes. |
| `fn cGraphicDeviceWinBase::create_texture_2d_with_depth_stencil(&mut self, depth_surface: &mut cDepthSurfaceImpl, big: &mut cDepthSurfaceRequest) -> bool` | Creates a 2D depth-stencil surface from `big`. |
| `fn cGraphicDeviceWinBase::create_render_target(&mut self, rt: &mut cRenderTargetImpl, tex: &mut cTextureImpl, conf: &mut RenderTargetTexConf) -> bool` |  |
| `fn cGraphicDeviceWinBase::create_compute_buffer_set(&mut self, p2: &mut cComputeBufferSet, p3: i64, p4: &cHeapInfo, p5: &mut cComputeBufferSetDesc) -> bool` | Creates a buffer plus its shader resource view and up to three unordered access views. |
| `fn cGraphicDeviceWinBase::init_compute_context(&mut self, manager: &mut cComputeContextManager, desc: &mut cComputeContextDesc) -> bool` | Creates the compute context on the device context of the graphics context `desc` names and gives it to `manager` with as many zeroed records as `desc` asks for; false when `desc` is not enabled or names no graphics context, and panics when it asks for no records. |
| `fn cGraphicDeviceWinBase::build_content_texture_from_dds(&mut self, texture: &mut cTextureImpl, request: &mut TextureLoadRequest) -> bool` | Uploads the DDS image of `request` into `texture` and fills in its description. |

## `nierbindings::gameext::hw::graphics::render_context`

Source: [render_context.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/render_context.rs)

| Item | What it does |
| --- | --- |
| `const TOPOLOGY_QUAD` | Primitive mode the full screen quad passes draw with. |
| `struct TexturedQuadDraw` | One full screen textured quad draw through a chosen viewport. |
| `fn cRenderTargetRequest::new() -> Self` | The game's constructor: the four colour slots, the depth surface and the flags cleared, the slice count one. |
| `fn cRenderTargetRequest::set_target(&mut self, index: i32, texture: &mut cTargetTexture, resolve: bool, mip_level: i32) -> bool` | Puts `texture` into colour slot `index` at `mip_level`. `resolve` makes the slot its own resolve target: when the slot is later rebound to another texture, the device resolves the multisampled texture into its single sample copy. False for an index past the fourth slot, with nothing written. |
| `fn cRenderTargetRequest::set_depth(&mut self, depth: &mut DepthSurfaceContainer)` | The depth surface the pass draws against. The holder's address goes into the request, as the vanilla passes do, and the binder reads the surface pointer out of it. |
| `fn cRenderTargetRequest::set_depth_only(&mut self)` | No colour target at all: the device binds only the depth view and takes the viewport size from the depth surface. The bind fails without a depth surface. |
| `fn cGraphicsRenderContext::graphic_context(&mut self) -> Option<&mut cGraphicContextDx11>` | The device context this render context submits through, if it has one. |
| `fn cGraphicsRenderContext::bind_single_target(&mut self, target: &mut cTargetTexture) -> bool` | Binds `target` as the only colour target, without depth, resolve or slice. |
| `fn cGraphicsRenderContext::bind_single_target_resolve(&mut self, target: &mut cTargetTexture)` | Binds `target` as the only colour target with resolve enabled and slice count one, at mip level zero and without depth. |
| `fn cGraphicsRenderContext::bind_render_target(&mut self, request: &mut cRenderTargetRequest, full_viewport: bool) -> bool` | Turns the request into the device binding and sets the targets. The colour slots and the depth surface must agree in size, and a depth only request must carry a depth surface. `full_viewport` is the binder's third argument, true in the vanilla passes. |
| `fn cGraphicsRenderContext::copy_depth_to_texture(&mut self, depth: &mut DepthSurfaceContainer) -> bool` | Copies the depth buffer bound right now into the surface `depth` holds, a subresource copy that needs equal sample counts. False without a submit interface, without a surface in the holder, or when the device copy fails. |
| `fn cGraphicsRenderContext::set_blend_state(&mut self, state: Option<&mut cBlendStateHandle>) -> bool` | `None` passes a null handle. |
| `fn cGraphicsRenderContext::set_depth_stencil_state(&mut self, state: &mut cDepthStencilStateHandle) -> bool` | Binds the depth-stencil state `state` holds for the next draws, skipping the bind when it is already bound; false without a submit interface, when `state` holds none, or when the graphics context refuses it. |
| `fn cGraphicsRenderContext::set_rasterizer_state(&mut self, state: &mut cRasterizerStateHandle) -> bool` | Binds the rasterizer state `state` holds for the next draws, skipping the bind when it is already bound; false without a submit interface, when `state` holds none, or when the graphics context refuses it. |
| `fn cGraphicsRenderContext::bind_camera_constant_buffer(&mut self, stage: ShaderStage, camera_index: i32)` | Binds the constant buffer of camera `camera_index` to `stage`. |
| `fn cGraphicsRenderContext::bind_constant_buffer(&mut self, stage: ShaderStage, table: u32, slot: u32, slot_holder: &mut impl ConstantBufferSlotExt) -> bool` | Binds the buffer `slot_holder` holds into `slot` of `stage`, with `table` as the middle word of the device's binding triple. Nothing happens, and false comes back, for an empty holder, a slot of 14 or more, or no device context. |
| `fn cGraphicsRenderContext::clear_texture_srv(&mut self, stage: ShaderStage, slot: u32)` | Clears the shader resource view in `slot` of `stage`. |
| `fn cGraphicsRenderContext::set_shader_pair(&mut self, shaders: &mut ShaderStruct2) -> bool` | Sets the vertex shader and then the pixel shader of `shaders` for the next draws; false without a submit interface or vertex shader, or when the graphics context refuses either, the vertex shader staying set when only the pixel one fails. |
| `fn cGraphicsRenderContext::set_texture_srv(&mut self, stage: ShaderStage, slot: u32, texture: &mut cTexture, sampler: &mut cSamplerStateHandle) -> bool` | Binds `texture` with `sampler` into `slot` of `stage` for the next draws; false without a submit interface, when either holds nothing, while the texture is mapped, for some texture and sampler combinations, or when the graphics context refuses the texture or the sampler. |
| `fn cGraphicsRenderContext::bind_unit_quad(&mut self)` | Binds the unit quad's position and uv buffers plus the matching input layout, and tracks the vertex count the draw needs. |
| `fn cGraphicsRenderContext::draw_unit_quad(&mut self)` | Draws the unit quad with whatever shader and bindings are current. |
| `fn cGraphicsRenderContext::draw_textured_quad(&mut self, draw: TexturedQuadDraw)` | Draws one full screen textured quad through the given viewport, then restores the viewport to the full size of the bound target. |

## `nierbindings::gameext::hw::graphics::shader_library`

Source: [shader_library.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/shader_library.rs)

| Item | What it does |
| --- | --- |
| `enum ShaderStages` | Which of the two blobs `<name>.vso` / `<name>.pso` a load should pull out of the archive. |
| `fn cShaderLibrary::global() -> &'static mut Self` | The library the graphics startup fills, keyed by the shader names in `Self::load`. |
| `fn cShaderLibrary::archive() -> &'static mut cFmerge` | The archive `.vso`/`.pso` blobs are read from. |
| `fn cShaderLibrary::init_maps(&mut self, heap: &mut cHeapInfo) -> bool` | Makes `heap` the library's heap and allocates in it the entry lists for 3000 vertex and 3000 pixel shaders, keeping lists that already exist; true even when the heap cannot hold them. |
| `fn cShaderLibrary::load(&mut self, name: &str, archive: &mut cFmerge, stages: ShaderStages) -> bool` | Compiles `<name>.vso` and/or `<name>.pso` out of `archive` and files the result under `name`. Both stages share the base name; `Both` loads the vertex one first and stops on its failure. |
| `fn cShaderLibrary::load_from_archive(&mut self, name: &str, stages: ShaderStages) -> bool` | Same as `Self::load` against the global archive. |
| `fn cShaderLibrary::find_vertex_shader(&mut self, name: &str) -> *mut cShaderHandle` | Both finders hand back the entry's shader handle (`cShaderMemorizeVS/PS::m_Shader`), null when the name is not in the map. The callers pass that handle straight back into the game, so it stays a raw pointer here. |
| `fn cShaderLibrary::find_pixel_shader(&mut self, name: &str) -> *mut cShaderHandle` | The handle of the pixel shader filed under exactly `name` (case-sensitive), null when no pixel shader has that name. |
| `fn cShaderLibrary::pixel_shader_object(&mut self, name: &str) -> Option<&mut cShaderObject>` | The shader object filed under the pixel shader `name`, `None` when the name is not in the map. |
| `fn cShaderObject::pixel_shader(&self) -> Option<ID3D11PixelShader>` | The pixel shader the object draws with, `None` while it holds none. |
| `fn cShaderObject::set_pixel_shader(&mut self, shader: &ID3D11PixelShader)` | Makes the object draw with `shader` and releases the one it held. |
| `fn cShaderHandle::create_pixel_shader(&mut self, bytecode: &[u8]) -> bool` | Makes a shader object out of compiled pixel shader `bytecode` and points the handle at it. False when the device refuses the bytecode. |
| `fn ShaderStruct2::assign_pair(&mut self, vertex: &str, pixel: &str) -> bool` | Looks both stages up in the global library and hands the pair to the game. Fails when the vertex shader is not in the map; a missing pixel shader leaves that half untouched. |
| `fn ShaderStruct2::assign(&mut self, name: &str) -> bool` | Same name for both stages, the common case. |
| `fn ShaderStruct2::assign_handles(&mut self, vertex: &mut cShaderHandle, pixel: &mut cShaderHandle) -> bool` | Hands over shaders that were built rather than looked up by name. |
| `fn ShaderStruct2::assign_vertex_of(&mut self, vertex: &mut ShaderStruct2, pixel: &mut cShaderHandle) -> bool` | The vertex shader of `vertex` together with the pixel shader behind `pixel`. The pair's previous shaders are released first; the new ones go in unowned, so dropping the pair later destroys neither. |

## `nierbindings::gameext::hw::graphics::texture`

Source: [texture.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/texture.rs)

| Item | What it does |
| --- | --- |
| `fn cTexture::init(&mut self)` | `Hw::cTexture::ctor` on uninitialised storage: vtable, no texture, owning. |
| `fn cTexture::reset(&mut self) -> bool` | Frees the texture this holder owns, lets go of a borrowed one without freeing it, and leaves the holder empty and owning; the returned flag is not set by the call and means nothing. |
| `fn cTexture::is_empty(&mut self) -> bool` | Whether the holder has no texture. |
| `fn cTexture::create_from_desc(&mut self, desc: &mut TextureDesc) -> bool` | Empties the holder as `Self::reset` does, then creates a new texture from `desc` on the device, owned by the holder; false, leaving the holder empty, without graphics or when the device cannot create it. |
| `fn cTexture::d3d_resource(&mut self) -> Option<ManuallyDrop<ID3D11Resource>>` | Borrowed: the game hands out the raw pointer without AddRef, so the wrapper must not Release it. `clone()` the inner value to take a reference. |
| `fn dxgi_format_bytes_per_pixel(format: DXGI_FORMAT) -> i32` | Bytes per pixel of `format` from a partial table: 16 for RGBA32, 8 for RGBA16, 4 for RGBA8, BGRA8, R11G11B10, R32 float and R9G9B9E5, 2 for most RG8, 1 for most R8 and A8; 0 for every other format, the block-compressed ones, RGB32, RG32, RG16, R16 and R10G10B10A2 included. |
| `fn TextureDesc::new(width: u32, height: u32, depth: u32, element_count: u32, format_index: u32, texture_kind: u32, bind_class: u32) -> Self` | A description for `cTexture::create_from_desc` holding these seven values, every other field zero. |
| `fn cTargetTexture::v2(&self) -> bool` | Whether the target is empty: true when it has no render target or no texture. |
| `fn cTargetTexture::width(&self) -> u32` | Width in pixels of the target's texture, 0 while it holds none. |
| `fn cTargetTexture::height(&self) -> u32` | Height in pixels of the target's texture, 0 while it holds none. |
| `fn cTargetTexture::mip_count(&self) -> u32` | Mip levels of the target's texture, 0 while it holds none. |
| `fn cTargetTexture::rebuild(&mut self, width: u32, height: u32, mip_levels: u32) -> bool` | Rebuilds the target at `width` x `height` with `mip_levels` mips, 0 for the full chain. Keeps the format, the sample count setting and the global texture slot; the size constants of that slot take the new size. False when the target was never created or the device refuses it. |
| `fn cTextureResource::load_or_get(wta: *mut WTBHeader, wtp: *mut WTBHeader) -> Option<NonNull<cTextureResource>>` | Registers a wta/wtp texture bank with the texture resource manager and returns the shared resource. A bank already registered for the same data is reused. |

## `nierbindings::gameext::hw::graphics::texture_impl`

Source: [texture_impl.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/texture_impl.rs)

| Item | What it does |
| --- | --- |
| `fn cTextureImpl::alloc_in_work_heap() -> Option<NonNull<Self>>` | A texture object from the graphics work heap, constructed; None without graphics or when the heap is full. |
| `unsafe fn cTextureImpl::construct(this: NonNull<Self>)` | Runs the constructor on storage for one texture object: vtables, no views, not recreatable. Safety: `this` is storage for one texture object that only this thread reaches. |
| `unsafe fn cTextureImpl::release_resources(this: NonNull<Self>)` | Frees the CPU block and the views and clears the description; the object stays a constructed texture object. Safety: `this` is a constructed texture object whose views nothing draws with any more. |
| `unsafe fn cTextureImpl::delete(this: NonNull<Self>)` | Tears the texture object down and gives its memory back. Safety: `this` is a live texture object that nothing uses afterwards. |
| `unsafe fn cTextureImpl::build_from_dds(this: NonNull<Self>, resources: NonNull<cGraphicDeviceResources>, image: &DdsImage<'_>, srgb: bool, format_class: u32) -> bool` | Builds the D3D texture and view of `this` from `image` and fills in its description. False, with `this` left without views, when the views block does not allocate or D3D refuses the image. Safety: `this` is a constructed texture object without views, such as one from `Self::alloc_in_work_heap`, that only this thread reaches, and `resources` are the graphics device's. |
| `fn cTexture::alloc_in_global_heap() -> Option<NonNull<Self>>` | An empty handle from the global heap, constructed; None when the heap is full. |
| `fn cTexture::from_srv(srv: &ID3D11ShaderResourceView, format_class: u32) -> Option<NonNull<Self>>` | A handle over `srv` and its texture, holding a reference to each, described by the texture's own description. None when the view has no 2D texture or the global heap is full. Freed by `Self::free_from_srv`. |
| `unsafe fn cTexture::free_from_srv(this: NonNull<Self>)` | Frees a handle `Self::from_srv` made: the texture object with its views block, which lets go of the view and its texture, then the handle. Safety: `this` came from `Self::from_srv`, is freed once, and nothing draws with it any more. |
| `unsafe fn cTexture::srv_of(texture: NonNull<Self>) -> Option<ID3D11ShaderResourceView>` | The D3D view of the handle at `texture`, with a reference of its own; None while it has no texture object or no views. Safety: `texture` points to a live handle whose texture object and views stay alive for the call. |

## `nierbindings::gameext::hw::graphics::texture_resource_manager`

The texture resource manager: loaded banks in a tree keyed by their wtp then wta pointer and in a flat list, plus the id registry every bank shares. `m_Lock` guards all of it. Loading a bank, unloading it with the memory it was read from, freeing a texture's D3D resources and deleting a registry entry all happen inside the lock. A texture's D3D resources are created before the texture is registered and before its bank is filed, and both of those happen inside the lock, so a reader inside it only reaches finished textures. Every walk and every change from Rust goes through a `ManagerLock`, which holds the lock.

Source: [texture_resource_manager.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/texture_resource_manager.rs)

| Item | What it does |
| --- | --- |
| `struct ManagerLock` | `m_Lock` held. Every walk and every change of the banks and the id registry goes through it, and the lock is left when it drops. Not `Send`: a critical section is left on the thread that entered it. The critical section is recursive, so a thread holding a guard may take a second one; no method forms a reference to the manager, so two guards never alias it. |
| `struct Held` | An object the lock keeps alive, readable while the guard `'g` lives. |
| `fn Held::as_ptr(self) -> *mut T` | The object's address; after the guard drops it is only an address. |
| `struct FoundBank` | A filed bank as `ManagerLock::find` met it. |
| `fn cTextureResourceManager::is_global(manager: *const Self) -> bool` | Whether `manager` is the global texture resource manager. |
| `fn cTextureResourceManager::lock() -> Option<ManagerLock>` | Takes `m_Lock`. None while the manager is off or its lock is not set up; until then nothing reaches the manager from Rust. |
| `fn cTextureResourceManager::d3d_texture_by_id(id: u32) -> Option<ID3D11Texture2D>` | The D3D texture registered under `id`, once uploaded; takes and leaves `m_Lock`. |
| `fn cTextureResourceManager::d3d_texture_of_bank(texture: *const cTexture) -> Option<ID3D11Texture2D>` | The D3D texture of `texture` while a filed bank holds it; takes and leaves `m_Lock`. |
| `fn ManagerLock::find(&self, wta: *mut WTBHeader, wtp: *mut WTBHeader) -> Option<FoundBank<'_>>` | The filed bank for this wta/wtp pair. |
| `fn ManagerLock::new_resource(&mut self) -> Option<NonNull<cTextureResource>>` | An empty bank from the manager heap, every field zero and filed nowhere; None when the heap is full. |
| `unsafe fn ManagerLock::alloc_entries(&mut self, bank: NonNull<cTextureResource>, count: u32) -> Option<NonNull<WTBTextureEntry>>` | `count` constructed entries for `bank`, behind an eight-byte count of them. Sets the bank's entries and their count at once, so a teardown at any later point releases whatever the entries have registered. None when the heap is full. Safety: `bank` came from `Self::new_resource`, is filed nowhere and has no entries yet. |
| `unsafe fn ManagerLock::register(&mut self, slot: NonNull<WTBTextureEntry>, id: u32) -> bool` | Registers the texture of bank entry `slot` under `id`: in the registry entry for `id`, created when there is none, at the tail of the flagged or the default variant list as the slot's `m_bUseFlaggedList` says. A bank's teardown releases each registration through the slot's `m_pLookupEntry` and that flag, so a slot registers once, and its `m_pLookupEntry` is set last, once the reference is linked. False, with nothing changed, when the slot is registered already, the texture is on one of the entry's lists, or the heap is full. Safety: `slot` is an entry from `Self::alloc_entries` of a bank filed nowhere, its texture is uploaded, its `m_bUseFlaggedList` is set from the bank file's `SECONDARY_VARIANT_LIST` flag, and no other thread reaches the slot. |
| `unsafe fn ManagerLock::link(&mut self, bank: NonNull<cTextureResource>) -> bool` | Files a loaded bank: head of the flat list, the tree, and the dirty flag the mesh update job watches. False, and nothing filed, when its load state is not 0, a bank of the same pair is filed already, or `bank` is in the list. Safety: `bank` came from `Self::new_resource`, and nothing else files it. |
| `unsafe fn ManagerLock::discard(&mut self, bank: NonNull<cTextureResource>) -> bool` | Tears `bank` down, releasing what its entries registered, and returns its memory. False, and nothing freed, when `bank` is filed. Safety: `bank` came from `Self::new_resource`, and nothing refers to it. |
| `fn ManagerLock::drain_pending_destroys(&mut self)` | Deletes the registry entries whose last texture went away, then moves the mesh update job's dirty flag to the other half. Runs once per frame, after the present. |
| `fn ManagerLock::registered_texture(&self, id: u32) -> Option<Held<'_, cTexture>>` | The texture registered under `id`: the head of the default variant list, else of the flagged one. |
| `fn ManagerLock::d3d_texture_by_id(&self, id: u32) -> Option<ID3D11Texture2D>` | The D3D texture registered under `id`, once uploaded; id 0 names none. |
| `fn ManagerLock::d3d_texture_of_bank(&self, texture: *const cTexture) -> Option<ID3D11Texture2D>` | The D3D texture of `texture` while a filed bank holds it; `texture` is only compared until a bank's entry is found at its address. |
| `fn ManagerLock::textures_of_file(&self, file: &Range<usize>) -> Vec<usize>` | The textures of every filed bank whose wta or wtp lies in the memory range `file`, as addresses: the textures that go away when that file is released. |
| `unsafe fn ManagerLock::entry_state(&self, entry: NonNull<cTextureLookupEntry>) -> EntryState` | Where `entry` stands in the registry. Safety: `entry` is readable: a registry entry, or memory one was freed from. |
| `unsafe fn ManagerLock::lost_registration(&self, bank: NonNull<cTextureResource>) -> Option<LostRegistration>` | The first texture of `bank` whose registration the registry no longer holds as it was made: its entry in this registry, filed under its id, listing the texture and counting it. Safety: `bank` is filed. |
| `fn ManagerLock::first_lost_registration(&self) -> Option<(Held<'_, cTextureResource>, LostRegistration)>` | The first filed bank, in list order, with a texture whose registration the registry no longer holds, and that registration. |
| `unsafe fn ManagerLock::placement(&self, entry: NonNull<cTextureLookupEntry>) -> EntryPlacement` | Where `entry` sits in the id tree and the registry's lists. Safety: `entry` is readable: a registry entry, or memory one was freed from. |
| `fn ManagerLock::tree_fault(&self) -> Option<TreeFault>` | The first fault in the id tree's shape: a child that does not name its parent, a node outside the id range its place allows, or a live entry the tree does not file under its id. The tree keeps larger ids left and equal or smaller ones right. |
| `unsafe fn ManagerLock::surroundings(&self, entry: NonNull<cTextureLookupEntry>) -> NodeSurroundings` | The nodes a removal of `entry` from the id tree touches: the entry, its parent, children and sibling, and the node that takes its place when it has two children (the rightmost one below its left child) with that node's parent and left child. Safety: `entry` is a node of the id tree. |
| `fn ManagerLock::tree_links(&self) -> Vec<NodeLinks>` | The links and colour of every node of the id tree, in no particular order; at most `MAX_LIST_LEN` nodes. |
| `struct NodeLinks` | A tree node's address, id, colour and links, as addresses. |
| `struct NodeInfo` | A tree node's address, id and colour. |
| `struct NodeSurroundings` | The nodes a removal from the id tree touches; see `ManagerLock::surroundings`. |
| `enum TreeFault` | A fault in the shape of the id tree. |
| `struct EntryPlacement` | Where a registry entry sits in the id tree and the registry's lists. |
| `struct EntryState` | Where a registry entry stands, as read under the lock. |
| `struct LostRegistration` | A texture registration the registry no longer holds as it was made. |
| `enum RegistrationFault` |  |

## `nierbindings::gameext::hw::graphics::vertex_layout`

Source: [vertex_layout.rs](../../../../nams/nierbindings/src/gameext/hw/graphics/vertex_layout.rs)

| Item | What it does |
| --- | --- |
| `struct VertexSemantic` |  |
| `fn VertexSemantic::from_name(name: &CStr) -> Option<Self>` | The semantic called `name` in any letter case, one of POSITION, BLENDWEIGHT, BLENDINDICES, NORMAL, TEXCOORD, TANGENT and COLOR; `None` for any other name. |
| `fn VertexSemantic::name(self) -> &'static CStr` | The semantic's upper-case name as the input layout passes it to Direct3D, such as `TEXCOORD`. |
| `fn cVertexElementDesc::semantic(&self) -> Option<VertexSemantic>` | The semantic of this element, `None` when its semantic number is not one of the seven known. |
| `fn cVertexElementDesc::semantic_index(&self) -> u32` | The number after the semantic name, 1 for `TEXCOORD1`, taken from the low byte only (0 to 255). |
| `fn cVertexElementDesc::dxgi_format(&self) -> Option<DXGI_FORMAT>` | The DXGI format of the element's data: `DXGI_FORMAT_UNKNOWN` for format -1, `None` for a format number past the 14 known. |
| `fn cVertexLayoutImpl::cache_strides_and_elements(&mut self, elements: &mut [cVertexElementDesc]) -> bool` | Copies `elements` into the layout and sets each vertex stream's stride to the furthest end of its elements; false when there are more than 16 elements, a stream is 8 or more, or a format is not one of the 14 known. |

## `nierbindings::gameext::hw::movie`

Movie queue playback and inspection.

Source: [movie.rs](../../../../nams/nierbindings/src/gameext/hw/movie.rs)

| Item | What it does |
| --- | --- |
| `struct MovieHandle` | Non-zero identifier of a queued or playing movie slot. |
| `const fn MovieHandle::new(raw: i32) -> Option<Self>` | Wraps a raw handle identifier; returns `None` for zero. |
| `const fn MovieHandle::raw(self) -> i32` | Raw handle identifier. |
| `fn movie_play_params(create_flags: MovieCreateFlags) -> MoviePlayParams` | Builds a fullscreen `MoviePlayParams` with default UV corners and the given creation flags. |
| `struct MovieSlotRef` | Borrowed read-only view of one movie slot. |
| `fn MovieSlotRef::handle(&self) -> Option<MovieHandle>` | Handle identifier of this slot; `None` if unassigned. |
| `fn MovieSlotRef::slot_index(&self) -> i32` | Pool index assigned to this slot. |
| `fn MovieSlotRef::create_flags(&self) -> MovieCreateFlags` | Creation flags applied when the movie was started. |
| `fn MovieSlotRef::control_flags(&self) -> MovieControlFlags` | Pending control flags for the slot. |
| `fn MovieSlotRef::status(&self) -> &'t MovieStatus` | Current playback status record for the slot. |
| `fn MovieSlotRef::state(&self) -> MovieStatusState` | High-level playback state of the slot. |
| `fn MovieSlotRef::decoder_state(&self) -> MovieDecoderState` | Internal decoder state machine step of the slot. |
| `fn MovieSlotRef::decoder_flags(&self) -> MovieDecoderFlags` | Internal decoder status flags of the slot. |
| `fn MovieSlotRef::current_frame(&self) -> i32` | Current decoded frame number, or negative before the first frame. |
| `fn MovieSlotRef::total_frames(&self) -> i32` | Total number of frames reported by the movie header. |
| `fn MovieSlotRef::framerate(&self) -> i32` | Movie framerate in thousandths of a frame per second (e.g. `30000` for 30 fps). |
| `fn MovieSlotRef::dimensions(&self) -> (i32, i32)` | Display dimensions `(width, height)` reported by the movie header. |
| `fn MovieSlotRef::is_frame_uploaded(&self) -> bool` | Whether a frame has been presented for this slot. |
| `fn MovieSlotRef::is_reserved_slot(&self) -> bool` | Whether this slot belongs to the reserved slot pool. |
| `fn MovieSlotRef::tag(&self) -> String` | Tag string attached to this slot. |
| `fn MovieSlotRef::movie_path(&self) -> String` | Movie file path being played in this slot. |
| `struct MovieSlotIter` | Iterator over a linked list of movie slots. |
| `struct MovieQueueRef` | Read-only view of the movie queue, scoped to the scene thread. |
| `fn MovieQueueRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the movie queue for read-only inspection on the scene thread. |
| `fn MovieQueueRef::is_empty(&self) -> bool` | Whether neither the pending list nor the active list holds any movie slot. |
| `fn MovieQueueRef::has_active_frame(&self) -> bool` | Whether at least one active movie slot has a live decoded frame. |
| `fn MovieQueueRef::volume(&self) -> f32` | Current global movie audio volume multiplier. |
| `fn MovieQueueRef::status(&self, handle: MovieHandle) -> MovieStatusState` | Playback state of `handle`, or `MovieStatusState::IDLE` if not queued or active. |
| `fn MovieQueueRef::pending_slots(&self) -> MovieSlotIter<'t>` | Iterates over movie slots waiting to move into the active queue. |
| `fn MovieQueueRef::active_slots(&self) -> MovieSlotIter<'t>` | Iterates over currently active movie slots. |
| `fn MovieQueueRef::find(&self, handle: MovieHandle) -> Option<MovieSlotRef<'t>>` | Finds the queued or active slot matching `handle`. |
| `struct MovieQueueMut` | Mutable view of the movie queue, scoped to the scene thread. |
| `fn MovieQueueMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the movie queue for mutation on the scene thread. |
| `fn MovieQueueMut::as_ref(&self) -> MovieQueueRef<'_>` | Read-only view of the movie queue. |
| `fn MovieQueueMut::start(&mut self, path: &str, params: &mut MoviePlayParams) -> Option<MovieHandle>` | Starts playing `path` with `params` using the default movie file heap pool. |
| `unsafe fn MovieQueueMut::start_with_heap(&mut self, path: &str, params: &mut MoviePlayParams, heap: *mut cHeapInfo) -> Option<MovieHandle>` | Starts playing `path` with `params` allocated on `heap` (or the default pool when null). Safety: `heap` must be null or point to a live heap valid for the movie slot's lifetime. |
| `fn MovieQueueMut::play(&mut self, handle: MovieHandle)` | Requests playback start on the slot identified by `handle`. |
| `fn MovieQueueMut::play_all(&mut self)` | Requests playback start on every queued and active slot. |
| `fn MovieQueueMut::stop(&mut self, handle: MovieHandle)` | Requests playback stop on the slot identified by `handle`. |
| `fn MovieQueueMut::set_requested_seek_frame(&mut self, handle: MovieHandle, seek_frame: i32) -> bool` | Writes `seek_frame` into `requested_seek_frame` for the queued or active slot matching `handle`. |
| `fn MovieQueueMut::stop_all(&mut self)` | Requests playback stop on every queued and active slot. |
| `fn MovieQueueMut::set_volume(&mut self, volume: f32)` | Sets the global movie audio volume multiplier. |
