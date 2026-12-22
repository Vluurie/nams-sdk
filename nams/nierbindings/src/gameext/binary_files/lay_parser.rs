//! Zero-copy reader for `.lay` grid object layout files (`LAY\0`).

#![forbid(unsafe_code)]

use crate::gameext::bytes::{Reader, msb_bit_get};

const LAY_MAGIC: [u8; 4] = *b"LAY\0";
const HEADER_SIZE: usize = 0x28;
const PREFIX_STRIDE: usize = 0x04;
const ELEMENT_STRIDE: usize = 0x70;
const TRANSFORM_STRIDE: usize = 0x24;
const USER_SLOT_COUNT: usize = 0x100;

/// One object prefix entry declaring a two-letter category and numeric suffix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayPrefixEntry {
    pub prefix: [u8; 2],
    pub suffix: u16,
}

impl LayPrefixEntry {
    /// Formats the two-letter prefix and four-digit hex suffix into an object name.
    pub fn object_name(self) -> String {
        let p0 = if self.prefix[0].is_ascii_graphic() {
            self.prefix[0] as char
        } else {
            '?'
        };
        let p1 = if self.prefix[1].is_ascii_graphic() {
            self.prefix[1] as char
        } else {
            '?'
        };
        format!("{p0}{p1}{:04x}", self.suffix)
    }
}

/// One placed object record inside a `.lay` file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayElementRef<'a> {
    pub name: &'a str,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub layout_flag: u8,
    pub user_slot_bits: [u32; 8],
    pub instance_count: u32,
}

impl<'a> LayElementRef<'a> {
    /// Whether the element name carries the script-driven `hap` marker.
    pub fn is_hap(&self) -> bool {
        self.name.find("hap") == Some(7)
    }

    /// Whether layout user slot `slot` is enabled in `user_slot_bits`.
    pub const fn has_user_slot(&self, slot: usize) -> bool {
        slot < USER_SLOT_COUNT && msb_bit_get(&self.user_slot_bits, slot)
    }

    /// Iterates enabled user slot indices in ascending order.
    pub fn user_slots(&self) -> impl Iterator<Item = usize> + '_ {
        (0..USER_SLOT_COUNT).filter(|&slot| msb_bit_get(&self.user_slot_bits, slot))
    }
}

/// One grid-relative instance transform stored after the layout elements.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayInstanceTransform {
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

/// Borrowed zero-copy view over a `.lay` (`LAY\0`) buffer.
#[derive(Clone, Copy, Debug)]
pub struct LayView<'a> {
    bytes: &'a [u8],
    version: u32,
    prefix_offset: usize,
    prefix_count: usize,
    elements_offset: usize,
    elements_count: usize,
    transforms_offset: usize,
    transforms_count: usize,
}

impl<'a> LayView<'a> {
    const fn fit_count(len: usize, offset: usize, count: usize, stride: usize) -> usize {
        if offset > len || stride == 0 {
            return 0;
        }
        let max = (len - offset) / stride;
        if count < max { count } else { max }
    }

    const fn read_vec3(r: &Reader<'a>, at: usize) -> Option<[f32; 3]> {
        let (Some(x), Some(y), Some(z)) = (
            r.f32_at(at),
            r.f32_at(at.saturating_add(4)),
            r.f32_at(at.saturating_add(8)),
        ) else {
            return None;
        };
        Some([x, y, z])
    }

