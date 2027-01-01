# `nierbindings::gameext::effects`

_Generated from the comments in the source._

## `nierbindings::gameext::effects`

Effects: the particles, glows and other visuals that objects, rooms and animations show.

### `error.rs`

Why an effect could not be found, read, registered or played.

Source: [error.rs](../../../../nams/nierbindings/src/gameext/effects/error.rs) (re-exported from `nierbindings::gameext::effects`)

| Item | What it does |
| --- | --- |
| `enum EffectError` |  |

### `handle.rs`

Source: [handle.rs](../../../../nams/nierbindings/src/gameext/effects/handle.rs) (re-exported from `nierbindings::gameext::effects`)

| Item | What it does |
| --- | --- |
| `struct EffectRef` | One effect of a bank, by its number there. |
| `const fn EffectRef::new(bank: B, no: i32) -> Self` | Effect `no` of `bank`; nothing is checked until it is read or played. |
| `const fn EffectRef::bank(&self) -> &B` | The bank the effect is in. |
| `const fn EffectRef::no(&self) -> i32` | The effect's number in its bank. |
| `trait Readable` | Where the bytes of an effect file come from. |
| `trait Playable` | An effect that can be played: the bank it is in and its number there. |

### `hang.rs`

Source: [hang.rs](../../../../nams/nierbindings/src/gameext/effects/hang.rs) (re-exported from `nierbindings::gameext::effects`)

| Item | What it does |
| --- | --- |
| `struct Attach` | Where a hung effect sits on its entity, how big it plays and what tints it. |
| `fn Attach::entity() -> Self` | On the entity, at its own size and in its own colours. |
| `fn Attach::color(mut self, color: cVec4) -> Self` | Tinted with `color` while it runs. |
| `fn Attach::tint(&self) -> Option<cVec4>` | The colour set with `Self::color`, `None` while the effect keeps its own colours. |
| `fn Attach::lifted(mut self, height: f32) -> Self` | Moved up by `height` metres. |
| `fn Attach::shifted(mut self, by: cVec3) -> Self` | Moved by `by` metres in the space each record follows. |
| `fn Attach::scale(mut self, scale: f32) -> Self` | `scale` times its size. |
| `fn Attach::offset(&self) -> cVec3` | The offset from the entity that `Self::lifted` and `Self::shifted` added up, zero for `Self::entity`. |
| `fn Attach::size(&self) -> f32` | The size factor set with `Self::scale`, 1.0 for `Self::entity`. |
| `trait Hangable` | An effect the host can hang on an entity: one of a bank, or one of NAMS's own. |
| `enum HungSource` | What a hung effect plays. |
| `enum Lasts` | How long the host keeps an effect on its entity. |
| `struct HangRequest` | A request to hang an effect, as it crosses to the host. |
| `unsafe fn HangRequest::take(&self) -> Option<(EntityHandle, HungSource, Attach, Lasts)>` | What the request plays, where and for how long; `None` when its name is not `<mod>:<name>` or the request header is invalid. Safety: `name` points at `name_len` bytes, or is null. |
| `struct HungEffect` | An effect the host keeps on an entity: it starts again whenever its file runs out, fades once the entity dies and ends once the entity is gone. The host plays it in its own scene tick, so it can be hung from any thread. Dropping it takes the effect off at once; `fade_out` lets it fade first. |
| `fn HungEffect::fade_out(self, seconds: f32)` | Fades the effect out over `seconds`; the host keeps it until the fade has run down. `fade_out(0.0)` takes it off with its records' own fade times. |
| `trait HangOn` | An entity effects can be hung on. |

### `name.rs`

Source: [name.rs](../../../../nams/nierbindings/src/gameext/effects/name.rs) (re-exported from `nierbindings::gameext::effects`)

| Item | What it does |
| --- | --- |
| `struct EffectName` | The name of one of NAMS's own effects: the mod it comes from and its name there, written `<mod>:<name>`. It plays from the editor bank once a file was provided under it, by a mod's `effects/<name>.est` or by `Self::provide`. Cloning it only counts a reference. |
| `fn EffectName::new(mod_name: &str, name: &str) -> Option<Self>` | `None` when either part is empty or holds a `:`. |
| `fn EffectName::mod_name(&self) -> &str` | The part before the `:`, the mod the effect comes from. |
| `fn EffectName::name(&self) -> &str` | The part after the `:`, the effect's name inside its mod. |
| `fn EffectName::as_str(&self) -> &str` | `<mod>:<name>`. |
| `fn EffectName::seq_id(&self) -> Option<u32>` | The id a seq file names this effect by, as `EffDataId` with `EffDataType` 4: the case-insensitive crc32 of `<mod>:<name>`. `None` for a name of 128 bytes or more, which the hash does not cover. |
| `fn EffectName::handle(&self) -> ModEffectHandle` | The effect provided under this name. |
| `fn EffectName::provide(&self, bytes: impl AsRef<[u8]>) -> ModEffectHandle` | Puts `bytes` into the editor bank under this name at the next safe point. Given again, the name gets the new file under a new number; effects already playing keep the old one, and the returned handle plays only the new one. |
| `struct ModEffectHandle` | One of NAMS's own effects, by its name. Two handles are equal when their names are. |
| `fn ModEffectHandle::name(&self) -> &EffectName` | The name the handle plays the effect under. |
| `fn ModEffectHandle::patch(&self, bytes: impl AsRef<[u8]>) -> bool` | Overwrites the file this handle plays with `bytes` at the next safe point, in place: effects already playing it read the new values from then on, and nothing starts again. The host takes the bytes only while the file is still the name's and they keep its records and slots where they are. False when the file is not in the editor bank yet. |

### `play.rs`

Source: [play.rs](../../../../nams/nierbindings/src/gameext/effects/play.rs) (re-exported from `nierbindings::gameext::effects`)

