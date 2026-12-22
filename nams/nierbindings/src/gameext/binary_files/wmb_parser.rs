//! The WMB model file.
//!
//! WMB3 model format parser: skeleton, geometry, materials, and LODs.
//! materials. The meshes are gathered into named groups, each cut into levels of detail. The model
//! manager loads a WMB once per file, keeps it in memory unchanged and builds the GPU buffers and
//! the material objects from it.
//!
//! ```text
//!   em1000.dtt ── em1000.wmb
//!                  ├─ bones            the skeleton, each bone with its parent
//!                  ├─ vertex groups    the vertex and index buffers
//!                  ├─ meshes           ranges of a vertex group, bound to a bone set
//!                  ├─ mesh groups      named, with levels of detail and a collision tree
//!                  └─ materials        shader and textures per mesh
//! ```
//!
//! # Mesh names
//!
//! The group names are the names a modder addresses a model part by:
//!
//! ```toml
//! [[mesh_visibility]]
//! name   = "no_camp_placeholder"
//! meshes = ["g11420_dummybuild"]
//! hide   = true
//! room   = 0x110
//! ```

use std::ffi::CStr;

use crate::gameext::bytes::Reader;

#[inline]
unsafe fn read_u8(data: *const u8, offset: usize) -> u8 {
    // SAFETY: caller guarantees `data` has a readable byte at `offset`.
    unsafe { *data.add(offset) }
}

#[inline]
unsafe fn read_u16(data: *const u8, offset: usize) -> u16 {
    // SAFETY: caller guarantees `data` has 2 readable bytes at `offset`.
    unsafe { (data.add(offset) as *const u16).read_unaligned() }
}

#[inline]
unsafe fn read_u32(data: *const u8, offset: usize) -> u32 {
    // SAFETY: caller guarantees `data` has 4 readable bytes at `offset`.
    unsafe { (data.add(offset) as *const u32).read_unaligned() }
}

#[inline]
unsafe fn read_i32(data: *const u8, offset: usize) -> i32 {
    // SAFETY: caller guarantees `data` has 4 readable bytes at `offset`.
    unsafe { (data.add(offset) as *const i32).read_unaligned() }
}

#[inline]
unsafe fn read_f32(data: *const u8, offset: usize) -> f32 {
    // SAFETY: caller guarantees `data` has 4 readable bytes at `offset`.
    unsafe { (data.add(offset) as *const f32).read_unaligned() }
}

#[inline]
unsafe fn read_f32x3(data: *const u8, offset: usize) -> [f32; 3] {
    // SAFETY: caller guarantees `data` has 12 readable bytes at `offset`.
    unsafe {
        [
            read_f32(data, offset),
            read_f32(data, offset + 4),
            read_f32(data, offset + 8),
        ]
    }
}

#[inline]
unsafe fn read_f32x6(data: *const u8, offset: usize) -> [f32; 6] {
    // SAFETY: caller guarantees `data` has 24 readable bytes at `offset`.
    unsafe {
        [
            read_f32(data, offset),
            read_f32(data, offset + 4),
            read_f32(data, offset + 8),
            read_f32(data, offset + 12),
            read_f32(data, offset + 16),
            read_f32(data, offset + 20),
        ]
    }
}

unsafe fn read_cstr<'a>(data: *const u8, offset: usize) -> &'a str {
    // SAFETY: caller guarantees a NUL-terminated string at `offset` valid for `'a`.
    let cstr = unsafe {
        let ptr = data.add(offset);
        CStr::from_ptr(ptr as *const i8)
    };
    cstr.to_str().unwrap_or_default()
}

#[derive(Debug, Clone)]
pub struct Wmb3Header {
    pub magic: [u8; 4],
    pub version: u32,
    pub unknown08: u32,
    pub flags: u32,
    pub bounding_box: [f32; 6],
    pub bone_array_offset: u32,
    pub bone_count: u32,
    pub bone_index_translate_table_offset: u32,
    pub bone_index_translate_table_size: u32,
    pub vertex_group_array_offset: u32,
    pub vertex_group_count: u32,
    pub mesh_array_offset: u32,
    pub mesh_count: u32,
    pub mesh_group_info_array_offset: u32,
    pub mesh_group_info_count: u32,
    pub col_tree_nodes_offset: u32,
    pub col_tree_nodes_count: u32,
    pub bone_map_offset: u32,
    pub bone_map_count: u32,
    pub boneset_offset: u32,
    pub boneset_count: u32,
    pub material_array_offset: u32,
    pub material_count: u32,
    pub mesh_group_offset: u32,
    pub mesh_group_count: u32,
    pub mesh_materials_offset: u32,
    pub mesh_materials_count: u32,
    pub unknown_world_data_offset: u32,
    pub unknown_world_data_count: u32,
    pub unknown_8c: u32,
}

#[derive(Debug, Clone)]
pub struct Bone {
    pub bone_id: u16,
    pub parent_index: u16,
    pub local_position: [f32; 3],
    pub local_rotation: [f32; 3],
    pub local_scale: [f32; 3],
    pub world_position: [f32; 3],
    pub world_rotation: [f32; 3],
    pub world_scale: [f32; 3],
    pub world_position_tpose: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct Mesh {
    pub vertex_group_index: u32,
    pub boneset_index: u32,
    pub vertex_start: u32,
    pub face_start: u32,
    pub vertex_count: u32,
    pub face_count: u32,
    pub unknown: u32,
}

#[derive(Debug, Clone)]
pub struct MeshGroup<'a> {
    pub name: &'a str,
    pub bounding_box: [f32; 6],
    pub material_index_array_offset: u32,
    pub material_index_array_count: u32,
    pub bone_index_array: Vec<u16>,
}

#[derive(Debug, Clone)]
pub struct BoneSet {
    pub bone_indices: Vec<u16>,
}

#[derive(Debug, Clone)]
pub struct Material<'a> {
    pub material_name: &'a str,
    pub effect_name: &'a str,
    pub technique_name: &'a str,
}

#[derive(Debug, Clone)]
pub struct GroupedMesh {
    pub vertex_group_index: u32,
    pub mesh_group_index: u32,
    pub material_index: u32,
    pub col_tree_node_index: i32,
    pub mesh_group_info_material_pair: u32,
    pub unknown_world_data_index: i32,
}

#[derive(Debug, Clone)]
pub struct MeshGroupInfo<'a> {
    pub name: &'a str,
    pub lod_level: u32,
    pub mesh_start: u32,
    pub mesh_count: u32,
    pub grouped_meshes: Vec<GroupedMesh>,
}

