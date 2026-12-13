use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::{ManuallyDrop, MaybeUninit, size_of, transmute};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{copy_nonoverlapping, read_unaligned};
use std::slice::from_raw_parts;

use nierbindings::abi::Abi;
use nierbindings::gameext::mesh_textures::describe;
use nierbindings::gameext::texture_preview::{TexturePreview, full};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};
use windows::Win32::Graphics::Direct3D12::{
    ID3D12CommandQueue, ID3D12Device, ID3D12Resource,
};

/// Active graphics backend NAMS is presenting through.
#[repr(u32)]
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Abi)]
pub enum GraphicsBackend {
    #[default]
    Unknown = 0,
    D3d11 = 1,
    D3d12 = 2,
}

impl GraphicsBackend {
    #[doc(hidden)]
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            1 => Self::D3d11,
            2 => Self::D3d12,
            _ => Self::Unknown,
        }
    }
}

/// Sink callback receiving RGBA back-buffer pixels from the host.
#[doc(hidden)]
pub type ReadRgbaSink =
    extern "C" fn(ctx: *mut c_void, width: u32, height: u32, rgba: *const u8, len: usize);

/// Raw presentation frame table passed across the C ABI for both D3D11 and D3D12.
#[repr(C)]
#[non_exhaustive]
#[derive(Clone, Copy, Abi)]
pub struct PresentFrame {
    /// Byte size of this struct in the sender's ABI.
    pub size: u32,
    /// [`GraphicsBackend`] discriminant encoded as `u32`.
    pub backend: u32,
    pub width: u32,
    pub height: u32,
    /// `ID3D11Texture2D` on D3D11, `ID3D12Resource` on D3D12.
    pub texture: *mut c_void,
    /// `ID3D11Device` on D3D11, `ID3D12Device` on D3D12.
    pub device: *mut c_void,
    /// `ID3D11DeviceContext` on D3D11, `ID3D12CommandQueue` on D3D12.
    pub queue_or_context: *mut c_void,
    #[doc(hidden)]
    pub read_rgba: Option<extern "C" fn(ctx: *mut c_void, sink: ReadRgbaSink)>,
}

impl PresentFrame {
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        backend: GraphicsBackend,
        width: u32,
        height: u32,
        texture: *mut c_void,
        device: *mut c_void,
        queue_or_context: *mut c_void,
        read_rgba: Option<extern "C" fn(ctx: *mut c_void, sink: ReadRgbaSink)>,
    ) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            backend: backend as u32,
            width,
            height,
            texture,
            device,
            queue_or_context,
            read_rgba,
        }
    }
}

/// Borrowed D3D11 objects for the active presented frame.
#[non_exhaustive]
#[derive(Clone, Copy)]
pub struct D3d11Frame<'a> {
    pub device: &'a ID3D11Device,
    pub context: &'a ID3D11DeviceContext,
    pub texture: &'a ID3D11Texture2D,
}

/// Borrowed D3D12 objects for the active presented frame.
#[non_exhaustive]
#[derive(Clone, Copy)]
pub struct D3d12Frame<'a> {
    pub device: &'a ID3D12Device,
    pub queue: &'a ID3D12CommandQueue,
    pub texture: &'a ID3D12Resource,
}

/// The back buffer and device handles of the frame being presented (D3D11 or D3D12). Lent to
/// `set_on_after_present_draw` and `TaskApi::add_render_task` on the render thread and valid
/// only during that call.
pub struct BackBufferView<'a> {
    backend: GraphicsBackend,
    width: u32,
    height: u32,
    d3d11_texture: ManuallyDrop<Option<ID3D11Texture2D>>,
    d3d11_device: ManuallyDrop<Option<ID3D11Device>>,
    d3d11_context: ManuallyDrop<Option<ID3D11DeviceContext>>,
    d3d12_texture: ManuallyDrop<Option<ID3D12Resource>>,
    d3d12_device: ManuallyDrop<Option<ID3D12Device>>,
    d3d12_queue: ManuallyDrop<Option<ID3D12CommandQueue>>,
    read_rgba_fn: Option<extern "C" fn(ctx: *mut c_void, sink: ReadRgbaSink)>,
    _frame: PhantomData<&'a *const ()>,
}