| Item | What it does |
| --- | --- |
| `enum Place` | Where an effect plays. |
| `struct Playback` | The effects of one or more plays, held by a socket of their own. Dropping it ends them: the esp manager kills them on its next tick. |
| `fn Playback::new() -> Self` | A playback with nothing running yet. The engine gives it a controller on its first play. |
| `fn Playback::play(&mut self, effect: &impl Playable, place: Place<'_>, scale: f32) -> bool` | Plays `effect` at `place`, `scale` times its size. False when the effect cannot be played yet, when the engine started nothing, or when `scale` is not a positive number. |
| `fn Playback::is_running(&self) -> bool` | Whether anything played is still running. |
| `fn Playback::fade_out(&mut self, seconds: f32)` | Fades out everything running over `seconds`. A record with fade times of its own keeps them. Until the next play starts something, a second call changes nothing, so it can be called every frame: the engine itself only shortens a fade, but a fade of 0 seconds it would start over on every call, and a record with a vanish delay would then never vanish. |
| `fn Playback::set_color(&mut self, color: cVec4)` | Sets the colour the controller of this playback tints its effects with. Nothing happens before the first play, when there is no controller yet. |
| `fn Playback::stop(&mut self)` | Ends everything running. The esp manager kills the effects on its next tick and frees them afterwards, so `Self::is_running` stays true until then. |

### `variant.rs`

Source: [variant.rs](../../../../nams/nierbindings/src/gameext/effects/variant.rs) (re-exported from `nierbindings::gameext::effects`)

| Item | What it does |
| --- | --- |
| `const OUTER_LAYER` | The layer a call from code starts. The records on other layers start when a record of the same file plays it again on their layer. |
| `enum Anchor` | What a record follows, read from its bone number. |
| `fn Anchor::of(parts_no: i16) -> Self` | The anchor a record's bone number stands for. |
| `fn Anchor::follows_entity(self) -> bool` | Whether the record follows the entity or one of its bones. |
| `struct Variant` | A changed copy of an effect file. |
| `fn Variant::of(source: &(impl Readable + ?Sized)) -> Result<Self, EffectError>` | The records of the effect file `source` gives. |
| `fn Variant::len(&self) -> usize` | How many records the file has. |
| `fn Variant::is_empty(&self) -> bool` | Whether the file has no records. |
| `fn Variant::anchor(&self, index: usize) -> Option<Anchor>` | What record `index` follows. |
| `fn Variant::layer(&self, index: usize) -> Option<u8>` | The layer record `index` is on. |
| `fn Variant::starts(&self, index: usize) -> Option<Vec<u8>>` | The layers record `index` starts by playing the file again. Known for the nested-effect spawner and the model effect; other effect classes that call layers give none here. |
| `fn Variant::without(mut self, indices: &[usize]) -> Result<Self, EffectError>` | Leaves out the records at `indices`. |
| `fn Variant::attached(self) -> Self` | Keeps only the outer records that follow the entity or a bone. |
| `fn Variant::world(self) -> Self` | Keeps only the outer records in world space, the ones that start without an entity. |
| `fn Variant::on_bone(self, bone: u16) -> Result<Self, EffectError>` | Moves every outer record that follows the entity or a bone onto `bone`. The records they start stay on the entity: those follow their starter, and with a bone of their own they never start. |
| `fn Variant::on_entity(self) -> Self` | Moves every outer record that follows a bone onto the entity itself. |
| `fn Variant::in_world(self) -> Self` | Moves every outer record that follows the entity or a bone into world space, so the file starts without an entity. |
| `fn Variant::shifted(mut self, by: [f32; 3]) -> Self` | Moves every outer record by `by` metres in the space it follows; the records they start move with them. |
| `fn Variant::stopping_after(mut self, frames: NonZeroU16) -> Self` | Lets every record emit for `frames` at most, also the ones that would emit forever. |
| `fn Variant::build(&self) -> Result<Vec<u8>, EffectError>` | The bytes of the changed file. |
| `fn Variant::provide(&self, name: &EffectName) -> Result<ModEffectHandle, EffectError>` | Builds the changed file and puts it into the editor bank under `name` at the next safe point. |

## `nierbindings::gameext::effects::bank`

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/effects/bank/mod.rs)

| Item | What it does |
| --- | --- |
| `trait Bank` | A container of effects, found by its kind and id. |
| `const fn container_of(kind: EffectContainerKind, id: i32) -> EffectContainerId` | The container of `kind` and `id`, the key the engine looks banks up by. |
| `const fn EffectContainerId::named(name: &str) -> Option<Self>` | The container the engine calls `name`, in any case: `core`, a room such as `r200`, a phase such as `pf00`, a map such as `gfffff`, an event such as `p100eve000`, or an object such as `pl0200`. |
| `fn engine_container(container: EffectContainerId) -> EffectContainerId` | The container the engine looks `container` up under. The core-effects object stands for the core bank: the engine turns it into that bank before every lookup, and when it starts an effect or hands a container on to the parts of one. |

### `archive.rs`

Source: [archive.rs](../../../../nams/nierbindings/src/gameext/effects/bank/archive.rs) (re-exported from `nierbindings::gameext::effects::bank`)

| Item | What it does |
| --- | --- |
| `const SST_FIRST` | The first effect number that names a `.sst` file instead of an `.est` file. |
| `fn entry_name(no: i32) -> Option<String>` | The file of effect `no` inside its archive: `NNN.est` up to 999, `NNN.sst` from 1000 on. |
| `struct EffArchive` | An effect archive, read out of the game's archives and unpacked once. |
| `struct EffLocation` | Where a package sits in the game's archives. Finding it asks the engine's mounted slots; reading it afterwards is plain file access and needs nothing from the engine. |
| `fn EffLocation::find(name: &str) -> Result<Self, EffectError>` | The package `effect/<name>.eff`, such as `core`, `em1071` or `r200`. |
| `fn EffLocation::read(&self) -> Result<EffArchive, EffectError>` | Reads the package straight from its `.cpk` on disk, unpacked when stored compressed; `Err(FileUnreadable)` when reading or unpacking fails, `Err(NotAnArchive)` when the bytes are no `.dat` archive. |
| `fn EffArchive::package(name: &str) -> Result<Self, EffectError>` | The package `effect/<name>.eff`, such as `core`, `em1071` or `r200`. |
| `fn EffArchive::open(path: &str) -> Result<Self, EffectError>` | The archive at `path` inside the mounted `.cpk` archives, such as `effect/core.eff`, read from disk and unpacked; `Err(FileUnreadable)` when no mounted archive carries it or reading fails, `Err(NotAnArchive)` when it is no `.dat` archive. |
| `fn EffArchive::est(&self, no: i32) -> Result<&[u8], EffectError>` | The bytes of effect `no`, up to the end of its effect file. |
| `fn EffArchive::numbers(&self) -> Result<Vec<i32>, EffectError>` | The numbers of the effects the archive holds, lowest first. |

