use crate::bindings::{
    Hw::Graphics::cConstantBufferSlot,
    Hw::cHeapInfo,
    Math::cVec4,
    Shader::{
        Common::{
            cb_CB_v9, cb_CamParam_HPixel_Buffer, cb_ComputeParticleBufferIndex,
            cb_ConstantStripData, cb_OffsetBuffer, cb_PSParamBuffer1_v1, cb_ParamBuffer_v11,
            cb_SceneBuffer_v1, cb_SceneBuffer_v4, cb_ShadowView_Buffer,
        },
        Slots::{
            cConstantBufferSlot_CB_v9, cConstantBufferSlot_CamParam_HPixel_Buffer,
            cConstantBufferSlot_ComputeParticleBufferIndex, cConstantBufferSlot_ConstantStripData,
            cConstantBufferSlot_OffsetBuffer, cConstantBufferSlot_PSParamBuffer1_v1,
            cConstantBufferSlot_ParamBuffer_v11, cConstantBufferSlot_SceneBuffer_v1,
            cConstantBufferSlot_SceneBuffer_v4, cConstantBufferSlot_ShadowView_Buffer,
        },
    },
    cModel::cModelWork::cConstantBufferImpl,
    funcgen::Funcs::{
        CreateConstantBufferWithData, Hw_cConstantBufferImpl_BeginWrite,
        Hw_cConstantBufferImpl_CommitWrite, Hw_cConstantBufferImpl_GetCapacity,
        cConstantBufferSlot_FreeOwned, cConstantBufferSlot_FreeOwned_1, cConstantBufferSlot_Init,
    },
};
use std::ptr::null_mut;

impl cConstantBufferSlot {
    /// A new buffer of `size_of::<T>()` bytes initialised from `data`.
    pub fn create_with_data<T>(&mut self, data: &mut T, heap: &mut cHeapInfo) -> bool {
        let data: *mut T = data;
        let Ok(size) = u32::try_from(size_of::<T>()) else {
            return false;
        };
        unsafe { CreateConstantBufferWithData(self, data.cast(), size, heap) != 0 }
    }

    /// Frees the buffer when the slot owns it, then clears the slot.
    pub fn free_owned(&mut self) {
        unsafe { cConstantBufferSlot_FreeOwned(self) }
    }

    /// Same as [`Self::free_owned`].
    pub fn release_handle(&mut self) {
        unsafe { cConstantBufferSlot_FreeOwned_1(self) }
    }
}

pub trait ConstantBufferSlotExt: Sized {
    type Contents;

    fn as_raw(&mut self) -> *mut *mut cConstantBufferImpl {
        (self as *mut Self).cast()
    }

    fn is(&self, slot: *mut cConstantBufferSlot) -> bool {
        std::ptr::eq(slot.cast_const().cast(), self)
    }

    fn init(&mut self, byte_size: u32) -> bool {
        unsafe { cConstantBufferSlot_Init(0, self.as_raw().cast(), byte_size).get() }
    }

    /// Zero while the slot holds no buffer.
    fn capacity(&mut self) -> i64 {
        unsafe { Hw_cConstantBufferImpl_GetCapacity(self.as_raw()) }
    }

    /// The fields the shaders read. `None` while the slot holds no buffer, or holds one too
    /// small for them.
    fn contents(&mut self) -> Option<&mut Self::Contents> {
        unsafe {
            let buffer = self.as_raw().read().as_mut()?;
            if (buffer.base.m_uSliceByteSize as usize) < size_of::<Self::Contents>() {
                return None;
            }
            buffer
                .base
                .m_pCpuSliceData
                .cast::<Self::Contents>()
                .as_mut()
        }
    }

