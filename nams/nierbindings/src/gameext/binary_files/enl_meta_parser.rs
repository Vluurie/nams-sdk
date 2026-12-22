//! Zero-copy Enlighten `.enlMeta` scene metadata parser.

#![forbid(unsafe_code)]

use crate::gameext::bytes::Reader;

/// Magic word stored at byte 0 of `.enlMeta` files.
pub const ENL_META_MAGIC: u32 = 0xAD10_5174;
const HEADER_SIZE: usize = 0x88;
const BLOB_OFFSET: usize = 0x0C;
const INSTANCE_STRIDE: usize = 0x38;
const SYSTEM_STRIDE: usize = 0xA0;
const GEOMETRY_STRIDE: usize = 0x58;
const MESH_STRIDE: usize = 0x58;
const PROBE_SET_STRIDE: usize = 0x50;
const CUBEMAP_STRIDE: usize = 0x60;
const SPOT_LIGHT_STRIDE: usize = 0x70;
const POINT_LIGHT_STRIDE: usize = 0x60;
const DIR_LIGHT_STRIDE: usize = 0x50;
const ENV_LIGHT_STRIDE: usize = 0x40;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

#[derive(Clone, Copy, Debug)]
struct TableSpan {
    offset: usize,
    count: usize,
}

impl TableSpan {
    const fn parse(r: &Reader<'_>, index: usize, stride: usize) -> Option<Self> {
        let desc_at = BLOB_OFFSET + 4 + index * 12;
        let (Some(rel_offset), Some(count)) = (r.u32_at(desc_at), r.u32_at(desc_at + 8)) else {
            return None;
        };
        let count = count as usize;
        if count == 0 {
            return Some(Self { offset: 0, count: 0 });
        }
        let Some(offset) = desc_at.checked_add(rel_offset as usize) else {
            return None;
        };
        if !r.fits(offset, count, stride) {
            return None;
        }
        Some(Self { offset, count })
    }
}

/// Borrowed instance record inside an [`EnlMetaView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnlInstanceRef {
    pub rss_id: u32,
    pub geometry_guid: [u8; 16],
    pub geometry_index: u32,
}

/// Borrowed radiosity system record inside an [`EnlMetaView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnlSystemRef<'a> {
    pub guid: [u8; 16],
    pub name: &'a str,
    pub flags: i32,
    pub lod_count: i32,
    pub instance_start: i32,
    pub instance_count: i32,
}

/// Borrowed GUID + name record for geometries, meshes, probe sets, or cubemaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnlNamedRef<'a> {
    pub guid: [u8; 16],
    pub name: &'a str,
}

/// Baked light record inside an [`EnlMetaView`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnlLightRef {
    pub rss_id: u32,
    pub enabled: bool,
    pub color: [f32; 4],
    pub intensity: f32,
    pub position_cm: Option<[f32; 4]>,
}

/// Zero-copy bounds-checked view over an `.enlMeta` byte slice.
#[derive(Clone, Copy, Debug)]
pub struct EnlMetaView<'a> {
    bytes: &'a [u8],
    version: i32,
    blob_size: u32,
    instances: TableSpan,
    systems: TableSpan,
    geometries: TableSpan,
    meshes: TableSpan,
    probe_sets: TableSpan,
    cube_maps: TableSpan,
    spot_lights: TableSpan,
    point_lights: TableSpan,
    directional_lights: TableSpan,
    environment_lights: TableSpan,
}