#[derive(Debug, Clone)]
pub struct VertexGroupHeader {
    pub vertex_array_offset: u32,
    pub vertex_ex_data_offset: u32,
    pub unknown08: u32,
    pub unknown0c: u32,
    pub vertex_stride: u32,
    pub vertex_ex_data_stride: u32,
    pub unknown18: u32,
    pub unknown1c: u32,
    pub vertex_count: u32,
    pub vertex_flags: u32,
    pub face_array_offset: u32,
    pub face_count: u32,
}

#[derive(Debug, Clone)]
pub struct ColTreeNode {
    pub p1: [f32; 3],
    pub p2: [f32; 3],
    pub left: i32,
    pub right: i32,
}

#[derive(Debug, Clone)]
pub struct WorldData {
    pub values: [u32; 6],
}

#[derive(Debug, Clone)]
pub struct BoneIndexTranslateTable {
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct MeshMaterial {
    pub data: [u32; 4],
}

#[derive(Debug, Clone)]
pub struct Wmb3<'a> {
    pub header: Wmb3Header,
    pub bones: Vec<Bone>,
    pub bone_index_translate_table: BoneIndexTranslateTable,
    pub vertex_groups: Vec<VertexGroupHeader>,
    pub meshes: Vec<Mesh>,
    pub mesh_group_infos: Vec<MeshGroupInfo<'a>>,
    pub col_tree_nodes: Vec<ColTreeNode>,
    pub bone_map: Vec<u32>,
    pub bone_sets: Vec<BoneSet>,
    pub materials: Vec<Material<'a>>,
    pub mesh_groups: Vec<MeshGroup<'a>>,
    pub mesh_materials: Vec<MeshMaterial>,
    pub world_data: Vec<WorldData>,
}

impl<'a> Wmb3<'a> {
    /// Triangle count of the whole file, read straight from the mesh table without parsing
    /// anything else. A full parse walks every bone, bone map and collision node, which is far
    /// too much work just to find out a model is too big to be worth reading.
    ///
    /// # Safety
    /// `data` must point at a WMB3 file.
    pub unsafe fn triangle_count(data: *const u8) -> Option<u32> {
        let magic = [
            unsafe { read_u8(data, 0) },
            unsafe { read_u8(data, 1) },
            unsafe { read_u8(data, 2) },
            unsafe { read_u8(data, 3) },
        ];
        if &magic != b"WMB3" {
            return None;
        }
        let base = unsafe { read_u32(data, 0x40) } as usize;
        let count = unsafe { read_u32(data, 0x44) } as usize;
        let mut total = 0u32;
        for i in 0..count {
            total = total.saturating_add(unsafe { read_u32(data, base + i * 28 + 0x14) } / 3);
        }
        Some(total)
    }

    /// Reads the `.wmb` model at `data` in place, every table at the offset and count its header gives without bounds checks, so `data` must hold the whole file; `None` when `data` is null or does not start with `WMB3`, and a name that is no UTF-8 reads as empty.
    ///
    /// # Safety
    /// When non-null, `data` must point to a complete, immutable WMB3 buffer valid for `'a` with all header offsets and counts in bounds.
    pub unsafe fn parse(data: *const u8) -> Option<Self> {
        if data.is_null() {
            return None;
        }

        // SAFETY: caller guarantees `data` points to a readable WMB3 buffer when non-null.
        let magic = unsafe {
            [
                read_u8(data, 0),
                read_u8(data, 1),
                read_u8(data, 2),
                read_u8(data, 3),
            ]
        };
        if &magic != b"WMB3" {
            return None;
        }

        // SAFETY: WMB3 header spans 0x8C bytes within the caller-provided buffer.
        let header = unsafe {
            Wmb3Header {
                magic,
                version: read_u32(data, 0x04),
                unknown08: read_u32(data, 0x08),
                flags: read_u32(data, 0x0C),
                bounding_box: read_f32x6(data, 0x10),
                bone_array_offset: read_u32(data, 0x28),
                bone_count: read_u32(data, 0x2C),
                bone_index_translate_table_offset: read_u32(data, 0x30),
                bone_index_translate_table_size: read_u32(data, 0x34),
                vertex_group_array_offset: read_u32(data, 0x38),
                vertex_group_count: read_u32(data, 0x3C),
                mesh_array_offset: read_u32(data, 0x40),
                mesh_count: read_u32(data, 0x44),
                mesh_group_info_array_offset: read_u32(data, 0x48),
                mesh_group_info_count: read_u32(data, 0x4C),
                col_tree_nodes_offset: read_u32(data, 0x50),
                col_tree_nodes_count: read_u32(data, 0x54),
                bone_map_offset: read_u32(data, 0x58),
                bone_map_count: read_u32(data, 0x5C),
                boneset_offset: read_u32(data, 0x60),
                boneset_count: read_u32(data, 0x64),
                material_array_offset: read_u32(data, 0x68),
                material_count: read_u32(data, 0x6C),
                mesh_group_offset: read_u32(data, 0x70),
                mesh_group_count: read_u32(data, 0x74),
                mesh_materials_offset: read_u32(data, 0x78),
                mesh_materials_count: read_u32(data, 0x7C),
                unknown_world_data_offset: read_u32(data, 0x80),
                unknown_world_data_count: read_u32(data, 0x84),
                unknown_8c: read_u32(data, 0x88),
            }
        };

        // SAFETY: all table offsets, counts, and strings in `header` lie within `data` valid for `'a`.
        let (
            bones,
            bone_index_translate_table,
            vertex_groups,
            meshes,
            mesh_group_infos,
            col_tree_nodes,
            bone_map,
            bone_sets,
            materials,
            mesh_groups,
            mesh_materials,
            world_data,
        ) = unsafe {
            (
                Self::parse_bones(data, &header),
                Self::parse_bone_index_translate_table(data, &header),
                Self::parse_vertex_groups(data, &header),
                Self::parse_meshes(data, &header),
                Self::parse_mesh_group_infos(data, &header),
                Self::parse_col_tree_nodes(data, &header),
                Self::parse_bone_map(data, &header),
                Self::parse_bone_sets(data, &header),
                Self::parse_materials(data, &header),
                Self::parse_mesh_groups(data, &header),
                Self::parse_mesh_materials(data, &header),
                Self::parse_world_data(data, &header),
            )
        };

        Some(Wmb3 {
            header,
            bones,
            bone_index_translate_table,
            vertex_groups,
            meshes,
            mesh_group_infos,
            col_tree_nodes,
            bone_map,
            bone_sets,
            materials,
            mesh_groups,
            mesh_materials,
            world_data,
        })
    }

