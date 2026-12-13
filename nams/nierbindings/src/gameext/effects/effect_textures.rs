//! Effect textures.
//!
//! `EffectTextureRegistry` lists, per texture id, the `EffectTextureDep` of each loaded effect
//! that uses it. A dependency holds the texture's `.wta`/`.wtp` files and, once the effect tick on
//! the main loop has filed them, the textures of their bank. The registry's lock guards the lists
//! and the release of a dependency.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::NonNull;

use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::System::Threading::{EnterCriticalSection, LeaveCriticalSection};

use crate::bindings::GameGlobals;
use crate::bindings::Hw::Graphics::cTexture;
use crate::bindings::Hw::{EffectTextureData, EffectTextureDep};
use crate::bindings::hap::EffectTextureRegistry;
use crate::gameext::texture_preview::TextureSource;
use crate::gameext::threads::Scene;

/// Texture ids the registry has a slot for.
const SLOTS: u16 = 1000;

impl EffectTextureRegistry {
    /// Takes the registry's lock. The effect tick records a texture's data without the lock, and
    /// it does not run while a scene token lives.
    pub fn lock<'s>(_scene: &'s Scene<'_>) -> EffectTextureLock<'s> {
        // SAFETY: only the global's address is taken.
        let registry = unsafe { (*GameGlobals::ptr()).g_EffectTextureRegistry.as_ptr() };
        // SAFETY: a plain read of a flag set once, when the registry starts.
        let entered = unsafe { (*registry).inited } != 0;
        if entered {
            // SAFETY: an initialised critical section, reached through its address alone since
            // other threads take it at the same time.
            unsafe { EnterCriticalSection(&raw mut (*registry).lock) };
        }
        EffectTextureLock {
            registry,
            entered,
            _scene: PhantomData,
        }
    }
}

/// The registry's lock, held while this lives. Not `Send`: it is left on the thread that took it.
pub struct EffectTextureLock<'s> {
    registry: *mut EffectTextureRegistry,
    entered: bool,
    _scene: PhantomData<&'s Scene<'s>>,
}

impl Drop for EffectTextureLock<'_> {
    fn drop(&mut self) {
        if self.entered {
            // SAFETY: leaves the section `lock` entered on this thread.
            unsafe { LeaveCriticalSection(&raw mut (*self.registry).lock) };
        }
    }
}

impl EffectTextureLock<'_> {
    /// The texture registered under `id` by the first loaded effect that uses it.
    pub fn texture(&self, id: u16) -> Option<EffectTextureView<'_>> {
        if id >= SLOTS {
            return None;
        }
        // SAFETY: the slot array and the slot for `id`, read under the lock; a slot's head is the
        // link that starts its dependency.
        let head = unsafe {
            let slots = NonNull::new((*self.registry).by_id)?;
            (*slots.as_ptr().add(usize::from(id))).head
        };
        let dependency = NonNull::new(head)?.cast::<EffectTextureDep>();
        // SAFETY: a listed dependency, which the lock keeps from going back to the pool and the
        // scene token keeps from being recorded while the view lives.
        let data = unsafe { &(*dependency.as_ptr()).data };
        Some(EffectTextureView { data })
    }
}

/// One effect texture's recorded data, readable while the lock is held.
pub struct EffectTextureView<'g> {
    data: &'g EffectTextureData,
}

/// How an effect texture is cut into frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectTextureLayout {
    /// Images the texture's bank holds.
    pub images: u32,
    /// Frames an effect plays from it: the atlas cells, else the images.
    pub frames: u32,
    /// Atlas cells per row; 0 when the texture is no atlas.
    pub columns: u32,
    /// Width of one atlas cell as a fraction of the image's.
    pub cell_u: f32,
    /// Height of one atlas cell as a fraction of the image's.
    pub cell_v: f32,
}

impl EffectTextureView<'_> {
    /// The image count, frame count and atlas cells recorded for this texture, as [`EffectTextureLayout`] describes them.
    pub fn layout(&self) -> EffectTextureLayout {
        EffectTextureLayout {
            images: self.data.texture_count,
            frames: self.data.frame_count,
            columns: self.data.atlas_columns,
            cell_u: self.data.atlas_cell_u,
            cell_v: self.data.atlas_cell_v,
        }
    }

    /// Image `image`, as a reference of its own to the D3D texture, which stays valid after the
    /// effect unloads; None while it is not uploaded.
    fn texture(&self, image: u32) -> Option<&cTexture> {
        if image >= self.data.texture_count {
            return None;
        }
        let textures = NonNull::new(self.data.textures)?;
        let at = usize::try_from(image).ok()?;
        // SAFETY: entry `image` of the list of `texture_count` textures, which the lock keeps
        // allocated.
        let texture = unsafe { textures.add(at).read() };
        // SAFETY: a texture of the bank the dependency's files keep loaded while it is listed.
        unsafe { texture.as_ref() }
    }

    /// Image `image` of the texture's bank as a reference of its own to its Direct3D 11 texture, which stays valid after the effect unloads; `None` past the last image or while it is not uploaded.
    pub fn image(&self, image: u32) -> Option<ID3D11Texture2D> {
        self.texture(image)?.d3d_texture()
    }

    /// A preview source for image `image` of the texture's bank, as [`cTexture::preview_source`] gives it; `None` past the last image or when there is none.
    pub fn preview_source(&self, image: u32) -> Option<TextureSource> {
        self.texture(image)?.preview_source()
    }
}
