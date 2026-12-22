use std::ptr::NonNull;
use std::slice;

use crate::gameext::bytes::{Patch, Reader};
use crate::gameext::ui::core::LayerType;
use crate::gameext::ui::extension::ExtensionType;
use crate::gameext::ui::handle::{PartMut, PartRef};

use super::fields::FIELD_TABLE;
use super::layer::kind_of;
use super::{
    ENTRY_SIZE, EXTENSION_BYTES, FieldDef, FieldKind, FieldName, HEADER_SIZE, OFFSET_BLOB,
    OFFSET_EXT, OFFSET_EXT_TYPE, OFFSET_TYPE, Place, UidError, UidExtension, UidLayer,
    file_blob_size,
};

/// Which fields a view reaches: the entry every layer has, the type data of one layer type, or
/// the words of one extension type.
#[derive(Clone, Copy)]
enum Select {
    Entry,
    Layer(LayerType),
    Extension(ExtensionType),
}

/// The row of the field table named `name` for `select`; the build fails when there is none.
const fn row(name: FieldName, select: Select) -> usize {
    let mut i = 0;
    while i < FIELD_TABLE.len() {
        let def = &FIELD_TABLE[i];
        if def.name as u16 == name as u16 {
            let hit = match select {
                Select::Entry => matches!(def.place, Place::Entry),
                Select::Layer(kind) => {
                    matches!(def.place, Place::Blob) && def.layers.contains(kind)
                }
                Select::Extension(extension) => {
                    matches!(def.place, Place::Extension)
                        && match def.extension {
                            Some(own) => own as i32 == extension as i32,
                            None => false,
                        }
                }
            };
            if hit {
                return i;
            }
        }
        i += 1;
    }
    panic!("the field table has no such field for this layer or extension");
}

/// Whether `T` stores the field in row `row`: one of its kinds, as many components.
const fn fits<T: FieldValue>(row: usize) -> bool {
    let def = &FIELD_TABLE[row];
    if def.components != T::COMPONENTS {
        return false;
    }
    let mut k = 0;
    while k < T::KINDS.len() {
        if T::KINDS[k] as u8 == def.kind as u8 {
            return true;
        }
        k += 1;
    }
    false
}

