# `nierbindings::gameext::animations`

_Generated from the comments in the source._

## `nierbindings::gameext::animations`

Animation: the clips an actor plays and the tree that blends them.

### `actors.rs`

Playing clips on an actor.

Source: [actors.rs](../../../../nams/nierbindings/src/gameext/animations/actors.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `struct AnimSlotState` | What plays on an animation slot, read in one go. |
| `fn BehaviorAppBase::anim_slot_state(&mut self, slot: AnimSlot) -> Option<AnimSlotState>` | What plays on `slot`; `None` when the slot holds nothing or the actor has no manager. |
| `fn BehaviorAppBase::step_slot(&mut self, slot: AnimSlot, frames: i32)` | Moves the clip or blend node on `slot` by `frames` frames, held between its start and its end. Nothing happens when the slot reports no time. |
| `fn BehaviorAppBase::try_get_anim_manager(&self) -> Option<&AnimationManager>` | The behavior's animation manager; `None` while it has none. |
| `fn BehaviorAppBase::try_get_anim_manager_mut(&mut self) -> Option<&mut AnimationManager>` | The behavior's animation manager for changes; `None` while it has none. |
| `fn BehaviorAppBase::play_animation(&mut self, name: &(impl CStrPtr + ?Sized), slot: Option<AnimSlot>, fade_secs: f32, flags: MotionNodeFlags, weight: f32, start_secs: f32, speed: f32) -> Option<AnimSlot>` | Plays clip `name` on `slot`, or on no slot with `None`, with a blend of `fade_secs`. `start_secs` -1 starts at 0, or at the end when `speed` is negative. Returns where the clip plays: `slot`, or its node handle for `None`; `None` when the clip or the manager is missing or `slot` is a node handle. |
| `fn BehaviorAppBase::play_animation_once(&mut self, name: &(impl CStrPtr + ?Sized), slot: Option<AnimSlot>, fade_secs: f32, flags: MotionNodeFlags, weight: f32, start_secs: f32, speed: f32) -> Option<AnimSlot>` | `Self::play_animation` with `MotionNodeFlags::Once` added to `flags`. |
| `fn BehaviorAppBase::stop_slot(&mut self, slot: AnimSlot, fade_secs: f32)` | Stops the clip or blend node on `slot`, fading it out over `fade_secs`; with 0 it is removed at once. A slot index is free again right away. |
| `fn BehaviorAppBase::make_node_grid_blend(&mut self, name: &(impl CStrPtr + ?Sized), slot: Option<AnimSlot>, fade_secs: f32, flags: MotionNodeFlags, child_capacity: Option<u32>) -> Option<AnimSlot>` | Starts a grid-blend node called `name` on `slot`, or on no slot with `None`, faded in over `fade_secs`. Its clips are added with `Self::add_blend_child` and weighted with `Self::set_blend_point`. `child_capacity` caps the number of clips; with `None` the list grows. Returns where the node sits: `slot`, or its node handle for `None`. |
| `fn BehaviorAppBase::make_node_ring_blend(&mut self, name: &(impl CStrPtr + ?Sized), slot: Option<AnimSlot>, fade_secs: f32, flags: MotionNodeFlags, child_capacity: Option<u32>) -> Option<AnimSlot>` | `Self::make_node_grid_blend` for a ring-blend node. |
| `fn BehaviorAppBase::add_blend_child(&mut self, name: &(impl CStrPtr + ?Sized), parent: AnimSlot, x: i32, y: i32, z: i32, fade_secs: f32, flags: MotionNodeFlags, child_slot: Option<AnimSlot>) -> Option<AnimSlot>` | Adds clip `name` to the blend node on `parent` at grid point `(x, y, z)`. With `child_slot` the clip also takes that slot and the slot comes back; with `None` the clip's node handle comes back. `None` when `parent` holds no blend node or the clip is missing. |
| `fn BehaviorAppBase::set_blend_point(&mut self, slot: AnimSlot, x: f32, y: f32, z: f32) -> bool` | Moves the sample point of the grid- or ring-blend node on `slot` to `(x, y, z)`. Returns `false` when `slot` holds no blend node, or when the manager is missing or its clips are not bound. |
| `fn BehaviorAppBase::slot_time(&mut self, slot: AnimSlot) -> Option<f32>` | The time in seconds of the clip or blend node on `slot`. `None` when `slot` holds none, or when the manager is missing or its clips are not bound. |
| `fn BehaviorAppBase::slot_duration(&mut self, slot: AnimSlot) -> Option<f32>` | The length in seconds of the clip or blend node on `slot`, with the same `None` cases as `Self::slot_time`. |
| `fn BehaviorAppBase::check_anim_done(&mut self, slot: AnimSlot) -> bool` | Whether the clip on `slot` has finished. Also `true` when the actor has no animation manager or samples no clip at all. |
| `fn BehaviorAppBase::set_slot_speed(&mut self, slot: AnimSlot, speed: f32)` | Sets the playback speed of the clip or blend node on `slot` (1.0 is the clip's own rate, 0 pauses it). Only a node directly under the root takes it: a clip inside a blend node runs at its parent's speed. Nothing happens without an animation manager or before its clips are bound. |
| `fn BehaviorAppBase::jump_slot_to(&mut self, slot: AnimSlot, secs: f32)` | Moves the clip or blend node on `slot` to `secs`; the stretch from the old time counts as not played. -1 is the start, or the end for a clip running backwards. Only a node directly under the root moves: a clip inside a blend node follows its parent. |
| `fn BehaviorAppBase::sweep_slot_to(&mut self, slot: AnimSlot, secs: f32)` | `Self::jump_slot_to`, but the stretch from the old time to `secs` counts as played. |
| `fn BehaviorAppBase::bind_anim_source_archives(&mut self, archive_obj: eObj, prefix_obj: eObj)` | Binds `archive_obj`'s animation archive with `prefix_obj`'s motion prefix on this actor's animation manager. |
| `fn BehaviorAppBase::add_motion_pack(&mut self, archive_obj: eObj, prefix_obj: eObj)` | Appends a motion pack pairing `archive_obj`'s archive with `prefix_obj`'s prefix on this actor's animation manager. |
| `fn BehaviorAppBase::load_seq_file(&mut self, name: &CStr, slot: AnimSlot) -> i32` | Loads and attaches the seq file named `name` onto `slot` through this actor's class vtable, returning the seq index or -1. |
| `fn BehaviorAppBase::release_slot_seqs_and_clear_flags(&mut self, slot: AnimSlot)` | Releases sequence files on `slot` and clears this actor's cached sequence flags and argument counts. |
| `fn BehaviorAppBase::tick_anim_with_root_motion(&mut self, anim_speed: f32, xz_move_scale: f32, y_move_scale: f32)` | Advances this actor's clips by one tick with slot 0 at `anim_speed`, and scales the position change they produce by `xz_move_scale` on the ground plane and by `y_move_scale` upwards. |
| `fn Pl0000::tick_anim_with_root_motion(&mut self, anim_speed: f32, xz_move_scale: f32, y_move_scale: f32, turn_scale: f32)` | Advances this player's clips by one tick and applies their root motion: slot 0 runs at `anim_speed`, the position change the clips produce is scaled by `xz_move_scale` on the ground plane and by `y_move_scale` upwards, and the turn by `turn_scale`. A player state handler calls it once per frame; one that does not leaves its clips standing still. It also refreshes the seq flag words of the playing clips. |
| `fn EmBase::tick_anim_with_root_motion(&mut self, anim_speed: f32, xz_move_scale: f32, y_move_scale: f32, turn_scale: f32)` | Advances this enemy's clips by one tick and applies their root motion: slot 0 runs at `anim_speed` when it holds a clip, the turn the clips produce is scaled by `turn_scale`, and the position change by `xz_move_scale` on the ground plane and `y_move_scale` upwards. While `Self::lock_movement_for` runs, `xz_move_scale` counts as 0. The position is only rescaled when `xz_move_scale` is not 1, so with 1 the clips move the enemy unscaled whatever `y_move_scale` is. |
| `fn AnimationManager::slot_state(&mut self, slot: AnimSlot) -> Option<AnimSlotState>` | What plays on `slot`; `None` when the slot holds nothing. |
| `fn AnimationManager::play_animation(&mut self, name: &(impl CStrPtr + ?Sized), slot: Option<AnimSlot>, fade_secs: f32, flags: MotionNodeFlags, weight: f32, start_secs: f32, speed: f32) -> Option<AnimSlot>` | Plays clip `name` on `slot`, or on no slot with `None`, with a blend of `fade_secs`. `start_secs` -1 starts at 0, or at the end when `speed` is negative. Returns where the clip plays: `slot`, or its node handle for `None`; `None` when the clip is missing or `slot` is a node handle. |
| `fn AnimationManager::stop_slot(&mut self, slot: AnimSlot, fade_secs: f32)` | Stops the clip or blend node on `slot`, fading it out over `fade_secs`; with 0 it is removed at once. A slot index is free again right away. |
| `fn AnimationManager::slot_time(&mut self, slot: AnimSlot) -> Option<f32>` | The time in seconds of the clip or blend node on `slot`. `None` when `slot` holds none or the manager's clips are not bound. |
| `fn AnimationManager::slot_duration(&mut self, slot: AnimSlot) -> Option<f32>` | The length in seconds of the clip or blend node on `slot`, with the same `None` cases as `Self::slot_time`. |
| `fn AnimationManager::set_slot_speed(&mut self, slot: AnimSlot, speed: f32)` | Sets the playback speed of the clip or blend node on `slot` (1.0 is the clip's own rate, 0 pauses it). Only a node directly under the root takes it: a clip inside a blend node runs at its parent's speed. Nothing happens before the manager's clips are bound. |
| `fn AnimationManager::set_blend_point(&mut self, slot: AnimSlot, x: f32, y: f32, z: f32) -> bool` | Moves the sample point of the grid- or ring-blend node on `slot` to `(x, y, z)`, returning `false` when unbound or missing. |
| `fn AnimationManager::jump_slot_to(&mut self, slot: AnimSlot, secs: f32)` | Moves the clip or blend node on `slot` to `secs`; the stretch from the old time counts as not played. -1 is the start, or the end for a clip running backwards. Only a node directly under the root moves: a clip inside a blend node follows its parent. |
| `fn AnimationManager::sweep_slot_to(&mut self, slot: AnimSlot, secs: f32)` | `Self::jump_slot_to`, but the stretch from the old time to `secs` counts as played. |
| `fn AnimationManager::step_slot(&mut self, slot: AnimSlot, frames: i32)` | Moves the clip or blend node on `slot` by `frames` frames, held between its start and its end. Nothing happens when the slot reports no time. |
| `fn AnimationManager::root_motion_enabled(&self) -> bool` | Whether a tick moves the actor by the motion of its clips' root bone. |
| `fn AnimationManager::set_root_motion_enabled(&mut self, enabled: bool)` | Lets a tick move the actor by its clips' root motion, or keeps it in place. Some classes switch it themselves: an enemy turns root motion back on when it plays a clip. |
| `fn AnimationManager::is_time_running(&self) -> bool` | Whether a tick moves the clips on in time. |
| `fn AnimationManager::pause_time(&mut self) -> AnimationManagerUpdateFlags` | Stops time for this manager's clips: a tick still poses the bones, but no clip moves on. Returns the clock flags it cleared, to hand to `Self::resume_time`. |
| `fn AnimationManager::resume_time(&mut self, clock: AnimationManagerUpdateFlags)` | Restarts time with the clock flags `Self::pause_time` returned. |
| `fn AnimationManager::is_source_bound(&self) -> bool` | Whether this animation manager has its motion source archives bound. |
| `fn AnimationManager::set_source_bound(&mut self, bound: bool)` | Marks whether this animation manager has its motion source archives bound. |
| `fn AnimationManager::bind_source_archives(&mut self, archive_obj: eObj, prefix_obj: eObj)` | Binds `archive_obj`'s animation archive using the motion prefix of `prefix_obj`. |
| `fn AnimationManager::bind_source_archives_if_needed(&mut self, archive_obj: eObj, prefix_obj: eObj)` | Checks source binding and binds `archive_obj`'s animation archive using `prefix_obj`'s prefix. |
| `fn AnimationManager::add_motion_pack(&mut self, archive_obj: eObj, prefix_obj: eObj) -> bool` | Appends a motion pack pairing `archive_obj`'s archive with `prefix_obj`'s prefix, returning whether a free pack slot existed. |
| `fn AnimationManager::has_node_flag(&mut self, slot: AnimSlot, flag: MotionNodeFlags) -> bool` | Whether the node on `slot` (or this manager for negative flag bits) has any bit of `flag` set. |
| `fn AnimationManager::tick(&mut self)` | Evaluates active animation nodes and updates bone poses for one tick. |
| `fn AnimationManager::slot_speed(&self, slot: AnimSlot) -> Option<f32>` | Playback speed of the node on `slot` (0 when empty), or `None` while clips are not bound. |

### `attacks.rs`

Attack boxes: the hit boxes an attack clip opens.

Source: [attacks.rs](../../../../nams/nierbindings/src/gameext/animations/attacks.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `struct AttackEntry` | One active `<AttackTrack>` entry of the playing mot's `_seq.bxm`: `offset`, `rot` and `size` are relative to bone `parts` (-1 = the model). |
| `fn SeqDataWrapper::attack_entries(&mut self) -> Vec<AttackEntry>` | The attack entries active at the current animation time. |
| `fn SeqDataWrapper::flags_at(&mut self, flag_index: u32) -> u32` | Active sequence flag bitmask for word `flag_index` (`0..2`), or 0 when out of range. |
| `fn SeqDataWrapper::flag_args_at(&mut self, out_args: &mut [i16], arg_index: i32) -> i32` | Copies active sequence flag arguments at `arg_index` (`0..4`, or negative for all 4) into `out_args`, returning the count written. |
| `fn AnimationManager::attack_entries(&mut self) -> Vec<AttackEntry>` | The attack entries of the playing mot's `_seq.bxm` active right now. |
| `enum SeqAttackVolume` | The world space volume an attack entry hits in. |
| `fn cModel::seq_attack_volume(&self, attack: &SeqAttack) -> Option<SeqAttackVolume>` | Where `attack` sits on this model right now: rotated by its `rot` (radians, turned z, y, then x) and moved by its `offset`, both in the space of bone `parts_no`, or of the model when that is -1 or no bone of this model. `None` for a shape other than 0 to 2. |

### `clips.rs`

Clips: the mot files an animation manager plays, and the motion packs it finds them in.

Source: [clips.rs](../../../../nams/nierbindings/src/gameext/animations/clips.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `struct ClipInfo` | A clip one of the motion packs holds. |
| `fn AnimationManager::clips(&self) -> Vec<ClipInfo>` | Every clip in the loaded motion packs, pack by pack in archive order, read from each archive's name table. A name an earlier pack holds as well plays that pack's clip. |
| `fn AnimationManager::find_mot(&mut self, name: &CStr) -> Option<&mut MotHeader>` | The loaded mot called `name` (the file stem, e.g. `c"0000"`), without playing it. |
| `fn AnimationManager::play_mot(&mut self, name: &CStr, slot: Option<AnimSlot>, fade_secs: f32) -> Option<(AnimSlot, f32)>` | Plays mot `name` (the file stem, e.g. `c"0000"`) on `slot`, or on no slot with `None`, faded in over `fade_secs` (0 cuts). Returns where the clip plays, as `play_animation` does, and the clip's length in seconds; `None` when no loaded motion pack has the mot or the manager's clips are not bound. |
| `fn AnimationManager::play_mot_with(&mut self, name: &CStr, slot: Option<AnimSlot>, fade_secs: f32, flags: MotionNodeFlags, weight: f32, start_secs: f32, speed: f32) -> Option<(AnimSlot, f32)>` | Plays mot `name` (the file stem, e.g. `c"0000"`) on `slot`, or on no slot with `None`, faded in over `fade_secs` (0 cuts) with explicit `flags`, `weight`, `start_secs`, and `speed`. Returns where the clip plays and the clip's length in seconds; `None` when no loaded motion pack has the mot or the manager's clips are not bound. |
| `fn AnimationManager::loaded_motion_packs(&self) -> impl Iterator<Item = &MotionPack>` | The motion packs a clip lookup searches, in search order. |
| `fn MotionPack::is_loaded(&self) -> bool` | Whether a clip lookup searches this pack: it names an archive and that archive's dat is loaded. |
| `fn MotionPack::file_names(&self) -> impl Iterator<Item = &str>` | The file names in this pack's archive, in archive order, read from its name table. |
| `fn MotionPack::archive_path(&self) -> String` | The path this pack's archive is loaded under, `<category>\<object>.dat`. |
| `fn MotionPack::archive(&self) -> Option<FileRef>` | This pack's whole archive file, pinned as the file manager holds it; `None` when no loaded file entry is this pack's archive. |
| `fn MotionPack::files(&self) -> impl Iterator<Item = (&str, &[u8])>` | Every file of this pack's archive with its name, in archive order. |
| `fn MotionPack::file(&self, name: &str) -> Option<&[u8]>` | The file `name` of this pack's archive, as the bytes it was loaded with. |
| `fn MotionPack::file_at(&self, data: *const u8) -> Option<(&str, &[u8])>` | The file of this pack's archive whose bytes start at `data`, with its name. |

### `node_tables.rs`

`HandleManage`, the handle table of the motion nodes, and `NodePool`, the budget motion and control nodes are allocated under.

Source: [node_tables.rs](../../../../nams/nierbindings/src/gameext/animations/node_tables.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `fn HandleManage::init(&mut self, heap: &mut cHeapInfo, capacity: u32) -> bool` | Gives the table `capacity` empty entries from `heap`, starts its counters at zero and initialises its lock; false when `heap` has no room, which leaves the table without entries. |
| `fn NodePool::init(&mut self, heap: &mut cHeapInfo, limit: i32)` | Initialises the pool's lock and lets it hand out up to `limit` nodes from `heap`, none of them in use yet. |

### `nodes.rs`

Nodes: the tree an animation manager plays.

Source: [nodes.rs](../../../../nams/nierbindings/src/gameext/animations/nodes.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `enum NodeDowncast` | A node as the class it was created as. |
| `enum NodeDowncastMut` | Mutable `NodeDowncast`. |
| `enum NodeKind` | The class a node was created as. |
| `fn Node::kind(&self) -> NodeKind` | The class this node was created as, told by its vtable. |
| `fn Node::name(&self) -> &str` | The name the node was played or created under; empty when it is not text. |
| `fn Node::destroy(&mut self)` | Removes this node from its tree and frees it. The node must not be used afterwards. |
| `fn Node::downcast(&self) -> NodeDowncast<'_>` | This node as the class it was created as, told by its vtable. |
| `fn Node::downcast_mut(&mut self) -> NodeDowncastMut<'_>` | Mutable `Self::downcast`. |

### `seq_file.rs`

Seq files as values.

Source: [seq_file.rs](../../../../nams/nierbindings/src/gameext/animations/seq_file.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `const MOD_EFFECT_SOURCE` | The `EffDataType` NAMS gives to an effect key that names one of NAMS's own effects; its `EffDataId` is the name's `EffectName::seq_id`. |
| `struct SeqEffect` | An effect key: plays effect `eff_no` of the source `eff_data_type`/`eff_data_id` at `start_time`, on bone `parts_no`. |
| `struct SeqSound` | A sound key: posts the sound event `event_name` at `start_time`, from bone `parts_no`. |
| `struct SeqFlags` | A flag range: between `start_time` and `end_time` the bits of `flags[0]` and `flags[1]` are on in the actor's 2 seq flag words, and `free_args` is readable with them. |
| `struct SeqSpeed` | A speed range: between `start_time` and `end_time` the clip plays at `speed` times its speed. |
| `struct SeqAttack` | An attack box: between `start_time` and `end_time` a hit box of `shape` and `size` sits at `offset`/`rot` on bone `parts_no` and hits with attack `no`, `dir` and `power`. |
| `struct SeqVibration` | A vibration key: shakes the controller for `length` frames from `start_time`, each motor going from its begin force to its end force. |
| `struct SeqMesh` | A mesh key: at `start_time` shows or hides up to 4 meshes, `mesh_act`i`` acting on `mesh_no`i``. |
| `struct SeqFile` | The entries of 1 seq, track by track, in file order. |
| `fn NodeSequenceData::to_seq_file(&self) -> SeqFile` | The entries of this loaded seq as values, in file order. |
| `fn SeqFile::from_bxm(bytes: &[u8]) -> Option<Self>` | Reads a seq file. `None` when `bytes` are no bxm document. A track the file lacks is empty, and a value it lacks or that is no number reads as 0, as the seq loader's text-to-number conversion gives it. |
| `fn SeqFile::to_bxm(&self) -> Vec<u8>` | This seq as a seq file: the bytes `AnimationManager::attach_seq` takes, or what to store as `<clip>_<n>_seq.bxm`. All 7 tracks are written, empty ones too, since a missing track is read from a node that does not exist. Floats are written so they read back as the same values. |

### `seq_writer.rs`

Seq files written back from loaded seqs.

Source: [seq_writer.rs](../../../../nams/nierbindings/src/gameext/animations/seq_writer.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `fn NodeSequenceData::to_bxm(&self) -> Vec<u8>` | This seq as a seq file: the bytes `AnimationManager::attach_seq` takes, or what to save as `<name>_seq.bxm`. All seven tracks are written, empty ones too. Floats are written so the game reads back the same values; start times snap to 1/30720 s again when it loads them. |

### `seqs.rs`

Seqs: the time lines that run with a clip.

Source: [seqs.rs](../../../../nams/nierbindings/src/gameext/animations/seqs.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `fn AnimationManager::seq_node(&self, slot: AnimSlot) -> Option<&NodeSequence>` | The clip on `slot` when it can carry seqs. |
| `fn AnimationManager::seq_node_mut(&mut self, slot: AnimSlot) -> Option<&mut NodeSequence>` | Mutable `Self::seq_node`. |
| `fn AnimationManager::load_seq(&mut self, name: &CStr, slot: AnimSlot) -> Option<u32>` | Attaches the seq file `<name>_seq.bxm` of the loaded motion packs to the clip on `slot`. Returns the seq's position on that clip; `None` when the file is missing, the clip cannot carry seqs or already carries four, all 24 seqs of the manager are in use, the manager's clips are not bound, or the file name does not fit the game's name buffers. |
| `fn AnimationManager::attach_seq(&mut self, bxm: &[u8], name: &CStr, slot: AnimSlot) -> Option<u32>` | `Self::load_seq` from the bytes of a seq file, attached under `name`. The bytes are only read during the call; `None` also when they are no complete bxm file. |
| `fn AnimationManager::release_seqs(&mut self, slot: AnimSlot)` | Frees every seq attached to the clip on `slot`, without playing the keys a seq plays when its clip stops. |
| `fn AnimationManager::seq_file(&self, name: &CStr) -> Option<(usize, &str, &[u8])>` | The seq file attached for `name`, looked up pack by pack in order, each with its own prefix. Returns the pack, the file's name in that pack's archive and its bytes; `None` when no loaded pack holds it or the name overruns the 32-byte file name buffers. |
| `fn NodeSequence::seqs(&self) -> impl Iterator<Item = &MotionSeq>` | The seqs attached to this clip, in the order they were attached. |
| `fn NodeSequence::seqs_mut(&mut self) -> impl Iterator<Item = &mut MotionSeq>` | Mutable `Self::seqs`. |
| `fn MotionSeq::name(&self) -> &CStr` | The name the seq was attached under. |
| `fn NodeSequenceData::effects(&self) -> &[NodeSequenceEffectTrackNode]` | Effect keys. |
| `fn NodeSequenceData::effects_mut(&mut self) -> &mut [NodeSequenceEffectTrackNode]` | Mutable `Self::effects`. |
| `fn NodeSequenceData::sounds(&self) -> &[NodeSequenceSeTrackNodeReal]` | Sound keys. |
| `fn NodeSequenceData::sounds_mut(&mut self) -> &mut [NodeSequenceSeTrackNodeReal]` | Mutable `Self::sounds`. |
| `fn NodeSequenceData::flags(&self) -> &[NodeSequenceFlagTrackNode]` | Flag ranges. |
| `fn NodeSequenceData::flags_mut(&mut self) -> &mut [NodeSequenceFlagTrackNode]` | Mutable `Self::flags`. |
| `fn NodeSequenceData::speeds(&self) -> &[NodeSequenceSpeedTrackNode]` | Playback speed ranges. |
| `fn NodeSequenceData::speeds_mut(&mut self) -> &mut [NodeSequenceSpeedTrackNode]` | Mutable `Self::speeds`. |
| `fn NodeSequenceData::attacks(&self) -> &[AttackSequenceNode]` | Attack hit box ranges. |
| `fn NodeSequenceData::attacks_mut(&mut self) -> &mut [AttackSequenceNode]` | Mutable `Self::attacks`. |
| `fn NodeSequenceData::vibrations(&self) -> &[AnimationSequenceVibNode]` | Controller vibration keys. |
| `fn NodeSequenceData::vibrations_mut(&mut self) -> &mut [AnimationSequenceVibNode]` | Mutable `Self::vibrations`. |
| `fn NodeSequenceData::meshes(&self) -> &[AnimationSequenceMeshNode]` | Mesh show and hide keys. |
| `fn NodeSequenceData::meshes_mut(&mut self) -> &mut [AnimationSequenceMeshNode]` | Mutable `Self::meshes`. |

### `slots.rs`

Slots: the labels callers put on the clips an animation manager plays.

Source: [slots.rs](../../../../nams/nierbindings/src/gameext/animations/slots.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `const ANIM_SLOT_COUNT` | Number of slots of an animation manager. |
| `struct AnimSlot` | One clip or blend node of an animation manager: one of its `ANIM_SLOT_COUNT` slots, or the node handle a play call returns for a node it put in no slot. |
| `fn AnimSlot::all() -> impl Iterator<Item = AnimSlot>` | Every slot, slot 0 first. |
| `const fn AnimSlot::index(index: u32) -> Option<AnimSlot>` | Slot `index`, or `None` when it is not below `ANIM_SLOT_COUNT`. |
| `const fn AnimSlot::from_raw(raw: i32) -> Option<AnimSlot>` | The value a play call returns: a slot, a node handle, or -1 when nothing was played. |
| `const fn AnimSlot::raw(self) -> u32` | The value the game takes as a `slot` argument. |
| `const fn AnimSlot::slot_index(self) -> Option<u32>` | The slot index, or `None` for a node handle. |
| `fn AnimationManager::try_root_node(&self) -> Option<&Node>` | The root of the node tree; `None` before the tree exists. |
| `fn AnimationManager::try_root_node_mut(&mut self) -> Option<&mut Node>` | Mutable `Self::try_root_node`. |
| `fn AnimationManager::node(&self, slot: AnimSlot) -> Option<&Node>` | The node behind `slot`: a slot index reads that slot, a node handle reads the handle table every actor shares and is rejected once its node was freed and the entry reused. |
| `fn AnimationManager::node_mut(&mut self, slot: AnimSlot) -> Option<&mut Node>` | Mutable `Self::node`. |
| `fn AnimationManager::node_ptr(&self, slot: AnimSlot) -> *mut Node` | The address `Self::node` reads, not checked: for a reader that must look at it before treating it as a node. |
| `fn AnimationManager::is_slot_finished(&self, slot: AnimSlot) -> bool` | Whether `slot` has finished playing or has no active motion node. |
| `fn AnimationManagerNodes::is_slot_finished(&self, slot: AnimSlot) -> bool` | Whether `slot` in this animation node table has finished playing or is empty. |

### `weapons.rs`

Weapons playing along with their owner.

Source: [weapons.rs](../../../../nams/nierbindings/src/gameext/animations/weapons.rs) (re-exported from `nierbindings::gameext::animations`)

| Item | What it does |
| --- | --- |
| `fn BehaviorWeapon::is_drawn(&self) -> bool` | Whether the weapon is drawn: following its parent instead of sitting on its owner's mount bone. |
| `fn BehaviorWeapon::stays_drawn(&self) -> bool` | Whether the weapon stays drawn when it is sheathed. |
| `fn BehaviorWeapon::motion_name(&self) -> &str` | The clip the weapon played last. While drawn, it follows its parent only as long as its owner's slot 0 plays a clip of this name. |
| `fn BehaviorWeapon::attach_to_parent(&mut self, parent: &mut Entity, stay_drawn: bool)` | Hangs the weapon on `parent` and draws it. With `stay_drawn` it stays drawn when it is sheathed. |
| `fn BehaviorWeapon::sheathe(&mut self)` | Puts the weapon back on its owner's mount bone and ends its clip. |
| `fn BehaviorWeapon::play_motion(&mut self, name: &CStr, seq_name: &CStr, flags: MotionNodeFlags, fade_secs: f32, start_secs: f32)` | Plays clip `name` on slot 0, faded in over `fade_secs` and starting `start_secs` into it, and attaches seq file `seq_name` to it. Without `MotionNodeFlags::NoSeqFile` the clip's default seq file is attached as well. A clip played with `MotionNodeFlags::Once` sheathes the weapon when it ends. |
| `fn BehaviorWeapon::set_owner(&mut self, owner: &mut Entity, mount_bone: Option<i16>)` | Gives the weapon to `owner`. Sheathed, it sits on the owner's bone with part number `mount_bone`, or on the owner's root with `None`. |
| `fn BehaviorWeapon::play_owner_clip(&mut self, name: &CStr, flags: MotionNodeFlags, fade_secs: f32) -> bool` | Plays clip `name` on slot 0 to go with the owner's clip of the same name, faded in over `fade_secs`, with seq file `<name>_0`. Returns false when the weapon's motion packs hold no clip `name`. |
| `fn BehaviorWeapon::follow_owner_clip(&mut self)` | Keeps slot 0 of a drawn weapon on its owner's slot 0: the same time, the same speed, and speed 0 while the owner's clock stands. Sheathes the weapon once the owner's slot 0 plays a clip other than `Self::motion_name`. Does nothing while the weapon is sheathed or stays drawn. Call it once per frame, after the owner's clips advanced. |
| `fn Pl0000::attach_weapons_to_parents(&mut self, current: bool, paired: bool)` | With `current`, hangs the current weapon on its parent and lets that parent follow this player. With `paired`, does the same for the weapon of the paired slot, but only in the light attack state and when the current combo uses two weapons. Nothing happens while weapon slot 4 is current. |
| `fn Pl0000::stop_weapon_parents_following(&mut self)` | Stops the parent of the current weapon from following this player, and in the light attack state with a two-weapon combo the parent of the paired weapon too. Nothing happens while weapon slot 4 is current. |

## `nierbindings::gameext::animations::exp`

Bone expressions: the `.exp` file of a model.

Source: [exp.rs](../../../../nams/nierbindings/src/gameext/animations/exp.rs)

| Item | What it does |
| --- | --- |
| `struct ExpWord` | One 8-byte word of an expression, as stored. A curve call takes 2 words; the second is kept as stored. |
| `fn ExpWord::bone(part_no: i16, channel: ExpChannel) -> Self` | Reads `channel` of bone `part_no`; -1 reads the model's own transform. |
| `fn ExpWord::constant(value: f32) -> Self` | A constant word holding `value`. |
| `fn ExpWord::operator(operator: ExpOperator) -> Self` | Joins the value so far with the next one. Operators apply strictly left to right. |
| `struct ExpRecord` | One expression of an `.exp` file, as stored. |
| `fn ExpRecord::copy_channel(part_no: i16, channel: ExpChannel, source_part_no: i16, source_channel: ExpChannel) -> Self` | `channel` of bone `part_no` takes `source_channel` of bone `source_part_no`: the form every shipped record has. |
| `struct ExpFile` | An `.exp` file: the expressions, run in this order. |
| `fn ExpFile::parse(bytes: &[u8]) -> Option<Self>` | `None` also when an expression runs past the bytes or never ends. |
| `fn ExpFile::to_bytes(&self) -> Vec<u8>` | The file, laid out like the shipped ones: the records, their expressions in record order, then the curve table. |
| `fn AnimationManager::exp_enabled(&self) -> bool` | Whether this manager runs its bone expressions on the ticks it poses the bones. |
| `fn AnimationManager::set_exp_enabled(&mut self, enabled: bool)` | Lets this manager run its bone expressions, or stops it; the bones keep what they were last given until something else writes them. |

## `nierbindings::gameext::animations::mot`

Motion clip `.mot` header view.

Source: [mot.rs](../../../../nams/nierbindings/src/gameext/animations/mot.rs)

| Item | What it does |
| --- | --- |
| `struct MotView` | Zero-copy read-only view of a `.mot` clip header over borrowed bytes. |
| `const fn MotView::parse(bytes: &'a [u8]) -> Option<Self>` | Validates a `.mot` header in `bytes`; `None` when the magic is wrong or the buffer is truncated. |
| `const fn MotView::bytes(&self) -> &'a [u8]` | Underlying borrowed `.mot` bytes. |
| `const fn MotView::version(&self) -> u32` | Header format version. |
| `const fn MotView::flags(&self) -> u16` | Clip header flags. |
| `const fn MotView::frame_count(&self) -> u16` | Number of animation frames in the clip. |
| `const fn MotView::records_offset(&self) -> u32` | Byte offset of the track record table. |
| `const fn MotView::record_count(&self) -> u32` | Number of track records in the clip. |
| `const fn MotView::name(&self) -> &'a str` | Borrowed ASCII clip name stored in the header. |

## `nierbindings::gameext::animations::sop`

Bone constraints: the `.sop` file of a model.

Source: [sop.rs](../../../../nams/nierbindings/src/gameext/animations/sop.rs)

| Item | What it does |
| --- | --- |
| `struct SopBone` | A bone a constraint names, by part number. A negative part number names no bone, and the record then does nothing. |
| `struct SopValue` | A named value of a constraint, as stored. Only values of type 1 are read, as floats; a constraint reads any other value, and a missing one, as 0. |
| `fn SopValue::float(name: SopName, value: f32) -> Self` | A float value, the only type a constraint reads. |
| `fn SopValue::as_float(&self) -> Option<f32>` | The value when it is a float. |
| `enum SopConstraint` | The values of a constraint by kind, as its kind reads them. Angles are in degrees. A rate of 0 gives the output none of the input's turn, 1 all of it. |
| `fn SopConstraint::kind(&self) -> SopName` | The record kind of this constraint. |
| `fn SopConstraint::values(&self) -> Vec<SopValue>` | The named values, in the order the shipped records hold them. |
| `struct SopRecord` | One constraint of a `.sop` file, as stored. |
| `fn SopRecord::new(constraint: SopConstraint, output_part_no: i32, input_part_no: i32) -> Self` | A record laid out like the shipped ones: the output bone, the input bone, the unnamed value every shipped record starts with, then the values of `constraint`. |
| `fn SopRecord::output(&self) -> Option<i32>` | The part number of the bone the constraint writes: the first output named `OutputObject`. |
| `fn SopRecord::input(&self) -> Option<i32>` | The part number of the bone the constraint reads: the first input named `InputObject`. |
| `fn SopRecord::value(&self, name: SopName) -> f32` | The value `name` as a constraint reads it: the first value of that name when it is a float, else 0. |
| `fn SopRecord::constraint(&self) -> Option<SopConstraint>` | The constraint this record runs; `None` for a kind no constraint runs for. |
| `struct SopFile` | A `.sop` file: the constraints, run in this order. |
| `fn SopFile::parse(bytes: &[u8]) -> Option<Self>` | Reads a `.sop` file, each record found through the offset table after the header; `None` when the magic is wrong or a read runs past the end, and the version is taken as it is. |
| `fn SopFile::to_bytes(&self) -> Vec<u8>` | The file, laid out like the shipped ones: the records in order, one after the other. |
| `fn AnimationManager::sop_enabled(&self) -> bool` | Whether this manager runs its bone constraints on the ticks it poses the bones. |
| `fn AnimationManager::set_sop_enabled(&mut self, enabled: bool)` | Lets this manager run its bone constraints, or stops it; the bones keep what they were last given until something else writes them. |
| `fn AnimationManager::sop_bytes(&self) -> Option<&[u8]>` | The bone constraint file this manager runs, inside the object's loaded archive; `None` when the archive has none. The bytes end with the last record. |
| `fn AnimationManager::sop_file(&self) -> Option<SopFile>` | `Self::sop_bytes` as a file. |
