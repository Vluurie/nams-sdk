use crate::gameext::bytes::Reader;

const HEADER_SIZE: usize = 0x10;
const SPRITE_SIZE: usize = 0x60;
const SPRITE_NAME: usize = 0x40;
const TEXTURE_SIZE: usize = 0x24;
const TEXTURE_NAME: usize = 0x20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpriteError {
    TooShort,
    /// A table reaches past the end of the file or into the header.
    BadOffset {
        at: usize,
    },
    /// The sprite and texture tables cover the same bytes.
    Overlap,
    /// A name holds no terminator within its field or is not ASCII.
    BadName {
        at: usize,
    },
    /// A rectangle or atlas size is infinite or not a number, or an atlas size is not positive.
    BadNumber {
        sprite: usize,
    },
    /// The sprites are not in ascending order of texture id and sprite id, which the layers'
    /// sprite lookup searches by halving.
    Unsorted {
        sprite: usize,
    },
}

/// A rectangle of an atlas texture that image and nine-grid layers name by sprite id.
#[derive(Debug, Clone, PartialEq)]
pub struct Sprite {
    pub name: String,
    pub id: u32,
    /// The id of the atlas texture the sprite lies on.
    pub texture_id: u32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// The atlas texture's width and height in pixels.
    pub atlas_width: f32,
    pub atlas_height: f32,
}

impl Sprite {
    /// The sprite's rectangle in texture coordinates: left, top, right, bottom.
    pub fn uv(&self) -> [f32; 4] {
        [
            self.x / self.atlas_width,
            self.y / self.atlas_height,
            (self.x + self.width) / self.atlas_width,
            (self.y + self.height) / self.atlas_height,
        ]
    }
}

/// A sprite's rectangle on its atlas texture in pixels, and the texture coordinates per pixel, as
/// the sprite lookup of image and nine-grid layers returns them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub u_scale: f32,
    pub v_scale: f32,
}

impl SpriteRect {
    /// The rectangle in texture coordinates: left, top, right, bottom.
    pub fn uv(&self) -> [f32; 4] {
        [
            self.x * self.u_scale,
            self.y * self.v_scale,
            (self.x + self.width) * self.u_scale,
            (self.y + self.height) * self.v_scale,
        ]
    }
}

/// An atlas texture of a UI archive, by its texture id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtlasTexture {
    pub name: String,
    pub id: u32,
}

/// The `.uvd` of a UI archive: its atlas textures and the sprites on them, in ascending order of
/// texture id and sprite id.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpriteTable {
    sprites: Vec<Sprite>,
    textures: Vec<AtlasTexture>,
}

fn bad(at: usize) -> SpriteError {
    SpriteError::BadOffset { at }
}

/// `count` items of `size` bytes at `at`, checked to lie inside the file after the header;
/// returns the end of the span.
fn span(reader: &Reader<'_>, at: usize, count: usize, size: usize) -> Result<usize, SpriteError> {
    if count == 0 {
        return Ok(at);
    }
    if at < HEADER_SIZE {
        return Err(bad(at));
    }
    let len = count.checked_mul(size).ok_or(bad(at))?;
    reader.bytes_at(at, len).ok_or(bad(at))?;
    Ok(at + len)
}

/// The NUL-terminated ASCII name in the `cap` bytes at `at`.
fn name(reader: &Reader<'_>, at: usize, cap: usize) -> Result<String, SpriteError> {
    let field = reader.bytes_at(at, cap).ok_or(bad(at))?;
    let end = field
        .iter()
        .position(|byte| *byte == 0)
        .ok_or(SpriteError::BadName { at })?;
    let text = &field[..end];
    if !text.is_ascii() {
        return Err(SpriteError::BadName { at });
    }
    Ok(String::from_utf8_lossy(text).into_owned())
}

impl SpriteTable {
    /// Reads a `.uvd`.
    pub fn open(bytes: &[u8]) -> Result<Self, SpriteError> {
        if bytes.len() < HEADER_SIZE {
            return Err(SpriteError::TooShort);
        }
        let reader = Reader::new(bytes);
        let header = |at: usize| {
            reader
                .u32_at(at)
                .map(|value| value as usize)
                .ok_or(SpriteError::TooShort)
        };
        let texture_count = header(0x00)?;
        let sprite_count = header(0x04)?;
        let sprites_at = header(0x08)?;
        let textures_at = header(0x0c)?;
        let sprites_end = span(&reader, sprites_at, sprite_count, SPRITE_SIZE)?;
        let textures_end = span(&reader, textures_at, texture_count, TEXTURE_SIZE)?;
        let disjoint = sprites_end <= textures_at || textures_end <= sprites_at;
        if sprite_count > 0 && texture_count > 0 && !disjoint {
            return Err(SpriteError::Overlap);
        }

        let mut sprites = Vec::with_capacity(sprite_count);
        for index in 0..sprite_count {
            let at = sprites_at + index * SPRITE_SIZE;
            let word = |offset: usize| reader.u32_at(at + offset).ok_or(bad(at + offset));
            let float = |offset: usize| reader.f32_at(at + offset).ok_or(bad(at + offset));
            let (x, y, width, height) = (float(0x48)?, float(0x4c)?, float(0x50)?, float(0x54)?);
            let (u_scale, v_scale) = (float(0x58)?, float(0x5c)?);
            let finite = [x, y, width, height, u_scale, v_scale]
                .iter()
                .all(|value| value.is_finite());
            if !finite || u_scale <= 0.0 || v_scale <= 0.0 {
                return Err(SpriteError::BadNumber { sprite: index });
            }
            let sprite = Sprite {
                name: name(&reader, at, SPRITE_NAME)?,
                id: word(0x40)?,
                texture_id: word(0x44)?,
                x,
                y,
                width,
                height,
                atlas_width: 1.0 / u_scale,
                atlas_height: 1.0 / v_scale,
            };
            let key = (sprite.texture_id, sprite.id);
            if sprites
                .last()
                .is_some_and(|last: &Sprite| (last.texture_id, last.id) >= key)
            {
                return Err(SpriteError::Unsorted { sprite: index });
            }
            sprites.push(sprite);
        }

        let mut textures = Vec::with_capacity(texture_count);
        for index in 0..texture_count {
            let at = textures_at + index * TEXTURE_SIZE;
            textures.push(AtlasTexture {
                name: name(&reader, at, TEXTURE_NAME)?,
                id: reader
                    .u32_at(at + TEXTURE_NAME)
                    .ok_or(bad(at + TEXTURE_NAME))?,
            });
        }

        Ok(Self { sprites, textures })
    }

    /// The sprites in ascending order of texture id, then sprite id, as the file has to store them.
    pub fn sprites(&self) -> &[Sprite] {
        &self.sprites
    }

    /// The atlas textures in file order.
    pub fn textures(&self) -> &[AtlasTexture] {
        &self.textures
    }

    /// The sprite `sprite_id` on atlas texture `texture_id`, found as an image or nine-grid
    /// layer naming both finds it.
    pub fn find(&self, texture_id: u32, sprite_id: u32) -> Option<&Sprite> {
        self.sprites
            .binary_search_by_key(&(texture_id, sprite_id), |sprite| {
                (sprite.texture_id, sprite.id)
            })
            .ok()
            .map(|at| &self.sprites[at])
    }
}