    unsafe fn parse_bones(data: *const u8, header: &Wmb3Header) -> Vec<Bone> {
        let count = header.bone_count as usize;
        let base = header.bone_array_offset as usize;
        let mut bones = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 88;
            // SAFETY: caller guarantees `bone_count` 88-byte bone records at `bone_array_offset`.
            bones.push(unsafe {
                Bone {
                    bone_id: read_u16(data, off),
                    parent_index: read_u16(data, off + 0x02),
                    local_position: read_f32x3(data, off + 0x04),
                    local_rotation: read_f32x3(data, off + 0x10),
                    local_scale: read_f32x3(data, off + 0x1C),
                    world_position: read_f32x3(data, off + 0x28),
                    world_rotation: read_f32x3(data, off + 0x34),
                    world_scale: read_f32x3(data, off + 0x40),
                    world_position_tpose: read_f32x3(data, off + 0x4C),
                }
            });
        }
        bones
    }

    unsafe fn parse_bone_index_translate_table(
        data: *const u8,
        header: &Wmb3Header,
    ) -> BoneIndexTranslateTable {
        let size = header.bone_index_translate_table_size as usize;
        let off = header.bone_index_translate_table_offset as usize;
        let mut table_data = vec![0u8; size];
        for (i, byte) in table_data.iter_mut().enumerate() {
            // SAFETY: caller guarantees `size` readable bytes at `bone_index_translate_table_offset`.
            *byte = unsafe { read_u8(data, off + i) };
        }
        BoneIndexTranslateTable { data: table_data }
    }

    unsafe fn parse_vertex_groups(data: *const u8, header: &Wmb3Header) -> Vec<VertexGroupHeader> {
        let count = header.vertex_group_count as usize;
        let base = header.vertex_group_array_offset as usize;
        let mut groups = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 0x30;
            // SAFETY: caller guarantees `vertex_group_count` 0x30-byte records at `vertex_group_array_offset`.
            groups.push(unsafe {
                VertexGroupHeader {
                    vertex_array_offset: read_u32(data, off),
                    vertex_ex_data_offset: read_u32(data, off + 0x04),
                    unknown08: read_u32(data, off + 0x08),
                    unknown0c: read_u32(data, off + 0x0C),
                    vertex_stride: read_u32(data, off + 0x10),
                    vertex_ex_data_stride: read_u32(data, off + 0x14),
                    unknown18: read_u32(data, off + 0x18),
                    unknown1c: read_u32(data, off + 0x1C),
                    vertex_count: read_u32(data, off + 0x20),
                    vertex_flags: read_u32(data, off + 0x24),
                    face_array_offset: read_u32(data, off + 0x28),
                    face_count: read_u32(data, off + 0x2C),
                }
            });
        }
        groups
    }

    unsafe fn parse_meshes(data: *const u8, header: &Wmb3Header) -> Vec<Mesh> {
        let count = header.mesh_count as usize;
        let base = header.mesh_array_offset as usize;
        let mut meshes = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 28;
            // SAFETY: caller guarantees `mesh_count` 28-byte records at `mesh_array_offset`.
            meshes.push(unsafe {
                Mesh {
                    vertex_group_index: read_u32(data, off),
                    boneset_index: read_u32(data, off + 0x04),
                    vertex_start: read_u32(data, off + 0x08),
                    face_start: read_u32(data, off + 0x0C),
                    vertex_count: read_u32(data, off + 0x10),
                    face_count: read_u32(data, off + 0x14),
                    unknown: read_u32(data, off + 0x18),
                }
            });
        }
        meshes
    }

    unsafe fn parse_mesh_group_infos(
        data: *const u8,
        header: &Wmb3Header,
    ) -> Vec<MeshGroupInfo<'a>> {
        let count = header.mesh_group_info_count as usize;
        let base = header.mesh_group_info_array_offset as usize;
        let mut infos = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 0x14;
            // SAFETY: caller guarantees `mesh_group_info_count` 0x14-byte entries and their names in `data`.
            let (name, lod_level, mesh_start, grouped_mesh_offset, mesh_count) = unsafe {
                let name_offset = read_u32(data, off) as usize;
                let lod_level = read_u32(data, off + 0x04);
                let mesh_start = read_u32(data, off + 0x08);
                let grouped_mesh_offset = read_u32(data, off + 0x0C) as usize;
                let mesh_count = read_u32(data, off + 0x10);
                let name = read_cstr(data, name_offset);
                (name, lod_level, mesh_start, grouped_mesh_offset, mesh_count)
            };

            let mut grouped_meshes = Vec::with_capacity(mesh_count as usize);
            for j in 0..mesh_count as usize {
                let goff = grouped_mesh_offset + j * 24;
                // SAFETY: caller guarantees `mesh_count` 24-byte grouped mesh entries at `grouped_mesh_offset`.
                grouped_meshes.push(unsafe {
                    GroupedMesh {
                        vertex_group_index: read_u32(data, goff),
                        mesh_group_index: read_u32(data, goff + 0x04),
                        material_index: read_u32(data, goff + 0x08),
                        col_tree_node_index: read_i32(data, goff + 0x0C),
                        mesh_group_info_material_pair: read_u32(data, goff + 0x10),
                        unknown_world_data_index: read_i32(data, goff + 0x14),
                    }
                });
            }

            infos.push(MeshGroupInfo {
                name,
                lod_level,
                mesh_start,
                mesh_count,
                grouped_meshes,
            });
        }
        infos
    }

    unsafe fn parse_col_tree_nodes(data: *const u8, header: &Wmb3Header) -> Vec<ColTreeNode> {
        let count = header.col_tree_nodes_count as usize;
        let base = header.col_tree_nodes_offset as usize;
        let mut nodes = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 32;
            // SAFETY: caller guarantees `col_tree_nodes_count` 32-byte nodes at `col_tree_nodes_offset`.
            nodes.push(unsafe {
                ColTreeNode {
                    p1: read_f32x3(data, off),
                    p2: read_f32x3(data, off + 0x0C),
                    left: read_i32(data, off + 0x18),
                    right: read_i32(data, off + 0x1C),
                }
            });
        }
        nodes
    }

    unsafe fn parse_bone_map(data: *const u8, header: &Wmb3Header) -> Vec<u32> {
        let count = header.bone_map_count as usize;
        let base = header.bone_map_offset as usize;
        let mut map = Vec::with_capacity(count);
        for i in 0..count {
            // SAFETY: caller guarantees `bone_map_count` u32 entries at `bone_map_offset`.
            map.push(unsafe { read_u32(data, base + i * 4) });
        }
        map
    }

    unsafe fn parse_bone_sets(data: *const u8, header: &Wmb3Header) -> Vec<BoneSet> {
        let count = header.boneset_count as usize;
        let base = header.boneset_offset as usize;
        let mut sets = Vec::with_capacity(count);
        for i in 0..count {
            let entry_off = base + i * 8;
            // SAFETY: caller guarantees `boneset_count` 8-byte descriptors at `boneset_offset`.
            let (offset, num) = unsafe {
                (
                    read_u32(data, entry_off) as usize,
                    read_u32(data, entry_off + 4) as usize,
                )
            };
            let mut bone_indices = Vec::with_capacity(num);
            for j in 0..num {
                // SAFETY: caller guarantees `num` u16 bone indices at `offset`.
                bone_indices.push(unsafe { read_u16(data, offset + j * 2) });
            }
            sets.push(BoneSet { bone_indices });
        }
        sets
    }

    unsafe fn parse_materials(data: *const u8, header: &Wmb3Header) -> Vec<Material<'a>> {
        let count = header.material_count as usize;
        let base = header.material_array_offset as usize;
        let mut materials = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 0x30;
            // SAFETY: caller guarantees `material_count` 0x30-byte records and their strings in `data`.
            materials.push(unsafe {
                let material_name_offset = read_u32(data, off + 0x08) as usize;
                let effect_name_offset = read_u32(data, off + 0x0C) as usize;
                let technique_name_offset = read_u32(data, off + 0x10) as usize;

                Material {
                    material_name: read_cstr(data, material_name_offset),
                    effect_name: read_cstr(data, effect_name_offset),
                    technique_name: read_cstr(data, technique_name_offset),
                }
            });
        }
        materials
    }

    unsafe fn parse_mesh_groups(data: *const u8, header: &Wmb3Header) -> Vec<MeshGroup<'a>> {
        let count = header.mesh_group_count as usize;
        let base = header.mesh_group_offset as usize;
        let mut groups = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 0x2C;
            // SAFETY: caller guarantees `mesh_group_count` 0x2C-byte entries and their names in `data`.
            let (
                name,
                bounding_box,
                material_index_array_offset,
                material_index_array_count,
                bone_index_array_offset,
                bone_index_array_count,
            ) = unsafe {
                let name_offset = read_u32(data, off) as usize;
                let bounding_box = read_f32x6(data, off + 0x04);
                let material_index_array_offset = read_u32(data, off + 0x1C);
                let material_index_array_count = read_u32(data, off + 0x20);
                let bone_index_array_offset = read_u32(data, off + 0x24) as usize;
                let bone_index_array_count = read_u32(data, off + 0x28) as usize;
                let name = read_cstr(data, name_offset);
                (
                    name,
                    bounding_box,
                    material_index_array_offset,
                    material_index_array_count,
                    bone_index_array_offset,
                    bone_index_array_count,
                )
            };

            let mut bone_index_array = Vec::with_capacity(bone_index_array_count);
            for j in 0..bone_index_array_count {
                // SAFETY: caller guarantees `bone_index_array_count` u16 entries at `bone_index_array_offset`.
                bone_index_array.push(unsafe { read_u16(data, bone_index_array_offset + j * 2) });
            }

            groups.push(MeshGroup {
                name,
                bounding_box,
                material_index_array_offset,
                material_index_array_count,
                bone_index_array,
            });
        }
        groups
    }

    unsafe fn parse_mesh_materials(data: *const u8, header: &Wmb3Header) -> Vec<MeshMaterial> {
        let count = header.mesh_materials_count as usize;
        let base = header.mesh_materials_offset as usize;
        let mut materials = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 16;
            // SAFETY: caller guarantees `mesh_materials_count` 16-byte records at `mesh_materials_offset`.
            materials.push(unsafe {
                MeshMaterial {
                    data: [
                        read_u32(data, off),
                        read_u32(data, off + 4),
                        read_u32(data, off + 8),
                        read_u32(data, off + 12),
                    ],
                }
            });
        }
        materials
    }

    unsafe fn parse_world_data(data: *const u8, header: &Wmb3Header) -> Vec<WorldData> {
        let count = header.unknown_world_data_count as usize;
        let base = header.unknown_world_data_offset as usize;
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            let off = base + i * 24;
            // SAFETY: caller guarantees `unknown_world_data_count` 24-byte records at `unknown_world_data_offset`.
            entries.push(unsafe {
                WorldData {
                    values: [
                        read_u32(data, off),
                        read_u32(data, off + 4),
                        read_u32(data, off + 8),
                        read_u32(data, off + 12),
                        read_u32(data, off + 16),
                        read_u32(data, off + 20),
                    ],
                }
            });
        }
        entries
    }

    /// The name of every mesh group, in file order; a name that is no UTF-8 is empty.
    pub fn mesh_group_names(&self) -> Vec<&str> {
        self.mesh_groups.iter().map(|g| g.name).collect()
    }

    /// The 16-bit id each bone entry starts with, for every bone in file order.
    pub fn bone_ids(&self) -> Vec<u16> {
        self.bones.iter().map(|b| b.bone_id).collect()
    }

    /// The name of every material, in file order; a name that is no UTF-8 is empty.
    pub fn material_names(&self) -> Vec<&str> {
        self.materials.iter().map(|m| m.material_name).collect()
    }

    /// Materials the mesh group at `mesh_group_index` is drawn with, in the order the file lists
    /// them. A group can be split across several mesh group infos (one per LOD), so every entry
    /// pointing at the group contributes.
    pub fn materials_of_mesh_group(&self, mesh_group_index: usize) -> Vec<u32> {
        let mut out = Vec::new();
        for info in &self.mesh_group_infos {
            for grouped in &info.grouped_meshes {
                if grouped.mesh_group_index as usize == mesh_group_index
                    && !out.contains(&grouped.material_index)
                {
                    out.push(grouped.material_index);
                }
            }
        }
        out
    }

    /// Index of the mesh group called `name`, if the file has one.
    pub fn mesh_group_index_by_name(&self, name: &str) -> Option<usize> {
        self.mesh_groups.iter().position(|g| g.name == name)
    }

    /// Triangles of the mesh group at `mesh_group_index`, in model space.
    ///
    /// A mesh group is a named object; its geometry is spread over the batches the LOD records
    /// point at. `SubmitLodMeshesForRender` walks a LOD's grouped meshes and draws batch
    /// `m_iMeshStart + j` for slot `j`, so only the slots naming this group contribute — taking a
    /// LOD's whole batch range instead would hand every group the entire model.
    ///
    /// Only `lod_level` is read, so the picker sees the same geometry the renderer draws instead
    /// of a shadow or distance mesh sitting in the same place.
    ///
    /// The position is the first three floats of every vertex regardless of the vertex flags,
    /// which only describe what follows it; indices are 16 bit unless header flag 0x8 is set.
    ///
    /// # Safety
    /// `data` must be the same buffer this was parsed from.
    pub unsafe fn mesh_group_triangles(
        &self,
        data: *const u8,
        mesh_group_index: usize,
        lod_level: u32,
    ) -> Vec<[[f32; 3]; 3]> {
        let index_size = if self.header.flags & 0x8 != 0 { 4 } else { 2 };
        let mut out = Vec::new();
        for info in &self.mesh_group_infos {
            if info.lod_level != lod_level {
                continue;
            }
            for (slot, grouped) in info.grouped_meshes.iter().enumerate() {
                if grouped.mesh_group_index as usize != mesh_group_index {
                    continue;
                }
                let Some(mesh) = self.meshes.get(info.mesh_start as usize + slot) else {
                    continue;
                };
                unsafe { self.append_mesh_triangles(data, mesh, index_size, &mut out) };
            }
        }
        out
    }

    /// Triangles of one geometry batch, appended to `out`.
    ///
    /// # Safety
    /// `data` must be the same buffer this was parsed from.
    unsafe fn append_mesh_triangles(
        &self,
        data: *const u8,
        mesh: &Mesh,
        index_size: usize,
        out: &mut Vec<[[f32; 3]; 3]>,
    ) {
        {
            let Some(group) = self.vertex_groups.get(mesh.vertex_group_index as usize) else {
                return;
            };
            if group.vertex_stride == 0 {
                return;
            }
            let read_index = |i: u32| -> u32 {
                let at = group.face_array_offset as usize + (i as usize) * index_size;
                if index_size == 4 {
                    unsafe { read_u32(data, at) }
                } else {
                    unsafe { read_u16(data, at) as u32 }
                }
            };
            let read_position = |vertex: u32| -> [f32; 3] {
                let at = group.vertex_array_offset as usize
                    + (vertex as usize) * group.vertex_stride as usize;
                unsafe { read_f32x3(data, at) }
            };
            let faces = mesh.face_count / 3;
            for face in 0..faces {
                let base = mesh.face_start + face * 3;
                if base + 2 >= group.face_count {
                    break;
                }
                let (a, b, c) = (read_index(base), read_index(base + 1), read_index(base + 2));
                if a >= group.vertex_count || b >= group.vertex_count || c >= group.vertex_count {
                    continue;
                }
                out.push([read_position(a), read_position(b), read_position(c)]);
            }
        }
    }
}

