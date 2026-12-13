//! `PART` — EffectParticleGenerationData.
//!
//! How long the emitter lives and what it hangs off.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{byte_array, Entry};

#[derive(Debug, Clone, Copy)]
pub struct EffectParticleGenerationData {
    pub esp_id: u16,
    /// Frames the emitter runs for. 0 means it never stops on its own.
    pub life: u16,
    pub flag: [u32; 2],
    pub parent_no: i16,
    /// Bone the particles follow, -1 for the entity, -2 and -3 for world space. A record with
    /// a [`Self::call_id`] other than [`Self::OUTER_LAYER`] is started by another record of the
    /// same file and only inherits that record's transform, so it must keep -1: with a bone it
    /// never starts.
    pub parts_no: i16,
    /// Frames until a bone-anchored record lets go of the bone and stays in world space; -1
    /// never.
    pub release_time: i16,
    /// With bit `0x8000` set, the bone is taken from the entity instead.
    pub flag2: u16,
    /// The layer this record is on. An emit from code starts only the records on
    /// [`Self::OUTER_LAYER`]. The other layers are started by carrier records inside the same
    /// file, which re-emit the file once on their layer, attached to themselves. `0xff` also
    /// lets the effect controller supply the bone.
    pub call_id: u8,
    pub rand_fix: u8,
    /// Render sort key. `0xc0` draws last, `0x3f` first; other values sort by
    /// their own magnitude.
    pub priority: i8,
    pub fog_type: u8,
    pub event_obj_id: i32,
    /// The record is skipped when this exceeds [`Self::attenuation_alpha_angle`].
    pub vanish_alpha_angle: u8,
    pub attenuation_alpha_angle: u8,
    /// Bits 0/1/2 enable the `TSC `/`TSM `/`TSN ` slots. A slot is only bound
    /// when its bit is set here *and* the slot itself has `anim_flag & 0x20000000`.
    pub chunk_flag: u16,
    pub project_flag: u32,
    pub vector_scaler: f32,
    /// Picks which of the manager's 32 vector fields apply to this effect. Bit `i`
    /// is `0x80000000 >> i`.
    pub vector_field_flag: u32,
    pub vector_field_tightness: f32,
    pub u_0x30: [u8; 16],
}

impl EffectParticleGenerationData {
    /// The [`Self::call_id`] an emit from code starts.
    pub const OUTER_LAYER: u8 = 0xff;
}

impl Default for EffectParticleGenerationData {
    fn default() -> Self {
        Self {
            esp_id: 0,
            life: 0,
            flag: [0x8000_0000, 0],
            parent_no: 0,
            parts_no: -1,
            release_time: -1,
            flag2: 0,
            call_id: Self::OUTER_LAYER,
            rand_fix: 0,
            priority: 0,
            fog_type: 5,
            event_obj_id: 0,
            vanish_alpha_angle: 0,
            attenuation_alpha_angle: 0,
            chunk_flag: 0,
            project_flag: 0,
            vector_scaler: 1.0,
            vector_field_flag: 0,
            vector_field_tightness: 0.0,
            u_0x30: [0; 16],
        }
    }
}

impl Entry for EffectParticleGenerationData {
    const SIZE: usize = 0x40;
    const SLOT: usize = 0;

    fn write(&self, out: &mut Patch<'_>) {
        out.u16(0x00, self.esp_id)
            .u16(0x02, self.life)
            .u32(0x04, self.flag[0])
            .u32(0x08, self.flag[1])
            .i16(0x0c, self.parent_no)
            .i16(0x0e, self.parts_no)
            .i16(0x10, self.release_time)
            .u16(0x12, self.flag2)
            .u8(0x14, self.call_id)
            .u8(0x15, self.rand_fix)
            .i8(0x16, self.priority)
            .u8(0x17, self.fog_type)
            .i32(0x18, self.event_obj_id)
            .u8(0x1c, self.vanish_alpha_angle)
            .u8(0x1d, self.attenuation_alpha_angle)
            .u16(0x1e, self.chunk_flag)
            .u32(0x20, self.project_flag)
            .f32(0x24, self.vector_scaler)
            .u32(0x28, self.vector_field_flag)
            .f32(0x2c, self.vector_field_tightness)
            .bytes(0x30, &self.u_0x30);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            esp_id: r.u16_at(0x00).unwrap_or(0),
            life: r.u16_at(0x02).unwrap_or(0),
            flag: [r.u32_at(0x04).unwrap_or(0), r.u32_at(0x08).unwrap_or(0)],
            parent_no: r.i16_at(0x0c).unwrap_or(0),
            parts_no: r.i16_at(0x0e).unwrap_or(0),
            release_time: r.i16_at(0x10).unwrap_or(0),
            flag2: r.u16_at(0x12).unwrap_or(0),
            call_id: r.u8_at(0x14).unwrap_or(0),
            rand_fix: r.u8_at(0x15).unwrap_or(0),
            priority: r.i8_at(0x16).unwrap_or(0),
            fog_type: r.u8_at(0x17).unwrap_or(0),
            event_obj_id: r.i32_at(0x18).unwrap_or(0),
            vanish_alpha_angle: r.u8_at(0x1c).unwrap_or(0),
            attenuation_alpha_angle: r.u8_at(0x1d).unwrap_or(0),
            chunk_flag: r.u16_at(0x1e).unwrap_or(0),
            project_flag: r.u32_at(0x20).unwrap_or(0),
            vector_scaler: r.f32_at(0x24).unwrap_or(0.0),
            vector_field_flag: r.u32_at(0x28).unwrap_or(0),
            vector_field_tightness: r.f32_at(0x2c).unwrap_or(0.0),
            u_0x30: byte_array(&r, 0x30),
        }
    }
}

crate::est_entry_layout!(EffectParticleGenerationData, last: 0x30, 16);
