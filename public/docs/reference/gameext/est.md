# `nierbindings::gameext::est`

_Generated from the comments in the source._

## `nierbindings::gameext::est`

Reading and writing `.est`/`.sst` effect files.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/est/mod.rs)

| Item | What it does |
| --- | --- |
| `const MAGIC` |  |
| `const HEADER_SIZE` |  |
| `const TYPE_HEADER_SIZE` |  |
| `struct Slot` | One slot of a record from the slot definition table: tag, byte size, and offset into the fully-populated record. |
| `const SLOTS` |  |
| `trait Entry` | Writes a fixed-size entry into a record. |
| `macro est_entry_layout!` |  |
| `struct Record` | One emitter: the entries it fills, keyed by slot. |
| `fn Record::new() -> Self` | A record with no entries. |
| `fn Record::set<E: Entry>(&mut self, entry: &E) -> &mut Self` | Places `entry` in its slot, replacing whatever was there. |
| `fn Record::set_raw(&mut self, slot: usize, bytes: Vec<u8>) -> &mut Self` | Places raw bytes in `slot`, for the entry types with no typed writer. |
| `fn Record::slots(&self) -> impl Iterator<Item = (usize, &[u8])>` | Every entry the record holds, as its slot (an index into `SLOTS`) and its bytes, lowest slot first. |
| `fn Record::has(&self, slot: usize) -> bool` | True when the record holds an entry in `slot`, an index into `SLOTS`. |
| `fn Record::raw(&self, slot: usize) -> Option<&[u8]>` | The bytes of the entry in `slot`, an index into `SLOTS`; `None` when the record holds none there. |
| `fn Record::raw_mut(&mut self, slot: usize) -> Option<&mut [u8]>` | The bytes of the entry in `slot`, an index into `SLOTS`, to change in place; `None` when the record holds none there. |
| `fn Record::take(&mut self, slot: usize) -> Option<Vec<u8>>` | Takes the entry out of `slot`. |
| `fn Record::get<E: Entry + Default>(&self) -> Option<E>` | Reads the entry in `E`'s slot, if the record carries one. |
| `fn parse(data: &[u8]) -> Option<Vec<Record>>` | Splits a file into its records. Returns `None` when the header is not an effect file. |
| `fn build(records: &[Record]) -> Vec<u8>` | Builds the file bytes for `records`. |

## `nierbindings::gameext::est::builder`

Assembling `.est`/`.sst` files.

Source: [builder.rs](../../../../nams/nierbindings/src/gameext/est/builder.rs)

| Item | What it does |
| --- | --- |
| `struct Emitter` | One emitter of an effect. `PART`, `MOVE`, `EMIF` and `TEX ` are always written; the rest only when set. |
| `fn Emitter::new() -> Self` | An emitter with `PART`, `MOVE`, `EMIF` and `TEX ` at their defaults and no optional entry. |
| `fn Emitter::from_record(r: &Record) -> Self` | The emitter a record describes: `PART`, `MOVE`, `EMIF` and `TEX ` at their defaults when the record lacks them, each optional entry set only when the record holds it; the record's emitter sin animation, `REND` and model shader entries are dropped. |
| `fn Emitter::to_record(&self) -> Record` | Serializes into a `Record`, announcing the optional sin-animation slots in `MOVE`'s flag so the game reads them. |
| `struct EstBuilder` |  |
| `fn EstBuilder::new() -> Self` | A builder with no emitters. |
| `fn EstBuilder::from_bytes(data: &[u8]) -> Option<Self>` | Loads every emitter of an existing file. |
| `fn EstBuilder::emitters(&self) -> &[Emitter]` | The emitters, in the order they are written. |
| `fn EstBuilder::add(&mut self, emitter: Emitter) -> usize` | Adds `emitter` after the others and returns its index. |
| `fn EstBuilder::add_billboard(&mut self, tex_id: u16, life: u16) -> usize` | Emitter drawing `tex_id` for `life` frames. |
| `fn EstBuilder::get_mut(&mut self, index: usize) -> Option<&mut Emitter>` | Emitter `index`, to change in place; `None` past the last one. |
| `fn EstBuilder::len(&self) -> usize` | The number of emitters. |
| `fn EstBuilder::is_empty(&self) -> bool` | True when the builder holds no emitter. |
| `fn EstBuilder::build(&self) -> Vec<u8>` | The effect file of every emitter in order, each written as `Emitter::to_record` does; no emitter gives an empty file without even a header. |

## `nierbindings::gameext::est::effect_emitter_data`

`EMIF` — EffectEmitterData.

Source: [effect_emitter_data.rs](../../../../nams/nierbindings/src/gameext/est/effect_emitter_data.rs)

| Item | What it does |
| --- | --- |
| `struct EffectEmitterData` |  |

## `nierbindings::gameext::est::effect_emitter_move_data`

`EMMV` — EffectEmitterMoveData.