### `event.rs`

Source: [event.rs](../../../../nams/nierbindings/src/gameext/effects/bank/event.rs) (re-exported from `nierbindings::gameext::effects::bank`)

| Item | What it does |
| --- | --- |
| `struct EventBank` | The effects of one event: `effect/ev####.eff` for an event of its own, `effect/p###ev####.eff` for an event of a phase and `effect/r###ev####.eff` for an event of a room. |
| `const fn EventBank::event(event: u16) -> Self` | An event that belongs to no phase or room. |
| `const fn EventBank::phase_event(phase: u16, event: u16) -> Option<Self>` | An event of phase `phase`; `None` above `0xfff`, which gets no name. |
| `const fn EventBank::room_event(room: u16, event: u16) -> Option<Self>` | An event of room `room`; `None` above `0xfff`, which gets no name. |

### `global.rs`

Source: [global.rs](../../../../nams/nierbindings/src/gameext/effects/bank/global.rs) (re-exported from `nierbindings::gameext::effects::bank`)

| Item | What it does |
| --- | --- |
| `enum GlobalBank` | The three banks the engine keeps in a table of their own instead of its bank tree. |

### `map.rs`

Source: [map.rs](../../../../nams/nierbindings/src/gameext/effects/bank/map.rs) (re-exported from `nierbindings::gameext::effects::bank`)

| Item | What it does |
| --- | --- |
| `struct MapBank` | The effects of one map grid, `effect/g<hex>.eff` with the grid number in hex without leading zeros. The shipped data has no archive of this kind. |
| `const fn MapBank::new(grid: u16) -> Option<Self>` | `None` above `0xfff`, which gets no name. |
| `const fn MapBank::grid(self) -> u16` | The grid number, 0 to `0xfff`, written in hex in the bank's name. |

### `object.rs`

Source: [object.rs](../../../../nams/nierbindings/src/gameext/effects/bank/object.rs) (re-exported from `nierbindings::gameext::effects::bank`)

| Item | What it does |
| --- | --- |
| `struct ObjectBank` | The effects of one object, `effect/<object>.eff`, such as `effect/em1000.eff`. |
| `const fn ObjectBank::new(object: eObj) -> Self` | The bank of `object`; for `eObj::OBJ_CORE_EFFECTS` it stands for the core bank. |
| `const fn ObjectBank::object(self) -> eObj` | The object whose bank this is. |

### `phase.rs`

Source: [phase.rs](../../../../nams/nierbindings/src/gameext/effects/bank/phase.rs) (re-exported from `nierbindings::gameext::effects::bank`)

| Item | What it does |
| --- | --- |
| `struct PhaseBank` | The effects of one phase group, such as `0x100` for `p100`. When the group has loaded, the engine fills the bank from the `.eff` inside the group's archive; registered on its own, it reads `effect/p###.eff`. The shipped data has only `effect/pf00.eff`, and no group archive carries an `.eff`. |
| `const fn PhaseBank::new(group: u16) -> Option<Self>` | `None` above `0xfff`, which gets no name. |
| `const fn PhaseBank::group(self) -> u16` | The phase group number, 0 to `0xfff`, such as `0x100` for `p100`. |

### `room.rs`

Source: [room.rs](../../../../nams/nierbindings/src/gameext/effects/bank/room.rs) (re-exported from `nierbindings::gameext::effects::bank`)

| Item | What it does |
| --- | --- |
| `struct RoomBank` | The effects of one room, `effect/r###.eff`. Besides its `.est` files a room archive carries `.sst` files, numbered from `SST_FIRST` on. |
| `const fn RoomBank::new(room: u16) -> Option<Self>` | `None` above `0xfff`, which gets no name. |
| `const fn RoomBank::room(self) -> u16` | The room number, 0 to `0xfff`, such as `0x200` for `r200`. |
| `const fn RoomBank::sst_no(file: u16) -> Option<i32>` | The effect number of the room's `NNN.sst`; `None` from 1000 on, which has no such file. |

## `nierbindings::gameext::effects::edit`

Effect files, edited record by record.

### `blank.rs`

Source: [blank.rs](../../../../nams/nierbindings/src/gameext/effects/edit/blank.rs) (re-exported from `nierbindings::gameext::effects::edit`)

| Item | What it does |
| --- | --- |
| `trait Blank` | What a new record, or an entry of one, starts as. |
| `trait BlankSlot` | The bytes a slot starts with in a new record. |

### `classes.rs`

Source: [classes.rs](../../../../nams/nierbindings/src/gameext/effects/edit/classes.rs) (re-exported from `nierbindings::gameext::effects::edit`)

| Item | What it does |
| --- | --- |
| `enum EspFamily` | Roughly what an effect class does, for grouping the classes in a picker. |
| `struct EspClass` | An effect class, picked by a record's `PART.espId`. |
| `const ESP_CLASSES` | Every class a record can pick, by id. A record with an id not in here starts nothing. |
| `fn esp_class(id: u16) -> Option<&'static EspClass>` | The class `id` picks; `None` for an id no class has. |

### `field.rs`

Source: [field.rs](../../../../nams/nierbindings/src/gameext/effects/edit/field.rs) (re-exported from `nierbindings::gameext::effects::edit`)

| Item | What it does |
| --- | --- |
| `enum FieldKind` | How a field is stored, little-endian. |
| `const fn FieldKind::width(self) -> usize` | Bytes the field takes. |
| `const fn FieldKind::is_float(self) -> bool` | True for `FieldKind::F32`, the one kind stored as a float. |
| `fn FieldKind::value(self, number: f64) -> Value` | `number` as a value of this kind: a float as is, a whole number rounded. |
| `struct Field` | A field of a record: its slot, its byte offset in the slot and how it is stored. |
| `const fn Field::new(slot: usize, offset: usize, kind: FieldKind) -> Self` | The field stored as `kind` at byte `offset` of slot `slot`, an index into `SLOTS`; nothing is checked until it is read or written. |
| `enum Value` | The value of a field: whole numbers for the integer kinds, a float for `FieldKind::F32`. |
| `fn Value::number(self) -> f64` | The value as an `f64`, whole number or float alike; an integer past 2^53 loses its lowest bits. |
| `trait Fields` | Reading and writing the fields of a record where they sit. Every other byte of the record stays as it was. |