/// A value one component of a field holds.
trait Scalar: Copy + Default {
    const KINDS: &'static [FieldKind];
    fn get(kind: FieldKind, reader: &Reader<'_>, at: usize) -> Option<Self>;
    fn put(self, kind: FieldKind, patch: &mut Patch<'_>, at: usize);
}

macro_rules! scalar {
    ($($ty:ty: $kind:ident, $read:ident, $write:ident;)*) => {$(
        impl Scalar for $ty {
            const KINDS: &'static [FieldKind] = &[FieldKind::$kind];

            fn get(_: FieldKind, reader: &Reader<'_>, at: usize) -> Option<Self> {
                reader.$read(at)
            }

            fn put(self, _: FieldKind, patch: &mut Patch<'_>, at: usize) {
                patch.$write(at, self);
            }
        }
    )*};
}

scalar! {
    f32: F32, f32_at, f32;
    i32: I32, i32_at, i32;
    u32: U32, u32_at, u32;
    i16: I16, i16_at, i16;
    u16: U16, u16_at, u16;
    i8: I8, i8_at, i8;
    u8: U8, u8_at, u8;
}

impl Scalar for bool {
    const KINDS: &'static [FieldKind] = &[FieldKind::Bool8, FieldKind::Bool32];

    fn get(kind: FieldKind, reader: &Reader<'_>, at: usize) -> Option<Self> {
        match kind {
            FieldKind::Bool8 => reader.u8_at(at).map(|value| value != 0),
            _ => reader.u32_at(at).map(|value| value != 0),
        }
    }

    fn put(self, kind: FieldKind, patch: &mut Patch<'_>, at: usize) {
        match kind {
            FieldKind::Bool8 => patch.u8(at, u8::from(self)),
            _ => patch.u32(at, u32::from(self)),
        };
    }
}

/// The Rust type of a field: one value, or one per component.
trait FieldValue: Sized {
    const KINDS: &'static [FieldKind];
    const COMPONENTS: u8;
    fn read(def: &FieldDef, bytes: &[u8]) -> Self;
    fn write(self, def: &FieldDef, bytes: &mut [u8]);
}

macro_rules! single {
    ($($ty:ty),*) => {$(
        impl FieldValue for $ty {
            const KINDS: &'static [FieldKind] = <$ty as Scalar>::KINDS;
            const COMPONENTS: u8 = 1;

            fn read(def: &FieldDef, bytes: &[u8]) -> Self {
                <$ty as Scalar>::get(def.kind, &Reader::new(bytes), def.offset).unwrap_or_default()
            }

            fn write(self, def: &FieldDef, bytes: &mut [u8]) {
                self.put(def.kind, &mut Patch::new(bytes), def.offset);
            }
        }
    )*};
}

single!(f32, i32, u32, i16, u16, i8, u8, bool);

impl<T: Scalar, const N: usize> FieldValue for [T; N] {
    const KINDS: &'static [FieldKind] = T::KINDS;
    const COMPONENTS: u8 = N as u8;

    fn read(def: &FieldDef, bytes: &[u8]) -> Self {
        let reader = Reader::new(bytes);
        std::array::from_fn(|i| {
            T::get(def.kind, &reader, def.offset + i * def.stride).unwrap_or_default()
        })
    }

    fn write(self, def: &FieldDef, bytes: &mut [u8]) {
        let mut patch = Patch::new(bytes);
        for (i, value) in self.into_iter().enumerate() {
            value.put(def.kind, &mut patch, def.offset + i * def.stride);
        }
    }
}

/// Writes `text` into the text field in row `field` after the checks of [`UidLayer::set_text`].
fn write_text(field: usize, bytes: &mut [u8], text: &str) -> Result<(), UidError> {
    let def = &FIELD_TABLE[field];
    if !text.bytes().all(|byte| byte != 0 && byte.is_ascii()) {
        return Err(UidError::TextNotPlain { field });
    }
    let cap = def.text_capacity();
    if text.len() > cap {
        return Err(UidError::TextTooLong { field, cap });
    }
    def.write_text(bytes, text);
    Ok(())
}

mod sealed {
    pub trait Sealed {}
}

/// The bytes of one layer a field view reads: its entry, its type data and its extension words.
pub trait LayerBytes: sealed::Sealed {
    #[doc(hidden)]
    fn bytes(&self, place: Place) -> &[u8];
}

/// The bytes of one layer a field view writes.
pub trait LayerBytesMut: LayerBytes {
    #[doc(hidden)]
    fn bytes_mut(&mut self, place: Place) -> &mut [u8];
}

fn owned_bytes(layer: &UidLayer, place: Place) -> &[u8] {
    match place {
        Place::Entry => layer.entry().as_slice(),
        Place::Blob => layer.blob(),
        Place::Extension => layer.extension().map_or(&[], UidExtension::bytes),
    }
}

impl sealed::Sealed for &UidLayer {}

impl LayerBytes for &UidLayer {
    fn bytes(&self, place: Place) -> &[u8] {
        owned_bytes(self, place)
    }
}

impl sealed::Sealed for &mut UidLayer {}

impl LayerBytes for &mut UidLayer {
    fn bytes(&self, place: Place) -> &[u8] {
        owned_bytes(self, place)
    }
}

impl LayerBytesMut for &mut UidLayer {
    fn bytes_mut(&mut self, place: Place) -> &mut [u8] {
        match place {
            Place::Entry => self.entry_mut().as_mut_slice(),
            Place::Blob => self.blob_mut(),
            Place::Extension => self
                .extension_mut()
                .map_or(Default::default(), UidExtension::bytes_mut),
        }
    }
}

/// Whether the owned layer has the bytes `select` reaches.
fn owned_serves(layer: &UidLayer, select: Select) -> bool {
    match select {
        Select::Entry => true,
        Select::Layer(kind) => {
            layer.layer_type() == kind
                && file_blob_size(kind).is_some_and(|size| layer.blob().len() >= size)
        }
        Select::Extension(kind) => layer.extension().is_some_and(|extension| {
            extension.kind() == kind && extension.bytes().len() >= EXTENSION_BYTES
        }),
    }
}

/// A part's layer in the UID file it was parsed from, read while the token borrow lasts.
pub struct LoadedLayer<'t> {
    entry: &'t [u8],
    blob: &'t [u8],
    extension: &'t [u8],
}

/// A part's layer in the UID file it was parsed from, written through a write view of the part.
/// The file is shared: every UI parsed from it later reads what was written.
pub struct LoadedLayerMut<'t> {
    entry: &'t mut [u8],
    blob: &'t mut [u8],
    extension: &'t mut [u8],
}

