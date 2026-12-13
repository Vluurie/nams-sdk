use std::ffi::c_void;

use windows::Win32::Graphics::Direct3D11::ID3D11PixelShader;
use windows::core::{IUnknown, Interface};

use crate::bindings::Hw::Graphics::{cShaderHandle, cShaderObject};
use crate::bindings::Hw::cHeapInfo;
use crate::bindings::cModel::cModelWork::{ShaderStruct2, cShaderLibrary};
use crate::bindings::funcgen::Funcs::{
    CreatePixelShaderFromBytecode, ShaderStruct2_AssignShaderPair, cShaderLibrary_FindPixelShader,
    cShaderLibrary_FindVertexShader, cShaderLibrary_InitMaps, cShaderLibrary_LoadShader,
};
use crate::bindings::Hw::cFmerge;
use crate::{AsCString, CStrPtr, game_globals};

/// Which of the two blobs `<name>.vso` / `<name>.pso` a load should pull out of the archive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShaderStages {
    Vertex,
    Pixel,
    Both,
}

impl ShaderStages {
    const fn flags(self) -> (i32, i32) {
        match self {
            Self::Vertex => (1, 0),
            Self::Pixel => (0, 1),
            Self::Both => (1, 1),
        }
    }
}

impl cShaderLibrary {
    /// The library the graphics startup fills, keyed by the shader names in [`Self::load`].
    pub fn global() -> &'static mut Self {
        &mut game_globals().g_ShaderLibrary
    }

    /// The archive `.vso`/`.pso` blobs are read from.
    pub fn archive() -> &'static mut cFmerge {
        &mut game_globals().g_ShaderArchive
    }

    /// Makes `heap` the library's heap and allocates in it the entry lists for 3000 vertex and 3000 pixel shaders, keeping lists that already exist; true even when the heap cannot hold them.
    pub fn init_maps(&mut self, heap: &mut cHeapInfo) -> bool {
        unsafe { cShaderLibrary_InitMaps(self, heap) }.get()
    }

    /// Compiles `<name>.vso` and/or `<name>.pso` out of `archive` and files the result under
    /// `name`. Both stages share the base name; `Both` loads the vertex one first and stops on
    /// its failure.
    pub fn load(&mut self, name: &str, archive: &mut cFmerge, stages: ShaderStages) -> bool {
        let (vertex, pixel) = stages.flags();
        unsafe {
            cShaderLibrary_LoadShader(self, name.as_cstring().as_cptr(), archive, vertex, pixel)
                != 0
        }
    }

    /// Same as [`Self::load`] against the global archive.
    pub fn load_from_archive(&mut self, name: &str, stages: ShaderStages) -> bool {
        let archive = Self::archive();
        self.load(name, archive, stages)
    }

    /// Both finders hand back the entry's shader handle (`cShaderMemorizeVS/PS::m_Shader`), null
    /// when the name is not in the map. The callers pass that handle straight back into the game,
    /// so it stays a raw pointer here.
    pub fn find_vertex_shader(&mut self, name: &str) -> *mut cShaderHandle {
        unsafe { cShaderLibrary_FindVertexShader(self, name.as_cstring().as_cptr()) }
    }

    /// The handle of the pixel shader filed under exactly `name` (case-sensitive), null when no pixel shader has that name.
    pub fn find_pixel_shader(&mut self, name: &str) -> *mut cShaderHandle {
        unsafe { cShaderLibrary_FindPixelShader(self, name.as_cstring().as_cptr()) }
    }

    /// The shader object filed under the pixel shader `name`, `None` when the name is not in the
    /// map.
    pub fn pixel_shader_object(&mut self, name: &str) -> Option<&mut cShaderObject> {
        let handle = unsafe { self.find_pixel_shader(name).as_ref() }?;
        unsafe { handle.m_pShader.as_mut() }
    }
}

impl cShaderObject {
    /// The pixel shader the object draws with, `None` while it holds none.
    pub fn pixel_shader(&self) -> Option<ID3D11PixelShader> {
        let raw = unsafe { self.m_pPayload.cast::<*mut c_void>().as_ref() }?;
        unsafe { ID3D11PixelShader::from_raw_borrowed(raw) }.cloned()
    }

    /// Makes the object draw with `shader` and releases the one it held.
    pub fn set_pixel_shader(&mut self, shader: &ID3D11PixelShader) {
        let cell = self.m_pPayload.cast::<*mut c_void>();
        if cell.is_null() {
            return;
        }
        let old = unsafe { cell.replace(shader.clone().into_raw()) };
        if !old.is_null() {
            drop(unsafe { IUnknown::from_raw(old) });
        }
    }
}

impl cShaderHandle {
    /// Makes a shader object out of compiled pixel shader `bytecode` and points the handle at it.
    /// False when the device refuses the bytecode.
    pub fn create_pixel_shader(&mut self, bytecode: &[u8]) -> bool {
        #[allow(deprecated)]
        unsafe {
            CreatePixelShaderFromBytecode(
                self,
                bytecode.as_ptr().cast_mut().cast(),
                bytecode.len() as u64,
            )
            .get()
        }
    }
}

impl ShaderStruct2 {
    /// Looks both stages up in the global library and hands the pair to the game. Fails when the
    /// vertex shader is not in the map; a missing pixel shader leaves that half untouched.
    pub fn assign_pair(&mut self, vertex: &str, pixel: &str) -> bool {
        let lib = cShaderLibrary::global();
        let vs = lib.find_vertex_shader(vertex);
        let ps = lib.find_pixel_shader(pixel);
        unsafe { ShaderStruct2_AssignShaderPair(self, vs.cast(), ps.cast()) != 0 }
    }

    /// Same name for both stages, the common case.
    pub fn assign(&mut self, name: &str) -> bool {
        self.assign_pair(name, name)
    }

    /// Hands over shaders that were built rather than looked up by name.
    pub fn assign_handles(
        &mut self,
        vertex: &mut cShaderHandle,
        pixel: &mut cShaderHandle,
    ) -> bool {
        let vs: *mut *mut () = (vertex as *mut cShaderHandle).cast();
        let ps: *mut *mut () = (pixel as *mut cShaderHandle).cast();
        #[allow(deprecated)]
        unsafe {
            ShaderStruct2_AssignShaderPair(self, vs, ps) != 0
        }
    }

    /// The vertex shader of `vertex` together with the pixel shader behind `pixel`. The pair's
    /// previous shaders are released first; the new ones go in unowned, so dropping the pair
    /// later destroys neither.
    pub fn assign_vertex_of(&mut self, vertex: &mut ShaderStruct2, pixel: &mut cShaderHandle) -> bool {
        let vs: *mut *mut () = &raw mut vertex.m_pVertexShader;
        let ps: *mut *mut () = (pixel as *mut cShaderHandle).cast();
        #[allow(deprecated)]
        unsafe {
            ShaderStruct2_AssignShaderPair(self, vs, ps) != 0
        }
    }
}