### `fields.rs`

Source: [fields.rs](../../../../nams/nierbindings/src/gameext/effects/edit/fields.rs) (re-exported from `nierbindings::gameext::effects::edit`)

| Item | What it does |
| --- | --- |
| `enum FieldGroup` | The part of the editor a field is shown in. |
| `const fn FieldGroup::slot(self) -> Option<usize>` | The optional slot the group edits; `None` for the groups every record has. |
| `fn FieldGroup::copy(self, from: &Record, to: &mut Record) -> Result<(), EffectError>` | Copies the group from `from` into `to`. An optional group copies its whole slot, or removes the slot when `from` has none. |
| `enum FieldUnit` | How the editor shows the numbers of a field. |
| `enum FieldName` | What a field means; the editor names it after this. |
| `struct FieldDef` | One field of the editor: one or more values of a record, shown in a row. |
| `fn FieldDef::component(&self, component: u8) -> Option<Field>` | The field of value `component` in the row. |
| `fn FieldDef::shown(&self, record: &Record) -> bool` | Whether `record` shows the field: its slot is there and the condition holds. |
| `fn FieldDef::numbers(&self, record: &Record) -> Option<Vec<f64>>` | The numbers `record` holds for the row; a switch reads 1 or 0. |
| `fn FieldDef::copy(&self, from: &Record, to: &mut Record) -> Result<(), EffectError>` | Copies the row's values from `from` into `to`; a switch copies only its bit. |
| `fn FieldDef::set(&self, record: &mut Record, component: u8, number: f64) -> Result<(), EffectError>` | Writes `number` into value `component` of the row; a switch turns on for anything but 0. |
| `const FIELDS` | Every field the editor shows, in the order it shows them. |

### `file.rs`

Source: [file.rs](../../../../nams/nierbindings/src/gameext/effects/edit/file.rs) (re-exported from `nierbindings::gameext::effects::edit`)

| Item | What it does |
| --- | --- |
| `struct EffectFile` | An effect file opened for editing: its records in file order. A record keeps every byte it was read with until one of its fields changes. |
| `fn EffectFile::new() -> Self` | A file without records. |
| `fn EffectFile::open(source: &(impl Readable + ?Sized)) -> Result<Self, EffectError>` | The records of the file `source` gives. |
| `fn EffectFile::records(&self) -> &[Record]` | The records, in file order. |
| `fn EffectFile::record_mut(&mut self, index: usize) -> Result<&mut Record, EffectError>` | Record `index`, to change in place; `Err(RecordOutOfRange)` past the last record. |
| `fn EffectFile::insert(&mut self, index: usize, record: Record) -> Result<(), EffectError>` | Puts `record` in at `index`; the records from there on move one back. `index` may be the number of records, which appends it. |
| `fn EffectFile::duplicate(&mut self, index: usize) -> Result<(), EffectError>` | Puts a copy of the record at `index` right after it. |
| `fn EffectFile::remove(&mut self, index: usize) -> Result<Record, EffectError>` | Takes record `index` out and returns it, the records after it moving up one; `Err(RecordOutOfRange)` past the last record. |
| `fn EffectFile::move_record(&mut self, from: usize, to: usize) -> Result<(), EffectError>` | Moves the record at `from` to `to`; the records between close up. |
| `fn EffectFile::problems(&self) -> Vec<Problem>` | Every reason a record never starts, by record in file order. |
| `fn EffectFile::build(&self) -> Result<Vec<u8>, EffectError>` | The bytes of the file, every record finalized. |
| `fn EffectFile::solo(&self, index: usize) -> Result<Self, EffectError>` | A copy in which only the record at `index` plays; every other record is never emitted. |
| `fn EffectFile::save_to_mod(&self, mod_folder: &Path, name: &EffectName) -> Result<ModEffectHandle, EffectError>` | Writes the file into `mod_folder` as `effects/<name>.est`, where the mod loader reads it as `<mod>:<name>`, and puts it into the editor bank under `name` right away. |
| `fn EffectFile::provide(&self, name: &EffectName) -> Result<ModEffectHandle, EffectError>` | Builds the file and puts it into the editor bank under `name` at the next safe point. What played under `name` before goes on until it ends; new plays take this file. |

### `finalize.rs`

Source: [finalize.rs](../../../../nams/nierbindings/src/gameext/effects/edit/finalize.rs) (re-exported from `nierbindings::gameext::effects::edit`)

| Item | What it does |
| --- | --- |
| `trait Finalize` | Turning a record into the form a file is saved and played in. |

### `problem.rs`

Source: [problem.rs](../../../../nams/nierbindings/src/gameext/effects/edit/problem.rs) (re-exported from `nierbindings::gameext::effects::edit`)

| Item | What it does |
| --- | --- |
| `enum Problem` | Why a record of a file never starts, or never does what one of its parts says, found without playing it. |

### `templates.rs`

Source: [templates.rs](../../../../nams/nierbindings/src/gameext/effects/edit/templates.rs) (re-exported from `nierbindings::gameext::effects::edit`)

| Item | What it does |
| --- | --- |
| `enum Template` | A vanilla effect a new effect can start from. Every one but the vector field lies in the core package, whose textures and models are always loaded. |
| `const fn Template::source(self) -> (&'static str, i32)` | The package and number of the vanilla effect. |
| `fn EffectFile::from_template(template: Template) -> Result<Self, EffectError>` | A copy of the template's records, read from its package. |

## `nierbindings::gameext::effects::edit::slots`

Source: [slots.rs](../../../../nams/nierbindings/src/gameext/effects/edit/slots.rs)