impl sealed::Sealed for LoadedLayer<'_> {}

impl LayerBytes for LoadedLayer<'_> {
    fn bytes(&self, place: Place) -> &[u8] {
        match place {
            Place::Entry => self.entry,
            Place::Blob => self.blob,
            Place::Extension => self.extension,
        }
    }
}

impl sealed::Sealed for LoadedLayerMut<'_> {}

impl LayerBytes for LoadedLayerMut<'_> {
    fn bytes(&self, place: Place) -> &[u8] {
        match place {
            Place::Entry => &*self.entry,
            Place::Blob => &*self.blob,
            Place::Extension => &*self.extension,
        }
    }
}

impl LayerBytesMut for LoadedLayerMut<'_> {
    fn bytes_mut(&mut self, place: Place) -> &mut [u8] {
        match place {
            Place::Entry => &mut *self.entry,
            Place::Blob => &mut *self.blob,
            Place::Extension => &mut *self.extension,
        }
    }
}

/// Where a part's layer lies in the UID file it was parsed from.
struct Located {
    entry: NonNull<u8>,
    blob: Option<(NonNull<u8>, usize)>,
    extension: Option<NonNull<u8>>,
    kind: LayerType,
    extension_type: Option<ExtensionType>,
}

/// Whether the byte ranges `a` and `b`, as start and length, share no byte.
fn disjoint((a, a_len): (usize, usize), (b, b_len): (usize, usize)) -> bool {
    a.saturating_add(a_len) <= b || b.saturating_add(b_len) <= a
}

/// The entry, type data and extension words of the part's layer in its UID file. Type data or
/// words that would overlap the entry or each other are left out.
fn locate(part: &PartRef<'_>) -> Option<Located> {
    let header = NonNull::new(part.uid_header().cast_mut())?;
    let index = usize::try_from(part.entry_index()?).ok()?;
    // SAFETY: the UID file the part samples its tracks from, alive while the part is. It may sit
    // at any offset of its archive, so its header is read as bytes.
    let header_bytes =
        Reader::new(unsafe { slice::from_raw_parts(header.as_ptr().cast::<u8>(), HEADER_SIZE) });
    let count = header_bytes.u32_at(0x00)?;
    let start = header_bytes.u32_at(0x0c)?;
    if index >= count as usize {
        return None;
    }
    let entry_at = (start as usize).checked_add(index.checked_mul(ENTRY_SIZE)?)?;
    let base = header.cast::<u8>();
    // SAFETY: the parser read `layer_count` entries from `layer_array_start` of this file.
    let entry = unsafe { base.add(entry_at) };
    // SAFETY: as above, the whole entry, read while nothing writes it.
    let fields = Reader::new(unsafe { slice::from_raw_parts(entry.as_ptr(), ENTRY_SIZE) });
    let kind = kind_of(fields.u32_at(OFFSET_TYPE)?);
    let blob_at = fields.u32_at(OFFSET_BLOB)? as usize;
    let extension_at = fields.u32_at(OFFSET_EXT)? as usize;
    let extension_id = fields.u32_at(OFFSET_EXT_TYPE)?;

    let entry_span = (entry_at, ENTRY_SIZE);
    let blob = file_blob_size(kind)
        .filter(|_| blob_at != 0)
        .map(|size| (blob_at, size))
        .filter(|span| disjoint(*span, entry_span));
    let extension = (extension_at != 0)
        .then_some((extension_at, EXTENSION_BYTES))
        .filter(|span| {
            disjoint(*span, entry_span) && blob.is_none_or(|blob| disjoint(*span, blob))
        });
    Some(Located {
        entry,
        // SAFETY: the parser read the layer's type data and extension words from these offsets.
        blob: blob.map(|(at, size)| (unsafe { base.add(at) }, size)),
        // SAFETY: as above.
        extension: extension.map(|(at, _)| unsafe { base.add(at) }),
        kind,
        extension_type: extension.map(|_| ExtensionType::from(extension_id as i32)),
    })
}

impl Located {
    /// Whether the layer has the bytes `select` reaches.
    fn serves(&self, select: Select) -> bool {
        match select {
            Select::Entry => true,
            Select::Layer(kind) => self.kind == kind && self.blob.is_some(),
            Select::Extension(kind) => {
                self.extension_type == Some(kind) && self.extension.is_some()
            }
        }
    }
}