const WMB3_MAGIC: u32 = u32::from_le_bytes(*b"WMB3");
const WMB3_HEADER_SIZE: usize = 0x8C;
const WMB3_CSTR_CAP: usize = 256;
const _: () = assert!(size_of::<usize>() >= size_of::<u32>());

/// Borrowed view of one LOD entry inside a [`Wmb3View`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wmb3LodRef<'a> {
    pub name: &'a str,
    pub lod_level: u32,
    pub mesh_count: u32,
}

/// Borrowed view of one material record inside a [`Wmb3View`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wmb3MaterialRef<'a> {
    pub name: &'a str,
    pub effect: &'a str,
    pub technique: &'a str,
}

/// Borrowed view of one material texture slot inside a [`Wmb3View`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wmb3TextureSlotRef<'a> {
    pub sampler: &'a str,
    pub texture_id: u32,
}

/// Decoded render triangle with positions, normals, UVs, material index, and mesh group index from a [`Wmb3View`].
#[derive(Clone, Copy, Debug)]
pub struct Wmb3RenderTriangle {
    pub positions: [[f32; 3]; 3],
    pub normals: [[f32; 3]; 3],
    pub uvs: [[f32; 2]; 3],
    pub material_index: u32,
    pub mesh_group_index: u32,
}

const LAYOUT_ATTR_MASKS: [u32; 17] = [
    0x107, 0x307, 0x707, 0x10107, 0x10307, 0x10707, 0x137, 0x337, 0x737, 0x10137, 0x10337, 0x10737,
    0x12307, 0xf07, 0x10f07, 0xf37, 0x10f37,
];