impl<'a> EnlMetaView<'a> {
    /// Validates header magic, version, and all 10 table bounds over `bytes`.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let (Some(magic), Some(version), Some(blob_size)) =
            (r.u32_at(0), r.i32_at(4), r.u32_at(8))
        else {
            return None;
        };
        if magic != ENL_META_MAGIC {
            return None;
        }
        let (
            Some(instances),
            Some(systems),
            Some(geometries),
            Some(meshes),
            Some(probe_sets),
            Some(cube_maps),
            Some(spot_lights),
            Some(point_lights),
            Some(directional_lights),
            Some(environment_lights),
        ) = (
            TableSpan::parse(&r, 0, INSTANCE_STRIDE),
            TableSpan::parse(&r, 1, SYSTEM_STRIDE),
            TableSpan::parse(&r, 2, GEOMETRY_STRIDE),
            TableSpan::parse(&r, 3, MESH_STRIDE),
            TableSpan::parse(&r, 4, PROBE_SET_STRIDE),
            TableSpan::parse(&r, 5, CUBEMAP_STRIDE),
            TableSpan::parse(&r, 6, SPOT_LIGHT_STRIDE),
            TableSpan::parse(&r, 7, POINT_LIGHT_STRIDE),
            TableSpan::parse(&r, 8, DIR_LIGHT_STRIDE),
            TableSpan::parse(&r, 9, ENV_LIGHT_STRIDE),
        )
        else {
            return None;
        };
        Some(Self {
            bytes,
            version,
            blob_size,
            instances,
            systems,
            geometries,
            meshes,
            probe_sets,
            cube_maps,
            spot_lights,
            point_lights,
            directional_lights,
            environment_lights,
        })
    }

    /// Format version stored in header (`1`).
    pub const fn version(&self) -> i32 {
        self.version
    }

    /// Declared payload size stored in header.
    pub const fn blob_size(&self) -> u32 {
        self.blob_size
    }

    /// Number of instances in the metadata file.
    pub const fn instance_count(&self) -> usize {
        self.instances.count
    }

    /// Number of radiosity systems in the metadata file.
    pub const fn system_count(&self) -> usize {
        self.systems.count
    }

    /// Number of geometries in the metadata file.
    pub const fn geometry_count(&self) -> usize {
        self.geometries.count
    }

    /// Number of source meshes in the metadata file.
    pub const fn mesh_count(&self) -> usize {
        self.meshes.count
    }

    /// Number of probe sets in the metadata file.
    pub const fn probe_set_count(&self) -> usize {
        self.probe_sets.count
    }

    /// Number of cubemaps in the metadata file.
    pub const fn cube_map_count(&self) -> usize {
        self.cube_maps.count
    }

    /// Number of spot lights in the metadata file.
    pub const fn spot_light_count(&self) -> usize {
        self.spot_lights.count
    }

    /// Number of point lights in the metadata file.
    pub const fn point_light_count(&self) -> usize {
        self.point_lights.count
    }

    /// Number of directional lights in the metadata file.
    pub const fn directional_light_count(&self) -> usize {
        self.directional_lights.count
    }

    /// Number of environment lights in the metadata file.
    pub const fn environment_light_count(&self) -> usize {
        self.environment_lights.count
    }

    /// Reads instance `index`, or `None` when out of bounds.
    pub const fn instance(&self, index: usize) -> Option<EnlInstanceRef> {
        if index >= self.instances.count {
            return None;
        }
        let at = self.instances.offset + index * INSTANCE_STRIDE;
        let r = Reader::new(self.bytes);
        let (Some(rss_id), Some(geometry_guid), Some(geometry_index)) =
            (r.u32_at(at + 0x08), r.array_at::<16>(at + 0x18), r.u32_at(at + 0x28))
        else {
            return None;
        };
        Some(EnlInstanceRef {
            rss_id,
            geometry_guid,
            geometry_index,
        })
    }

    /// Reads system `index`, or `None` when out of bounds.
    pub const fn system(&self, index: usize) -> Option<EnlSystemRef<'a>> {
        if index >= self.systems.count {
            return None;
        }
        let at = self.systems.offset + index * SYSTEM_STRIDE;
        let r = Reader::new(self.bytes);
        let (
            Some(guid),
            Some(flags),
            Some(lod_count),
            Some(instance_start),
            Some(instance_count),
        ) = (
            r.array_at::<16>(at),
            r.i32_at(at + 0x50),
            r.i32_at(at + 0x94),
            r.i32_at(at + 0x98),
            r.i32_at(at + 0x9C),
        )
        else {
            return None;
        };
        let name = match r.cstr_until(at + 0x10, 0x40) {
            Some(s) => s,
            None => "",
        };
        Some(EnlSystemRef {
            guid,
            name,
            flags,
            lod_count,
            instance_start,
            instance_count,
        })
    }

    const fn named_entry(
        &self,
        span: TableSpan,
        stride: usize,
        name_cap: usize,
        index: usize,
    ) -> Option<EnlNamedRef<'a>> {
        if index >= span.count {
            return None;
        }
        let at = span.offset + index * stride;
        let r = Reader::new(self.bytes);
        let Some(guid) = r.array_at::<16>(at) else {
            return None;
        };
        let name = match r.cstr_until(at + 0x10, name_cap) {
            Some(s) => s,
            None => "",
        };
        Some(EnlNamedRef { guid, name })
    }

    /// Reads geometry `index`, or `None` when out of bounds.
    pub const fn geometry(&self, index: usize) -> Option<EnlNamedRef<'a>> {
        self.named_entry(self.geometries, GEOMETRY_STRIDE, 0x48, index)
    }

    /// Reads mesh `index`, or `None` when out of bounds.
    pub const fn mesh(&self, index: usize) -> Option<EnlNamedRef<'a>> {
        self.named_entry(self.meshes, MESH_STRIDE, 0x48, index)
    }

    /// Reads probe set `index`, or `None` when out of bounds.
    pub const fn probe_set(&self, index: usize) -> Option<EnlNamedRef<'a>> {
        self.named_entry(self.probe_sets, PROBE_SET_STRIDE, 0x40, index)
    }

    /// Reads cubemap `index`, or `None` when out of bounds.
    pub const fn cube_map(&self, index: usize) -> Option<EnlNamedRef<'a>> {
        self.named_entry(self.cube_maps, CUBEMAP_STRIDE, 0x50, index)
    }

    const fn light_entry(
        &self,
        span: TableSpan,
        stride: usize,
        has_pos: bool,
        index: usize,
    ) -> Option<EnlLightRef> {
        if index >= span.count {
            return None;
        }
        let at = span.offset + index * stride;
        let r = Reader::new(self.bytes);
        let (
            Some(rss_id),
            Some(enabled),
            Some(c0),
            Some(c1),
            Some(c2),
            Some(c3),
            Some(intensity),
        ) = (
            r.u32_at(at + 0x08),
            r.u8_at(at + 0x10),
            r.f32_at(at + 0x20),
            r.f32_at(at + 0x24),
            r.f32_at(at + 0x28),
            r.f32_at(at + 0x2C),
            r.f32_at(at + 0x30),
        )
        else {
            return None;
        };
        let position_cm = if has_pos {
            let (Some(x), Some(y), Some(z), Some(w)) = (
                r.f32_at(at + 0x40),
                r.f32_at(at + 0x44),
                r.f32_at(at + 0x48),
                r.f32_at(at + 0x4C),
            ) else {
                return None;
            };
            Some([x, y, z, w])
        } else {
            None
        };
        Some(EnlLightRef {
            rss_id,
            enabled: enabled != 0,
            color: [c0, c1, c2, c3],
            intensity,
            position_cm,
        })
    }

    /// Reads spot light `index`, or `None` when out of bounds.
    pub const fn spot_light(&self, index: usize) -> Option<EnlLightRef> {
        self.light_entry(self.spot_lights, SPOT_LIGHT_STRIDE, true, index)
    }

    /// Reads point light `index`, or `None` when out of bounds.
    pub const fn point_light(&self, index: usize) -> Option<EnlLightRef> {
        self.light_entry(self.point_lights, POINT_LIGHT_STRIDE, true, index)
    }

    /// Reads directional light `index`, or `None` when out of bounds.
    pub const fn directional_light(&self, index: usize) -> Option<EnlLightRef> {
        self.light_entry(self.directional_lights, DIR_LIGHT_STRIDE, true, index)
    }

    /// Reads environment light `index`, or `None` when out of bounds.
    pub const fn environment_light(&self, index: usize) -> Option<EnlLightRef> {
        self.light_entry(self.environment_lights, ENV_LIGHT_STRIDE, false, index)
    }

    /// Lazy iterator over all radiosity systems.
    pub fn systems(&self) -> impl Iterator<Item = EnlSystemRef<'a>> + 'a {
        let view = *self;
        (0..self.systems.count).filter_map(move |i| view.system(i))
    }

    /// Lazy iterator over all geometries.
    pub fn geometries(&self) -> impl Iterator<Item = EnlNamedRef<'a>> + 'a {
        let view = *self;
        (0..self.geometries.count).filter_map(move |i| view.geometry(i))
    }

    /// Lazy iterator over all source meshes.
    pub fn meshes(&self) -> impl Iterator<Item = EnlNamedRef<'a>> + 'a {
        let view = *self;
        (0..self.meshes.count).filter_map(move |i| view.mesh(i))
    }

    /// Lazy iterator over all probe sets.
    pub fn probe_sets(&self) -> impl Iterator<Item = EnlNamedRef<'a>> + 'a {
        let view = *self;
        (0..self.probe_sets.count).filter_map(move |i| view.probe_set(i))
    }

    /// Lazy iterator over all cubemaps.
    pub fn cube_maps(&self) -> impl Iterator<Item = EnlNamedRef<'a>> + 'a {
        let view = *self;
        (0..self.cube_maps.count).filter_map(move |i| view.cube_map(i))
    }

    /// Lazy iterator over all instances.
    pub fn instances(&self) -> impl Iterator<Item = EnlInstanceRef> + 'a {
        let view = *self;
        (0..self.instances.count).filter_map(move |i| view.instance(i))
    }
}