Source: [effect_emitter_move_data.rs](../../../../nams/nierbindings/src/gameext/est/effect_emitter_move_data.rs)

| Item | What it does |
| --- | --- |
| `struct EffectEmitterMoveData` |  |

## `nierbindings::gameext::est::effect_free_vec_work`

`FVWK` — EffectFreeVecWork.

Source: [effect_free_vec_work.rs](../../../../nams/nierbindings/src/gameext/est/effect_free_vec_work.rs)

| Item | What it does |
| --- | --- |
| `struct EffectFreeVecWork` |  |

## `nierbindings::gameext::est::effect_free_work`

`FWK ` — EffectFreeWork.

Source: [effect_free_work.rs](../../../../nams/nierbindings/src/gameext/est/effect_free_work.rs)

| Item | What it does |
| --- | --- |
| `struct EffectFreeWork` |  |

## `nierbindings::gameext::est::effect_move_data`

`MOVE` — EffectMoveData.

Source: [effect_move_data.rs](../../../../nams/nierbindings/src/gameext/est/effect_move_data.rs)

| Item | What it does |
| --- | --- |
| `struct SizeAnimationNormal` | The size animation when `size_anm_type` is 0. |
| `struct SizeAnimationKeyFrame` | The size animation when `size_anm_type` is 1. |
| `enum SizeAnimation` | `size_anm_type` together with the union it selects. |
| `fn SizeAnimation::anm_type(&self) -> i8` | The size animation type the `MOVE` entry stores for this animation: 0 for `Normal`, 1 for `KeyFrame`, the kept value for `Other`. |
| `struct ColorAnimationNormal` | The colour animation when `col_anm_type` is 0. |
| `struct ColorAnimationKeyFrame` | The colour animation when `col_anm_type` is 1. |
| `enum ColorAnimation` | `col_anm_type` together with the union it selects. |
| `fn ColorAnimation::anm_type(&self) -> i8` | The colour animation type the `MOVE` entry stores for this animation: 0 for `Normal`, 1 for `KeyFrame`, the kept value for `Other`. |
| `struct EffectMoveData` |  |

## `nierbindings::gameext::est::effect_particle_generation_data`

`PART` — EffectParticleGenerationData.

Source: [effect_particle_generation_data.rs](../../../../nams/nierbindings/src/gameext/est/effect_particle_generation_data.rs)

| Item | What it does |
| --- | --- |
| `struct EffectParticleGenerationData` |  |

## `nierbindings::gameext::est::effect_pos_sin_animation`

`PSSA` — EffectPosSinAnimation.

Source: [effect_pos_sin_animation.rs](../../../../nams/nierbindings/src/gameext/est/effect_pos_sin_animation.rs)

| Item | What it does |
| --- | --- |
| `struct EffectPosSinAnimation` |  |

## `nierbindings::gameext::est::effect_render_setting`

`REND` — EffectRenderSetting.

Source: [effect_render_setting.rs](../../../../nams/nierbindings/src/gameext/est/effect_render_setting.rs)

| Item | What it does |
| --- | --- |
| `struct EffectRenderSetting` |  |

## `nierbindings::gameext::est::effect_rot_sin_animation`

`RTSA` — EffectRotSinAnimation.

Source: [effect_rot_sin_animation.rs](../../../../nams/nierbindings/src/gameext/est/effect_rot_sin_animation.rs)

| Item | What it does |
| --- | --- |
| `struct EffectRotSinAnimation` |  |

## `nierbindings::gameext::est::effect_size_sin_animation`

`SZSA` — EffectSizeSinAnimation.

Source: [effect_size_sin_animation.rs](../../../../nams/nierbindings/src/gameext/est/effect_size_sin_animation.rs)

| Item | What it does |
| --- | --- |
| `struct SinAxis` | One axis of a sin animation. |
| `struct EffectSizeSinAnimation` |  |

## `nierbindings::gameext::est::effect_texture_info_data`

`TEX ` — EffectTextureInfoData.

Source: [effect_texture_info_data.rs](../../../../nams/nierbindings/src/gameext/est/effect_texture_info_data.rs)

| Item | What it does |
| --- | --- |
| `struct EffectTextureInfoData` |  |

## `nierbindings::gameext::est::effect_texture_setting`

`TSC `, `TSM `, `TSN ` — EffectTextureSetting{Color,Mask,Normal}.

Source: [effect_texture_setting.rs](../../../../nams/nierbindings/src/gameext/est/effect_texture_setting.rs)

| Item | What it does |
| --- | --- |
| `struct UvAnim` | How the texture coordinates are tiled, scrolled and turned. |
| `struct EffectTextureSetting` |  |
| `struct EffectTextureSettingColor` |  |
| `struct EffectTextureSettingMask` |  |
| `struct EffectTextureSettingNormal` |  |

## `nierbindings::gameext::est::emitter_effect_free_vec_work`