const ATTR_ORDER: [(u32, usize); 11] = [
    (0x0001, 12),
    (0x0004, 4),
    (0x0100, 4),
    (0x0020, 4),
    (0x0010, 4),
    (0x0200, 4),
    (0x10000, 4),
    (0x0002, 8),
    (0x0400, 4),
    (0x2000, 12),
    (0x0800, 4),
];

/// Zero-copy bounds-checked view over a WMB3 byte slice with no unsafe pointer dereferences.
#[derive(Clone, Copy, Debug)]
pub struct Wmb3View<'a> {
    bytes: &'a [u8],
    version: u32,
    flags: u32,
    bone_count: u32,
    boneset_count: u32,
    vg_offset: usize,
    vg_count: usize,
    mesh_offset: usize,
    mesh_count: usize,
    lod_offset: usize,
    lod_count: usize,
    col_tree_nodes_count: u32,
    mat_offset: usize,
    mat_count: usize,
    group_offset: usize,
    group_count: usize,
}

impl<'a> Wmb3View<'a> {
    const fn fit_count(len: usize, offset: usize, count: u32, stride: usize) -> usize {
        let Some(max_fit) = len.saturating_sub(offset).checked_div(stride) else {
            return 0;
        };
        let count = count as usize;
        if count < max_fit { count } else { max_fit }
    }

    const fn layout_attr_location(vertex_flags: u32, wanted_bit: u32) -> Option<(usize, usize)> {
        let idx = vertex_flags as usize;
        if idx >= LAYOUT_ATTR_MASKS.len() {
            return None;
        }
        let mask = LAYOUT_ATTR_MASKS[idx];
        if (mask & wanted_bit) == 0 {
            return None;
        }
        let mut stream = 0usize;
        let mut offset = 0usize;
        let mut i = 0usize;
        while i < ATTR_ORDER.len() {
            let (bit, size) = ATTR_ORDER[i];
            if (mask & bit) != 0 {
                if offset + size > 0x1C {
                    stream += 1;
                    offset = 0;
                }
                if bit == wanted_bit {
                    return Some((stream, offset));
                }
                offset += size;
            }
            i += 1;
        }
        None
    }