impl<'t> LoadedLayer<'t> {
    fn of(part: &PartRef<'t>, select: Select) -> Option<Self> {
        let located = locate(part).filter(|located| located.serves(select))?;
        // SAFETY: the regions `locate` found in the part's UID file, which lives as long as the
        // token borrow and is not written while it lasts but through a write view.
        unsafe {
            Some(Self {
                entry: slice::from_raw_parts(located.entry.as_ptr(), ENTRY_SIZE),
                blob: match located.blob {
                    Some((ptr, len)) => slice::from_raw_parts(ptr.as_ptr(), len),
                    None => &[],
                },
                extension: match located.extension {
                    Some(ptr) => slice::from_raw_parts(ptr.as_ptr(), EXTENSION_BYTES),
                    None => &[],
                },
            })
        }
    }
}

impl<'a> LoadedLayerMut<'a> {
    fn of(part: &'a mut PartMut<'_>, select: Select) -> Option<Self> {
        let located = locate(&part.as_ref()).filter(|located| located.serves(select))?;
        // SAFETY: as in `LoadedLayer::of`; the three regions share no byte, and the write view,
        // borrowed for `'a`, proves no other view of the UIs exists.
        unsafe {
            Some(Self {
                entry: slice::from_raw_parts_mut(located.entry.as_ptr(), ENTRY_SIZE),
                blob: match located.blob {
                    Some((ptr, len)) => slice::from_raw_parts_mut(ptr.as_ptr(), len),
                    None => Default::default(),
                },
                extension: match located.extension {
                    Some(ptr) => slice::from_raw_parts_mut(ptr.as_ptr(), EXTENSION_BYTES),
                    None => Default::default(),
                },
            })
        }
    }
}

/// A getter and a setter per field, typed after the field's row; the build fails when the type
/// does not match the row's kind and component count.
macro_rules! values {
    ($select:expr; $($get:ident, $set:ident: $ty:ty = $name:ident;)*) => {$(
        pub fn $get(&self) -> $ty {
            const ROW: usize = row(FieldName::$name, $select);
            const _: () = assert!(fits::<$ty>(ROW));
            let def = &FIELD_TABLE[ROW];
            <$ty as FieldValue>::read(def, LayerBytes::bytes(&self.bytes, def.place))
        }

        pub fn $set(&mut self, value: $ty)
        where
            B: LayerBytesMut,
        {
            const ROW: usize = row(FieldName::$name, $select);
            let def = &FIELD_TABLE[ROW];
            FieldValue::write(value, def, LayerBytesMut::bytes_mut(&mut self.bytes, def.place));
        }
    )*};
}

/// A getter and a setter per text field; the setter refuses a text with a NUL or a character
/// outside ASCII, and one longer than the field holds.
macro_rules! texts {
    ($select:expr; $($get:ident, $set:ident = $name:ident;)*) => {$(
        pub fn $get(&self) -> Option<String> {
            const ROW: usize = row(FieldName::$name, $select);
            const _: () = assert!(FIELD_TABLE[ROW].kind.is_text());
            let def = &FIELD_TABLE[ROW];
            def.read_text(LayerBytes::bytes(&self.bytes, def.place))
        }

        pub fn $set(&mut self, text: &str) -> Result<(), UidError>
        where
            B: LayerBytesMut,
        {
            const ROW: usize = row(FieldName::$name, $select);
            let place = FIELD_TABLE[ROW].place;
            write_text(ROW, LayerBytesMut::bytes_mut(&mut self.bytes, place), text)
        }
    )*};
}

/// The fields of the entry every layer has.
macro_rules! entry_values {
    () => {
        values! { Select::Entry;
            translation, set_translation: [f32; 3] = Translation;
            rotation, set_rotation: [f32; 3] = Rotation;
            scale, set_scale: [f32; 3] = Scale;
            color, set_color: [f32; 3] = Color;
            alpha, set_alpha: f32 = Alpha;
            gradient_color, set_gradient_color: [f32; 4] = GradientColor;
            visible, set_visible: bool = Visible;
            gradient_mode, set_gradient_mode: u16 = GradientMode;
            gradient_offset, set_gradient_offset: u16 = GradientOffset;
            gradient_length, set_gradient_length: u16 = GradientLength;
            anchor_pivot, set_anchor_pivot: u32 = AnchorPivot;
            z_order, set_z_order: f32 = ZOrder;
            ignore_parent_position, set_ignore_parent_position: bool = IgnoreParentPosition;
            ignore_parent_rotation, set_ignore_parent_rotation: bool = IgnoreParentRotation;
            ignore_parent_scale, set_ignore_parent_scale: bool = IgnoreParentScale;
            ignore_parent_color, set_ignore_parent_color: bool = IgnoreParentColor;
            animate, set_animate: [bool; 4] = Animate;
            random_enabled, set_random_enabled: [bool; 4] = RandomEnabled;
            random_duration, set_random_duration: [f32; 16] = RandomDuration;
            random_cycles, set_random_cycles: [i32; 16] = RandomCycles;
            random_amplitude, set_random_amplitude: [f32; 16] = RandomAmplitude;
            random_interpolation, set_random_interpolation: [u32; 16] = RandomInterpolation;
        }
    };
}