| Item | What it does |
| --- | --- |
| `const PART` |  |
| `const MOVE` |  |
| `const EMIF` |  |
| `const TEX` |  |
| `const SZSA` |  |
| `const PSSA` |  |
| `const RTSA` |  |
| `const FVWK` |  |
| `const FWK` |  |
| `const EMMV` |  |
| `const EMSA` |  |
| `const EMPA` |  |
| `const EMRA` |  |
| `const EMFV` |  |
| `const EMFW` |  |
| `const TSC` |  |
| `const TSM` |  |
| `const TSN` |  |
| `const REND` |  |
| `const MJSG` |  |
| `const MJCM` |  |
| `const MJNM` |  |
| `const MJMM` |  |
| `const MJDT` |  |
| `const MJFN` |  |
| `const MJCB` |  |
| `const MJVA` |  |
| `const REQUIRED` | The slots every record has. |
| `trait OptionalSlots` | Adding and removing the slots of a record, together with the bit that announces a slot to the engine where there is one. |

## `nierbindings::gameext::effects::effect_area`

Effect areas: the effects a room plays by itself.

Source: [effect_area.rs](../../../../nams/nierbindings/src/gameext/effects/effect_area.rs)

| Item | What it does |
| --- | --- |
| `const PRIM_TYPE_CYLINDER` |  |
| `const COMMON_FLAG_TEST_PLAYER_POS` | CommonFlag bit: test the player position instead of the camera (EffectArea::Tick pass 1). |
| `const MAX_AREA_NO` | area_no indexes SstBxm.area_flags\[64\]; the runtime rejects anything >= 0x40. |
| `struct SpawnedEffect` |  |
| `struct EffectEntryInfo` |  |
| `fn effect_area_entries(room_id: u32) -> Vec<EffectEntryInfo>` | One `EffectEntryInfo` per line of the effect list of room `room_id`, in list order, with its phase check against the current phase and its emitted mark in `playing`; empty when no effect area of that room is loaded. |
| `fn loaded_effect_areas() -> Vec<&'static mut EffectArea>` | Every effect area in the list of loaded effect areas, empty slots skipped. |
| `fn find_effect_area(room_id: u32) -> Option<&'static mut EffectArea>` | The first loaded effect area of room `room_id`, `None` when none is loaded. |
| `fn camera_room_id() -> u32` | The room id looked up from the camera's position, the value every effect area compares with its own room each tick to keep its zone 0 on. |
| `fn packed_phase() -> u32` | phase << 16 \| subphase, the packed value EffectArea::Tick compares phase lists against. |
| `fn EffectArea::at_infos_mut(&mut self) -> &mut [EffectAreaAtInfoData]` | The zone volumes of this effect area, the ones it tests each tick, to change in place; empty when it has none. |
| `fn EffectArea::easpds(&self) -> &[EffectAreaScrPlayerData]` | The lines of this effect area's list, each naming one room effect file and its zone; empty when there are none. |
| `fn EffectArea::area_flag(&self, area_no: u16) -> u32` | The flag word of zone `area_no`, whose top bit is set while the zone is on; 0 for 64 or above. |
| `fn EffectArea::volume(&mut self, area_no: u16) -> Option<&mut EffectAreaAtInfoData>` | The first volume of zone `area_no`, to change in place; `None` when the zone has none. |
| `fn EffectArea::set_area_muted(&mut self, area_no: u16, muted: bool) -> bool` | Mutes or unmutes every volume of zone `area_no` as `EffectAreaAtInfoData::set_muted` does; `false` when the zone has no volume. |
| `fn EffectArea::is_area_muted(&mut self, area_no: u16) -> bool` | True when at least one volume of zone `area_no` is muted. |
| `fn EffectArea::force_area_off(&mut self, area_no: u16)` | Mutes every volume of zone `area_no` and clears the zone's on bit and its two per-tick request bits; zone 0 comes back on every tick the camera is in the room, and 64 or above does nothing. |
| `fn EffectArea::set_entry_emitted(&mut self, index: usize, emitted: bool) -> bool` | Tick keeps area_flags[0] set for as long as the camera is in the room, so an entry without a volume of its own cannot be stopped through the flags. Marking it emitted is what holds. |
| `fn EffectArea::fade_out_entry(&mut self, index: usize, duration: f32) -> bool` | Starts a fade of length `duration` on the effects line `index` started, on both of the area's sockets; an effect whose `MOVE` entry sets vanish times of its own fades by those instead, and `false` when there is no line `index`. |
| `fn EffectArea::is_entry_emitted(&self, index: usize) -> bool` | True when line `index` carries the emitted mark, which keeps the area from emitting it again; `false` for an index past the marks. |
| `fn EffectAreaAtInfoData::is_area(&self, area_no: u16) -> bool` | True when this volume belongs to zone `area_no`; a volume with a negative zone number belongs to none. |
| `fn EffectAreaAtInfoData::is_muted(&self) -> bool` | True when this volume is muted, so the effect area skips it in its tick and it no longer switches its zone. |
| `fn EffectAreaAtInfoData::set_muted(&mut self, muted: bool)` | Mutes or unmutes this volume; a muted volume is skipped when the effect area tests its volumes each tick, so it no longer switches its zone on or off. |
| `fn EffectAreaAtInfoData::center(&self) -> Option<cVec3>` | The middle of this volume, a cylinder's axis or the mean of a hexahedron's four corners, at half its height; `None` for another shape or no shape data. |
| `fn EffectAreaAtInfoData::move_to(&mut self, pos: cVec3) -> bool` | Moves this volume so that `Self::center` lands on `pos`, keeping its size; `false` and no change for another shape than cylinder or hexahedron, or no shape data. |
| `fn EffectAreaScrPlayerData::is_phase_bound(&self) -> bool` | True when the line's phase list counts at least one range. |
| `fn EffectAreaScrPlayerData::set_phase_bound(&mut self, bound: bool, phases: u16, not_phases: u16)` | Sets how many ranges the line's phase list and not-phase list count, to `phases` and `not_phases`, or both to 0 when `bound` is false; the lists are not touched, so a count above what they hold reads past them. |
| `fn EffectAreaScrPlayerData::phase_counts(&self) -> (u16, u16)` | How many ranges the line's phase list and not-phase list count, in that order. |
| `fn EffectAreaScrPlayerData::allows_phase(&self, packed: u32) -> bool` | Mirrors EffectArea::Tick: an empty PhaseList allows everything (the NotPhaseList is then never consulted); otherwise the exclusion wins. |
| `fn at_info_center(info: &EffectAreaAtInfoData) -> Option<cVec3>` | The middle of `info`'s volume, a cylinder's axis or the mean of a hexahedron's four corners, at half its height; `None` for another shape or no shape data. |
| `fn move_at_info_to(info: &mut EffectAreaAtInfoData, pos: cVec3) -> bool` | Moves `info`'s volume so that `at_info_center` lands on `pos`, keeping its size; `false` and no change for another shape than cylinder or hexahedron, or no shape data. |
| `fn spawn_effect_area_at(pos: cVec3) -> Result<SpawnedEffect, String>` | Moves one of the current room's effect volumes onto `pos`, switches it to the player-position test and releases its request flags so EffectArea::Tick activates it naturally. Picks the first volume-bound effect whose phase list admits the current phase and which has no GAArea coupling. |
| `fn spawn_area_at(room_id: u32, area_no: u16, pos: cVec3) -> Result<SpawnedEffect, String>` | Same as `spawn_effect_area_at` for a caller that already knows which area it wants, so the effect is picked by the user instead of by phase order. |
| `fn clear_emitted_for(ea: &mut EffectArea, sst_no: u16) -> bool` | Clears the emitted flag of the volume-less binding for `sst_no` so the next tick emits it again. This is how one-shot effects can be replayed through the ambient machinery, which otherwise emits each entry exactly once. |
| `fn set_effect_area_active(room_id: u32, area_no: u16, active: bool, instant: bool)` | Switches zone `area_no` of the effect area of room `room_id` on or off and holds it there against its volumes until `clear_effect_area_request`; zone 0 still follows the camera every tick, `instant` is stored with the switch, and nothing happens for 64 or above or without a loaded effect area of that room. |
| `fn clear_effect_area_request(room_id: u32, area_no: u16)` | Releases zone `area_no` of the effect area of room `room_id` from `set_effect_area_active`, so its volumes switch it again from the next tick while it keeps its current state; nothing happens for 64 or above or without a loaded effect area of that room. |
| `const ROOM_EFFECT_KINDS` | Rooms loaded from a standalone effect file register under this kind (the same value EffectArea::Tick emits with); kind 3 is the rarer variant with the effect file embedded in the room archive. |
| `fn room_effect_ids(room_id: u32) -> Vec<i32>` | All effect ids currently registered on the room's effect container, straight from its node list. Empty when the container has no entries. |
| `fn room_effect_mounted(room_id: u32, sst_no: u16) -> bool` | Read-only check whether the room's loaded effect container knows the given file number, i.e. whether an emit for it would actually resolve. The tree walk is null checked and depth bounded. |

