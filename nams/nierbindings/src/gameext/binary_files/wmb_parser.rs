//! The WMB model file.
//!
//! WMB is the model format of the engine. A file holds a model's skeleton, its geometry and its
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
