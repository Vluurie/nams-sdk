use crate::bindings::app::ResourceGet;
use crate::bindings::hap::Puid;
use crate::bindings::lib::message_slot::Slot;
use crate::bindings::lib::sany_detail::SerializableAnyImpl;
use crate::bindings::lib::variants::VariantCore;
use std::fmt::Debug;
use std::marker::PhantomData;
use std::mem::transmute_copy;
use std::ops::{Deref, DerefMut};
#[derive(Debug)]
#[repr(C)]
pub struct StaticArray<T: 'static + Debug, const N: usize> {
    pub arr: Array<T>,
    pub items: [T; N],
}

#[derive(Debug)]
#[repr(C)]
pub struct CCallbackImpl<const N: usize> {
}

#[derive(Debug)]
#[repr(C)]
pub struct CCallback<T, P, const N: usize> {
    pub base: CCallbackImpl<N>,
    pub m_pObj: *mut T,
    pub m_Func: *mut (),
    pd: PhantomData<P>,
}

#[repr(C)]
#[derive(Debug)]
pub struct MessageSlot<RET, Args> {
    base: Slot,
    pd: PhantomData<(RET, Args)>,
}
impl<RET, Args> Deref for MessageSlot<RET, Args> {
    type Target = Slot;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}
impl<RET, Args> DerefMut for MessageSlot<RET, Args> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct HandleContentT<T> {
    pd: PhantomData<T>,
}
#[repr(C)]
pub struct stream_output_adapter<T> {
    pd: PhantomData<T>,
}
#[repr(C)]
pub struct string_output_adapter<T> {
    pd: PhantomData<T>,
}
#[repr(C)]
pub struct component_buffers<T> {
    pd: PhantomData<T>,
}
#[repr(C)]
pub struct argument_list<T> {
    pd: PhantomData<T>,
}
#[repr(C)]
pub struct format_string_parser<T> {
    pd: PhantomData<T>,
}

#[repr(C)]
pub struct scanset_buffer<T> {
    pd: PhantomData<T>,
}
#[repr(C)]
pub struct Listener<RET, Args> {
    pd: PhantomData<(RET, Args)>,
}
#[repr(C)]
pub struct StaticListenerRequest<RET, Args> {
    pd: PhantomData<(RET, Args)>,
}

impl Debug for ResourceGet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResourceGet")
            .field("base", &self.base)
            .finish()
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct Chain<T: 'static + Debug> {
    pd: PhantomData<T>,
}

#[derive(Debug)]
#[repr(C)]
pub struct Tree<T: 'static + Debug> {
    parent: Option<&'static mut T>,
    first_child: Option<&'static mut T>,
    last_child: Option<&'static mut T>,
    prev_sibling: Option<&'static mut T>,
    next_sibling: Option<&'static mut T>,

    pd: PhantomData<T>,
}

impl<T: 'static + Debug> Tree<T> {
    pub fn children_mut(&mut self) -> Vec<&mut T> {
        let mut result = vec![];

        let mut cur = &mut self.first_child;

        while let Some(this) = cur {
            result.push(unsafe { transmute_copy(this) });

            // because Tree is always at offset 8
            cur = &mut unsafe { &mut *(&raw mut **this).byte_add(0x8).cast::<Self>() }
                .next_sibling;
        }

        result
    }
    pub fn children(&self) -> Vec<&T> {
        let mut result = vec![];

        let mut cur = &self.first_child;

        while let Some(this) = cur {
            result.push(unsafe { transmute_copy(this) });

            // because Tree is always at offset 8
            cur = &unsafe { &*(&raw const **this).byte_add(0x8).cast::<Self>() }.next_sibling;
        }

        result
    }

    pub fn parent(&mut self) -> Option<&mut T> {
        self.parent.as_deref_mut()
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SerializableAnyImplT<T: 'static + Debug> {
    pub(crate) base: SerializableAnyImpl,
    pub(crate) item: T,
}

#[derive(Debug)]
#[repr(C)]
pub struct VariantCore_PuidType<T: 'static + Debug> {
    pub(crate) base: VariantCore,
    pub(crate) item: T,
}

#[derive(Debug)]
#[repr(C)]
pub struct VariantCore_BuildInType<T: 'static + Debug> {
    pub(crate) base: VariantCore,
    _marker: PhantomData<T>,
}

#[derive(Debug)]
#[repr(C)]
pub struct VariantCore_AllocateType<T: 'static + Debug> {
    pub(crate) base: VariantCore,
    _marker: PhantomData<T>,
}

#[derive(Debug)]
#[repr(C)]
pub struct VariantCore_ShareType<T: 'static + Debug> {
    pub(crate) base: VariantCore,
    _marker: PhantomData<T>,
}

#[repr(C)]
pub struct ProxyT<GETTER: 'static> {
    pub(crate) getter: *mut GETTER,
    pub(crate) puid: Puid,
}
impl<GETTER: 'static> Debug for ProxyT<GETTER>
where
    GETTER: Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyT")
            .field("getter", &self.getter)
            .field("puid", &self.puid)
            .finish()
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct DynamicArray<T: 'static + Debug> {
    pub arr: Array<T>,
}
#[repr(C)]
#[derive(Debug)]
pub struct AllocatedArray<T: 'static + Debug> {
    pub arr: Array<T>,
}
#[repr(C)]
#[derive(Debug)]
pub struct pair<A: Debug, B: Debug> {
    pub a: A,
    pub b: B,
}
unsafe impl<A: Debug + Sync, B: Debug + Sync> Sync for pair<A, B> {}

#[repr(C)]
#[derive(Debug)]
pub struct Array<T: 'static + Debug> {
    pub(crate) mvt: *mut usize,
    pub(crate) p_items: *mut T,
    pub(crate) count: usize,
    pub(crate) size: usize,
}