## `nierbindings::gameext::effects::effect_light`

Effect lights.

Source: [effect_light.rs](../../../../nams/nierbindings/src/gameext/effects/effect_light.rs)

| Item | What it does |
| --- | --- |
| `fn EspEntry::point_light(position: cVec4, inner: f32, outer: f32, rgb: [f32; 3]) -> Self` | A point light with the values the light esp class starts from when its est carries no `FWK `/`FVWK` slots. |
| `fn EspEntry::register(&mut self)` | Registers the light for the current frame. |

## `nierbindings::gameext::effects::effect_resource`

Effect resource entries: where the engine keeps loaded effect files.

Source: [effect_resource.rs](../../../../nams/nierbindings/src/gameext/effects/effect_resource.rs)

| Item | What it does |
| --- | --- |
| `const SST_ID_BASE` | Room effects are addressed as `sst_no + 1000`. |
| `struct EffectBytes` | Bytes in the effect heap, freed when dropped. |
| `fn EffectBytes::copy_from(bytes: &[u8]) -> Self` | Copies `bytes` into a block of the effect heap that is freed when the value is dropped; panics when the heap has no room. |
| `fn EffectBytes::as_ptr(&self) -> *mut ()` | Where the copy starts in the effect heap. |
| `fn EffectBytes::len(&self) -> usize` | The size of the copy in bytes. |
| `fn EffectBytes::is_empty(&self) -> bool` | True when the copy holds no bytes. |
| `struct RegisteredEffect` | A registered effect. Unregisters and frees its bytes when dropped. |
| `fn RegisteredEffect::effect_id(&self) -> i32` | The number the effect is registered under in its entry. |
| `fn RegisteredEffect::len(&self) -> usize` | The size of the registered effect file in bytes. |
| `fn RegisteredEffect::is_empty(&self) -> bool` | True when the registered file has no bytes, which never happens for one made by `EffectResource::insert_sst`. |
| `fn EffectResource::find(mut target: EffectContainerId) -> Option<&'static mut Self>` | The entry registered for container `target`, `None` when there is none; the three global banks answer from their fixed table, and an object container of the core-effects object answers `Some` with no valid entry behind it, so pass the core bank for that. |
| `fn EffectResource::find_room(room_id: u32) -> Option<&'static mut Self>` | The entry registered for the bank of room `room_id`, `None` when there is none. |
| `fn EffectResource::find_sst(&self, effect_id: i32) -> Option<&'static mut EffectNode>` | The node of effect `effect_id` in this entry's tree, `None` when the entry holds no effect under that number. |
| `fn EffectResource::sst_ids(&self) -> Vec<i32>` | The number of every effect the entry holds, in the order of its list; empty when it holds none. |
| `fn EffectResource::insert_sst(&mut self, effect_id: i32, bytes: &[u8]) -> Result<RegisteredEffect, String>` | Registers `bytes` as `effect_id`. The returned handle owns the bytes and unregisters them when dropped. |
| `fn EffectResource::remove_sst(&mut self, effect_id: i32) -> Result<(), String>` | Takes effect `effect_id` out of this entry and hands its node back to the pool, leaving the effect's bytes where they are and running effects untouched; `Err` when the entry holds no effect under that number. |
| `fn EffectResource::get_or_register(target: EffectContainerId) -> Result<&'static mut Self, String>` | The entry for `target`, registering an empty one when none exists. |
| `fn EffectResource::unregister(&mut self)` | Hands the entry back. The engine releases its nodes and pool slot. |
| `const fn EffectContainerId::new(kind: EffectContainerKind, id: i32) -> Self` | The container of kind `kind` and number `id`, the key banks are looked up by. |
| `const fn EffectContainerId::room(room_id: u32) -> Self` | The container of the bank of room `room_id`. |
| `const fn EffectContainerId::from_obj_id(obj_id: eObj) -> Self` | Container for `obj_id`, mapping core effects to the global bank with id 0. |
| `fn EffectContainerId::find_entry(&mut self) -> Option<&'static mut EffectResource>` | Looks up the registered effect resource entry for this container id. |
| `fn EffectContainerId::has_sst(&mut self, sst_id: i32) -> bool` | Returns whether this container has an SST entry for `sst_id` (remapping core effects to global). |
| `struct EffectSocket` | Owns a socket and the controller every emitted effect gets chained onto. |
| `fn EffectSocket::create() -> Option<Self>` | A new socket with an effect controller of its own from the controller pool; `None` when the pool is not set up yet or gives no controller. |
| `fn EffectSocket::running(&self) -> Vec<&'static mut cEspBase>` | Every effect on the list of the socket's controller, newest first; empty when the socket has no controller. |
| `fn EffectSocket::fade_out(&mut self, duration: f32) -> usize` | Starts the fade that retires everything on this socket. They end a frame or more later, once the tick has counted the fade down. |
| `fn EffectSocket::stop(&mut self) -> usize` | Starts a fade of length 0 on the socket's effects, which end on a later tick, and returns how many were on it; an effect whose `MOVE` entry sets vanish times of its own fades by those instead. |

