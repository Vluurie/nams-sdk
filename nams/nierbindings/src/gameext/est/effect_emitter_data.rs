//! `EMIF` — EffectEmitterData.
//!
//! How many particles the record emits and when.

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::est::{byte_array, Entry};

#[derive(Debug, Clone, Copy)]
pub struct EffectEmitterData {
    pub num: u16,
    pub interval: u16,
    pub emt_id: u16,
    pub interval_mul: u16,
    pub start_frame: u16,
    pub end_frame: u16,
    pub a_num: i8,
    pub r_num: i8,
    pub a_interval: i8,
    pub r_interval: u8,
    /// Non-zero forces the effect off the bone.
    pub div_num: u8,
    pub set_priority: i8,
    pub lod_type: i8,
    pub u_0x13: u8,
    pub lod_dist_ofs: f32,
    /// `1.2e-7` or more forces the effect off the bone.
    pub div_dist: f32,
    pub u_0x1c: [u8; 20],
}

impl Default for EffectEmitterData {
    fn default() -> Self {
        Self {
            num: 1,
            interval: 0,
            emt_id: 0,
            interval_mul: 0,
            start_frame: 0,
            end_frame: 1,
            a_num: 0,
            r_num: 0,
            a_interval: 0,
            r_interval: 0,
            div_num: 0,
            set_priority: 0,
            lod_type: 0,
            u_0x13: 0,
            lod_dist_ofs: 0.0,
            div_dist: 0.0,
            u_0x1c: [0; 20],
        }
    }
}

impl Entry for EffectEmitterData {
    const SIZE: usize = 0x30;
    const SLOT: usize = 2;

    fn write(&self, out: &mut Patch<'_>) {
        out.u16(0x00, self.num)
            .u16(0x02, self.interval)
            .u16(0x04, self.emt_id)
            .u16(0x06, self.interval_mul)
            .u16(0x08, self.start_frame)
            .u16(0x0a, self.end_frame)
            .i8(0x0c, self.a_num)
            .i8(0x0d, self.r_num)
            .i8(0x0e, self.a_interval)
            .u8(0x0f, self.r_interval)
            .u8(0x10, self.div_num)
            .i8(0x11, self.set_priority)
            .i8(0x12, self.lod_type)
            .u8(0x13, self.u_0x13)
            .f32(0x14, self.lod_dist_ofs)
            .f32(0x18, self.div_dist)
            .bytes(0x1c, &self.u_0x1c);
    }

    fn read(data: &[u8]) -> Self {
        let r = Reader::new(data);
        Self {
            num: r.u16_at(0x00).unwrap_or(0),
            interval: r.u16_at(0x02).unwrap_or(0),
            emt_id: r.u16_at(0x04).unwrap_or(0),
            interval_mul: r.u16_at(0x06).unwrap_or(0),
            start_frame: r.u16_at(0x08).unwrap_or(0),
            end_frame: r.u16_at(0x0a).unwrap_or(0),
            a_num: r.i8_at(0x0c).unwrap_or(0),
            r_num: r.i8_at(0x0d).unwrap_or(0),
            a_interval: r.i8_at(0x0e).unwrap_or(0),
            r_interval: r.u8_at(0x0f).unwrap_or(0),
            div_num: r.u8_at(0x10).unwrap_or(0),
            set_priority: r.i8_at(0x11).unwrap_or(0),
            lod_type: r.i8_at(0x12).unwrap_or(0),
            u_0x13: r.u8_at(0x13).unwrap_or(0),
            lod_dist_ofs: r.f32_at(0x14).unwrap_or(0.0),
            div_dist: r.f32_at(0x18).unwrap_or(0.0),
            u_0x1c: byte_array(&r, 0x1c),
        }
    }
}

crate::est_entry_layout!(EffectEmitterData, last: 0x1c, 20);
