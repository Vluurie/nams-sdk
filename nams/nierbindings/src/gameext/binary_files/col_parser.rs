//! Zero-copy reader for `.col` world and object collision files (`COL2`).

#![forbid(unsafe_code)]

use crate::gameext::bytes::Reader;

const COL_MAGIC: [u8; 4] = *b"COL2";
const HEADER_SIZE: usize = 0x38;
const NAME_OFF_STRIDE: usize = 0x04;
const MESH_STRIDE: usize = 0x14;
const BATCHED_TRI_STRIDE: usize = 0x14;
const FLAT_TRI_STRIDE: usize = 0x10;
const MESH_MAP_STRIDE: usize = 0x04;
const TREE_NODE_STRIDE: usize = 0x28;
const COL_CSTR_CAP: usize = 256;

/// Collision primitive shape class carried by a mesh record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColShapeType {
    Sphere,
    Capsule,
    TriangleBatched,
    TriangleFlat,
    Unknown(u32),
}

impl ColShapeType {
    /// Converts a raw shape type code into a typed variant.
    pub const fn from_raw(raw: u32) -> Self {
        match raw {
            0 => Self::Sphere,
            1 => Self::Capsule,
            2 => Self::TriangleBatched,
            3 => Self::TriangleFlat,
            other => Self::Unknown(other),
        }
    }

    /// Short display label for this shape class.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sphere => "Sphere",
            Self::Capsule => "Capsule",
            Self::TriangleBatched => "Triangle (Batched)",
            Self::TriangleFlat => "Triangle (Flat)",
            Self::Unknown(_) => "Unknown",
        }
    }
}

/// One collision mesh header record inside a `COL2` buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColMeshRef {
    pub collision_layer_mask: u32,
    pub name_index: i32,
    pub shape_type: ColShapeType,
    pub batch_offset: usize,
    pub batch_count: usize,
}

/// One triangle batch header inside a batched or flat triangle collision mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColBatchRef {
    pub bone_index: Option<i32>,
    pub vertices_offset: usize,
    pub vertex_count: u32,
    pub indices_offset: usize,
    pub index_count: u32,
}

impl ColBatchRef {
    /// Number of triangles represented by `index_count`.
    pub const fn triangle_count(self) -> u32 {
        self.index_count / 3
    }
}

/// One spatial BVH node inside a `COL2` collision tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColTreeNodeRef {
    pub p1: [f32; 3],
    pub p2: [f32; 3],
    pub left: i32,
    pub right: i32,
    pub mesh_indices_offset: usize,
    pub mesh_index_count: usize,
}

/// Aggregate primitive counts summed across every bounded mesh in a `.col` file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColStats {
    pub meshes: usize,
    pub batches: u64,
    pub vertices: u64,
    pub triangles: u64,
    pub spheres: u64,
    pub capsules: u64,
}

/// Borrowed zero-copy view over a `.col` (`COL2`) buffer.
#[derive(Clone, Copy, Debug)]
pub struct ColView<'a> {
    bytes: &'a [u8],
    version: u32,
    names_offset: usize,
    name_count: usize,
    meshes_offset: usize,
    mesh_count: usize,
    bone_map_offset: usize,
    bone_map_count: u32,
    bone_map2_offset: usize,
    bone_map2_count: u32,
    mesh_map_offset: usize,
    mesh_map_count: usize,
    tree_offset: usize,
    tree_count: usize,
}

impl<'a> ColView<'a> {
    const fn fit_count(len: usize, offset: usize, count: usize, stride: usize) -> usize {
        if offset > len || stride == 0 {
            return 0;
        }
        let max = (len - offset) / stride;
        if count < max { count } else { max }
    }