## `nierbindings::gameext::effects::effect_textures`

Effect textures.

Source: [effect_textures.rs](../../../../nams/nierbindings/src/gameext/effects/effect_textures.rs)

| Item | What it does |
| --- | --- |
| `fn EffectTextureRegistry::lock<'s>(_scene: &'s Scene<'_>) -> EffectTextureLock<'s>` | Takes the registry's lock. The effect tick records a texture's data without the lock, and it does not run while a scene token lives. |
| `struct EffectTextureLock` | The registry's lock, held while this lives. Not `Send`: it is left on the thread that took it. |
| `fn EffectTextureLock::texture(&self, id: u16) -> Option<EffectTextureView<'_>>` | The texture registered under `id` by the first loaded effect that uses it. |
| `struct EffectTextureView` | One effect texture's recorded data, readable while the lock is held. |
| `struct EffectTextureLayout` | How an effect texture is cut into frames. |
| `fn EffectTextureView::layout(&self) -> EffectTextureLayout` | The image count, frame count and atlas cells recorded for this texture, as `EffectTextureLayout` describes them. |
| `fn EffectTextureView::image(&self, image: u32) -> Option<ID3D11Texture2D>` | Image `image` of the texture's bank as a reference of its own to its Direct3D 11 texture, which stays valid after the effect unloads; `None` past the last image or while it is not uploaded. |
| `fn EffectTextureView::preview_source(&self, image: u32) -> Option<TextureSource>` | A preview source for image `image` of the texture's bank, as `cTexture::preview_source` gives it; `None` past the last image or when there is none. |

## `nierbindings::gameext::effects::esp_view`

Borrowed read and write views for active particle effects.

Source: [esp_view.rs](../../../../nams/nierbindings/src/gameext/effects/esp_view.rs)

| Item | What it does |
| --- | --- |
| `struct EspRef` | Read view of a live particle or emitter instance. |
| `fn EspRef::new(esp: &'t cEspBase) -> Self` | Wraps a borrowed effect instance for reading. |
| `fn EspRef::effect_no(self) -> i32` | Effect number within its bank container. |
| `fn EspRef::container(self) -> &'t EffectContainerId` | Bank container identifier that spawned this effect. |
| `fn EspRef::serial(self) -> i32` | Monotonic serial number assigned to this effect instance. |
| `fn EspRef::tag(self) -> i32` | Optional tag identifier assigned to this effect instance. |
| `fn EspRef::parts_no(self) -> i16` | Attached bone part identifier, or negative when unattached. |
| `fn EspRef::age(self) -> f32` | Elapsed age in ticks. |
| `fn EspRef::life(self) -> f32` | Configured lifetime in ticks. |
| `fn EspRef::scale(self) -> f32` | Uniform scale multiplier of this effect. |
| `fn EspRef::position(self) -> cVec3` | Local or base position vector of this effect. |
| `fn EspRef::computed_position(self) -> cVec3` | Final computed world-space position of this effect. |
| `fn EspRef::velocity(self) -> cVec3` | Current linear velocity vector of this effect. |
| `fn EspRef::acceleration(self) -> cVec3` | Current linear acceleration vector of this effect. |
| `fn EspRef::rotation(self) -> cVec3` | Euler rotation angles in radians. |
| `fn EspRef::rotation_speed(self) -> cVec3` | Angular rotation speed in radians per tick. |
| `fn EspRef::color(self) -> cVec4` | Active RGBA color of this effect. |
| `fn EspRef::base_color(self) -> cVec4` | Base RGBA color before color animation and scaling. |
| `fn EspRef::color_scale(self) -> cVec4` | RGBA color multiplier applied to this effect. |
| `fn EspRef::alpha_factor(self) -> f32` | Alpha attenuation factor from 0 to 1. |
| `fn EspRef::fade_remaining(self) -> f32` | Remaining fade-out duration in ticks. |
| `fn EspRef::fade_length(self) -> f32` | Total configured fade-out length in ticks. |
| `fn EspRef::state_flags(self) -> EspStateFlags` | State flag bitmask of this effect. |
| `fn EspRef::runtime_flags(self) -> EspRuntimeFlags` | Runtime flag bitmask of this effect. |
| `fn EspRef::emit_flags(self) -> EspEmitFlags` | Emission flag bitmask of this effect. |
| `fn EspRef::is_emitter(self) -> bool` | Whether this instance is an emitter node. |
| `fn EspRef::is_marked_killed(self) -> bool` | Whether this instance is marked to be killed on the next effect tick. |
| `struct EspMut` | Write view of an exclusively borrowed particle or emitter instance. |
| `fn EspMut::new(esp: &'t mut cEspBase) -> Self` | Wraps an exclusively borrowed effect instance for changes. |
| `fn EspMut::as_ref(&self) -> EspRef<'_>` | A read view that cannot outlive this write view. |
| `fn EspMut::set_position(&mut self, pos: cVec3)` | Sets the local or base position vector of this effect. |
| `fn EspMut::set_velocity(&mut self, velocity: cVec3)` | Sets the linear velocity vector of this effect. |
| `fn EspMut::set_acceleration(&mut self, acceleration: cVec3)` | Sets the linear acceleration vector of this effect. |
| `fn EspMut::set_rotation(&mut self, rotation: cVec3)` | Sets the euler rotation angles in radians. |
| `fn EspMut::set_scale(&mut self, scale: f32)` | Sets the uniform scale multiplier, clamped at zero. |
| `fn EspMut::set_color(&mut self, color: cVec4)` | Sets the active RGBA color. |
| `fn EspMut::set_color_scale(&mut self, color_scale: cVec4)` | Sets the RGBA color multiplier. |
| `fn EspMut::set_alpha_factor(&mut self, alpha: f32)` | Sets the alpha attenuation factor, clamped to 0..=1. |
| `fn EspMut::set_life(&mut self, life: f32)` | Sets the configured lifetime in ticks, clamped at zero. |
| `fn EspMut::mark_killed(&mut self)` | Marks this effect to be killed cleanly on the next effect tick. |