    /// Validates a WMB3 header and table bounds over `bytes`; `None` when the magic is missing or the header is truncated.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < WMB3_HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.u32_at(0) else {
            return None;
        };
        if magic != WMB3_MAGIC {
            return None;
        }
        let (
            Some(version),
            Some(flags),
            Some(bone_count),
            Some(vg_off),
            Some(vg_cnt),
            Some(mesh_off),
            Some(mesh_cnt),
            Some(lod_off),
            Some(lod_cnt),
            Some(col_tree_nodes_count),
            Some(boneset_count),
            Some(mat_off),
            Some(mat_cnt),
            Some(grp_off),
            Some(grp_cnt),
        ) = (
            r.u32_at(0x04),
            r.u32_at(0x0C),
            r.u32_at(0x2C),
            r.u32_at(0x38),
            r.u32_at(0x3C),
            r.u32_at(0x40),
            r.u32_at(0x44),
            r.u32_at(0x48),
            r.u32_at(0x4C),
            r.u32_at(0x54),
            r.u32_at(0x64),
            r.u32_at(0x68),
            r.u32_at(0x6C),
            r.u32_at(0x70),
            r.u32_at(0x74),
        )
        else {
            return None;
        };
        let vg_offset = vg_off as usize;
        let mesh_offset = mesh_off as usize;
        let lod_offset = lod_off as usize;
        let mat_offset = mat_off as usize;
        let group_offset = grp_off as usize;
        Some(Self {
            bytes,
            version,
            flags,
            bone_count,
            boneset_count,
            vg_offset,
            vg_count: Self::fit_count(bytes.len(), vg_offset, vg_cnt, 0x30),
            mesh_offset,
            mesh_count: Self::fit_count(bytes.len(), mesh_offset, mesh_cnt, 28),
            lod_offset,
            lod_count: Self::fit_count(bytes.len(), lod_offset, lod_cnt, 0x14),
            col_tree_nodes_count,
            mat_offset,
            mat_count: Self::fit_count(bytes.len(), mat_offset, mat_cnt, 0x30),
            group_offset,
            group_count: Self::fit_count(bytes.len(), group_offset, grp_cnt, 0x2C),
        })
    }

    /// Underlying borrowed WMB3 bytes.
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Header version word.
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Header flags word.
    pub const fn flags(&self) -> u32 {
        self.flags
    }

    /// Bone count recorded in the header.
    pub const fn bone_count(&self) -> u32 {
        self.bone_count
    }

    /// Bone set count recorded in the header.
    pub const fn boneset_count(&self) -> u32 {
        self.boneset_count
    }

    /// Bounded number of vertex group headers inside the buffer.
    pub const fn vertex_group_count(&self) -> usize {
        self.vg_count
    }

    /// Mesh count recorded in the header.
    pub const fn mesh_count(&self) -> u32 {
        self.mesh_count as u32
    }

    /// Collision tree node count recorded in the header.
    pub const fn col_tree_nodes_count(&self) -> u32 {
        self.col_tree_nodes_count
    }

    /// Bounded number of mesh group records inside the buffer.
    pub const fn mesh_group_count(&self) -> usize {
        self.group_count
    }

    /// Bounded number of LOD records inside the buffer.
    pub const fn lod_count(&self) -> usize {
        self.lod_count
    }

    /// Bounded number of material records inside the buffer.
    pub const fn material_count(&self) -> usize {
        self.mat_count
    }

    /// Sums vertex and triangle counts across all bounded vertex group headers.
    pub const fn total_vertices_and_triangles(&self) -> (u64, u64) {
        let r = Reader::new(self.bytes);
        let mut vertices = 0u64;
        let mut faces = 0u64;
        let mut i = 0usize;
        while i < self.vg_count {
            let Some(delta) = i.checked_mul(0x30) else {
                break;
            };
            let Some(off) = self.vg_offset.checked_add(delta) else {
                break;
            };
            if let Some(v) = r.u32_at(off.saturating_add(0x20)) {
                vertices = vertices.saturating_add(v as u64);
            }
            if let Some(f) = r.u32_at(off.saturating_add(0x2C)) {
                faces = faces.saturating_add(f as u64);
            }
            i = i.saturating_add(1);
        }
        (vertices, faces / 3)
    }

    /// Borrowed name of mesh group `index`, or `None` when out of bounds.
    pub const fn mesh_group_name(&self, index: usize) -> Option<&'a str> {
        if index >= self.group_count {
            return None;
        }
        let Some(delta) = index.checked_mul(0x2C) else {
            return None;
        };
        let Some(off) = self.group_offset.checked_add(delta) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let Some(name_off) = r.u32_at(off) else {
            return None;
        };
        r.cstr_until(name_off as usize, WMB3_CSTR_CAP)
    }

    /// Lazy iterator over borrowed mesh group names in file order.
    pub fn mesh_group_names(&self) -> impl ExactSizeIterator<Item = &'a str> + 'a {
        let view = *self;
        (0..self.group_count).map(move |i| view.mesh_group_name(i).unwrap_or_default())
    }

    /// Borrowed LOD record `index`, or `None` when out of bounds.
    pub const fn lod(&self, index: usize) -> Option<Wmb3LodRef<'a>> {
        if index >= self.lod_count {
            return None;
        }
        let Some(delta) = index.checked_mul(0x14) else {
            return None;
        };
        let Some(off) = self.lod_offset.checked_add(delta) else {
            return None;
        };
        let (Some(lod_off), Some(mesh_off)) = (off.checked_add(0x04), off.checked_add(0x10)) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (Some(name_off), Some(lod_level), Some(mesh_count)) =
            (r.u32_at(off), r.u32_at(lod_off), r.u32_at(mesh_off))
        else {
            return None;
        };
        let name = match r.cstr_until(name_off as usize, WMB3_CSTR_CAP) {
            Some(name) => name,
            None => "",
        };
        Some(Wmb3LodRef {
            name,
            lod_level,
            mesh_count,
        })
    }

    /// Lazy iterator over borrowed LOD records in file order.
    pub fn lods(&self) -> impl ExactSizeIterator<Item = Wmb3LodRef<'a>> + 'a {
        let view = *self;
        (0..self.lod_count).map(move |i| {
            view.lod(i).unwrap_or(Wmb3LodRef {
                name: "",
                lod_level: 0,
                mesh_count: 0,
            })
        })
    }

    /// Borrowed material record `index`, or `None` when out of bounds.
    pub const fn material(&self, index: usize) -> Option<Wmb3MaterialRef<'a>> {
        if index >= self.mat_count {
            return None;
        }
        let Some(delta) = index.checked_mul(0x30) else {
            return None;
        };
        let Some(off) = self.mat_offset.checked_add(delta) else {
            return None;
        };
        let (Some(name_field), Some(effect_field), Some(tech_field)) = (
            off.checked_add(0x08),
            off.checked_add(0x0C),
            off.checked_add(0x10),
        ) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let name = match r.u32_at(name_field) {
            Some(o) => match r.cstr_until(o as usize, WMB3_CSTR_CAP) {
                Some(text) => text,
                None => "",
            },
            None => "",
        };
        let effect = match r.u32_at(effect_field) {
            Some(o) => match r.cstr_until(o as usize, WMB3_CSTR_CAP) {
                Some(text) => text,
                None => "",
            },
            None => "",
        };
        let technique = match r.u32_at(tech_field) {
            Some(o) => match r.cstr_until(o as usize, WMB3_CSTR_CAP) {
                Some(text) => text,
                None => "",
            },
            None => "",
        };
        Some(Wmb3MaterialRef {
            name,
            effect,
            technique,
        })
    }

    /// Lazy iterator over borrowed material records in file order.
    pub fn materials(&self) -> impl ExactSizeIterator<Item = Wmb3MaterialRef<'a>> + 'a {
        let view = *self;
        (0..self.mat_count).map(move |i| {
            view.material(i).unwrap_or(Wmb3MaterialRef {
                name: "",
                effect: "",
                technique: "",
            })
        })
    }

    /// Texture sampler bindings `(sampler, texture_id)` of material `index`.
    pub fn material_textures(
        &self,
        index: usize,
    ) -> impl Iterator<Item = Wmb3TextureSlotRef<'a>> + '_ {
        let span = (index < self.mat_count)
            .then(|| {
                let off = index.checked_mul(0x30)?.checked_add(self.mat_offset)?;
                let r = Reader::new(self.bytes);
                let tex_off = r.u32_at(off + 0x18)? as usize;
                let tex_cnt = r.i32_at(off + 0x1C)?;
                if tex_cnt <= 0 {
                    return None;
                }
                let count = tex_cnt as usize;
                r.fits(tex_off, count, 8).then_some((tex_off, count))
            })
            .flatten();
        let (base, count) = span.unwrap_or((0, 0));
        let bytes = self.bytes;
        (0..count).filter_map(move |i| {
            let r = Reader::new(bytes);
            let at = i.checked_mul(8).and_then(|d| base.checked_add(d))?;
            let name_off = r.u32_at(at)? as usize;
            let texture_id = r.u32_at(at + 4)?;
            let sampler = r.cstr_until(name_off, WMB3_CSTR_CAP).unwrap_or("");
            Some(Wmb3TextureSlotRef {
                sampler,
                texture_id,
            })
        })
    }

    /// Best diffuse/albedo texture ID for material `index`, if present.
    pub fn material_albedo_texture_id(&self, index: usize) -> Option<u32> {
        let mut fallback = None;
        for needle in ["g_AlbedoMap", "Albedo", "Diffuse", "Color"] {
            for slot in self.material_textures(index) {
                if slot.texture_id == 0 {
                    continue;
                }
                if fallback.is_none() {
                    fallback = Some(slot.texture_id);
                }
                if slot.sampler.contains(needle) {
                    return Some(slot.texture_id);
                }
            }
        }
        fallback
    }

    /// Returns deduplicated mesh group indices referenced by LOD entry `lod_index` in first-seen order.
    pub fn lod_mesh_group_indices(&self, lod_index: usize) -> Vec<u32> {
        if lod_index >= self.lod_count {
            return Vec::new();
        }
        let r = Reader::new(self.bytes);
        let Some(off) = lod_index
            .checked_mul(0x14)
            .and_then(|d| self.lod_offset.checked_add(d))
        else {
            return Vec::new();
        };
        let (Some(grouped_off), Some(mesh_cnt)) = (r.u32_at(off + 0x0C), r.u32_at(off + 0x10))
        else {
            return Vec::new();
        };
        let grouped_base = grouped_off as usize;
        let mesh_cnt = mesh_cnt as usize;
        if !r.fits(grouped_base, mesh_cnt, 24) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for slot in 0..mesh_cnt {
            let Some(group_idx) = r.u32_at(grouped_base + slot * 24 + 0x04) else {
                continue;
            };
            if !out.contains(&group_idx) {
                out.push(group_idx);
            }
        }
        out
    }

    fn append_lod_entry_triangles(
        &self,
        lod_idx: usize,
        max_triangles: usize,
        inspected: &mut usize,
        max_inspected: usize,
        out: &mut Vec<Wmb3RenderTriangle>,
    ) {
        if lod_idx >= self.lod_count || out.len() >= max_triangles {
            return;
        }
        let r = Reader::new(self.bytes);
        let index_size = if self.flags & 0x8 != 0 { 4usize } else { 2usize };
        let Some(off) = lod_idx
            .checked_mul(0x14)
            .and_then(|d| self.lod_offset.checked_add(d))
        else {
            return;
        };
        let (Some(mesh_start), Some(grouped_off), Some(mesh_cnt)) = (
            r.u32_at(off + 0x08),
            r.u32_at(off + 0x0C),
            r.u32_at(off + 0x10),
        ) else {
            return;
        };
        let grouped_base = grouped_off as usize;
        let mesh_cnt = mesh_cnt as usize;
        if !r.fits(grouped_base, mesh_cnt, 24) {
            return;
        }
        for slot in 0..mesh_cnt {
            if out.len() >= max_triangles {
                break;
            }
            let mesh_group_index = r.u32_at(grouped_base + slot * 24 + 0x04).unwrap_or(0);
            let material_index = r.u32_at(grouped_base + slot * 24 + 0x08).unwrap_or(0);
            let Some(mesh_idx) = (mesh_start as usize).checked_add(slot) else {
                continue;
            };
            if mesh_idx >= self.mesh_count {
                continue;
            }
            let mesh_at = self.mesh_offset + mesh_idx * 28;
            let (Some(vg_idx), Some(face_start), Some(face_count)) = (
                r.u32_at(mesh_at),
                r.u32_at(mesh_at + 0x0C),
                r.u32_at(mesh_at + 0x14),
            ) else {
                continue;
            };
            let vg_idx = vg_idx as usize;
            if vg_idx >= self.vg_count {
                continue;
            }
            let vg_at = self.vg_offset + vg_idx * 0x30;
            let (
                Some(v_off),
                Some(ex_off),
                Some(v_stride),
                Some(ex_stride),
                Some(v_count),
                Some(v_flags),
                Some(f_off),
                Some(f_count),
            ) = (
                r.u32_at(vg_at),
                r.u32_at(vg_at + 0x04),
                r.u32_at(vg_at + 0x10),
                r.u32_at(vg_at + 0x14),
                r.u32_at(vg_at + 0x20),
                r.u32_at(vg_at + 0x24),
                r.u32_at(vg_at + 0x28),
                r.u32_at(vg_at + 0x2C),
            )
            else {
                continue;
            };
            if v_stride < 12 || v_count == 0 {
                continue;
            }
            let uv_loc = Self::layout_attr_location(v_flags, 0x0100);
            let nrm_loc = Self::layout_attr_location(v_flags, 0x0002);
            let read_stream_at = |stream: usize, vertex: u32, attr_off: usize| -> Option<usize> {
                let (base, stride) = match stream {
                    0 => (v_off as usize, v_stride as usize),
                    1 => (ex_off as usize, ex_stride as usize),
                    _ => return None,
                };
                if base == 0 || stride == 0 {
                    return None;
                }
                base.checked_add((vertex as usize).checked_mul(stride)?)?
                    .checked_add(attr_off)
            };
            let read_pos = |vertex: u32| -> Option<[f32; 3]> {
                let at = read_stream_at(0, vertex, 0)?;
                Some([r.f32_at(at)?, r.f32_at(at + 4)?, r.f32_at(at + 8)?])
            };
            let read_uv = |vertex: u32| -> [f32; 2] {
                let Some((stream, attr_off)) = uv_loc else {
                    return [0.0, 0.0];
                };
                let Some(at) = read_stream_at(stream, vertex, attr_off) else {
                    return [0.0, 0.0];
                };
                let (Some(uf), Some(vf)) = (r.f16_at(at), r.f16_at(at + 2)) else {
                    return [0.0, 0.0];
                };
                if uf.is_finite() && vf.is_finite() {
                    [uf, vf]
                } else {
                    [0.0, 0.0]
                }
            };
            let read_nrm = |vertex: u32| -> Option<[f32; 3]> {
                let (stream, attr_off) = nrm_loc?;
                let at = read_stream_at(stream, vertex, attr_off)?;
                let x = r.f16_at(at)?;
                let y = r.f16_at(at + 2)?;
                let z = r.f16_at(at + 4)?;
                let len2 = x * x + y * y + z * z;
                if len2.is_finite() && len2 > 1e-6 {
                    let inv = len2.sqrt().recip();
                    Some([x * inv, y * inv, z * inv])
                } else {
                    None
                }
            };
            let read_idx = |i: u32| -> Option<u32> {
                let at = (f_off as usize).checked_add((i as usize).checked_mul(index_size)?)?;
                if index_size == 4 {
                    r.u32_at(at)
                } else {
                    r.u16_at(at).map(u32::from)
                }
            };

            let faces = face_count / 3;
            for face in 0..faces {
                if out.len() >= max_triangles || *inspected >= max_inspected {
                    break;
                }
                *inspected += 1;
                let Some(base) = face_start.checked_add(face.saturating_mul(3)) else {
                    break;
                };
                if base.saturating_add(2) >= f_count {
                    break;
                }
                let (Some(a), Some(b), Some(c)) =
                    (read_idx(base), read_idx(base + 1), read_idx(base + 2))
                else {
                    break;
                };
                if a >= v_count || b >= v_count || c >= v_count {
                    continue;
                }
                let (Some(pa), Some(pb), Some(pc)) = (read_pos(a), read_pos(b), read_pos(c)) else {
                    continue;
                };
                let face_nrm = {
                    let e1 = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
                    let e2 = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
                    let nx = e1[1] * e2[2] - e1[2] * e2[1];
                    let ny = e1[2] * e2[0] - e1[0] * e2[2];
                    let nz = e1[0] * e2[1] - e1[1] * e2[0];
                    let l2 = nx * nx + ny * ny + nz * nz;
                    if l2.is_finite() && l2 > 1e-12 {
                        let inv = l2.sqrt().recip();
                        [nx * inv, ny * inv, nz * inv]
                    } else {
                        [0.0, 1.0, 0.0]
                    }
                };
                let na = read_nrm(a).unwrap_or(face_nrm);
                let nb = read_nrm(b).unwrap_or(face_nrm);
                let nc = read_nrm(c).unwrap_or(face_nrm);
                out.push(Wmb3RenderTriangle {
                    positions: [pa, pb, pc],
                    normals: [na, nb, nc],
                    uvs: [read_uv(a), read_uv(b), read_uv(c)],
                    material_index,
                    mesh_group_index,
                });
            }
        }
    }

    /// Extracts bounds-checked render triangles for LOD entry `lod_index`, capped at `max_triangles`.
    pub fn extract_lod_index_triangles(
        &self,
        lod_index: usize,
        max_triangles: usize,
    ) -> Vec<Wmb3RenderTriangle> {
        let mut out = Vec::new();
        let max_inspected = max_triangles.saturating_mul(8).max(4096);
        let mut inspected = 0usize;
        self.append_lod_entry_triangles(lod_index, max_triangles, &mut inspected, max_inspected, &mut out);
        out
    }

    /// Extracts bounds-checked render triangles for `lod_level` (or the lowest available LOD), capped at `max_triangles`.
    pub fn extract_lod_triangles(
        &self,
        lod_level: u32,
        max_triangles: usize,
    ) -> Vec<Wmb3RenderTriangle> {
        let target_lod = (0..self.lod_count)
            .filter_map(|i| self.lod(i).map(|l| l.lod_level))
            .find(|&lvl| lvl == lod_level)
            .or_else(|| {
                (0..self.lod_count)
                    .filter_map(|i| self.lod(i).map(|l| l.lod_level))
                    .min()
            });
        let Some(target_lod) = target_lod else {
            return Vec::new();
        };

        let mut out = Vec::new();
        let max_inspected = max_triangles.saturating_mul(8).max(4096);
        let mut inspected = 0usize;
        for lod_idx in 0..self.lod_count {
            if out.len() >= max_triangles {
                break;
            }
            if self.lod(lod_idx).is_some_and(|l| l.lod_level == target_lod) {
                self.append_lod_entry_triangles(
                    lod_idx,
                    max_triangles,
                    &mut inspected,
                    max_inspected,
                    &mut out,
                );
            }
        }
        out
    }
}