    const fn pos_count(raw: i32) -> usize {
        if raw > 0 { raw as usize } else { 0 }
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

    /// Validates a `COL2` header and returns a bounded zero-copy view.
    pub const fn parse(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < HEADER_SIZE {
            return None;
        }
        let r = Reader::new(bytes);
        let Some(magic) = r.array_at::<4>(0) else {
            return None;
        };
        if magic[0] != COL_MAGIC[0]
            || magic[1] != COL_MAGIC[1]
            || magic[2] != COL_MAGIC[2]
            || magic[3] != COL_MAGIC[3]
        {
            return None;
        }
        let (
            Some(version),
            Some(names_off),
            Some(name_cnt),
            Some(meshes_off),
            Some(mesh_cnt),
            Some(bm_off),
            Some(bm_cnt),
            Some(bm2_off),
            Some(bm2_cnt),
            Some(mm_off),
            Some(mm_cnt),
            Some(tree_off),
            Some(tree_cnt),
        ) = (
            r.u32_at(0x04),
            r.u32_at(0x08),
            r.i32_at(0x0C),
            r.u32_at(0x10),
            r.i32_at(0x14),
            r.u32_at(0x18),
            r.u32_at(0x1C),
            r.u32_at(0x20),
            r.u32_at(0x24),
            r.u32_at(0x28),
            r.i32_at(0x2C),
            r.u32_at(0x30),
            r.i32_at(0x34),
        )
        else {
            return None;
        };
        let names_offset = names_off as usize;
        let meshes_offset = meshes_off as usize;
        let mesh_map_offset = mm_off as usize;
        let tree_offset = tree_off as usize;
        Some(Self {
            bytes,
            version,
            names_offset,
            name_count: Self::fit_count(bytes.len(), names_offset, Self::pos_count(name_cnt), NAME_OFF_STRIDE),
            meshes_offset,
            mesh_count: Self::fit_count(bytes.len(), meshes_offset, Self::pos_count(mesh_cnt), MESH_STRIDE),
            bone_map_offset: bm_off as usize,
            bone_map_count: bm_cnt,
            bone_map2_offset: bm2_off as usize,
            bone_map2_count: bm2_cnt,
            mesh_map_offset,
            mesh_map_count: Self::fit_count(bytes.len(), mesh_map_offset, Self::pos_count(mm_cnt), MESH_MAP_STRIDE),
            tree_offset,
            tree_count: Self::fit_count(bytes.len(), tree_offset, Self::pos_count(tree_cnt), TREE_NODE_STRIDE),
        })
    }

    /// Underlying borrowed `.col` bytes.
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Header version word.
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Bounded number of collision part names.
    pub const fn name_count(&self) -> usize {
        self.name_count
    }

    /// Bounded number of collision mesh records.
    pub const fn mesh_count(&self) -> usize {
        self.mesh_count
    }

    /// Bone map count recorded in the header.
    pub const fn bone_map_count(&self) -> u32 {
        self.bone_map_count
    }

    /// Secondary bone map count recorded in the header.
    pub const fn bone_map2_count(&self) -> u32 {
        self.bone_map2_count
    }

    /// Bone map byte offset recorded in the header.
    pub const fn bone_map_offset(&self) -> usize {
        self.bone_map_offset
    }

    /// Secondary bone map byte offset recorded in the header.
    pub const fn bone_map2_offset(&self) -> usize {
        self.bone_map2_offset
    }

    /// Bounded number of root mesh-map entries.
    pub const fn mesh_map_count(&self) -> usize {
        self.mesh_map_count
    }

    /// Bounded number of spatial collision tree nodes.
    pub const fn tree_node_count(&self) -> usize {
        self.tree_count
    }

    /// Borrowed collision part name at `index`, or `None` when out of bounds.
    pub const fn name(&self, index: usize) -> Option<&'a str> {
        if index >= self.name_count {
            return None;
        }
        let Some(delta) = index.checked_mul(NAME_OFF_STRIDE) else {
            return None;
        };
        let Some(slot) = self.names_offset.checked_add(delta) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let Some(str_off) = r.u32_at(slot) else {
            return None;
        };
        r.cstr_until(str_off as usize, COL_CSTR_CAP)
    }

    /// Lazy iterator over all bounded part names.
    pub fn names(&self) -> impl ExactSizeIterator<Item = &'a str> + 'a {
        let view = *self;
        (0..self.name_count).map(move |i| view.name(i).unwrap_or_default())
    }