## `nierbindings::gameext::effects::particlesocketext`

Particle sockets: what holds a running effect.

Source: [particlesocketext.rs](../../../../nams/nierbindings/src/gameext/effects/particlesocketext.rs)

| Item | What it does |
| --- | --- |
| `unsafe fn particle_socket_fade_out<T>(socket: *mut T, length: f32, delay: f32, flag: u32)` | Starts the fade-out of every effect on `socket` and detaches nothing: each effect waits `delay`, then fades over `length`, both counted down once per effect update; with `flag` 0 an effect that sets its own vanish times keeps those and effects marked to ignore fades are skipped. Safety: `socket` must point to a valid, live [`ParticleSocket`] (or a compatible layout starting with one) safe to mutate for the call. |
| `fn ParticleSocket::fade_out(&mut self)` | Starts the fade-out of every effect on this socket with no delay and no fade length, and detaches nothing: an effect that sets its own vanish times fades by those, and effects marked to ignore fades are skipped. |
| `fn ParticleSocket::fade_out_with(&mut self, length: f32, delay: f32, flag: i32)` | Starts the fade-out of every effect on this socket and detaches nothing: each effect waits `delay`, then fades over `length`, both counted down once per effect update; with `flag` 0 an effect that sets its own vanish times keeps those and effects marked to ignore fades are skipped. |
| `fn ParticleSocket::is_active(&self) -> bool` | True when the socket has a controller with at least one effect on its list. |
| `fn ParticleSocket::fade_out_effects(&mut self, duration: f32, delay: f32)` | Starts the fade-out of the effects on this socket: each waits `delay`, then fades over `duration`, both counted down once per effect update; an effect that sets its own vanish times keeps those, and effects marked to ignore fades are skipped. |
| `fn ParticleSocket::destroy_effects(&mut self)` | Immediately kills and unlinks every non-persistent effect attached to this socket. |
| `fn ParticleSocket::destroy_effects_by_tag(&mut self, tag: i32)` | Immediately kills and unlinks non-persistent effects on this socket carrying `tag`. |
| `fn ParticleSocket::has_tagged_effect(&self, tag: i32) -> bool` | Whether this socket has any active effect carrying `tag`. |
| `fn ParticleSocket::fade_out_tagged(&mut self, tag: i32, length: f32, delay: f32)` | Starts fading out effects on this socket carrying `tag` over `length` after `delay`. |
| `fn ParticleSocket::set_color(&mut self, color: cVec4)` | Tints the socket's effects: where they are drawn their colour and alpha are multiplied by `color` (RGBA, 1.0 keeps a channel); does nothing while the socket has no controller. |
| `fn ParticleSocket::controller_mut(&mut self) -> Option<&mut ControllerBase>` | The controller of this socket, once the first emit into it created one. |
| `fn ParticleSocket::destroy_all_effects(&mut self)` | Destroys and unlinks every effect attached to this socket, including persistent effects. |
| `fn ParticleSocket::reset_controller(&mut self)` | Resets this socket's effect controller when one is attached. |
| `fn ParticleSocket::create_controller(&mut self) -> bool` | Allocates and initializes an effect controller for this socket from the controller pool when none exists yet. |
| `fn ParticleSocket::effect_count(&self) -> i32` | Number of active effects currently attached to this socket, or zero without a controller. |
| `fn ParticleSocket::destroy(&mut self)` | Releases this socket's effect controller back to the pool and clears its handle. |
| `fn kill_all_subscreen_effects(_scene: &mut Scene<'_>)` | Immediately kills all active effects owned by the sub-screen effect manager. |
| `fn ControllerBase::destroy(&mut self)` |  |
| `fn ControllerBase::add_to_effect_chain(&mut self, esp: &mut cEspBase)` | Puts `esp` at the head of this controller's effect list under the list's lock and counts it; it is not taken off a list it is already on. |
| `fn ControllerBase::for_each_effect(&mut self, mut f: impl FnMut(&mut cEspBase))` | Runs `f` on every effect on this controller's list, head first, with the list's lock held. |
| `fn cEspBase::vFree(&mut self, mode: u64)` |  |
| `fn cEspBase::vOnDestroy(&mut self)` |  |
| `fn cEspBase::vRender(&mut self)` |  |
| `fn cEspBase::vTick(&mut self)` |  |
| `fn cEspBase::mark_killed(&mut self)` | Leaves this effect to the esp manager to kill: it runs the kill on its next tick and frees the effect afterwards. Unlike `Self::vOnDestroy` it does not race with the frame being drawn. |
| `fn cEspBase::outlives_controller(&self) -> bool` | Whether this effect lives on when its controller is destroyed. |
| `fn cEspBase::ignores_fade(&self) -> bool` | Whether this is an emitter that keeps emitting through a fade. |