impl BackBufferView<'_> {
    /// # Safety
    /// `raw` must point to a valid [`PresentFrame`] whose COM pointers match its `backend` and
    /// remain alive for the lifetime of this view.
    pub(crate) unsafe fn from_present_frame(raw: *const PresentFrame) -> Option<Self> {
        if raw.is_null() {
            return None;
        }
        // SAFETY: `PresentFrame` is plain C data, overwritten below from `raw`.
        let mut frame: PresentFrame = unsafe { MaybeUninit::zeroed().assume_init() };
        // SAFETY: caller guarantees `raw` points to a readable `PresentFrame` header.
        let reported = unsafe { read_unaligned(raw.cast::<u32>()) } as usize;
        if reported < size_of::<u32>() * 2 {
            return None;
        }
        let copy_len = reported.min(size_of::<PresentFrame>());
        // SAFETY: `raw` is a readable `PresentFrame` of at least `reported` bytes.
        unsafe {
            copy_nonoverlapping(raw.cast::<u8>(), (&raw mut frame).cast::<u8>(), copy_len);
        }
        let backend = GraphicsBackend::from_raw(frame.backend);
        // SAFETY: `Option<ID3D*>` is a transparent nullable COM pointer; `ManuallyDrop` prevents
        // releasing a reference the view does not own.
        let (d3d11_texture, d3d11_device, d3d11_context, d3d12_texture, d3d12_device, d3d12_queue) =
            match backend {
                GraphicsBackend::D3d11 => unsafe {
                    (
                        ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D11Texture2D>>(
                            frame.texture,
                        )),
                        ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D11Device>>(
                            frame.device,
                        )),
                        ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D11DeviceContext>>(
                            frame.queue_or_context,
                        )),
                        ManuallyDrop::new(None),
                        ManuallyDrop::new(None),
                        ManuallyDrop::new(None),
                    )
                },
                GraphicsBackend::D3d12 => unsafe {
                    (
                        ManuallyDrop::new(None),
                        ManuallyDrop::new(None),
                        ManuallyDrop::new(None),
                        ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12Resource>>(
                            frame.texture,
                        )),
                        ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12Device>>(
                            frame.device,
                        )),
                        ManuallyDrop::new(transmute::<*mut c_void, Option<ID3D12CommandQueue>>(
                            frame.queue_or_context,
                        )),
                    )
                },
                GraphicsBackend::Unknown => (
                    ManuallyDrop::new(None),
                    ManuallyDrop::new(None),
                    ManuallyDrop::new(None),
                    ManuallyDrop::new(None),
                    ManuallyDrop::new(None),
                    ManuallyDrop::new(None),
                ),
            };
        Some(Self {
            backend,
            width: frame.width,
            height: frame.height,
            d3d11_texture,
            d3d11_device,
            d3d11_context,
            d3d12_texture,
            d3d12_device,
            d3d12_queue,
            read_rgba_fn: frame.read_rgba,
            _frame: PhantomData,
        })
    }

    /// Which graphics backend owns this frame.
    pub fn backend(&self) -> GraphicsBackend {
        self.backend
    }

    /// Back buffer width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Back buffer height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The D3D11 back buffer texture, or `None` when running on D3D12.
    pub fn texture(&self) -> Option<&ID3D11Texture2D> {
        self.d3d11_texture.as_ref()
    }

    /// Borrowed D3D11 device, context, and back buffer texture, or `None` on D3D12.
    pub fn d3d11(&self) -> Option<D3d11Frame<'_>> {
        Some(D3d11Frame {
            device: self.d3d11_device.as_ref()?,
            context: self.d3d11_context.as_ref()?,
            texture: self.d3d11_texture.as_ref()?,
        })
    }

    /// Borrowed D3D12 device, command queue, and back buffer resource, or `None` on D3D11.
    pub fn d3d12(&self) -> Option<D3d12Frame<'_>> {
        Some(D3d12Frame {
            device: self.d3d12_device.as_ref()?,
            queue: self.d3d12_queue.as_ref()?,
            texture: self.d3d12_texture.as_ref()?,
        })
    }

    /// The whole frame as tightly packed RGBA, read back from the GPU on either D3D11 or D3D12;
    /// `None` when the back buffer cannot be read back. The read stalls the device, so call it
    /// only for a frame you need.
    pub fn read_rgba(&self) -> Option<TexturePreview> {
        if let Some(read_fn) = self.read_rgba_fn {
            extern "C" fn capture_sink(
                ctx: *mut c_void,
                width: u32,
                height: u32,
                rgba: *const u8,
                len: usize,
            ) {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    if ctx.is_null()
                        || rgba.is_null()
                        || width == 0
                        || height == 0
                        || len > isize::MAX as usize
                    {
                        return;
                    }
                    // SAFETY: `ctx` points to the stack-local `Option<TexturePreview>`.
                    let out = unsafe { &mut *ctx.cast::<Option<TexturePreview>>() };
                    // SAFETY: host guarantees `rgba` covers `len` readable bytes for this call.
                    let bytes = unsafe { from_raw_parts(rgba, len) };
                    *out = Some(TexturePreview {
                        width,
                        height,
                        rgba: bytes.to_vec(),
                    });
                }));
            }
            let mut out: Option<TexturePreview> = None;
            read_fn((&raw mut out).cast::<c_void>(), capture_sink);
            return out;
        }
        let texture = self.d3d11_texture.as_ref()?;
        if describe(texture).SampleDesc.Count > 1 {
            return None;
        }
        // SAFETY: `texture` is a live borrowed D3D11 texture for this frame.
        let device = unsafe { texture.GetDevice() }.ok()?;
        // SAFETY: `device` is a live D3D11 device returned by `GetDevice`.
        let context = unsafe { device.GetImmediateContext() }.ok()?;
        full(&device, &context, texture)
    }
}