    /// Reads collision mesh record `index`, or `None` when out of bounds.
    pub const fn mesh(&self, index: usize) -> Option<ColMeshRef> {
        if index >= self.mesh_count {
            return None;
        }
        let Some(delta) = index.checked_mul(MESH_STRIDE) else {
            return None;
        };
        let Some(at) = self.meshes_offset.checked_add(delta) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (
            Some(collision_layer_mask),
            Some(name_index),
            Some(raw_shape),
            Some(batch_off),
            Some(batch_cnt),
        ) = (
            r.u32_at(at),
            r.i32_at(at.saturating_add(4)),
            r.u32_at(at.saturating_add(8)),
            r.u32_at(at.saturating_add(12)),
            r.i32_at(at.saturating_add(16)),
        )
        else {
            return None;
        };
        let shape_type = ColShapeType::from_raw(raw_shape);
        let raw_count = Self::pos_count(batch_cnt);
        let batch_offset = batch_off as usize;
        let batch_count = match shape_type {
            ColShapeType::TriangleBatched => {
                Self::fit_count(self.bytes.len(), batch_offset, raw_count, BATCHED_TRI_STRIDE)
            }
            ColShapeType::TriangleFlat => {
                Self::fit_count(self.bytes.len(), batch_offset, raw_count, FLAT_TRI_STRIDE)
            }
            _ => raw_count,
        };
        Some(ColMeshRef {
            collision_layer_mask,
            name_index,
            shape_type,
            batch_offset,
            batch_count,
        })
    }