/// The fields of the entry every layer has.
pub struct EntryFields<B> {
    bytes: B,
}

impl<B: LayerBytes> EntryFields<B> {
    entry_values!();
}

/// A view of one layer type: the entry's fields and the type's own.
macro_rules! layer_view {
    ($(#[$doc:meta])* $view:ident; $($body:tt)*) => {
        $(#[$doc])*
        pub struct $view<B> {
            bytes: B,
        }

        impl<B: LayerBytes> $view<B> {
            entry_values!();
            $($body)*
        }
    };
}

/// A view of one extension type's words.
macro_rules! extension_view {
    ($(#[$doc:meta])* $view:ident; $($body:tt)*) => {
        $(#[$doc])*
        pub struct $view<B> {
            bytes: B,
        }

        impl<B: LayerBytes> $view<B> {
            $($body)*
        }
    };
}

layer_view! {
    /// The fields of a container layer.
    LocFields;
    texts! { Select::Layer(LayerType::Loc);
        embedded_name, set_embedded_name = EmbeddedName;
    }
    values! { Select::Layer(LayerType::Loc);
        embedded_part, set_embedded_part: u8 = EmbeddedPart;
        default_animation, set_default_animation: i32 = DefaultAnimation;
    }
}

layer_view! {
    /// The fields of an image layer.
    ImageFields;
    values! { Select::Layer(LayerType::Img);
        width, set_width: f32 = Width;
        height, set_height: f32 = Height;
        anchor_x, set_anchor_x: i32 = AnchorX;
        anchor_y, set_anchor_y: i32 = AnchorY;
        blend_state_index, set_blend_state_index: i32 = BlendStateIndex;
        pivot_blend_mode, set_pivot_blend_mode: i32 = PivotBlendMode;
        render_mode, set_render_mode: i32 = RenderMode;
        texture_hash, set_texture_hash: u32 = TextureHash;
        sprite_id, set_sprite_id: u32 = SpriteId;
        use_crop, set_use_crop: bool = UseCrop;
        texture_flags, set_texture_flags: bool = TextureFlags;
        alpha_flag, set_alpha_flag: bool = AlphaFlag;
        tile_mode, set_tile_mode: u8 = TileMode;
        flip_x, set_flip_x: bool = FlipX;
        flip_y, set_flip_y: bool = FlipY;
        crop, set_crop: [f32; 4] = Crop;
        frame_count, set_frame_count: f32 = FrameCount;
    }
}

layer_view! {
    /// The fields of a nine-grid layer.
    NineGridFields;
    values! { Select::Layer(LayerType::NineGrid);
        center, set_center: [f32; 2] = Center;
        border, set_border: [f32; 2] = Border;
        anchor_x, set_anchor_x: i32 = AnchorX;
        anchor_y, set_anchor_y: i32 = AnchorY;
        blend_state_index, set_blend_state_index: i32 = BlendStateIndex;
        pivot_blend_mode, set_pivot_blend_mode: i32 = PivotBlendMode;
        texture_hash, set_texture_hash: u32 = TextureHash;
        sprite_id, set_sprite_id: u32 = SpriteId;
        use_sprite_size, set_use_sprite_size: bool = UseSpriteSize;
        texture_flags, set_texture_flags: bool = TextureFlags;
        flip_x, set_flip_x: bool = FlipX;
        flip_y, set_flip_y: bool = FlipY;
        alpha_flag, set_alpha_flag: bool = AlphaFlag;
        scale_mode, set_scale_mode: bool = ScaleMode;
    }
}

layer_view! {
    /// The fields of a message layer.
    MessageFields;
    texts! { Select::Layer(LayerType::Msg);
        mcd_name, set_mcd_name = McdName;
    }
    values! { Select::Layer(LayerType::Msg);
        message_flags, set_message_flags: u32 = MessageFlags;
        message_ids, set_message_ids: [u32; 8] = MessageIds;
        paragraph, set_paragraph: i32 = Paragraph;
        slot_spacing, set_slot_spacing: [f32; 8] = SlotSpacing;
        anchor_packed, set_anchor_packed: u8 = AnchorPacked;
        shadow_offset, set_shadow_offset: [i8; 2] = ShadowOffset;
        letter_spacing, set_letter_spacing: f32 = LetterSpacing;
        line_spacing, set_line_spacing: f32 = LineSpacing;
        render_align, set_render_align: [u16; 2] = RenderAlign;
        shadow_color, set_shadow_color: [f32; 4] = ShadowColor;
        main_color, set_main_color: [f32; 4] = MainColor;
    }
}

layer_view! {
    /// The fields of a counter layer.
    CounterFields;
    values! { Select::Layer(LayerType::Str);
        anchor_h, set_anchor_h: u32 = AnchorH;
        anchor_v, set_anchor_v: u32 = AnchorV;
        letter_spacing, set_letter_spacing: f32 = LetterSpacing;
        font_id, set_font_id: u32 = FontId;
        shadow_pivot_blend_mode, set_shadow_pivot_blend_mode: u32 = ShadowPivotBlendMode;
        main_pivot_blend_mode, set_main_pivot_blend_mode: u32 = MainPivotBlendMode;
        shadow_blend_state_index, set_shadow_blend_state_index: u32 = ShadowBlendStateIndex;
        main_blend_state_index, set_main_blend_state_index: u32 = MainBlendStateIndex;
        shadow_color, set_shadow_color: [f32; 4] = ShadowColor;
        main_color, set_main_color: [f32; 4] = MainColor;
        shadow_texture_flags, set_shadow_texture_flags: i16 = ShadowTextureFlags;
        main_texture_flags, set_main_texture_flags: i16 = MainTextureFlags;
        shadow_offset, set_shadow_offset: [f32; 2] = ShadowOffset;
    }
}

layer_view! {
    /// The fields of a text layer.
    TextFields;
    texts! { Select::Layer(LayerType::Txt);
        font_guid, set_font_guid = FontGuid;
    }
    values! { Select::Layer(LayerType::Txt);
        position, set_position: [i16; 4] = Position;
        text_scale, set_text_scale: [f32; 2] = TextScale;
        align_h, set_align_h: u8 = AlignH;
        align_v, set_align_v: u8 = AlignV;
        offset_align, set_offset_align: [u8; 2] = OffsetAlign;
        enabled, set_enabled: bool = Enabled;
        center_lines, set_center_lines: bool = CenterLines;
        wrap_mode, set_wrap_mode: u8 = WrapMode;
        wrap_mode2, set_wrap_mode2: u8 = WrapMode2;
        justify, set_justify: bool = Justify;
        auto_shrink, set_auto_shrink: bool = AutoShrink;
    }
}

layer_view! {
    /// The fields of a mask layer.
    MaskFields;
    values! { Select::Layer(LayerType::Msk);
        mask_rect, set_mask_rect: bool = MaskRect;
        mask_full_alpha, set_mask_full_alpha: bool = MaskFullAlpha;
        mask_texture, set_mask_texture: u8 = MaskTexture;
        anchor_x, set_anchor_x: i32 = AnchorX;
        anchor_y, set_anchor_y: i32 = AnchorY;
        width, set_width: f32 = Width;
        height, set_height: f32 = Height;
    }
}

extension_view! {
    /// The words of a pie extension.
    PieFields;
    values! { Select::Extension(ExtensionType::Pie);
        start_angle, set_start_angle: i32 = PieStartAngle;
        end_angle, set_end_angle: i32 = PieEndAngle;
        use_pivot, set_use_pivot: bool = PieUsePivot;
    }
}

extension_view! {
    /// The words of a tiling extension.
    TilingFields;
    values! { Select::Extension(ExtensionType::Tiling);
        mode, set_mode: bool = TilingMode;
    }
}

extension_view! {
    /// The words of a wave extension.
    WaveFields;
    values! { Select::Extension(ExtensionType::Wave);
        segments, set_segments: i32 = WaveSegments;
        update_frames, set_update_frames: i32 = WaveUpdateFrames;
        large_probability, set_large_probability: i32 = WaveLargeProbability;
        small_shift, set_small_shift: f32 = WaveSmallShift;
        large_shift, set_large_shift: f32 = WaveLargeShift;
    }
}

extension_view! {
    /// The words of a blur extension.
    BlurFields;
    values! { Select::Extension(ExtensionType::Blur);
        mode, set_mode: i32 = BlurMode;
        use_alpha, set_use_alpha: bool = BlurUseAlpha;
        strength, set_strength: f32 = BlurStrength;
    }
}

extension_view! {
    /// The words of a punchthrough extension.
    PunchthroughFields;
    values! { Select::Extension(ExtensionType::Punchthrough);
        pattern, set_pattern: i32 = PunchPattern;
        start_frame, set_start_frame: i32 = PunchStartFrame;
        end_frame, set_end_frame: i32 = PunchEndFrame;
        reversed, set_reversed: bool = PunchReversed;
        edge_mode, set_edge_mode: bool = PunchEdgeMode;
        edge_amount, set_edge_amount: f32 = PunchEdgeAmount;
        edge_color, set_edge_color: [f32; 3] = PunchEdgeColor;
        edge_alpha, set_edge_alpha: f32 = PunchEdgeAlpha;
    }
}

extension_view! {
    /// The words of a glitch block extension.
    GlitchBlockFields;
    values! { Select::Extension(ExtensionType::GlitchBlock);
        blocks, set_blocks: i32 = GlitchBlocks;
        lifetime_frames, set_lifetime_frames: i32 = GlitchLifetimeFrames;
        lifetime_random, set_lifetime_random: i32 = GlitchLifetimeRandom;
        uv_flip, set_uv_flip: i32 = GlitchUvFlip;
        texture_source, set_texture_source: i32 = GlitchTextureSource;
        spawn_rate, set_spawn_rate: i32 = GlitchSpawnRate;
        position_rate, set_position_rate: [f32; 2] = GlitchPositionRate;
        size_rate, set_size_rate: [f32; 2] = GlitchSizeRate;
        color_shift, set_color_shift: [f32; 3] = GlitchColorShift;
    }
}

extension_view! {
    /// The words of a chromatic aberration extension.
    ChromAberFields;
    values! { Select::Extension(ExtensionType::ChromAber);
        mode, set_mode: bool = ChromMode;
        use_color_anim2, set_use_color_anim2: bool = ChromUseColorAnim2;
        shift, set_shift: [f32; 3] = ChromShift;
    }
}

extension_view! {
    /// The words of a lens distortion extension.
    LensDistortFields;
    values! { Select::Extension(ExtensionType::LensDistort);
        mode, set_mode: bool = LensMode;
        distortion, set_distortion: [i32; 3] = LensDistortion;
        vignette, set_vignette: i32 = LensVignette;
        stretch, set_stretch: f32 = LensStretch;
        red_shift, set_red_shift: [f32; 2] = LensRedShift;
        green_shift, set_green_shift: [f32; 2] = LensGreenShift;
        blue_shift, set_blue_shift: [f32; 2] = LensBlueShift;
        monochrome, set_monochrome: f32 = LensMonochrome;
    }
}

extension_view! {
    /// The words of a grid noise extension.
    GridNoiseFields;
    values! { Select::Extension(ExtensionType::GridNoise);
        grid, set_grid: [i32; 2] = NoiseGrid;
        color, set_color: i32 = NoiseColor;
        monochrome, set_monochrome: f32 = NoiseMonochrome;
    }
}

extension_view! {
    /// The words of a retro grid extension.
    RetroGridFields;
    values! { Select::Extension(ExtensionType::RetroGrid);
        mode, set_mode: i32 = RetroMode;
        grid_size, set_grid_size: [i32; 2] = RetroGridSize;
        monochrome, set_monochrome: i32 = RetroMonochrome;
        palette, set_palette: i32 = RetroPalette;
        tone, set_tone: f32 = RetroTone;
        v_shift, set_v_shift: f32 = RetroVShift;
    }
}

extension_view! {
    /// The words of a floating value extension.
    FloatValueFields;
    values! { Select::Extension(ExtensionType::FloatValue);
        debug, set_debug: bool = FloatDebug;
        appear_frames, set_appear_frames: f32 = FloatAppearFrames;
        shift, set_shift: f32 = FloatShift;
        display_frames, set_display_frames: f32 = FloatDisplayFrames;
        disappear_frames, set_disappear_frames: f32 = FloatDisappearFrames;
    }
}

extension_view! {
    /// The words of an audio visualiser extension.
    AudioVisFields;
    values! { Select::Extension(ExtensionType::AudioVis);
        count, set_count: i32 = AudioCount;
        interval, set_interval: f32 = AudioInterval;
    }
}

extension_view! {
    /// The words of a text scramble extension.
    TextScrambleFields;
    values! { Select::Extension(ExtensionType::TextScramble);
        update_frames, set_update_frames: i32 = ScrambleUpdateFrames;
        spawn_rate, set_spawn_rate: i32 = ScrambleSpawnRate;
    }
}

/// The ways into each view: from an owned layer, and from a part's layer in the UID file it was
/// parsed from. Each gives `None` unless the layer has that type, or that extension, and the
/// bytes the view reaches.
macro_rules! entry_points {
    ($($view:ident: $get:ident, $get_mut:ident = $select:expr;)*) => {
        impl UidLayer {
            $(
                pub fn $get(&self) -> Option<$view<&UidLayer>> {
                    owned_serves(self, $select).then_some($view { bytes: self })
                }

                pub fn $get_mut(&mut self) -> Option<$view<&mut UidLayer>> {
                    if !owned_serves(self, $select) {
                        return None;
                    }
                    Some($view { bytes: self })
                }
            )*
        }

        impl<'t> PartRef<'t> {
            $(
                pub fn $get(&self) -> Option<$view<LoadedLayer<'t>>> {
                    LoadedLayer::of(self, $select).map(|bytes| $view { bytes })
                }
            )*
        }

        impl PartMut<'_> {
            $(
                pub fn $get_mut(&mut self) -> Option<$view<LoadedLayerMut<'_>>> {
                    LoadedLayerMut::of(self, $select).map(|bytes| $view { bytes })
                }
            )*
        }
    };
}

entry_points! {
    EntryFields: entry_fields, entry_fields_mut = Select::Entry;
    LocFields: loc_fields, loc_fields_mut = Select::Layer(LayerType::Loc);
    ImageFields: image_fields, image_fields_mut = Select::Layer(LayerType::Img);
    NineGridFields: nine_grid_fields, nine_grid_fields_mut = Select::Layer(LayerType::NineGrid);
    MessageFields: message_fields, message_fields_mut = Select::Layer(LayerType::Msg);
    CounterFields: counter_fields, counter_fields_mut = Select::Layer(LayerType::Str);
    TextFields: text_fields, text_fields_mut = Select::Layer(LayerType::Txt);
    MaskFields: mask_fields, mask_fields_mut = Select::Layer(LayerType::Msk);
    PieFields: pie_fields, pie_fields_mut = Select::Extension(ExtensionType::Pie);
    TilingFields: tiling_fields, tiling_fields_mut = Select::Extension(ExtensionType::Tiling);
    WaveFields: wave_fields, wave_fields_mut = Select::Extension(ExtensionType::Wave);
    BlurFields: blur_fields, blur_fields_mut = Select::Extension(ExtensionType::Blur);
    PunchthroughFields: punchthrough_fields, punchthrough_fields_mut =
        Select::Extension(ExtensionType::Punchthrough);
    GlitchBlockFields: glitch_block_fields, glitch_block_fields_mut =
        Select::Extension(ExtensionType::GlitchBlock);
    ChromAberFields: chrom_aber_fields, chrom_aber_fields_mut =
        Select::Extension(ExtensionType::ChromAber);
    LensDistortFields: lens_distort_fields, lens_distort_fields_mut =
        Select::Extension(ExtensionType::LensDistort);
    GridNoiseFields: grid_noise_fields, grid_noise_fields_mut =
        Select::Extension(ExtensionType::GridNoise);
    RetroGridFields: retro_grid_fields, retro_grid_fields_mut =
        Select::Extension(ExtensionType::RetroGrid);
    FloatValueFields: float_value_fields, float_value_fields_mut =
        Select::Extension(ExtensionType::FloatValue);
    AudioVisFields: audio_vis_fields, audio_vis_fields_mut =
        Select::Extension(ExtensionType::AudioVis);
    TextScrambleFields: text_scramble_fields, text_scramble_fields_mut =
        Select::Extension(ExtensionType::TextScramble);
}
