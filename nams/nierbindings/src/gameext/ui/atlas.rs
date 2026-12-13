//! UI texture atlases.
//!
//! Each loaded UI archive has a `cTextureContainer` in `cTexHolder`, made when a reader loads the
//! archive's textures: the key hash of the archive's name, a reference count, the texture bank
//! built from the archive's `.wta` and `.wtp`, and the archive's `.uvd` sprite table where it was
//! loaded. The atlas lives as long as its archive stays registered. Image layers, nine-grid layers
//! and the icon letters of message text search the atlases front to back, in registration order,
//! for the texture and the sprite rectangle they name.
use std::iter::FusedIterator;
use std::ptr::{NonNull, addr_eq};

use crate::CCharArrayExt;
use crate::bindings::FileRead;
use crate::bindings::UI::cTextureContainer;
use crate::bindings::funcgen::Funcs::GetTextureIconScales;
use crate::bindings::hap::crc;
use crate::gameext::dat_parser::DatArchive;
use crate::gameext::scenestate::crc32_ci;
use crate::gameext::threads::Scene;
use crate::gameext::ui::holders;
use crate::gameext::ui::uid::{SpriteError, SpriteRect, SpriteTable};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtlasError {
    /// No archive record carries the atlas's name.
    NoArchive,
    /// The table the atlas holds is not the `.uvd` of a loaded archive.
    NotInArchive,
    /// The `.uvd` does not read.
    Table(SpriteError),
}

/// A registered atlas, valid while the scene borrow it came from lasts.
#[derive(Clone, Copy)]
pub struct Atlas<'a> {
    scene: &'a Scene<'a>,
    container: &'a cTextureContainer,
}

impl<'a> Atlas<'a> {
    /// The texture container record behind the atlas, valid as long as the scene borrow lasts.
    pub fn container(&self) -> &'a cTextureContainer {
        self.container
    }

    /// The key hash of the UI archive name the atlas was registered under.
    pub fn name_crc(&self) -> crc {
        self.container.nameCrc
    }

    /// Whether the atlas was registered for the UI archive `name`; registering matches archives
    /// by the same case-insensitive key hash.
    pub fn is_archive(&self, name: &str) -> bool {
        self.container.nameCrc == crc32_ci(name)
    }

    /// The atlas's `.uvd`, read where it was loaded and bounded by the loaded archive file it lies
    /// in; empty when the archive has none.
    pub fn sprite_table(&self) -> Result<SpriteTable, AtlasError> {
        let Some(table) = NonNull::new(self.container.spriteTable) else {
            return Ok(SpriteTable::default());
        };
        let record = holders::archive_record(self.scene, self.container.nameCrc)
            .ok_or(AtlasError::NoArchive)?;
        let name = record.name.to_str().map_err(|_| AtlasError::NoArchive)?;
        let archive = FileRead::Manager::entry_containing(table.as_ptr())
            .and_then(|file| file.bytes(self.scene))
            .ok_or(AtlasError::NotInArchive)?;
        let bytes = DatArchive::parse(archive)
            .and_then(|dat| dat.file_bytes(&format!("{name}.uvd")))
            .ok_or(AtlasError::NotInArchive)?;
        if !addr_eq(bytes.as_ptr(), table.as_ptr()) {
            return Err(AtlasError::NotInArchive);
        }
        SpriteTable::open(bytes).map_err(AtlasError::Table)
    }
}

/// The loaded atlases, first registered first: the order image and nine-grid layers search them.
pub fn atlases<'a>(scene: &'a Scene<'_>) -> impl FusedIterator<Item = Atlas<'a>> + 'a {
    holders::texture_atlases(scene).map(move |container| Atlas { scene, container })
}

/// The atlas registered for the UI archive `name`; registering finds an archive's atlas the same
/// way.
pub fn find_atlas<'a>(scene: &'a Scene<'_>, name: &str) -> Option<Atlas<'a>> {
    atlases(scene).find(|atlas| atlas.is_archive(name))
}

/// Sprite `sprite_id` on atlas texture `texture_hash`, from the first atlas that holds it: the
/// rectangle image and nine-grid layers take.
#[allow(deprecated)]
pub fn find_sprite(_scene: &Scene<'_>, texture_hash: u32, sprite_id: u32) -> Option<SpriteRect> {
    let mut offset = [0.0f32; 2];
    let mut size = [0.0f32; 2];
    let mut scale = [0.0f32; 2];
    // SAFETY: the token proves a task thread, where atlases are registered and released; each
    // array holds the two floats the lookup writes.
    let found = unsafe {
        GetTextureIconScales(
            texture_hash,
            sprite_id,
            offset.as_mut_ptr(),
            size.as_mut_ptr(),
            scale.as_mut_ptr(),
        )
    };
    found.get().then_some(SpriteRect {
        x: offset[0],
        y: offset[1],
        width: size[0],
        height: size[1],
        u_scale: scale[0],
        v_scale: scale[1],
    })
}
