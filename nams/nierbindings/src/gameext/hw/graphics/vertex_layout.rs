use std::ffi::CStr;
use std::sync::LazyLock;

use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_UNKNOWN};

use crate::bindings::Hw::Graphics::cVertexElementDesc;
use crate::bindings::Hw::cVertexLayoutImpl;
use crate::bindings::funcgen::Funcs::Hw_cVertexLayoutImpl_CacheStridesAndElements;
use crate::game_globals;

static SEMANTIC_NAMES: LazyLock<[Option<&'static CStr>; 7]> = LazyLock::new(|| {
    game_globals().g_VertexSemanticNames.map(|name| {
        if name.is_null() {
            None
        } else {
            Some(unsafe { CStr::from_ptr(name.cast()) })
        }
    })
});

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct VertexSemantic(usize);

impl VertexSemantic {
    /// The semantic called `name` in any letter case, one of POSITION, BLENDWEIGHT, BLENDINDICES, NORMAL, TEXCOORD, TANGENT and COLOR; `None` for any other name.
    pub fn from_name(name: &CStr) -> Option<Self> {
        SEMANTIC_NAMES
            .iter()
            .position(|entry| {
                entry.is_some_and(|entry| entry.to_bytes().eq_ignore_ascii_case(name.to_bytes()))
            })
            .map(Self)
    }

    /// The semantic's upper-case name as the input layout passes it to Direct3D, such as `TEXCOORD`.
    pub fn name(self) -> &'static CStr {
        SEMANTIC_NAMES[self.0].expect("a vertex semantic has a name")
    }
}

impl cVertexElementDesc {
    /// The semantic of this element, `None` when its semantic number is not one of the seven known.
    pub fn semantic(&self) -> Option<VertexSemantic> {
        let index = self.m_uSemantic as usize;
        SEMANTIC_NAMES.get(index)?.map(|_| VertexSemantic(index))
    }

    /// The number after the semantic name, 1 for `TEXCOORD1`, taken from the low byte only (0 to 255).
    pub fn semantic_index(&self) -> u32 {
        self.m_uSemanticIndex & 0xff
    }

    /// The DXGI format of the element's data: `DXGI_FORMAT_UNKNOWN` for format -1, `None` for a format number past the 14 known.
    pub fn dxgi_format(&self) -> Option<DXGI_FORMAT> {
        if self.m_uFormat == u32::MAX {
            return Some(DXGI_FORMAT_UNKNOWN);
        }
        game_globals()
            .g_VertexFormatToDxgiFormat
            .get(self.m_uFormat as usize)
            .copied()
    }
}

impl cVertexLayoutImpl {
    /// Copies `elements` into the layout and sets each vertex stream's stride to the furthest end of its elements; false when there are more than 16 elements, a stream is 8 or more, or a format is not one of the 14 known.
    pub fn cache_strides_and_elements(&mut self, elements: &mut [cVertexElementDesc]) -> bool {
        if elements.len() > self.m_ElementDescs.len()
            || elements
                .iter()
                .any(|element| usize::from(element.m_uStream) >= self.m_auStrides.len())
        {
            return false;
        }
        unsafe {
            Hw_cVertexLayoutImpl_CacheStridesAndElements(
                self,
                elements.as_mut_ptr().cast(),
                elements.len() as u32,
            )
            .get()
        }
    }
}