    /// Validates a `LAY\0` header and returns a bounded zero-copy view.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.array_at::<4>(0) else {
            return None;
        };
        if magic[0] != LAY_MAGIC[0]
            || magic[1] != LAY_MAGIC[1]
            || magic[2] != LAY_MAGIC[2]
            || magic[3] != LAY_MAGIC[3]
        {
            return None;
        }
        let (
            Some(version),
            Some(prefix_off),
            Some(prefix_cnt),
            Some(elem_off),
            Some(elem_cnt_i),
            Some(tx_off),
        ) = (
            r.u32_at(0x04),
            r.u32_at(0x08),
            r.u32_at(0x0C),
            r.u32_at(0x10),
            r.i32_at(0x14),
            r.u32_at(0x18),
        )
        else {
            return None;
        };
        let prefix_offset = prefix_off as usize;
        let prefix_count = Self::fit_count(bytes.len(), prefix_offset, prefix_cnt as usize, PREFIX_STRIDE);
        let elements_offset = elem_off as usize;
        let elem_cnt = if elem_cnt_i > 0 { elem_cnt_i as usize } else { 0 };
        let elements_count = Self::fit_count(bytes.len(), elements_offset, elem_cnt, ELEMENT_STRIDE);
        let transforms_offset = tx_off as usize;

        let mut total_instances = 0usize;
        let mut idx = 0usize;
        while idx < elements_count {
            if let Some(delta) = idx.checked_mul(ELEMENT_STRIDE)
                && let Some(at) = elements_offset.checked_add(delta)
                && let Some(cnt) = r.u32_at(at.saturating_add(0x6C))
            {
                total_instances = total_instances.saturating_add(cnt as usize);
            }
            idx += 1;
        }
        let transforms_count =
            Self::fit_count(bytes.len(), transforms_offset, total_instances, TRANSFORM_STRIDE);

        Some(Self {
            bytes,
            version,
            prefix_offset,
            prefix_count,
            elements_offset,
            elements_count,
            transforms_offset,
            transforms_count,
        })
    }

    /// Underlying borrowed `.lay` bytes.
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Header version word.
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Bounded number of prefix entries in the file.
    pub const fn prefix_count(&self) -> usize {
        self.prefix_count
    }

    /// Bounded number of placement elements in the file.
    pub const fn element_count(&self) -> usize {
        self.elements_count
    }

    /// Bounded number of instanced transforms in the file.
    pub const fn instance_transform_count(&self) -> usize {
        self.transforms_count
    }

    /// Reads prefix entry `index`, or `None` when out of bounds.
    pub const fn prefix_entry(&self, index: usize) -> Option<LayPrefixEntry> {
        if index >= self.prefix_count {
            return None;
        }
        let Some(delta) = index.checked_mul(PREFIX_STRIDE) else {
            return None;
        };
        let Some(at) = self.prefix_offset.checked_add(delta) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (Some(prefix), Some(suffix)) = (r.array_at::<2>(at), r.u16_at(at.saturating_add(2)))
        else {
            return None;
        };
        Some(LayPrefixEntry { prefix, suffix })
    }

    /// Lazy iterator over all bounded prefix entries.
    pub fn prefix_entries(&self) -> impl ExactSizeIterator<Item = LayPrefixEntry> + 'a {
        let view = *self;
        (0..self.prefix_count).map(move |i| {
            view.prefix_entry(i).unwrap_or(LayPrefixEntry {
                prefix: [0; 2],
                suffix: 0,
            })
        })
    }

    /// Reads placement element `index`, or `None` when out of bounds.
    pub const fn element(&self, index: usize) -> Option<LayElementRef<'a>> {
        if index >= self.elements_count {
            return None;
        }
        let Some(delta) = index.checked_mul(ELEMENT_STRIDE) else {
            return None;
        };
        let Some(at) = self.elements_offset.checked_add(delta) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let name = match r.cstr_at(at, 0x20) {
            Some(text) => text,
            None => "",
        };
        let (
            Some(position),
            Some(rotation),
            Some(scale),
            Some(layout_flag),
            Some(instance_count),
        ) = (
            Self::read_vec3(&r, at.saturating_add(0x20)),
            Self::read_vec3(&r, at.saturating_add(0x2C)),
            Self::read_vec3(&r, at.saturating_add(0x38)),
            r.u8_at(at.saturating_add(0x44)),
            r.u32_at(at.saturating_add(0x6C)),
        )
        else {
            return None;
        };
        let mut user_slot_bits = [0u32; 8];
        let mut w = 0usize;
        while w < 8 {
            if let Some(word) = r.u32_at(at.saturating_add(0x4C + w * 4)) {
                user_slot_bits[w] = word;
            }
            w += 1;
        }
        Some(LayElementRef {
            name,
            position,
            rotation,
            scale,
            layout_flag,
            user_slot_bits,
            instance_count,
        })
    }

    /// Lazy iterator over all bounded placement elements.
    pub fn elements(&self) -> impl ExactSizeIterator<Item = LayElementRef<'a>> + 'a {
        let view = *self;
        (0..self.elements_count).map(move |i| {
            view.element(i).unwrap_or(LayElementRef {
                name: "",
                position: [0.0; 3],
                rotation: [0.0; 3],
                scale: [0.0; 3],
                layout_flag: 0,
                user_slot_bits: [0; 8],
                instance_count: 0,
            })
        })
    }

    /// Reads instance transform `index`, or `None` when out of bounds.
    pub const fn instance_transform(&self, index: usize) -> Option<LayInstanceTransform> {
        if index >= self.transforms_count {
            return None;
        }
        let Some(delta) = index.checked_mul(TRANSFORM_STRIDE) else {
            return None;
        };
        let Some(at) = self.transforms_offset.checked_add(delta) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (Some(position), Some(rotation), Some(scale)) = (
            Self::read_vec3(&r, at),
            Self::read_vec3(&r, at.saturating_add(0x0C)),
            Self::read_vec3(&r, at.saturating_add(0x18)),
        ) else {
            return None;
        };
        Some(LayInstanceTransform {
            position,
            rotation,
            scale,
        })
    }

    /// Lazy iterator over all bounded instance transforms.
    pub fn instance_transforms(&self) -> impl ExactSizeIterator<Item = LayInstanceTransform> + 'a {
        let view = *self;
        (0..self.transforms_count).map(move |i| {
            view.instance_transform(i).unwrap_or(LayInstanceTransform {
                position: [0.0; 3],
                rotation: [0.0; 3],
                scale: [0.0; 3],
            })
        })
    }
}