    /// Lazy iterator over all bounded collision mesh records.
    pub fn meshes(&self) -> impl ExactSizeIterator<Item = ColMeshRef> + 'a {
        let view = *self;
        (0..self.mesh_count).map(move |i| {
            view.mesh(i).unwrap_or(ColMeshRef {
                collision_layer_mask: 0,
                name_index: -1,
                shape_type: ColShapeType::Unknown(u32::MAX),
                batch_offset: 0,
                batch_count: 0,
            })
        })
    }

    /// Reads triangle batch `batch_index` of collision mesh `mesh_index`.
    pub const fn mesh_batch(&self, mesh: ColMeshRef, batch_index: usize) -> Option<ColBatchRef> {
        if batch_index >= mesh.batch_count {
            return None;
        }
        let r = Reader::new(self.bytes);
        match mesh.shape_type {
            ColShapeType::TriangleBatched => {
                let Some(delta) = batch_index.checked_mul(BATCHED_TRI_STRIDE) else {
                    return None;
                };
                let Some(at) = mesh.batch_offset.checked_add(delta) else {
                    return None;
                };
                let (Some(bone), Some(v_off), Some(v_cnt), Some(i_off), Some(i_cnt)) = (
                    r.i32_at(at),
                    r.u32_at(at.saturating_add(4)),
                    r.u32_at(at.saturating_add(8)),
                    r.u32_at(at.saturating_add(12)),
                    r.u32_at(at.saturating_add(16)),
                ) else {
                    return None;
                };
                Some(ColBatchRef {
                    bone_index: Some(bone),
                    vertices_offset: v_off as usize,
                    vertex_count: v_cnt,
                    indices_offset: i_off as usize,
                    index_count: i_cnt,
                })
            }
            ColShapeType::TriangleFlat => {
                let Some(delta) = batch_index.checked_mul(FLAT_TRI_STRIDE) else {
                    return None;
                };
                let Some(at) = mesh.batch_offset.checked_add(delta) else {
                    return None;
                };
                let (Some(v_off), Some(v_cnt), Some(i_off), Some(i_cnt)) = (
                    r.u32_at(at),
                    r.u32_at(at.saturating_add(4)),
                    r.u32_at(at.saturating_add(8)),
                    r.u32_at(at.saturating_add(12)),
                ) else {
                    return None;
                };
                Some(ColBatchRef {
                    bone_index: None,
                    vertices_offset: v_off as usize,
                    vertex_count: v_cnt,
                    indices_offset: i_off as usize,
                    index_count: i_cnt,
                })
            }
            _ => None,
        }
    }

    /// Sums vertices and triangles across all triangle batches of `mesh`.
    pub const fn mesh_vertex_triangle_counts(&self, mesh: ColMeshRef) -> (u64, u64) {
        let mut verts = 0u64;
        let mut tris = 0u64;
        let mut idx = 0usize;
        while idx < mesh.batch_count {
            if let Some(batch) = self.mesh_batch(mesh, idx) {
                verts = verts.saturating_add(batch.vertex_count as u64);
                tris = tris.saturating_add(batch.triangle_count() as u64);
            }
            idx += 1;
        }
        (verts, tris)
    }

    /// Sums primitive counts across every bounded mesh in the file.
    pub const fn stats(&self) -> ColStats {
        let mut stats = ColStats {
            meshes: self.mesh_count,
            batches: 0,
            vertices: 0,
            triangles: 0,
            spheres: 0,
            capsules: 0,
        };
        let mut i = 0usize;
        while i < self.mesh_count {
            if let Some(mesh) = self.mesh(i) {
                match mesh.shape_type {
                    ColShapeType::Sphere => {
                        stats.spheres = stats.spheres.saturating_add(mesh.batch_count as u64);
                    }
                    ColShapeType::Capsule => {
                        stats.capsules = stats.capsules.saturating_add(mesh.batch_count as u64);
                    }
                    ColShapeType::TriangleBatched | ColShapeType::TriangleFlat => {
                        stats.batches = stats.batches.saturating_add(mesh.batch_count as u64);
                        let (v, t) = self.mesh_vertex_triangle_counts(mesh);
                        stats.vertices = stats.vertices.saturating_add(v);
                        stats.triangles = stats.triangles.saturating_add(t);
                    }
                    ColShapeType::Unknown(_) => {}
                }
            }
            i += 1;
        }
        stats
    }

    /// Reads collision tree node `index`, or `None` when out of bounds.
    pub const fn tree_node(&self, index: usize) -> Option<ColTreeNodeRef> {
        if index >= self.tree_count {
            return None;
        }
        let Some(delta) = index.checked_mul(TREE_NODE_STRIDE) else {
            return None;
        };
        let Some(at) = self.tree_offset.checked_add(delta) else {
            return None;
        };
        let r = Reader::new(self.bytes);
        let (Some(p1), Some(p2), Some(left), Some(right), Some(mi_off), Some(mi_cnt)) = (
            Self::read_vec3(&r, at),
            Self::read_vec3(&r, at.saturating_add(0x0C)),
            r.i32_at(at.saturating_add(0x18)),
            r.i32_at(at.saturating_add(0x1C)),
            r.u32_at(at.saturating_add(0x20)),
            r.i32_at(at.saturating_add(0x24)),
        ) else {
            return None;
        };
        let mesh_indices_offset = mi_off as usize;
        let mesh_index_count = Self::fit_count(
            self.bytes.len(),
            mesh_indices_offset,
            Self::pos_count(mi_cnt),
            MESH_MAP_STRIDE,
        );
        Some(ColTreeNodeRef {
            p1,
            p2,
            left,
            right,
            mesh_indices_offset,
            mesh_index_count,
        })
    }

    /// Lazy iterator over all bounded collision tree nodes.
    pub fn tree_nodes(&self) -> impl ExactSizeIterator<Item = ColTreeNodeRef> + 'a {
        let view = *self;
        (0..self.tree_count).map(move |i| {
            view.tree_node(i).unwrap_or(ColTreeNodeRef {
                p1: [0.0; 3],
                p2: [0.0; 3],
                left: -1,
                right: -1,
                mesh_indices_offset: 0,
                mesh_index_count: 0,
            })
        })
    }

    /// Reads root mesh-map segment index `index`, or `None` when out of bounds.
    pub const fn mesh_map_entry(&self, index: usize) -> Option<u16> {
        if index >= self.mesh_map_count {
            return None;
        }
        let Some(delta) = index.checked_mul(MESH_MAP_STRIDE) else {
            return None;
        };
        let Some(at) = self.mesh_map_offset.checked_add(delta) else {
            return None;
        };
        Reader::new(self.bytes).u16_at(at)
    }
}