`EMFV` — Emitter_EffectFreeVecWork.

Source: [emitter_effect_free_vec_work.rs](../../../../nams/nierbindings/src/gameext/est/emitter_effect_free_vec_work.rs)

| Item | What it does |
| --- | --- |
| `struct EmitterEffectFreeVecWork` |  |

## `nierbindings::gameext::est::emitter_effect_free_work`

`EMFW` — Emitter_EffectFreeWork.

Source: [emitter_effect_free_work.rs](../../../../nams/nierbindings/src/gameext/est/emitter_effect_free_work.rs)

| Item | What it does |
| --- | --- |
| `struct EmitterEffectFreeWork` |  |

## `nierbindings::gameext::est::emitter_sin_animation`

`EMSA`, `EMPA`, `EMRA` — Emitter_Effect{Size,Pos,Rot}SinAnimation.

Source: [emitter_sin_animation.rs](../../../../nams/nierbindings/src/gameext/est/emitter_sin_animation.rs)

| Item | What it does |
| --- | --- |
| `struct EmitterEffectSizeSinAnimation` |  |
| `struct EmitterEffectPosSinAnimation` |  |
| `struct EmitterEffectRotSinAnimation` |  |

## `nierbindings::gameext::est::header`

Source: [header.rs](../../../../nams/nierbindings/src/gameext/est/header.rs)

| Item | What it does |
| --- | --- |
| `struct Header` |  |
| `fn Header::parse(data: &[u8]) -> Option<Self>` | The header at the front of `data`, or `None` when `data` is no effect file. |
| `fn Header::tables_end(&self) -> Option<usize>` | Where the offset table and the slot header table end. |
| `fn Header::file_len(&self, data: &[u8]) -> Option<usize>` | The length of the whole file: the furthest end of any slot's data, at least the end of the tables and the start of the record data. `data` has to hold the file up to `Self::tables_end`. |
| `fn whole_len(data: &[u8]) -> Option<usize>` | The length of the effect file in `data`, when `data` holds the whole of it. |
| `fn same_layout(a: &[u8], b: &[u8]) -> bool` | Whether two effect files hold the same records with the same slots at the same places, so they differ at most in the values inside the slots. |
| `unsafe fn len_at(ptr: *const u8) -> Option<usize>` | The length of the effect file at `ptr`, read from its own header, or `None` when `ptr` holds no effect file. Safety: `ptr` must point to at least four readable bytes and, when those are the effect magic, to a whole effect file. |

## `nierbindings::gameext::est::model_shader_color_map`

`MJCM` — ModelShaderColorMap.

Source: [model_shader_color_map.rs](../../../../nams/nierbindings/src/gameext/est/model_shader_color_map.rs)

| Item | What it does |
| --- | --- |
| `struct ModelShaderColorMap` |  |

## `nierbindings::gameext::est::model_shader_jack`

`MJSG` — ModelShaderJackSettingData, `MJFN` — ModelShaderJackFresnelData.

Source: [model_shader_jack.rs](../../../../nams/nierbindings/src/gameext/est/model_shader_jack.rs)

| Item | What it does |
| --- | --- |
| `struct CommonKeyFrame` | A five-key curve, shared by `MJFN` and `MJDT`. |
| `struct ModelShaderJackSettingData` |  |
| `struct ModelShaderJackFresnelData` |  |

## `nierbindings::gameext::est::model_shader_maps`

`MJNM`, `MJMM`, `MJDT`, `MJCM` (slot 25), `MJVA` — the remaining ModelShader entries.

Source: [model_shader_maps.rs](../../../../nams/nierbindings/src/gameext/est/model_shader_maps.rs)

| Item | What it does |
| --- | --- |
| `struct ModelShaderNormalMap` | The same layout as `TSN `. |
| `struct ModelShaderMaskMap` | The same layout as `TSM `. |
| `struct ModelShaderJackDistortionData` |  |
| `struct ModelShaderJackCubeMapData` |  |
| `struct ModelShaderJackVertexAnimation` |  |

## `nierbindings::gameext::est::validate`

Source: [validate.rs](../../../../nams/nierbindings/src/gameext/est/validate.rs)

| Item | What it does |
| --- | --- |
| `const EST_MAGIC` |  |
| `fn validate_est(bytes: &[u8]) -> Result<usize, String>` | Checks an effect file: the `EFF\0` magic, at most 4096 records and 64 slots each, a filled `PART`, `EMIF` and `TEX ` entry somewhere in the file, and the position of every `MOVE` entry inside the bytes; the number of `MOVE` entries of 16 bytes or more, or the reason as `Err`. |
| `fn est_move_offsets(bytes: &[u8]) -> Result<Vec<usize>, String>` | Where the three position floats after the flag start in every `MOVE` entry of 16 bytes or more, record by record; `Err` when the header is cut short, names more than 4096 records or 64 slots, or a table or a `MOVE` position reaches past the end. |