    fn write(&mut self, bytes: usize, write: impl FnOnce(&mut [u8])) -> bool {
        let capacity = self.capacity();
        if capacity <= 0 || (capacity as usize) < bytes {
            return false;
        }
        let mut dst: *mut () = null_mut();
        unsafe {
            if !Hw_cConstantBufferImpl_BeginWrite(self.as_raw(), &mut dst, capacity as u64).get()
                || dst.is_null()
            {
                return false;
            }
            write(std::slice::from_raw_parts_mut(dst.cast(), bytes));
            Hw_cConstantBufferImpl_CommitWrite(self.as_raw(), 0);
        }
        true
    }

    fn write_value<T: Copy>(&mut self, value: &T) -> bool {
        let bytes =
            unsafe { std::slice::from_raw_parts((value as *const T).cast::<u8>(), size_of::<T>()) };
        self.write(bytes.len(), |dst| dst.copy_from_slice(bytes))
    }

    /// Rows the closure does not touch keep their previous contents.
    fn write_rows(&mut self, write: impl FnOnce(&mut [cVec4])) -> bool {
        let capacity = self.capacity();
        if capacity <= 0 {
            return false;
        }
        let mut dst: *mut () = null_mut();
        unsafe {
            if !Hw_cConstantBufferImpl_BeginWrite(self.as_raw(), &mut dst, capacity as u64).get()
                || dst.is_null()
            {
                return false;
            }
            write(std::slice::from_raw_parts_mut(
                dst.cast(),
                capacity as usize / size_of::<cVec4>(),
            ));
            Hw_cConstantBufferImpl_CommitWrite(self.as_raw(), 0);
        }
        true
    }

    fn buffer(&self) -> Option<&cConstantBufferImpl> {
        unsafe {
            (self as *const Self)
                .cast::<*const cConstantBufferImpl>()
                .read()
                .as_ref()
        }
    }

    fn can_write(&self) -> bool {
        self.buffer().is_some_and(|b| {
            b.base.m_bStorageCreated != 0
                && b.base.m_uSliceByteSize != 0
                && b.base.m_uPendingWriteSize == 0
                && b.base.m_uPendingUploadSize == 0
        })
    }

    fn slice_bytes(&self, index: i32) -> Option<&[u8]> {
        let b = self.buffer()?;
        if index < 0 || index >= b.base.m_nSlices || b.base.m_pCpuSliceData.is_null() {
            return None;
        }
        let size = b.base.m_uSliceByteSize as usize;
        unsafe {
            Some(std::slice::from_raw_parts(
                b.base
                    .m_pCpuSliceData
                    .cast::<u8>()
                    .add(index as usize * size),
                size,
            ))
        }
    }

    fn write_slice(&self) -> Option<&[u8]> {
        self.slice_bytes(self.buffer()?.base.m_iWriteSliceIndex)
    }

    fn committed_slice(&self) -> Option<&[u8]> {
        self.slice_bytes(self.buffer()?.base.m_iCommittedSliceIndex)
    }
}

macro_rules! constant_buffer_slots {
    ($($slot:ty => $contents:ty),* $(,)?) => {
        $(impl ConstantBufferSlotExt for $slot {
            type Contents = $contents;
        })*
    };
}

constant_buffer_slots! {
    cConstantBufferSlot => (),
    cConstantBufferSlot_CB_v9 => cb_CB_v9,
    cConstantBufferSlot_CamParam_HPixel_Buffer => cb_CamParam_HPixel_Buffer,
    cConstantBufferSlot_ComputeParticleBufferIndex => cb_ComputeParticleBufferIndex,
    cConstantBufferSlot_ConstantStripData => cb_ConstantStripData,
    cConstantBufferSlot_OffsetBuffer => cb_OffsetBuffer,
    cConstantBufferSlot_ParamBuffer_v11 => cb_ParamBuffer_v11,
    cConstantBufferSlot_PSParamBuffer1_v1 => cb_PSParamBuffer1_v1,
    cConstantBufferSlot_SceneBuffer_v1 => cb_SceneBuffer_v1,
    cConstantBufferSlot_SceneBuffer_v4 => cb_SceneBuffer_v4,
    cConstantBufferSlot_ShadowView_Buffer => cb_ShadowView_Buffer,
}
