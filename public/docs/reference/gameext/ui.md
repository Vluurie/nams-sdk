# `nierbindings::gameext::ui`

_Generated from the comments in the source._

## `nierbindings::gameext::ui::animation`

UI animations.

Source: [animation.rs](../../../../nams/nierbindings/src/gameext/ui/animation.rs)

| Item | What it does |
| --- | --- |
| `const ANIM_SHOW` | Animation the base show/hide machine plays when the show request is raised. |
| `const ANIM_HIDE` | Animation the base show/hide machine plays when the show request is cleared. |
| `fn UiRef::animation_count(&self) -> usize` | The number of animation slots of the UI's controller, 0 until it is parsed. |
| `fn UiRef::anim_state(&self) -> UIAnimState` | Where the UI is in its show/hide sequence. |
| `fn UiRef::appearance_state(&self) -> i32` | The class-private sub-state the engine's UIs step through their inner sequences with. |
| `fn UiRef::show_requested(&self) -> bool` | Whether the show request is raised. |
| `fn UiMut::set_anim_state(&mut self, state: UIAnimState)` | Puts the UI into `state` of its show/hide sequence without playing the animation that leads there. |
| `fn UiMut::set_appearance_state(&mut self, state: i32)` |  |
| `fn UiMut::set_enabled(&mut self, enabled: bool)` | Whether the UI renders; the show/hide machine clears it once hidden. |
| `fn UiMut::step_show_hide(&mut self) -> bool` | One step of the show/hide machine every engine UI runs in its tick: the show request starts `ANIM_SHOW` and enables the UI, clearing it starts `ANIM_HIDE` and disables the UI once that is done. Returns whether the UI is alive, so content work belongs behind a `true`. |
| `fn UiMut::has_animation(&mut self, anim_index: i32) -> bool` | Whether the UI's controller has an animation slot with index `anim_index`; `false` until it is parsed. |
| `fn UiMut::is_animation_done(&mut self, anim_index: i32) -> bool` | Whether slot `anim_index` and every part it moves are paused, which a play that does not loop reaches at the window end; `true` when the controller is not parsed or has no such slot. |
| `fn UiMut::play_animation(&mut self, anim_index: i32, flags: UIAnimTriggerFlags, time: f32)` | Starts slot `anim_index` on the parts it moves: their clocks take its window and start at `time` seconds with `EXPLICIT_TIME`, at the window end with `START_FROM_END`, else at its start, loop with `FORCE_LOOP` or when the slot loops, and stay paused with `PAUSED`; nothing until the controller is parsed or without such a slot. |
| `fn UiMut::play_animation_from_start(&mut self, anim_index: i32)` | Starts slot `anim_index` with its parts' clocks running from the window start, looping when the slot loops; nothing until the controller is parsed or without such a slot. |
| `fn UiMut::play_animation_looped(&mut self, anim_index: i32)` | Plays `anim_index` so it wraps to its start at its end, whether its slot loops or not. |
| `fn UiMut::play_animation_from_end(&mut self, anim_index: i32)` | Starts slot `anim_index` with its parts' clocks at the window end, so a slot that does not loop pauses there on the next tick; nothing until the controller is parsed or without such a slot. |
| `fn UiMut::play_animation_paused(&mut self, anim_index: i32, time: f32)` | Holds `anim_index` at `time` seconds. |
| `struct PartClock` | A part's clock, readable: the window of the slot that last started the part and the time in it the part's keyed values are sampled at, in seconds. |
| `fn PartClock::time(&self) -> f32` | The clock in seconds, the time the part's keyed values are sampled at. |
| `fn PartClock::start(&self) -> f32` | The window start in seconds, where a looping clock wraps to. |
| `fn PartClock::end(&self) -> f32` | The window end in seconds, where a clock that does not loop pauses. |
| `fn PartClock::slot(&self) -> u8` | The animation index of the slot that last started the part. |
| `fn PartClock::is_paused(&self) -> bool` | Whether the clock stands still; a part's clock stands at 0 until a slot starts it. |
| `fn PartClock::is_looped(&self) -> bool` | Whether the clock wraps to the window start at its end instead of pausing there. |
| `struct PartClockMut` | A part's clock, writable. |
| `fn PartClockMut::as_ref(&self) -> PartClock<'_>` | A read view of the clock that cannot outlive this write view. |
| `fn PartClockMut::set_time(&mut self, time: f32)` | Moves the clock to `time` seconds; the next tick samples the part there. |
| `fn PartClockMut::set_paused(&mut self, paused: bool)` | Stops the clock, or lets it run on from where it stands. |
| `fn PartRef::clock(&self) -> PartClock<'_>` | The part's animation clock: its time and the window of the slot that last started it. |
| `fn PartMut::clock_mut(&mut self) -> PartClockMut<'_>` | The part's animation clock, writable. |
| `fn PartMut::play_embedded_animation_from_start(&mut self, anim_index: i32) -> bool` | Plays `anim_index` from the start on the controller a container part links. |
| `fn PartMut::play_embedded_animation_looped(&mut self, anim_index: i32) -> bool` | Plays `anim_index` so it wraps to its start at its end, whether its slot loops or not, on the controller a container part links. |
| `fn PartMut::play_embedded_animation_paused(&mut self, anim_index: i32, time: f32) -> bool` | Holds `anim_index` at `time` seconds on the controller a container part links. |
| `fn cUICtrl::play_animation(&mut self, anim_index: i32, flags: UIAnimTriggerFlags, time: f32)` | Moves the parts of slot `anim_index` into its window. `time` is the clock in seconds they start at with `UIAnimTriggerFlags::EXPLICIT_TIME` and is ignored otherwise. |
| `fn cUICtrl::play_animation_from_start(&mut self, anim_index: i32)` | Play animation from the start |
| `fn cUICtrl::play_animation_looped(&mut self, anim_index: i32)` | Plays `anim_index` so it wraps to its start at its end, whether its slot loops or not. |
| `fn cUICtrl::play_animation_paused(&mut self, anim_index: i32, time: f32)` | Holds `anim_index` at `time` seconds. |
| `fn cUICtrl::play_animation_from_end(&mut self, anim_index: i32)` | Play animation from the end |
| `fn cUICtrl::has_animation(&mut self, anim_index: i32) -> bool` | Check if an animation exists at the given index |
| `fn cUICtrl::is_not_ready(&mut self) -> bool` | Whether this controller is not yet ready (still loading/initializing). |
| `fn cUICtrl::is_ready(&mut self) -> bool` | Whether this controller is ready to receive animation/input. |
| `fn cUICtrl::play_animation_if_ready(&mut self, anim_index: i32)` | Play `anim_index` only if the controller is ready and has that animation. |
| `fn cUICtrl::is_animation_done(&mut self, anim_index: i32) -> bool` | Check if animation has finished playing |
| `fn cUICtrl::set_sort_layer_recursive(&mut self, sort_layer: u8)` | Set sort layer for this UI and all children recursively |
| `fn cUICtrl::set_child_enabled(&mut self, child_index: u32, enabled: bool)` | Enable or disable a child part by its index |
| `fn cUICtrlImpl::play_animation(&mut self, anim_index: i32, flags: UIAnimTriggerFlags, time: f32)` | Starts slot `anim_index` on the parts it moves, with `flags` and `time` as in `UiMut::play_animation`; nothing without such a slot, and whether the controller is parsed is not checked. |
| `fn cUICtrlImpl::play_animation_from_start(&mut self, anim_index: i32)` | Starts slot `anim_index` with its parts' clocks running from the window start, looping when the slot loops; nothing without such a slot. |
| `fn cUICtrlImpl::play_animation_paused(&mut self, anim_index: i32, time: f32)` | Holds `anim_index` at `time` seconds. |
| `fn cUICtrlImpl::get_animation_count(&self) -> usize` | How many animation slots the controller built from its file. |
| `fn cUICtrlImpl::get_animation(&self, index: usize) -> Option<&cAnimation>` | The animation slot at position `index`, `None` past the last; a slot is played by the index it carries, which need not be its position. |
| `fn cUICtrlImpl::get_animation_mut(&mut self, index: usize) -> Option<&mut cAnimation>` | The animation slot at position `index`, writable, `None` past the last; a slot is played by the index it carries, which need not be its position. |
| `fn cAnimationBase::current_time(&self) -> f32` | The clock in seconds. |
| `fn cAnimationBase::set_current_time(&mut self, time: f32)` | Moves the clock to `time` seconds. |
| `fn cAnimationBase::start_time(&self) -> f32` | The window start in seconds. |
| `fn cAnimationBase::end_time(&self) -> f32` | The window end in seconds. |
| `fn cAnimationBase::anim_index(&self) -> u8` | The index of the slot that last started this clock; for a slot's own clock, the slot's index. |
| `fn cAnimationBase::is_paused(&self) -> bool` | Whether the clock stands still. |
| `fn cAnimationBase::is_looped(&self) -> bool` | Whether the clock wraps to the window start at its end instead of pausing there. |
| `fn cAnimationBase::set_paused(&mut self, paused: bool)` | Stops the clock, or lets it run on from where it stands. |
| `fn cAnimationBase::set_looped(&mut self, looped: bool)` | Makes the clock wrap to the window start at its end, or pause there. |
| `fn cAnimationBase::state_flags(&self) -> UIAnimStateFlags` | The clock's state flags, which hold its paused and looped bits. |
| `fn combine_anim_flags(flags: &[UIAnimTriggerFlags]) -> UIAnimTriggerFlags` | All of `flags` combined with `\|`, `NONE` for an empty slice. |
| `fn play_core_menu_tabs_animation(anim_index: i32)` | Plays `anim_index` on each of the 7 tab controllers of the core menu item background. |

## `nierbindings::gameext::ui::archive_reads`

UI archive reads.

Source: [archive_reads.rs](../../../../nams/nierbindings/src/gameext/ui/archive_reads.rs)

| Item | What it does |
| --- | --- |
| `enum ReadError` | Why an archive did not join a read request. |
| `struct ListedArchive` | An archive the last read request lists, with the heaps it goes into. |
| `fn ListedArchive::name(&self) -> &str` | The archive's name as the UI resource registry names it, the name `ReadRequest::load` takes. |
| `struct UiArchiveReads` | The UI archive reads, reached through the scene token, the only one that builds requests. |
| `fn UiArchiveReads::of(_scene: &'t mut Scene<'_>) -> Self` | The UI archive reads, usable for as long as the scene token stays borrowed. |
| `fn UiArchiveReads::idle(&self) -> bool` | Whether no request is being built, synced or loaded. |
| `fn UiArchiveReads::listed(&self) -> Vec<ListedArchive>` | The archives the last request lists, in request order. One whose files no mounted source carries is listed too; its reader finds nothing and stays empty. |
| `fn UiArchiveReads::begin(self) -> Option<ReadRequest<'t>>` | Starts a request for the platform and locale of the last one, so archives listed again keep their readers; `None` while another request is in flight. |
| `fn UiArchiveReads::building(self) -> Option<ReadRequest<'t>>` | The request the engine is building, between its begin and its commit; the engine commits it. |
| `struct ReadRequest` | A read request being built. One begun through `UiArchiveReads::begin` is committed when it is dropped; the engine's own is left to the engine. |
| `fn ReadRequest::keep(&mut self, archive: &ListedArchive) -> Result<(), ReadError>` | Lists `archive` again with the heaps it goes into, so it keeps its reader while it keeps its place. |
| `fn ReadRequest::load(&mut self, name: &str) -> Result<(), ReadError>` | Lists the UI archive named `name`, read into the UI heaps. |
| `fn ReadRequest::commit(self) {} fn queue(&mut self, name: &str, heaps: Heaps) -> Result<(), ReadError>` | Commits a request begun here; the next UI ticks sync and load its readers. |

## `nierbindings::gameext::ui::atlas`

UI texture atlases.

Source: [atlas.rs](../../../../nams/nierbindings/src/gameext/ui/atlas.rs)

| Item | What it does |
| --- | --- |
| `enum AtlasError` |  |
| `struct Atlas` | A registered atlas, valid while the scene borrow it came from lasts. |
| `fn Atlas::container(&self) -> &'a cTextureContainer` | The texture container record behind the atlas, valid as long as the scene borrow lasts. |
| `fn Atlas::name_crc(&self) -> crc` | The key hash of the UI archive name the atlas was registered under. |
| `fn Atlas::is_archive(&self, name: &str) -> bool` | Whether the atlas was registered for the UI archive `name`; registering matches archives by the same case-insensitive key hash. |
| `fn Atlas::sprite_table(&self) -> Result<SpriteTable, AtlasError>` | The atlas's `.uvd`, read where it was loaded and bounded by the loaded archive file it lies in; empty when the archive has none. |
| `fn atlases<'a>(scene: &'a Scene<'_>) -> impl FusedIterator<Item = Atlas<'a>> + 'a` | The loaded atlases, first registered first: the order image and nine-grid layers search them. |
| `fn find_atlas<'a>(scene: &'a Scene<'_>, name: &str) -> Option<Atlas<'a>>` | The atlas registered for the UI archive `name`; registering finds an archive's atlas the same way. |
| `fn find_sprite(_scene: &Scene<'_>, texture_hash: u32, sprite_id: u32) -> Option<SpriteRect>` | Sprite `sprite_id` on atlas texture `texture_hash`, from the first atlas that holds it: the rectangle image and nine-grid layers take. |

## `nierbindings::gameext::ui::bounds`

Source: [bounds.rs](../../../../nams/nierbindings/src/gameext/ui/bounds.rs)

| Item | What it does |
| --- | --- |
| `struct UIBounds` |  |
| `fn UIBounds::new(min_x: f32, max_x: f32, min_y: f32, max_y: f32) -> Self` | A rectangle spanning `min_x..=max_x` and `min_y..=max_y`. |
| `fn UIBounds::from_pos_size(x: f32, y: f32, width: f32, height: f32) -> Self` | A rectangle with its smaller corner at (`x`, `y`), `width` wide and `height` high. |
| `fn UIBounds::width(&self) -> f32` | `max_x - min_x`, negative when the x edges are swapped. |
| `fn UIBounds::height(&self) -> f32` | `max_y - min_y`, negative when the y edges are swapped. |
| `fn UIBounds::center(&self) -> (f32, f32)` | The point halfway between the edges. |
| `fn UIBounds::contains(&self, x: f32, y: f32) -> bool` | Whether (`x`, `y`) lies inside the rectangle or on its edge. |
| `fn UIBounds::intersects(&self, other: &UIBounds) -> bool` | Whether the two rectangles overlap or touch. |
| `fn UIBounds::union(&self, other: &UIBounds) -> UIBounds` | The smallest rectangle holding both rectangles. |
| `fn UIBounds::expand(&self, margin: f32) -> UIBounds` | The rectangle grown by `margin` on every side; a negative margin shrinks it. |
| `fn UIBounds::is_valid(&self) -> bool` | Whether the rectangle has a positive width and height. |
| `fn UIBounds::from_game_rect(rect: &cUIRect) -> Self` | The rectangle of a UI rect: its left and right edges as the x range, its top and bottom edges as `min_y` and `max_y`. |
| `fn PartRef::bounds(&self) -> UIBounds` | The part's rect in UI space, which is as many pixels as the render resolution: its layer's extent at its world position, grown by its children's. |
| `fn cUIParts::get_bounding_rect(&mut self) -> UIBounds` | The part's rect in UI space as the last transform update placed it: its layer's extent at its world position, grown by every child's rect, hidden ones included, and a container's by the root parts of the parsed controller it links; a mask part's covers its own extent only. |
| `fn cUIParts::get_bounding_rect_raw(&mut self) -> cUIRect` | The rect of `Self::get_bounding_rect` as a UI rect. |
| `fn cUIParts::hit_test(&mut self, x: f32, y: f32) -> bool` | Whether (`x`, `y`) in UI space lies inside or on the rect of `Self::get_bounding_rect`. |
| `fn cUIParts::get_display_size(&mut self) -> Option<(f32, f32)>` | The width and height an image part draws at: the screen size in fullscreen render mode, the source size less the crop when it crops a loaded texture, else its layer's size; `None` for other parts. |
| `fn cUICtrlImpl::get_combined_bounds(&mut self) -> UIBounds` | The union of `cUIParts::get_bounding_rect` over the parts whose own visible flag is set and whose rect has a positive size; all zero when there are none or before the parse. |
| `fn cUICtrlImpl::pick_part_at_mut(&mut self, x: f32, y: f32) -> Option<&mut cUIParts>` | The highest-index part whose own visible flag is set and whose rect holds (`x`, `y`) in UI space; `None` when none does or before the parse. |
| `fn cUICtrlImpl::get_parts_at_mut(&mut self, x: f32, y: f32) -> Vec<&mut cUIParts>` | Every part, in index order, whose own visible flag is set and whose rect holds (`x`, `y`) in UI space; empty before the parse. |

## `nierbindings::gameext::ui::core`

Core UI types: layer types, the part and controller helpers behind the views, the UI lists and the token-gated UI manager functions.

Source: [core.rs](../../../../nams/nierbindings/src/gameext/ui/core.rs)

| Item | What it does |
| --- | --- |
| `enum NoiseLevel` | Strength of the screen noise filter. |
| `enum DieFilterLevel` | Strength of the player death filter. |
| `fn set_ui_noise_filter(_scene: &mut Scene<'_>, level: NoiseLevel)` | Sets the screen noise filter. |
| `fn clear_ui_noise_filter(_scene: &mut Scene<'_>)` | Clears the screen filter level, which `set_ui_noise_filter`, `Max` included, and `set_2b_die_filter` share, and stops the noise sound of the current level. |
| `fn set_2b_die_filter(_scene: &mut Scene<'_>, level: DieFilterLevel)` | Sets the player death filter. |
| `fn clear_2b_die_filter(_scene: &mut Scene<'_>)` | Clears the same screen filter level as `clear_ui_noise_filter`, without stopping the noise sound. |
| `fn get_current_language_suffix() -> &'static str` | The suffix of localised files and texts for the current language: none for Japanese, `_us` for US and GB, `_de`, `_fr`, `_es`, `_it`, `_cn`, `_tw`, `_kr`. The language index is set once when the UI system is initialised. |
| `fn ui_file_suffixes() -> Vec<&'static str>` | The suffixes a UI archive `ui/ui_<name><suffix>.dat` of the current language is looked up with, in the order the UI file reader tries them: the language's own, then `_us` for the European languages, then the Japanese base. |
| `fn text_language_suffixes() -> Vec<&'static str>` | The language suffixes added texts are taken from: the current language's, then `_us` for Chinese and Korean when a text is missing in their own language. |
| `trait UIGroupMaskExt` | Masks of several UI groups at once. |
| `fn ui_resource_name(ui_id: u32) -> Option<String>` | The name the resource registry holds for `ui_id`, the stem of its archive and UID files; `None` for an id it does not list. |
| `fn ui_resource_index(name: &str) -> Option<u32>` | The id the resource registry holds for the UI archive `name`; `None` for a name it does not list. |
| `enum LayerType` | The kind of layer a part draws, from the four-character tag in the part. |
| `fn LayerType::as_str(&self) -> &'static str` | The three-character tag of the type, such as `LOC` or `9GD`; `???` for `Unknown`. |
| `fn LayerType::from_type_name(name: &[c_char; 4]) -> Self` | The layer type a part's tag names, such as `LOC\0` or `IMG\0`. |
| `unsafe trait UILayerDowncast` | A layer struct and the tag a part carries when its layer is one. Safety: `LAYER_TYPE` must be the tag of parts whose `layer` really points at a `Self`. |
| `fn cUIParts::layer_as_mut<T: UILayerDowncast>(&mut self) -> Option<&mut T>` | The part's layer as `T`, writable, when the part's tag names `T`; `None` otherwise or when the part has no layer. |
| `fn cUIParts::set_custom_texture_uv(&mut self, texture: &mut cTexture, mut uv_min: [f32; 2], mut uv_max: [f32; 2]) -> bool` | Binds a custom texture and normalized UV rectangle onto an image or nine-grid part. |
| `fn cUIParts::clear_custom_texture(&mut self) -> bool` | Detaches any custom texture bound to an image or nine-grid part. |
| `fn cUIParts::uses_texture(&self, texture: *const cTexture) -> bool` | Whether an image or nine-grid part currently points at `texture`. |
| `fn cUIParts::get_linked_impl_mut(&mut self) -> Option<&mut cUICtrlImpl>` | The controller a container part links, parsed or not, writable; `None` for other parts or when it links none. |
| `fn cUICtrlImpl::is_setup_done(&self) -> bool` | Whether the controller has parsed its layout. |
| `fn cUICtrlImpl::parts(&self) -> &[cUIParts]` | The parts of a parsed controller; empty before the parse. |
| `fn cUICtrlImpl::uid_headers(&self, out: &mut Vec<*const UIDHeader>)` | Adds the UID file every part of the controller was parsed from, and those of the controllers its container parts link, however deep; null for a part not parsed from one. |
| `fn cUICtrlImpl::get_part_mut(&mut self, index: usize) -> Option<&mut cUIParts>` | The part at `index`, writable; `None` past the last part or before the parse. |
| `fn cUICtrlImpl::find_part_by_layer_id_mut(&mut self, layer_id: u32) -> Option<&mut cUIParts>` | The first part carrying `layer_id`, writable; `layer_id` 0 finds the first part without an id, and `None` comes when no part carries it or before the parse. |
| `fn cUICtrlImpl::child_ctrl_impl(&mut self, layer_id: u32) -> Option<&mut cUICtrlImpl>` | The parsed controller of the container part at `layer_id`. |
| `unsafe fn cUIWork::destroy_raw(work: NonNull<cUIWork>)` | Marks a UI done, or starts its cleanup when it is loading or active; the tick frees it afterwards. Safety: `work` must be a live UI in the current list. |
| `fn cUIWorkBase::get_ctrl_impl(&self) -> Option<&cUICtrlImpl>` | The UI's controller, parsed or not; `None` while it has none. |
| `fn UIAppWorkBase::handle(&self) -> UIHandle` | A handle naming this UI across frames. |
| `fn UIWorkList::entries(&self) -> &[*mut UIAppWorkBase]` | The entries while the list is allocated and its count fits its capacity. |
| `fn UIWorkList::works(&self) -> impl Iterator<Item = &UIAppWorkBase>` | The UIs in list order, null entries skipped. |
| `unsafe fn UIWorkList::push(&mut self, work: *mut UIAppWorkBase) -> bool` | Appends `work`; `false` when the list is full or not allocated. Safety: The list's mutex must be held, and `work` must be a UI the UI heap owns, in no list yet, alive until the tick frees it or it is removed again. |
| `fn UIWorkList::remove(&mut self, work: *mut UIAppWorkBase)` | Removes `work` when it is in the list and shifts the rest down; the UI is not freed. |
| `fn UICtrlImplList::entries(&self) -> &[*mut cUICtrlImpl]` | The entries while the pool is allocated and its count fits its capacity. |
| `fn UICtrlImplList::ctrls(&self) -> impl Iterator<Item = &cUICtrlImpl>` | The pooled controllers in pool order, null entries skipped: every UI's own controller; the controllers of embedded UIs hang off their container parts instead. |
| `struct WorkListMut` | A UI list under its mutex, for the tick and for spawning. |
| `fn WorkListMut::len(&self) -> usize` | The number of entries, null ones included; 0 while the list is not allocated or its count exceeds its capacity. |
| `fn WorkListMut::is_empty(&self) -> bool` | Whether the list has no entries, as `Self::len` counts them. |
| `fn WorkListMut::entries(&self) -> &[*mut UIAppWorkBase]` | The entries in list order, null ones included; empty while the list is not allocated or its count exceeds its capacity. |
| `fn WorkListMut::pop_front(&mut self) -> Option<*mut UIAppWorkBase>` | Takes the oldest entry; the UI is not freed. |
| `fn WorkListMut::remove(&mut self, work: *mut UIAppWorkBase)` | Removes `work` when it is in the list; the UI is not freed. |
| `unsafe fn WorkListMut::push(&mut self, work: *mut UIAppWorkBase) -> bool` | Appends `work`; `false` when the list is full or not allocated. Safety: `work` must be a UI the UI heap owns, in no list yet, alive until the tick frees it or it is removed again. |
| `struct ReaderMut` | A reader of the current read request, writable while the `Scene` token is borrowed exclusively. |
| `fn ReaderMut::name(&self) -> String` | The name of the reader's archive, such as `title`. |
| `fn ReaderMut::platform(&self) -> UIReadPlatform` | The platform the reader reads for. |
| `fn ReaderMut::locale(&self) -> i32` | The locale the reader reads for. |
| `fn ReaderMut::load(&mut self) -> bool` | Loads the reader's files; `false` when they are not ready yet. |
| `fn ReaderMut::register_entry(&mut self) -> bool` | Registers the reader's UI entry under its name; `false` when no entry was made. |
| `fn ReaderMut::is_registered(&mut self) -> bool` | Whether the reader's UI entry is marked registered; the UI tick does not register a marked one again after loading the reader. |
| `fn ReaderMut::mark_registered(&mut self)` | Marks the reader's UI entry registered, so the UI tick does not register it again. |
| `fn ReaderMut::load_texture_atlas(&mut self)` | Registers the texture atlas of the reader's archive, its `<name>.wta`, `<name>.wtp` and `<name>.uvd`; does nothing once it is registered. |
| `fn ReaderMut::load_message_data(&mut self)` | Registers the message controller of the reader's archive from its `mess<name>.mcd`, `mess<name>.wta` and `mess<name>.wtp`; does nothing once it is registered. |
| `fn active_uis(ui: &impl CanTouchUi) -> Vec<UIHandle>` | Handles of the active UIs in list order, taken under the list mutex. |
| `fn find_ui(ui: &impl CanTouchUi, ui_id: u32) -> Option<UIHandle>` | The active UI with `ui_id`. |
| `fn active_fingerprint(ui: &impl CanTouchUi) -> u64` | Change detector for the active set: identity, id, part index and part count of every active UI in list order, read in one pass. Equal values mean the set most likely has not changed. |
| `fn destroy(scene: &mut Scene<'_>, ui: UIHandle) -> bool` | Marks the UI done, or starts its cleanup when it is loading or active; the tick frees it afterwards. `false` when the UI is gone. |
| `fn UiRef::part_by_layer_id(&self, layer_id: u32) -> Option<PartRef<'t>>` | The part of the UI's controller carrying `layer_id`. |
| `fn UiMut::part_by_layer_id_mut(&mut self, layer_id: u32) -> Option<PartMut<'_>>` | The part of the UI's controller carrying `layer_id`, writable. |
| `fn UiMut::set_root_translation(&mut self, x: f32, y: f32) -> bool` | Moves the root part in virtual UI space; `false` until the controller is parsed. |
| `fn UiMut::set_show_request(&mut self, on: bool)` | Raises or clears the show request the UI state machines key on. |
| `fn UiMut::set_visibility_flag(&mut self, flag: VisibilityFlags, on: bool)` | Sets or clears every bit of `flag` in the UI's visibility flags. |
| `fn UiMut::link_embedded_ctrl(&mut self, layer_id: u32, child: &mut cUICtrl)` | Links the controller of the container part at `layer_id` into `child`, the controller of a work embedded in this UI. |
| `fn UiMut::request_cleanup(&mut self)` | Marks the UI done, or starts its cleanup when it is loading or active; the tick frees it afterwards. |
| `fn PartRef::embedded_part_by_layer_id(&self, layer_id: u32) -> Option<PartRef<'t>>` | The part carrying `layer_id` in the controller a container part links. |
| `fn PartMut::embedded_part_by_layer_id_mut(&mut self, layer_id: u32) -> Option<PartMut<'_>>` | The part carrying `layer_id` in the controller a container part links, writable. |
| `fn ui_delta_time(_ui: &impl CanTouchUi) -> f32` | The time step the controllers advanced by this tick: the frame time scaled by the current speed factor, set at the top of every UI tick. |
| `fn manager_initialized(_ui: &impl CanTouchUi) -> bool` | The UI manager counts its initialisations and is up while the count is positive. |
| `fn with_current_list<R>(_ui: &impl CanTouchUi, f: impl FnOnce(&UIWorkList) -> R) -> R` | Runs `f` on the live UIs under their mutex. |
| `fn with_current_list_mut<R>(_scene: &mut Scene<'_>, f: impl FnOnce(WorkListMut<'_>) -> R) -> R` | Runs `f` on the live UIs under their mutex, for the tick that moves and frees them. |
| `fn with_pending_list<R>(_ui: &impl CanTouchUi, f: impl FnOnce(&UIWorkList) -> R) -> R` | Runs `f` on the UIs parked for the next tick under their mutex. |
| `fn with_pending_list_mut<R>(_scene: &mut Scene<'_>, f: impl FnOnce(WorkListMut<'_>) -> R) -> R` | Runs `f` on the UIs parked for the next tick under their mutex, for spawning and the tick. |
| `fn with_ctrl_impl_pool<R>(_ui: &impl CanTouchUi, f: impl FnOnce(&UICtrlImplList) -> R) -> R` | Runs `f` on the controller pool under its mutex. |
| `fn free_completed_works(_scene: &mut Scene<'_>)` | Frees every live UI that has reached its done state. |
| `fn destroy_all_works(_scene: &mut Scene<'_>)` | Starts the cleanup of every live UI and frees the ones already done. |
| `fn free_released_ctrl_impls(_scene: &mut Scene<'_>)` | Frees every controller that has been released. |
| `fn active_readers<'t>(_scene: &'t mut Scene<'_>) -> impl Iterator<Item = ReaderMut<'t>>` | The readers of the current read request, in request order. |
| `fn read_request_begin(_scene: &mut Scene<'_>, platform: UIReadPlatform, locale: i32) -> bool` | Starts a read of the UI files for `platform` and `locale`. |
| `fn read_request_commit(_scene: &mut Scene<'_>)` | Hands the request begun with `read_request_begin` to the UI tick, which syncs its readers and then loads them; does nothing unless a request is being built. |
| `fn read_request_is_pending(_ui: &impl CanTouchUi) -> bool` | Whether a read request is in flight, from `read_request_begin` until the UI tick has loaded its readers. |
| `fn sync_readers(_scene: &mut Scene<'_>)` | Syncs the readers of the current read request. |
| `fn set_group_enabled(_scene: &mut Scene<'_>, group: u32, enabled: bool)` | Sets group `group` in both the tick and the render group mask, bit `31 - group`. A group of 32 or more changes nothing. |

## `nierbindings::gameext::ui::core_menu`

Source: [core_menu.rs](../../../../nams/nierbindings/src/gameext/ui/core_menu.rs)

| Item | What it does |
| --- | --- |
| `fn UICoreMenuItemScrollItem::play_top_level_row_anim(&mut self)` | Gives the row the pose of a top-level list row, the one category headers and unnested entries use; the animation is skipped while the row is not loaded. |
| `fn UICoreMenuItemScrollItem::play_child_row_anim(&mut self)` | Gives the row the pose of an entry listed under an open category; the animation is skipped while the row is not loaded. |
| `fn UICoreMenuItemScrollItem::play_new_anim(&mut self, is_new: bool)` | Shows the row's NEW mark when `is_new`, else hides it, at once without animating, the same as `Self::set_new_mark_immediate`; does nothing while the row is not loaded. |
| `fn UICoreMenuItemScrollItem::set_enabled(&mut self, enabled: bool)` | Plays the row's enabled look, or its disabled look when `enabled` is false; does nothing while the row is not loaded. |
| `fn UICoreMenuItemScrollItem::set_label(&mut self, label: crc, msg_bank: i32)` | Shows text `label` of message table `msg_bank` as the row's label; the text stays as it was while the row or that table is not loaded. |
| `fn UICoreMenuItemScrollItem::set_box_sprite(&mut self, sprite: crc)` | Sets the row's box icon to sprite `sprite` of the `core_main` atlas, such as `core_box_plus`, `core_box_minus` or a weapon category icon; does nothing while the row is not loaded. |
| `fn UICoreMenuItemScrollItem::set_new_mark(&mut self, is_new: bool)` | Animates the row's NEW mark in when `is_new`, else out; does nothing while the row is not loaded. |
| `fn UICoreMenuItemScrollItem::set_new_mark_immediate(&mut self, is_new: bool)` | Shows the row's NEW mark when `is_new`, else hides it, at once by jumping to the end of its animation; does nothing while the row is not loaded. |
| `fn UICoreMenuItemScrollMenu::reset_items(&mut self)` | Puts all nine row widgets back to their default look: top-level pose, NEW mark hidden at once, enabled. |
| `fn UICoreMenuItemScrollMenu::reset_items_above_below(&mut self)` | Puts the two extra rows that scroll in above and below the list back to their default look: top-level pose, NEW mark hidden at once, enabled. |
| `fn UICoreMenuItemScrollMenu::set_selected_item(&mut self, visible_index: i32)` | Moves the highlight to visible row `visible_index`, playing its highlight animations, and plays the unhighlight on every other visible row. |
| `fn UICoreMenuItemScrollMenu::set_visible_item_count(&mut self, count: i32)` | Sets how many of the nine row widgets the list uses and hides the ones from `count` on, clearing their selection; the rows before `count` are left as they are. |
| `fn UICoreMenuItemScrollMenu::stop_scroll_animation(&mut self)` | Stops the list's scroll animation, resets its scroll pose and unselects the two extra rows above and below it. |
| `fn UICoreMenuItemScrollMenu::play_scroll_anim_from_fraction(&mut self)` | Plays the list's scroll animation for the sign of the scrollbar's drag fraction, starting at the point that fraction gives. |
| `fn UICoreMenuItemScrollMenu::pose_scroll_anim_at_fraction(&mut self)` | Holds the list's scroll animation for the sign of the scrollbar's drag fraction paused at the point that fraction gives. |
| `fn UICoreMenuItemScrollMenu::item_hovered_by_mouse_move(&mut self) -> Option<i32>` | The visible row the cursor is over when the mouse moved this frame without the left button going down; `None` otherwise. |
| `fn UICoreMenuItemScrollMenu::is_mouse_over_any_item(&mut self) -> bool` | Whether the cursor is over any visible row; false while the mouse is not pointing. |
| `fn UICoreMenuItemScrollMenu::hovered_item_index(&mut self) -> i32` | The index among the visible rows of the row under the cursor, -1 when there is none. |
| `fn UICoreMenuItemScrollMenu::set_highlighted_slot(&mut self, slot: i32)` | Sets the selection flag of visible row `slot` and clears it on the other visible rows, without playing any animation. |
| `fn UICoreMenuItemScrollBar::set_range(&mut self, visible_count: i32, total_count: i32)` | Sizes the thumb to `visible_count` of `total_count` rows, at least 20 units long, and sets `total_count - visible_count + 1` scroll positions; does nothing when `total_count` is below 1. |
| `fn UICoreMenuItemScrollBar::set_scroll_distance(&mut self, distance: i32)` | Moves the thumb to scroll position `distance`, 0 at the top, and turns the up arrow off at the top and the down arrow off at the last position, on elsewhere; `distance` is not clamped. |
| `fn UICoreMenuItemScrollBar::drag_thumb_by(&mut self, delta: f32)` | Drags the thumb by `delta` along the track, in the units of the track's length: whole steps move the scroll position, clamped to the ends, and the rest carries over to the next drag. |
| `fn UICoreMenuItemScrollBar::set_thumb_dragging(&mut self, dragging: bool)` | Plays the thumb's grabbed or released look; does nothing when it is in that state already. |
| `fn UICoreMenuItemScrollBar::is_mouse_over_up_button(&mut self) -> bool` | Whether the cursor is over the up arrow; false at the top position or while the mouse is not pointing. |
| `fn UICoreMenuItemScrollBar::is_mouse_over_down_button(&mut self) -> bool` | Whether the cursor is over the down arrow; false at the last position or while the mouse is not pointing. |
| `fn UICoreMenuItemScrollBar::is_mouse_over_thumb(&mut self) -> bool` | Whether the cursor is over the thumb; false when there are fewer than two scroll positions or while the mouse is not pointing. |
| `fn UICoreMenuItemScrollBar::set_up_button_pressed(&mut self, pressed: bool)` | Plays the up arrow's pressed or released look; does nothing when it is in that state already. |
| `fn UICoreMenuItemScrollBar::set_down_button_pressed(&mut self, pressed: bool)` | Plays the down arrow's pressed or released look; does nothing when it is in that state already. |
| `fn UICoreMenuItemHead::set_selectable(&mut self, selectable: bool)` | Marks the head selectable or not and plays the matching look. |
| `fn UICoreMenuItemHead::set_percentage(&mut self, rate: f32)` | Shows `rate`, 0 to 1, on the head as a whole percentage rounded to the nearest, followed by the percent symbol; outside Japanese the head's label is squeezed to fit beside it. |
| `fn UICoreMenuItemLayout::current() -> Option<&'static mut Self>` | The head layout of the open pause menu tab, the column of up to eight menu heads; `None` when there is none. |
| `fn UICoreMenuItemLayout::draw_text_on_button(index: u32, label: crc, msg_bank: i32, sprite: u32, scale: f32)` | Sets head `index` of the current layout to text `label` of message table `msg_bank` and icon `sprite` of the `core_main` atlas drawn at `scale`; does nothing without a current layout, and an `index` of 8 or more reaches past the eight heads. |
| `fn UICoreMenuItemLayout::set_item_count(&mut self, count: i32)` | Shows the first `count` of the eight heads, hides the rest and resizes the layout's frame to fit them. |
| `fn UICoreMenuItemLayout::head_under_mouse(&mut self) -> Option<i32>` | The index, 0 to 7, of the head under the cursor; `None` when the cursor is over none or the mouse is not pointing. |
| `fn UICoreMenuItemLayout::is_mouse_over_any_head(&mut self) -> bool` | Whether the cursor is over any of the eight heads; no mouse button is checked. |
| `fn UICoreMenuItemLayout::is_head_selectable(head_index: i32) -> bool` | Whether head `head_index` of the current layout is marked selectable; false without a current layout or for an index outside 0 to 7. |
| `fn UICoreMenuItemLayout::reset_heads_and_show(show_description: bool)` | Marks the first seven heads of the current layout selectable, sets them up for the open tab and shows the layout, and the description bar too when `show_description`, though only when the layout was hidden; does nothing without a current layout. |
| `fn UICoreMenuItemLayout::set_frame_shown(&mut self, shown: bool)` | Animates the head layout in when `shown`, else out; does nothing while the layout is not loaded. |
| `fn UICoreMenuItemLayout::draw_virtual_selected_animation(&mut self, index: i32)` |  |
| `fn cUIParts::set_msg_text_by_crc(&mut self, msg_ctrl: &mut cMsgCtrl, text: crc, slot: u32)` | On a MSG part, switches its message file to `msg_ctrl`, loads the message of event `text` into slot `slot` and lays the text out again; does nothing on other parts. |
| `fn message_table(index: i32) -> Option<&'static mut cMsgCtrl>` | The loaded message file of UI archive `index`; `None` while that archive is not loaded. |
| `fn UICoreMenuItemTitle::set_text_by_crc(&mut self, text: crc, msg_index: i32)` | Shows text `text` of message table `msg_index` in the title; does nothing while the title or that table is not loaded. |
| `fn UICoreMenuItemBg::set_frame_shown(&mut self, shown: bool)` | Animates the pause menu background in when `shown`, else out, and records which; the animation is skipped while the background is not loaded. |
| `fn UICoreMenuItemBg::show_tab_title(&mut self, tab: u32)` | For `tab` 1 to 9, switches the background's title part on and shows text `CORE_PM_MENU_<tab + 1>` (two digits) of message table 0 as the item title; does nothing for other values. |
| `fn UICoreMenuItemBg::set_item_title(&mut self, text: crc, msg_bank: i32, enable_children: bool)` | Shows text `text` of message table `msg_bank` as the item title, revealed letter by letter; `enable_children` also switches on the parts of that title text, and the text stays as it was while the title or that table is not loaded. |
| `fn UICoreMenuItemBg::render_shop_title(&mut self, text: crc, msg_bank: i32, enable_children: bool)` | Shows text `text` of message table `msg_bank` in the item title's other text slot, the one `Self::set_item_title` does not use, revealed letter by letter; `enable_children` also switches on the parts of that slot. |
| `fn UICoreMenuItemDescription::set_text_by_crc(&mut self, text: crc, msg_bank: i32, hide_child_0x10: bool, use_part_0x19: bool, part_0x18_offset_x: f32)` | Shows text `text` of message table `msg_bank` in the description bar, `use_part_0x19` choosing which of its two text parts holds it and `hide_child_0x10` hiding one more of its parts; the text stays as it was while the bar or that table is not loaded. |
| `unsafe fn UICoreMenuItemDescription::set_text_by_format(format: &CStr, value: u32, msg_bank: i32, hide_child_0x10: bool, use_part_0x19: bool, part_0x18_offset_x: f32)` | Formats `value` into the printf pattern `format`, at most 31 characters, and shows the text whose key that result names, from message table `msg_bank`, in the pause menu's description bar as `Self::set_text_by_crc` does; does nothing without the bar. Safety: `format` must be a valid C `printf` format string matching at most one `u32` specifier (or no format specifiers at all); extra or mismatched specifiers are undefined behavior. |
| `fn ButtonHelpBar::set_help_id(&mut self, help_id: i32, rebuild_now: bool)` | Switches the bar to the buttons of `help_id`: rebuilt and shown at once when `rebuild_now`, otherwise the current buttons hide and the new ones are created hidden; does nothing when the bar already has `help_id`. |
| `fn ButtonHelpBar::set_entries_visible(&mut self, visible: bool)` | Shows or hides every button the bar holds. |
| `fn cUICtrl::part_by_index(&mut self, index: u32) -> Option<&mut cUIParts>` | The part numbered `index`, 1 to 99, in the controller's layout; `None` while the controller is not loaded or when no part has that number. |
| `fn cUICtrl::link_embedded_ctrl(&mut self, layer_id: u32, child: &mut cUICtrl)` | Links the controller of the container part at `layer_id` into `child`. |
| `fn cUICtrl::move_part_after(&mut self, layer_id: u32, after: u32) -> bool` | Moves part `layer_id` right behind its sibling `after`, the order a stacking parent uses. |
| `fn cUICtrl::is_mouse_over_part(&mut self, index: u32) -> bool` | Whether the cursor lies on the bounds of part number `index`; false while the controller is not loaded, the part does not exist or the mouse is not pointing. |
| `fn cUIRect::is_mouse_inside(&mut self) -> bool` | Whether the cursor lies inside the rect, given in screen pixels; false while the mouse is not pointing or scripted menu input replaces the devices. |
| `fn GameGlobals::reset_pause_item_title(&mut self)` | Hides every text of the pause menu's item title; does nothing without the pause menu background. |
| `fn GameGlobals::pause_item_status_mut(&mut self) -> Option<&mut UIAppWorkBase>` |  |
| `fn GameGlobals::some_ui_mut(&mut self) -> Option<&mut UIAppWorkBase>` |  |
| `fn GameGlobals::core_menu_bg_mut(&mut self) -> Option<&mut UICoreMenuItemBg>` | The pause menu background, which holds the item title and the seven tab titles; `None` when there is none. |
| `fn GameGlobals::core_menu_description_mut(&mut self) -> Option<&mut UICoreMenuItemDescription>` | The pause menu's description bar; `None` when there is none. |
| `fn GameGlobals::show_core_menu_frame(&mut self, shown: bool)` | Animates the pause menu background and the current head layout in when `shown`, else out, and when showing with tab 1 to 6 open also puts that tab's title text in the item title; does nothing without the background. |
| `fn open_tb_wakeup(mode: i32)` | Opens the terminal wakeup menu for `mode`. |

## `nierbindings::gameext::ui::data_menu`

Source: [data_menu.rs](../../../../nams/nierbindings/src/gameext/ui/data_menu.rs)

| Item | What it does |
| --- | --- |
| `fn UIDataMenuManager::close_novel()` | Closes the Intel menu's novel reader: stops its player, ends its file read and resets its fade and reading state. |
| `fn UIDataMenuManager::fill_weapon_story_panel(&mut self, weapon_id: EItemId)` | Fills the weapon story panel for `weapon_id` with its name and its four story texts, showing the stories up to the weapon's level and keeping the rest hidden; does nothing without the panel. |
| `fn UIDataMenuManager::build_weapon_story_rows(&mut self)` | Rebuilds the weapon story list: a header row for each of the four weapon categories, followed, while that category is open, by the owned weapons of it, and counts each category's owned weapons. |
| `fn UIDataMenuManager::scroll_menu_mut(&mut self) -> Option<&mut UICoreMenuItemScrollMenu>` | The Intel menu's list, `None` when there is none. |
| `fn UIDataMenuManager::details_window_mut(&mut self) -> Option<&mut UIPauseMenuItemDataDetailsWindow>` | The details window beside the list, with its title, text and picture; `None` when there is none. |
| `fn UIDataMenuManager::weapon_story_mut(&mut self) -> Option<&mut UIPauseMenuItemWeaponStory>` | The weapon story panel, `None` when there is none. |
| `fn UIDataMenuManager::row_item(&mut self, row: i32) -> Option<&mut UICoreMenuItemScrollItem>` | The row widget that shows row `row` of the whole list, counted from the first row on screen; `None` when that falls outside the nine row widgets or there is no list. |
| `fn UIDataMenuManager::set_highlighted_slot(&mut self, slot: i32)` | Sets the selection flag of visible row `slot` of the list and clears it on the other visible rows, without animation; does nothing without a list. |
| `fn UIDataMenuManager::highlight_selected_row(&mut self)` | Sets the selection flag on the row widget of the selected item and clears it on the other visible rows, without animation; does nothing without a list. |
| `fn UIDataMenuManager::scroll_list_up(&mut self, scroll_top: i32, selected_item: i32, anim_variant: bool, tab: UIDataMenuTab)` | Fills the extra row above the list from row `scroll_top` of `tab` (the open tab for `CURRENT_TAB`) and starts the list's scroll-up animation, selecting that row when `selected_item` equals `scroll_top`; does nothing without a list. |
| `fn UIDataMenuManager::scroll_list_down(&mut self, scroll_top: i32, selected_item: i32, anim_variant: bool, tab: UIDataMenuTab)` | Fills the extra row below the list from row `scroll_top + 8` of `tab` (the open tab for `CURRENT_TAB`) and starts the list's scroll-down animation, selecting that row when `selected_item` equals `scroll_top + 8`; does nothing without a list. |
| `fn UIDataMenuManager::is_list_up_arrow_clicked(&mut self, pressed_only: bool) -> bool` | Whether the cursor is over the list scrollbar's up arrow while the left mouse button went down this frame, or, unless `pressed_only`, repeats while held; false without a list. |
| `fn UIDataMenuManager::is_list_down_arrow_clicked(&mut self, pressed_only: bool) -> bool` | Whether the cursor is over the list scrollbar's down arrow while the left mouse button went down this frame, or, unless `pressed_only`, repeats while held; false without a list. |
| `fn UIDataMenuManager::was_cancel_clicked(&mut self) -> bool` | Whether a right click just finished, the right mouse button let go within nine calls after it went down (four once the mouse moves), playing the cancel sound when it did; the timing holds only when it is called once every frame. |
| `fn UIDataMenuManager::enter_enemy_model_view(&mut self)` | Switches the enemy tab to the model viewer: hides the list, the description bar and the button bar, titles the view with the selected enemy and its current model, and shows the viewer's button help. |
| `fn UIDataMenuManager::model_view_title_mut(&mut self) -> Option<&mut UIPauseMenuItemDataModelViewTitle>` | The enemy model viewer's title bar, `None` when there is none. |
| `fn UIDataMenuManager::model_view_button_help_mut(&mut self) -> Option<&mut UICoreMenuItemButtonHelpWithBase>` | The enemy model viewer's button help, `None` when there is none. |
| `fn UIDataMenuManager::update_detail_text_scroll(&mut self, tab: UIDataMenuTab)` | Runs one frame of scrolling the details text of `tab` (the open tab for `CURRENT_TAB`) with up and down, the arrows and a thumb drag; cancel or a click on the list leaves the text, confirm on the enemy tab opens the model viewer, and nothing happens without the details window. |
| `fn UIDataMenuManager::confirm_novel(&mut self)` | One step of confirming the selected novel: the first call opens a yes/no dialog naming it, later calls read the answer; yes opens the novel, marks it read and clears its NEW mark, no returns to the list. |
| `fn UIDataMenuManager::confirm_picture_book(&mut self)` | One step of confirming the selected picture book: the first call opens a yes/no dialog naming it, later calls read the answer; yes opens the book and clears its NEW mark, no returns to the list. |
| `fn UIPauseMenuItemDataDetailsWindow::set_title(&mut self, title: crc, msg_bank: i32)` | Shows text `title` of message table `msg_bank` as the window's title and switches to the title layout without a subtitle; the text stays as it was while the window or that table is not loaded. |
| `fn UIPauseMenuItemDataDetailsWindow::set_text(&mut self, text: &str)` | Shows `text` as the body text of the window's text-only layout; does nothing while the window is not loaded. |
| `fn UIPauseMenuItemDataDetailsWindow::layout_text(&mut self)` | Measures the body text of the current layout, sizes the text scrollbar to it and scrolls the text back to the top. |
| `fn UIPauseMenuItemDataDetailsWindow::set_has_picture(&mut self, has_picture: bool)` | Switches the window between its picture layout (`true`) and its text-only layout without setting a picture; an item picture of a non-book item set before is hidden either way. |
| `fn UIPauseMenuItemDataDetailsWindow::set_text_by_crc(&mut self, text: crc, text_bank: u32)` | Shows the text with key hash `text` from loaded text table `text_bank` as the body text of the current layout; does nothing when the text is missing or the window is not loaded. |
| `fn UIPauseMenuItemDataDetailsWindow::set_subtitle(&mut self, subtitle: crc, msg_bank: i32)` | Shows text `subtitle` of message table `msg_bank` as the window's subtitle in the title layout with a subtitle; a `subtitle` of 0 switches to the title layout without one instead. |
| `fn UIPauseMenuItemDataDetailsWindow::set_picture_mode_text(&mut self, text: &str)` | Shows `text` as the body text of the window's picture layout; does nothing while the window is not loaded. |
| `fn UIPauseMenuItemDataDetailsWindow::show_captured_picture(&mut self)` | Switches to the picture layout and shows as the picture the screen capture taken when the scene is resolved to the back buffer, at the window's stored picture position and scale. |
| `fn UIPauseMenuItemDataDetailsWindow::hide_picture(&mut self)` | Switches the window to its text-only layout and hides the picture. |
| `fn UIPauseMenuItemDataDetailsWindow::is_text_scrollable(&self) -> bool` | Whether the body text is taller than the window shows, as measured by the last `Self::layout_text`. |
| `fn UIPauseMenuItemDataDetailsWindow::set_item_picture(&mut self, item_id: EItemId) -> bool` | Puts the loaded thumbnail of `item_id` into the window's picture, picture books into their own picture part; false for `invalid` or when its thumbnail is not loaded. |
| `fn UIPauseMenuItemDataModelViewTitle::set_title(&mut self, title: crc, subtitle: crc)` | Shows localized strings `title` and `subtitle` in the model viewer's title bar and rescales the bar to the width of the text; a `subtitle` of 0 hides the subtitle. |
| `fn UIPauseMenuItemWeaponStory::set_story_texture(&mut self, texture_id: EItemId) -> bool` | Puts the loaded thumbnail of `texture_id` into the panel's story picture; false when that thumbnail is not loaded. |
| `fn UIPauseMenuItemWeaponStory::set_display_mode(&mut self, mode: i32) -> bool` | Switches the panel to display mode `mode` with that mode's animation, one for 0 and one for any other value; false when it is in that mode already or the last switch still animates. |
| `fn EItemId::is_weapon_id(self) -> bool` | Whether the id lies in the weapon range, 1000 to 1999. |
| `fn EItemId::item_name_crc(self) -> crc` | The text key of the item's display name. |
| `fn EItemId::weapon_text_bank(self, default_bank: i32) -> i32` | The message table the texts of this weapon are read from: 18 for a fixed group of ids, 19 for id 984, 20 for id 985, `default_bank` for every other id. |
| `fn EItemId::weapon_category_icon_crc(self) -> crc` | The key of sprite `core_wp_icon_NN` that shows this weapon's category on list rows; a weapon id missing from the weapon table takes category 0's icon, a non-weapon id category 3's. |
| `fn EItemId::picture_book_name_crc(self) -> crc` | The text key `CORE_BOOK_NN` naming this picture book, `NN` being the id minus 7000 in two digits. |
| `fn EItemId::picture_book_name_bank(self) -> i32` | The message table holding that name: 18 for ids 7011 to 7013, 0 for every other id. |
| `fn PlayerDataManager::build_enemy_category_rows(&mut self) -> bool` | Rebuilds the Intel menu's enemy list as one closed header row per category that has an unlocked enemy; false when no category has one. |
| `fn PlayerDataManager::enemy_list_unlock_rate(&mut self) -> i32` | The share of enemy list entries unlocked in the save, as a whole percentage 0 to 100, at least 1 once any entry is unlocked. |
| `fn PlayerDataManager::enemy_list_unlocked_count(&self) -> usize` | How many enemy list entries are unlocked in the save; 0 when no player data is attached. |
| `fn PlayerDataManager::enemy_row_is_header(&self, row: i32) -> Option<bool>` | Whether row `row` of the enemy list is a category header; `None` outside the list. |
| `fn PlayerDataManager::enemy_row_is_new(&self, row: i32) -> Option<bool>` | Whether row `row` of the enemy list carries the NEW mark; `None` outside the list. |
| `fn PlayerDataManager::enemy_row_is_expanded(&self, row: i32) -> Option<bool>` | Whether row `row` of the enemy list is marked open: a header whose enemies are listed below it, or an enemy row listed under one; `None` outside the list. |
| `fn PlayerDataManager::enemy_header_row(&self, row: i32) -> Option<i32>` | The index of the header row above enemy row `row`; `None` for a header row and outside the list. |
| `fn PlayerDataManager::has_enemy_category_description(&self, row: i32) -> Option<bool>` | For a header row, whether its category id is 1 to 5, 7 or 8; `Some(false)` for an enemy row, `None` outside the list. |
| `fn PlayerDataManager::enemy_row_name_crc(&self, row: i32) -> crc` | The text key of the name row `row` shows: the category's name on a header, the enemy's name on an enemy row (a separate `PAUSE_ENEMY_E_` text while its name is not revealed), with the `_US` variant for two enemies outside Japanese, Chinese and Korean; 0 outside the list or when the row has no name. |
| `fn PlayerDataManager::mark_enemy_row_viewed(&mut self, row: i32, use_model_list: bool) -> bool` | Marks the enemy of row `row` viewed, with every unlocked model of the viewer's model list when `use_model_list`, marks its unlocked intel read and returns the row's NEW mark as `Self::update_enemy_row_new_flag` leaves it; false for a header row or outside the list. |
| `fn PlayerDataManager::enemy_category_row_text(&mut self, row: i32) -> Option<String>` | The localized name of the category row `row` belongs to; `None` outside the list, for a category without a name or when the text is missing. |
| `fn PlayerDataManager::enemy_row_detail_text(&mut self, row: i32) -> Option<String>` | The description of row `row` with the text of each unlocked intel entry of that enemy appended after a blank line, at most 2047 characters; `None` outside the list or when the description text is missing. |
| `fn PlayerDataManager::request_enemy_model_unload(&mut self)` | Flags the enemy viewer's model for unloading and drops any model requested before. |
| `fn PlayerDataManager::request_enemy_row_model(&mut self, row: i32)` | Requests the enemy of row `row` as the viewer's model, its camera angles not kept; does nothing for a header row or outside the list. |
| `fn PlayerDataManager::build_enemy_model_list(&mut self, row: i32)` | Fills the viewer's model list with every unlocked enemy list entry of the same category and type as row `row` and selects the one that shares the row's sort id; does nothing for a header row or outside the list. |
| `fn PlayerDataManager::current_enemy_model_name_crc(&mut self) -> crc` | The text key of the name of the model selected in the viewer's model list, the `_US` variant for two enemies outside Japanese, Chinese and Korean; 0 when none is selected, its name is hidden or it has none, and for two enemy types when it is the list's only model. |
| `fn PlayerDataManager::expand_enemy_category(&mut self, row: i32)` | Opens header row `row`: marks it open and inserts one row per unlocked enemy type of its category below it; does nothing for an enemy row or outside the list. |
| `fn PlayerDataManager::collapse_enemy_category(&mut self, row: i32) -> i32` | Closes the category row `row` belongs to: removes its enemy rows, carries their NEW marks onto the header and returns the header's index; -1 outside the list. |
| `fn PlayerDataManager::spawn_enemy_viewer_sphere(&mut self)` | Spawns the enemy viewer's sphere, object `um9000` named `EnemyList_Sphere`, and keeps its handle in place of the one held before, which is dropped without despawning its object. |
| `fn PlayerDataManager::despawn_enemy_viewer_sphere(&mut self)` | Despawns the enemy viewer's sphere if it exists and clears its handle. |
| `fn PlayerDataManager::update_enemy_row_new_flag(&mut self, row: i32, use_model_list: bool) -> bool` | Recomputes the NEW mark of enemy row `row`, set while an unlocked entry of its type (or of the viewer's model list when `use_model_list`) is unviewed or its intel is unread, refreshes its header's mark from the header's rows and returns the row's mark; false for a header row or outside the list. |
| `fn PlayerDataManager::select_next_enemy_model(&mut self)` | Steps the viewer to the next model of its model list, wrapping to the first, requests it with the camera angles kept and marks it viewed. |
| `fn PlayerDataManager::request_displayed_enemy_action(&mut self)` |  |
| `fn PlayerDataManager::displayed_enemy_counter(&mut self) -> (i32, i32)` |  |
| `fn GameGlobals::refresh_unlocked_tutorials(&mut self) -> bool` | Rebuilds the Intel menu's tutorial list from the tutorials unlocked in the save; false when the list ends up empty. |
| `fn GameGlobals::tutorial_collection_rate(&self) -> f32` | The share of the 50 counted tutorials whose dialog the save marks as seen, 0 to 1 in steps of 0.02. |
| `fn GameGlobals::weapon_story_collection_rate(&mut self) -> f32` | The share of weapon story levels reached, 0 to 1: the summed levels of the owned weapons over four levels for each weapon of the weapon table. |
| `fn GameGlobals::has_any_picture_book(&mut self) -> bool` | Whether the player owns any picture book; the three DLC books count only while the DLC is installed. |
| `fn GameGlobals::picture_book_collection_rate(&mut self) -> f32` | The owned picture books other than the three DLC books, over eight, 0 to 1 in whole-percent steps. |
| `fn GameGlobals::fish_collection_rate(&self) -> f32` | The share of the 41 fish the Intel menu's fish list holds, 0 to 1 in whole-percent steps, as of the list's last rebuild. |
| `fn GameGlobals::unlocked_tutorial_count(&self) -> i32` | How many tutorials the Intel menu's tutorial list holds, as of its last rebuild. |
| `fn GameGlobals::unlocked_tutorial_at(&self, index: i32) -> Option<i32>` | The id of the tutorial at position `index` of the Intel menu's tutorial list; `None` outside the list. |
| `fn GameGlobals::tutorial_title_crc(&self, tutorial_id: i32) -> crc` | The text key of the title of tutorial `tutorial_id`; the id is not range-checked. |
| `fn GameGlobals::tutorial_text_at(&self, index: i32) -> Option<String>` | The text of the tutorial at position `index` of the Intel menu's tutorial list, at most 1023 characters, in the pad or keyboard wording for the device in use where a tutorial has both; `None` at or past the end of the list, and a negative `index` is not checked. |
| `fn GameGlobals::is_tutorial_new(&self, tutorial_id: i32) -> bool` | Whether tutorial `tutorial_id` is unread in the Intel menu and shows as new; false for an id outside 0 to 63. |
| `fn GameGlobals::set_tutorial_read(&mut self, tutorial_id: i32, is_read: bool)` | Marks tutorial `tutorial_id` read, or unread so it shows as new again; does nothing for an id outside 0 to 63. |
| `fn GameGlobals::is_weapon_new(&self, weapon_id: EItemId) -> bool` | Whether the owned weapon `weapon_id` shows the NEW mark in the weapon story list; false when the player does not own it or no player data is loaded. |
| `fn GameGlobals::set_weapon_new(&mut self, weapon_id: EItemId, is_new: bool)` | Sets or clears the weapon story NEW mark of the owned weapon `weapon_id`; does nothing for `invalid`, a weapon the player does not own or without player data. |
| `fn GameGlobals::weapon_category(&mut self, weapon_id: EItemId) -> i32` | The category number of `weapon_id` in the weapon table, the number the weapon story list groups weapons by; 0 as well for an id the table lacks. |
| `fn GameGlobals::picture_book_item_at(&self, index: i32) -> EItemId` | The picture book in slot `index`, 0 to 63, of the player's picture books; `invalid` for an empty slot, an index outside the slots or without player data. |
| `fn GameGlobals::is_picture_book_new_at(&self, index: i32) -> bool` | Whether the picture book in slot `index` shows the NEW mark; false outside the slots or without player data. |
| `fn GameGlobals::set_picture_book_new(&mut self, index: i32, is_new: bool)` | Sets or clears the NEW mark of the picture book in slot `index`; does nothing outside the slots or without player data. |
| `fn GameGlobals::is_fish_new(&self, fish: i32) -> bool` | Whether fish number `fish` is unread in the Intel menu and shows as new; false for a number outside 0 to 63. |
| `fn GameGlobals::mark_caught_fish_read(&mut self, row: i32) -> bool` | Marks the fish on row `row` of the Intel menu's fish list read so it no longer shows as new; false outside the list or for an empty entry. |
| `fn GameGlobals::quest_statistics(&mut self) -> QuestStats` | Counts the quests, added quests included, by the state each is in now (requested, done, ended, finished, completable, active, total), fresh on each call; DLC quests count only while the DLC is installed. |

## `nierbindings::gameext::ui::downcast`

Source: [downcast.rs](../../../../nams/nierbindings/src/gameext/ui/downcast.rs)

| Item | What it does |
| --- | --- |
| `trait UiClass` | A class of UI a view can be cast to. |
| `fn UIAppWorkBase::is_a<T: UiClass>(&self) -> bool` | Whether this UI's class is `T` or derives from it. |
| `fn UIAppWorkBase::downcast<T: UiClass>(&self) -> Option<&T>` | `Some(self as T)` when the UI's class is `T` or derives from it. |
| `fn UIAppWorkBase::downcast_mut<T: UiClass>(&mut self) -> Option<&mut T>` | Mutable `UIAppWorkBase::downcast`. |
| `fn UiRef::downcast<T: UiClass>(&self) -> Option<&T>` | `Some(self as T)` when the UI's class is `T` or derives from it. |
| `fn UiMut::downcast_mut<T: UiClass>(&mut self) -> Option<&mut T>` | Mutable `UiRef::downcast`. |

## `nierbindings::gameext::ui::editor`

Source: [editor.rs](../../../../nams/nierbindings/src/gameext/ui/editor.rs)

| Item | What it does |
| --- | --- |
| `struct UIPartSelection` | A part hit by a screen position. |
| `fn pick_part_global(scene: &mut Scene<'_>, screen_x: f32, screen_y: f32) -> Option<UIPartSelection>` | The topmost visible part of the topmost UI under the screen position. |
| `fn pick_all_parts_global(scene: &mut Scene<'_>, screen_x: f32, screen_y: f32) -> Vec<UIPartSelection>` | Every visible part under the screen position across the active UIs, deepest first per UI. |

## `nierbindings::gameext::ui::etc_hud`

The manager behind the HP gauges, the boss gauge and the name tags shown over entities.

Source: [etc_hud.rs](../../../../nams/nierbindings/src/gameext/ui/etc_hud.rs)

| Item | What it does |
| --- | --- |
| `fn UIEtcHudManager::with<R>(f: impl FnOnce(&mut UIEtcHudManager) -> R) -> Option<R>` | Runs `f` on the manager under the HUD lock; `None` while the HUD takes no requests. |
| `fn UIEtcHudManager::add_hp_gauge_request(&mut self, mut handle: EntityHandle, boss: bool)` | Requests an HP gauge over `handle`, the boss gauge when `boss` is set. It hides 30 s after the last request; past 40 m it only shows for 2 s after a request. |
| `fn UIEtcHudManager::can_show_floating_number(&self, mut handle: EntityHandle, max_distance: f32) -> bool` | Whether floating damage or recovery numbers may be shown for `handle` within `max_distance` world units. |
| `fn EntityHandle::request_target_icon(mut self, _ui: &impl CanTouchUi)` | Requests a HUD objective target icon over this entity when HUD requests are enabled. |
| `fn EntityHandle::update_hacking_gauge_hud(mut self, _ui: &impl CanTouchUi, progress: f32, state: i32, style: i32)` | Updates the hacking progress gauge HUD for this entity with `progress`, `state`, and `style`. |
| `fn EntityHandle::set_hud_marker_mode(mut self, _ui: &impl CanTouchUi, enabled: bool)` | Sets whether the HUD marker mode is enabled for this entity. |

## `nierbindings::gameext::ui::extension`

Source: [extension.rs](../../../../nams/nierbindings/src/gameext/ui/extension.rs)

| Item | What it does |
| --- | --- |
| `enum ExtensionType` |  |
| `fn ExtensionType::id(&self) -> i32` | The type number an extension record carries for this type (1000 for Blur, 9020 for TextScramble), -1 for `Unknown`. |
| `fn ExtensionType::name(&self) -> &'static str` | A short English label of the type for display, such as `Pie/Radial` or `Wave/Scanline`; `Unknown` for `Unknown`. |
| `fn ExtensionType::is_runtime_only(&self) -> bool` | True for RenderMode, MultiInst, IconInstAlpha and WorldDamage, false for every other type. |
| `fn ExtensionType::takes(&self, layer: LayerType) -> bool` | Whether the extension draws a layer of type `layer` its own way. The extension draws in the layer's place, so on any other type the layer draws as usual or not at all; Tiling draws nothing on any type. |
| `trait UIExtensionDowncast` |  |
| `fn cUIExtendBase::get_type_id(&self) -> i32` | The extension's type number, the one a part's lookup by type matches; `ExtensionType` names the known numbers. |
| `fn cUIExtendBase::get_extension_type(&self) -> ExtensionType` | The extension's type, `ExtensionType::Unknown` for a type number not in the list. |
| `fn cUIExtendBase::downcast<T: UIExtensionDowncast>(&self) -> Option<&T>` | The extension as `T` when its type number is `T`'s type, `None` otherwise. |
| `fn cUIExtendBase::downcast_mut<T: UIExtensionDowncast>(&mut self) -> Option<&mut T>` | The extension as a mutable `T` when its type number is `T`'s type, `None` otherwise. |
| `fn cUIParts::has_extension(&self) -> bool` | Whether the part carries an extension; a part carries one at most. |
| `fn cUIParts::get_extension_direct(&self) -> Option<&cUIExtendBase>` | The part's extension, of whatever type, `None` when it has none. |
| `fn cUIParts::get_extension_direct_mut(&mut self) -> Option<&mut cUIExtendBase>` | The part's extension for writing, of whatever type, `None` when it has none. |
| `fn cUIParts::get_extension_type(&self) -> ExtensionType` | The type of the part's extension, `ExtensionType::None` when it has none and `Unknown` for a type number not in the list. |
| `fn cUIParts::get_extension_by_type_id_mut(&mut self, type_id: i32) -> Option<&mut cUIExtendBase>` | The part's extension when its type number is `type_id`, `None` when the part has none or one of another type. |
| `fn cUIParts::get_extension<T: UIExtensionDowncast>(&self) -> Option<&T>` | The part's extension as `T`, `None` when the part has none or one of another type. |
| `fn cUIParts::get_extension_mut<T: UIExtensionDowncast>(&mut self) -> Option<&mut T>` | The part's extension as a mutable `T`, `None` when the part has none or one of another type. |

## `nierbindings::gameext::ui::flags`

Source: [flags.rs](../../../../nams/nierbindings/src/gameext/ui/flags.rs)

| Item | What it does |
| --- | --- |
| `fn cUIParts::layer_flags(&self) -> UILayerFlags` | The part's flag bits: without `UILayerFlags::Visible` neither the part nor its children draw, and the ignore-parent bits keep the parent's translation, rotation, scale or color off the part. |
| `fn cUIParts::set_layer_flags(&mut self, flags: UILayerFlags)` | Replaces the part's flag bits; clearing `UILayerFlags::Visible` stops the part and its children from drawing at the next render. |
| `fn cUIParts::has_layer_flag(&self, flag: UILayerFlags) -> bool` | Whether every bit of `flag` is set in the part's flag bits. |
| `fn cUIParts::set_layer_flag(&mut self, flag: UILayerFlags, value: bool)` | Sets (`value` true) or clears every bit of `flag` in the part's flag bits. |
| `fn cUIParts::ignores_parent_color(&self) -> bool` | Whether the part draws with its own color and alpha alone instead of multiplied by its parent's. |
| `fn cUIParts::set_ignores_parent_color(&mut self, ignore: bool)` | Makes the part draw with its own color and alpha alone (`true`) or multiplied by its parent's (`false`). |
| `fn cUIParts::get_sort_layer(&self) -> u8` | The draw-order slot the part's draws are submitted under; when the UI is created every part gets the UI's. |
| `fn cUIParts::set_sort_layer(&mut self, sort_layer: u8)` | Sets the draw-order slot of this part's draws from the next render; its children keep theirs. |
| `fn cUIParts::get_z_order(&self) -> f32` | The gap the part leaves between the visible children it lines up in a row or column (see `Self::get_anchor_h`). |
| `fn cUIParts::set_z_order(&mut self, z_order: f32)` | Sets the gap the part leaves between the visible children it lines up in a row or column (see `Self::get_anchor_h`). |
| `fn cUIParts::get_render_flag(&self) -> u32` |  |
| `fn cUIParts::set_render_flag(&mut self, flag: u32)` |  |
| `fn cUIParts::get_gradient_mode(&self) -> i16` | 0 off, else the gradient from the color to the gradient color across the quad. |
| `fn cUIParts::set_gradient_mode(&mut self, mode: i16)` |  |
| `fn cUIParts::get_anchor_h(&self) -> i32` | How the part lines up its visible children on each tick of its UI: 0 not at all, 1 in a row along x, 2 in a column along y, spaced by `Self::get_z_order`. |
| `fn cUIParts::set_anchor_h(&mut self, anchor: i32)` | Sets how the part lines up its visible children on each tick of its UI: 0 not at all, 1 in a row along x, 2 in a column along y. |
| `fn cUIParts::get_anchor_v(&self) -> u32` | While the part lines up its children (see `Self::get_anchor_h`), 1 moves it back along x by half the width it covers with them and 2 by all of it; 0 leaves it in place. |
| `fn cUIParts::set_anchor_v(&mut self, anchor: u32)` | Sets how far the part moves back along x while it lines up its children: 1 half the width it covers with them, 2 all of it, 0 none. |
| `fn cUIParts::get_pivot_mode(&self) -> u32` | While the part lines up its children (see `Self::get_anchor_h`), 1 moves it back along y by half the height it covers with them and 2 by all of it; 0 leaves it in place. |
| `fn cUIParts::set_pivot_mode(&mut self, mode: u32)` | Sets how far the part moves back along y while it lines up its children: 1 half the height it covers with them, 2 all of it, 0 none. |

## `nierbindings::gameext::ui::floating_numbers`

Floating damage and recovery numbers.

Source: [floating_numbers.rs](../../../../nams/nierbindings/src/gameext/ui/floating_numbers.rs)

| Item | What it does |
| --- | --- |
| `enum NumberStyle` | Which of the three number parts of its kind a floating number is drawn with. |
| `fn EntityHandle::show_damage_number(mut self, _ui: &impl CanTouchUi, damage: i32, critical: bool, style: NumberStyle, bone: Option<u16>, mut lockon_offset: cVec3)` | Shows `damage` HP as a floating number that follows this entity: at its lock-on point, plus `lockon_offset` meters for a `pl` object, or on bone id `bone` (`None` = bone 3) when it has no lock-on point; `critical` picks the critical parts; needs the Damage Values chip, normally shows only within 30 m, does nothing once the entity is gone, and steps the main RNG three times. |
| `fn EntityHandle::show_damage_number_at(mut self, _ui: &impl CanTouchUi, mut pos: cVec3, damage: i32, critical: bool, style: NumberStyle)` | Shows `damage` HP as a floating number at the world position `pos`, following nothing; this entity only gives the scatter around `pos`, the choice of part and the 30 m test, under the conditions of `Self::show_damage_number`. |
| `fn EntityHandle::show_recovery_number(mut self, _ui: &impl CanTouchUi, value: i32, style: NumberStyle, bone: Option<u16>, mut lockon_offset: cVec3)` | Shows `+value` HP as a floating recovery number on this entity, placed and limited like `Self::show_damage_number`; on `em5000` the values add up and one number with the sum shows on every 20th call. |

## `nierbindings::gameext::ui::global_filter`

Fullscreen UI filter effects (CRT, glitch, grey overlays).

Source: [global_filter.rs](../../../../nams/nierbindings/src/gameext/ui/global_filter.rs)

| Item | What it does |
| --- | --- |
| `fn ui_global_filter_flags() -> u32` | The request bits of the fullscreen UI filters, which the filter tick reads every frame to bring each filter in or fade it out. |
| `fn set_ui_glitch_level(level: u32)` | Requests the glitch screen filter at `level`, 0, 1 or 2, in place of the level asked before; any other value, `u32::MAX` included, removes the request. |
| `fn set_ui_overlay(overlay: u32)` | Shows screen overlay `overlay`, 0 to 3, of the four the player's status ailments use, in place of the one shown before; any other value, `u32::MAX` included, removes the overlay. |

## `nierbindings::gameext::ui::handle`

Handles to UIs.

Source: [handle.rs](../../../../nams/nierbindings/src/gameext/ui/handle.rs)

| Item | What it does |
| --- | --- |
| `const MAX_DEPTH` | Containers a part can be nested in. |
| `struct UIHandle` | Names a UI across frames. |
| `const fn UIHandle::ui_id(&self) -> u32` | The id the UI was created with: the resource registry index of the archive its UID file is loaded from, `u32::MAX` for a UI that loads none. |
| `const fn UIHandle::part_index(&self) -> u32` | The part index of the UI's UID file, the `<part_index:04x>` in `<name><part_index:04x>.uid`. |
| `const fn UIHandle::raw(&self) -> (usize, u32, u32)` | The handle as plain numbers: the UI's address, id and part index. |
| `const fn UIHandle::from_raw(addr: usize, ui_id: u32, part_index: u32) -> Self` | A handle from plain numbers; one that names no live UI resolves to nothing. |
| `fn UIHandle::find<T>(ui: &impl CanTouchUi, ptr: *const T) -> Option<Self>` | The handle of the UI at `ptr` while it is live or parked; `ptr` may point at a class built on `UIAppWorkBase`, which starts with it. Any other address finds nothing. |
| `fn UIHandle::is_alive(&self, ui: &impl CanTouchUi) -> bool` | Whether the UI is live or parked. |
| `fn UIHandle::get<'t>(&self, ui: &'t impl CanTouchUi) -> Option<UiRef<'t>>` | A read view of the UI while it is live or parked. |
| `fn UIHandle::get_mut<'t>(&self, scene: &'t mut Scene<'_>) -> Option<UiMut<'t>>` | A write view of the UI while it is live; a parked UI is still being built. |
| `fn UIAppWorkBase::view(&self) -> UiRef<'_>` | A read view of a UI reached through another UI's view, such as one it embeds. |
| `fn UIAppWorkBase::view_mut(&mut self) -> UiMut<'_>` | A write view of a UI reached through another UI's write view, such as one it embeds. |
| `struct UIPartHandle` | Names a part of a UI across frames; minted from a `PartRef`. |
| `const fn UIPartHandle::ui(&self) -> UIHandle` | The handle of the UI the part belongs to. |
| `fn UIPartHandle::containers(&self) -> impl Iterator<Item = u32> + '_` | The indices of the container parts whose linked controllers lead to this part, outermost first. |
| `const fn UIPartHandle::index(&self) -> u32` | The index of the part in the controller its containers lead to. |
| `const fn UIPartHandle::layer_id(&self) -> u32` | The layer id the part had when the handle was made; the handle resolves only while the part at its index still has it. |
| `fn UIPartHandle::container_path(&self) -> Vec<(u32, u32)>` | The container parts between the UI and this part as `(index, layer id)`, outermost first. |
| `fn UIPartHandle::from_raw(ui: UIHandle, containers: &[(u32, u32)], index: u32, layer_id: u32) -> Option<Self>` | A handle from plain numbers; `None` past `MAX_DEPTH` containers. One that names no reachable part resolves to nothing. |
| `fn UIPartHandle::is_alive(&self, ui: &impl CanTouchUi) -> bool` | Whether the part is reachable: its UI is alive, its controllers are parsed and every container part above it still has the layer id it had. |
| `fn UIPartHandle::get<'t>(&self, ui: &'t impl CanTouchUi) -> Option<PartRef<'t>>` | A read view of the part while it is reachable. |
| `fn UIPartHandle::get_mut<'t>(&self, scene: &'t mut Scene<'_>) -> Option<PartMut<'t>>` | A write view of the part while its UI is live. |
| `struct UiRef` | A UI, readable while the token is borrowed. |
| `const fn UiRef::handle(&self) -> UIHandle` | The handle naming this UI across frames. |
| `const fn UiRef::ui_id(&self) -> u32` | The id the UI was created with: the resource registry index of the archive its UID file is loaded from, `u32::MAX` for a UI that loads none. |
| `const fn UiRef::part_index(&self) -> u32` | The part index of the UI's UID file, the `<part_index:04x>` in `<name><part_index:04x>.uid`. |
| `fn UiRef::is_active(&self) -> bool` | Whether the UI has finished loading and its cleanup has not started; only then does the UI tick call its update. |
| `fn UiRef::is_drawn(&self) -> bool` | Whether the UI draws this frame: it is active, the drawn groups are all groups or share one with it, it is enabled, and its controller has parsed its parts. |
| `fn UiRef::name(&self) -> Option<String>` | The UI file name, `{name}{part_index:04x}.uid`. |
| `fn UiRef::archive_name(&self) -> Option<String>` | The name of the UI archive the UI was created from, as the resource registry names it. |
| `fn UiRef::class_name(&self) -> &'static str` | The name of the UI's class, such as `UICoreMenuItemBg`, found by its vtable; `<unknown>` for a vtable the class table does not list. |
| `fn UiRef::is_parsed(&self) -> bool` | Whether the controller has parsed its parts. |
| `fn UiRef::parts_count(&self) -> u32` | The number of parts of the UI's controller, 0 until it is parsed. |
| `fn UiRef::part(&self, index: u32) -> Option<PartRef<'t>>` | The part at `index` of the UI's controller. |
| `fn UiRef::parts(self) -> impl Iterator<Item = PartRef<'t>>` | The parts of the UI's controller in index order, none until it is parsed. |
| `fn UiRef::texture_hashes(&self) -> Vec<u32>` | Every texture hash the UI and its embedded UIs use, sorted, each once. |
| `struct UiMut` | A UI, writable while the `Scene` token is borrowed exclusively. |
| `fn UiMut::as_ref(&self) -> UiRef<'_>` | A read view that cannot outlive this write view. |
| `fn UiMut::part_mut(&mut self, index: u32) -> Option<PartMut<'_>>` | The part at `index` of the UI's controller, writable. |
| `struct PartRef` | A part, readable while the token is borrowed. |
| `const fn PartRef::handle(&self) -> UIPartHandle` | A handle naming this part across frames. |
| `const fn PartRef::index(&self) -> u32` | The part's index in its controller. |
| `const fn PartRef::layer_id(&self) -> u32` | The id the id table of the part's UID file gives it, 0 when the table lists it under none. |
| `fn PartRef::layer_type(&self) -> LayerType` | The kind of layer the part draws, from the tag its layer was created with. |
| `fn PartRef::is_visible(&self) -> bool` | Whether the part's own visible flag is set; drawing skips a part without it together with every part below it. |
| `fn PartRef::is_drawn(&self) -> bool` | Whether the part draws in its controller: it and every part above it are visible, since drawing skips a hidden part together with all parts below it. A parent chain longer than the part count is a cycle and draws nothing. |
| `fn PartRef::position(&self) -> (f32, f32, f32)` | The extra offset (x, y, z) each transform update adds to the part's translation on top of the layout and runtime translations. |
| `fn PartRef::size(&self) -> (f32, f32)` |  |
| `fn PartRef::texture_hash(&self) -> Option<u32>` | The texture hash an image or nine-grid part's layer holds, taken from its UID file when the part is created; `None` for other parts. |
| `fn PartRef::sprite_id(&self) -> Option<u32>` | The sprite id an image or nine-grid part's layer holds, taken from its UID file when the part is created; `None` for other parts. |
| `fn PartRef::parent(&self) -> Option<PartRef<'t>>` | The parent part inside the same controller. |
| `fn PartRef::depth(&self) -> u32` | Nesting depth below the controller's root parts; a parent chain longer than the part count is a cycle and counts as depth 0. |
| `fn PartRef::children(self) -> impl Iterator<Item = PartRef<'t>>` | Children inside the same controller; a sibling chain longer than the part count is a cycle and counts as none. |
| `fn PartRef::children_count(&self) -> usize` | The number of parts `Self::children` yields. |
| `fn PartRef::loc_uid_name(&self) -> Option<String>` | The UID name a container part embeds, without extension. |
| `fn PartRef::loc_part_index(&self) -> Option<u32>` | The part index of the UID file `<name><part_index:04x>.uid` a container part embeds, `None` for other parts. |
| `fn PartRef::loc_uid_filename(&self) -> Option<String>` | The UID file a container part embeds, with the language suffix. |
| `fn PartRef::embedded_parts_count(&self) -> u32` | Parts of the controller a container part links, when it is parsed. |
| `fn PartRef::embedded_part(&self, index: u32) -> Option<PartRef<'t>>` | The part at `index` of the controller a container part links; `None` past `MAX_DEPTH` containers. |
| `fn PartRef::embedded_parts(self) -> impl Iterator<Item = PartRef<'t>>` | The parts of the controller a container part links, in index order; none for other parts, an unparsed controller or past `MAX_DEPTH` containers. |
| `fn PartRef::uid_header(&self) -> *const UIDHeader` | The UID file the part was parsed from and samples its tracks from; null for a part not parsed from one. |
| `fn PartRef::entry_index(&self) -> Option<u32>` | The index of the layer entry in that UID file the part was parsed from. |
| `fn PartRef::world_axes(&self) -> ([[f32; 2]; 2], [f32; 2])` | Where the part's local x and y axes and its origin land in UI space, as the last transform update left them: the x and y rows of the 2D part of its world matrix, and its world position. |
| `fn PartRef::parent_axes(&self) -> [[f32; 2]; 2]` | The x and y rows of the 2D part of the matrix the part's local transform is taken into: its parent part's world matrix, or its controller's for a root part, with the parent's rotation or scale left out where the part ignores them. |
| `struct PartMut` | A part, writable while the `Scene` token is borrowed exclusively. |
| `fn PartMut::as_ref(&self) -> PartRef<'_>` | A read view that cannot outlive this write view. |
| `fn PartMut::set_visible(&mut self, visible: bool)` | Sets or clears the part's own visible flag; drawing skips a part without it together with every part below it. |
| `fn PartMut::layer_mut<T: UILayerDowncast>(&mut self) -> Option<&mut T>` | The part's layer as `T` when the part's tag names `T`. |
| `fn PartMut::set_position(&mut self, x: f32, y: f32, z: f32)` | Sets the extra offset each transform update adds to the part's translation on top of the layout and runtime translations. |
| `fn PartMut::set_sort_layer_recursive(&mut self, layer: u8)` | Gives `layer` as sort layer to this part, every part below it, and every part of the parsed controllers that container parts among them link. |
| `fn PartMut::embedded_part_mut(&mut self, index: u32) -> Option<PartMut<'_>>` | The part at `index` of the controller a container part links, writable. |

## `nierbindings::gameext::ui::head_icon`

The talk mark over an entity's head.

Source: [head_icon.rs](../../../../nams/nierbindings/src/gameext/ui/head_icon.rs)

| Item | What it does |
| --- | --- |
| `fn EntityHandle::request_talk_mark(mut self, _scene: &Scene<'_>, blocked: bool)` | Asks for the talk mark over this entity for this frame, with `blocked` in its form for an entity that cannot be talked to now; it shows after 16 frames of requests in a row at 60 fps of scene time and goes about 3 frames after they stop, only the last request of a frame counts, and nothing happens for a gone entity, while HUD requests are off or while the `NpcUIMask` scene state is set. |

## `nierbindings::gameext::ui::holders`

UI resource holders.

Source: [holders.rs](../../../../nams/nierbindings/src/gameext/ui/holders.rs)

| Item | What it does |
| --- | --- |
| `fn texture_atlases<'a>(_scene: &'a Scene<'_>) -> impl FusedIterator<Item = &'a cTextureContainer> + 'a` | The texture atlases of the loaded UI archives, first registered first: the order image and nine-grid layers search them. |
| `fn archive_records<'a>(_scene: &'a Scene<'_>) -> impl FusedIterator<Item = &'a cDataContainer> + 'a` | The records of the loaded UI archives, first registered first. |
| `fn message_controllers<'a>(_scene: &'a Scene<'_>) -> impl FusedIterator<Item = &'a cMsgCtrl> + 'a` | The message controllers of the loaded UI archives, first registered first. |
| `fn archive_record<'a>(scene: &'a Scene<'_>, name_crc: crc) -> Option<&'a cDataContainer>` | The record of the UI archive whose name hashes to `name_crc`; registering finds an archive's record the same way. |

## `nierbindings::gameext::ui::hud`

Read view of the player HUD manager.

Source: [hud.rs](../../../../nams/nierbindings/src/gameext/ui/hud.rs)

| Item | What it does |
| --- | --- |
| `struct PlayerHudRef` | Read view of the player HUD manager, valid while a UI token is borrowed. |
| `fn PlayerHudRef::of(_ui: &'t impl CanTouchUi) -> Self` | Borrows the player HUD manager for reading on a UI-capable thread. |
| `fn PlayerHudRef::is_shown(self) -> bool` | Whether the player HUD is currently flagged as shown. |
| `fn PlayerHudRef::purpose_index(self) -> i32` | Active objective indicator index tracked by the HUD. |
| `fn PlayerHudRef::drop_item_count(self) -> i32` | Number of queued item drop notifications pending display. |
| `fn PlayerHudRef::item_drop_delay_frames(self) -> f32` | Remaining delay in frames before adding the next item drop notification. |
| `fn PlayerHudRef::shown_log_message_count(self) -> usize` | Number of currently visible HUD log messages. |
| `fn PlayerHudRef::has_hp_gauge(self) -> bool` | Whether the player health gauge widget is allocated. |
| `fn PlayerHudRef::has_ap_gauge(self) -> bool` | Whether the player AP gauge widget is allocated. |
| `fn PlayerHudRef::has_shortcut_menu(self) -> bool` | Whether the playable quick-item shortcut menu widget is allocated. |
| `fn PlayerHudRef::has_damage_anim(self) -> bool` | Whether the damage vignette animation widget is allocated. |
| `fn PlayerHudRef::has_self_destruct_timer(self) -> bool` | Whether the self-destruct countdown timer widget is allocated. |
| `fn PlayerHudRef::has_spectrum_analyzer(self) -> bool` | Whether the sound spectrum analyzer widget is allocated. |
| `fn PlayerHudRef::has_ciws(self) -> bool` | Whether the enemy projectile warning widget is allocated. |
| `fn UIPlHudManager::trigger_damage_hud(&mut self)` | Activates the damage HUD widget and records its flag bit. |

## `nierbindings::gameext::ui::hud_visibility`

Visibility of the timed HUD elements.

Source: [hud_visibility.rs](../../../../nams/nierbindings/src/gameext/ui/hud_visibility.rs)

| Item | What it does |
| --- | --- |
| `fn HudElementVisibility::new(skill: HudSkill) -> Self` | A hidden element that needs the HUD chip `skill`; `Self::update` decides when it shows. |
| `fn HudElementVisibility::update(&mut self, _scene: &Scene<'_>, hold: bool) -> bool` | Updates the element once and returns whether it shows: hidden when the played character lacks its HUD chip, while the `PlayerUIMask` scene state is active, in script event mode and in other UI states; otherwise shown, with the HUD Control chip only while a 300-frame timer lasts, refilled by `hold` and lowered by the scene time scale on each update. |
| `fn HudElementVisibility::is_shown(&self) -> bool` | Whether the last update showed the element. |

## `nierbindings::gameext::ui::item_notice`

Item and gold lines of the HUD's notification log.

Source: [item_notice.rs](../../../../nams/nierbindings/src/gameext/ui/item_notice.rs)

| Item | What it does |
| --- | --- |
| `fn show_item_notice(_ui: &impl CanTouchUi, item: EItemId, not_added: bool)` | Puts the line for `item` into the HUD's notification log, the obtained line or with `not_added` the line for an item that could not be added, plus a line for each quest that asks for the item; nothing while HUD requests are off, and no item is added. |
| `fn show_gold_notice(_ui: &impl CanTouchUi, gold: i32)` | Adds `gold` to the pending gold line of the HUD's notification log, which shows the sum once 30 frames at 60 fps of scene time pass without another add; nothing for 0 or less or while HUD requests are off, and no money is added. |

## `nierbindings::gameext::ui::item_shortcut`

Source: [item_shortcut.rs](../../../../nams/nierbindings/src/gameext/ui/item_shortcut.rs)

| Item | What it does |
| --- | --- |
| `fn item_shortcut() -> Option<&'static mut cItemShortcut>` | The live shortcut UI, or `None` before the HUD is built. |
| `fn cItemShortcut::is_open(&self) -> bool` | Whether the menu is currently open. |
| `fn cItemShortcut::selected_descriptor(&self) -> Option<usize>` | Descriptor index backing the currently selected visible slot. |
| `fn cItemShortcut::step_selection(&mut self, delta: i32)` | Moves the selection by `delta`, clamped to the active slots. Works with the menu closed; the highlight animation only runs while it is open. |
| `fn cItemShortcut::use_selected_item(&mut self)` | Consumes the selected item: sound, `ItemManager::UseItem`, count refresh, player effect and slot rebuild. |

## `nierbindings::gameext::ui::item_thumbnails`

Source: [item_thumbnails.rs](../../../../nams/nierbindings/src/gameext/ui/item_thumbnails.rs)

| Item | What it does |
| --- | --- |
| `fn GameGlobals::pinned_item_thumbnail(&self) -> EItemId` | The item whose thumbnail is pinned, which unloading one item and releasing the unpinned thumbnails both leave loaded; `invalid` when none is. |
| `fn GameGlobals::set_pinned_item_thumbnail(&mut self, item_id: EItemId)` | Pins the thumbnail of `item_id` without loading it, `invalid` unpins; an id that has no thumbnail leaves the pin as it is. |
| `fn GameGlobals::story_texture_id(&mut self, weapon_id: EItemId) -> EItemId` | The thumbnail id of the story picture of weapon `weapon_id`, 11000 plus the picture's number; 10999, an id with no thumbnail, for an id without a story picture. |
| `fn GameGlobals::load_item_thumbnail(&mut self, item_id: EItemId) -> bool` | Starts loading the thumbnail of `item_id` into the ten-slot thumbnail cache, taking a free slot, else replacing a loaded one whose keep flag is 0, else one that is not done loading; true when it is cached or its load started, false for an id with no thumbnail or when no slot frees up. |
| `fn GameGlobals::unload_item_thumbnail(&mut self, item_id: EItemId)` | Releases the cached thumbnail of `item_id` and frees its slot; does nothing for the pinned item, four more protected ids, an id with no thumbnail or one not cached. |
| `fn GameGlobals::set_item_icon_ref_flag(&mut self, item_id: EItemId, flag: u32)` | Sets the keep flag of the cached thumbnail of `item_id`: while it is not 0, a load that needs a slot does not replace this thumbnail once it is loaded; does nothing when it is not cached. |
| `fn GameGlobals::is_thumbnail_ready(&mut self, item_id: EItemId) -> bool` | Whether the thumbnail of `item_id` is cached and done loading; false when it is not cached, true for `invalid` and every id that has no thumbnail. |
| `fn GameGlobals::release_unpinned_thumbnails(&mut self)` | Releases every cached thumbnail except the pinned item's and those of four more protected ids, and frees their slots. |
| `fn GameGlobals::release_all_thumbnails(&mut self)` | Releases every cached thumbnail and clears the pin and the four protected ids as well. |
| `fn GameGlobals::caught_fish_thumbnail_id(&self, index: i32) -> EItemId` | The thumbnail id of the fish at position `index` of the Intel menu's fish list, the fish number plus 8200; `invalid` past the end of the list or for an empty entry. |

## `nierbindings::gameext::ui::layers::img`

Source: [img.rs](../../../../nams/nierbindings/src/gameext/ui/layers/img.rs)

| Item | What it does |
| --- | --- |
| `unsafe fn PartMut::set_runtime_texture(&mut self, tex: *mut cTexture, width: f32, height: f32) -> bool` | Points an image part at a runtime texture of `width` x `height` pixels, sampled whole; `false` when the part is not an image. Safety: `tex` must stay alive until the part is cleared or the UI is gone. |
| `fn PartMut::clear_texture(&mut self)` | Detaches the texture of an image part. |
| `fn PartMut::set_flip_y(&mut self, flip: bool)` | Mirrors an image part top to bottom (`true`) or not (`false`); does nothing for a part of another layer type. |
| `fn cUILayerImage::apply_file_data(&mut self, data: &IMGLayerData)` |  |
| `fn cUILayerImage::to_file_data(&self) -> IMGLayerData` |  |
| `fn cUILayerImage::get_size(&self) -> (f32, f32)` | The width and height the image is drawn and laid out at, except while crop is on with a texture (then the sprite's size less the crop) or in render mode 1 (then the screen's size). |
| `fn cUILayerImage::set_size(&mut self, width: f32, height: f32)` | Sets the width and height the image is drawn and laid out at from the next render; they go unused while crop is on with a texture or in render mode 1. |
| `fn cUILayerImage::get_base_size(&self) -> (f32, f32)` | The width and height the UI file gives the image, kept when the drawn size changes; a sprite change asked to fit the picture without a box of its own sizes it from this one at the sprite's aspect. |
| `fn cUILayerImage::get_source_size(&self) -> (f32, f32)` | The size in texture pixels of the region the image takes from its texture (its sprite's, or a custom region), 100 x 100 when its texture was not found. |
| `fn cUILayerImage::get_anchor(&self) -> (i32, i32)` | Where the image sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there. |
| `fn cUILayerImage::set_anchor(&mut self, x: i32, y: i32)` | Sets where the image sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render. |
| `fn cUILayerImage::get_blend_state_index(&self) -> i32` | The blend state the quad draws with. |
| `fn cUILayerImage::set_blend_state_index(&mut self, index: i32)` | Sets the blend state the quad draws with from the next render; 1, 2 and 3 each pick their own, every other value the same default one. |
| `fn cUILayerImage::get_pivot_blend_mode(&self) -> i32` | 0, 1 or 2: how the texture blends at the pivot. |
| `fn cUILayerImage::set_pivot_blend_mode(&mut self, mode: i32)` | Sets the pivot blend mode from the next render; the quad is drawn only for 0, 1 and 2 and skipped for any other value. |
| `fn cUILayerImage::get_crop(&self) -> (f32, f32, f32, f32)` | The texture pixels cut off the sprite's left, top, right and bottom edges; they are cut from the drawn picture whether crop is on or not. |
| `fn cUILayerImage::set_crop(&mut self, left: f32, top: f32, right: f32, bottom: f32)` | Sets the texture pixels cut off the sprite's left, top, right and bottom edges from the next render. |
| `fn cUILayerImage::is_crop_enabled(&self) -> bool` | Whether the image, while it has a texture, is sized as its sprite less the crop instead of by its width and height. |
| `fn cUILayerImage::set_crop_enabled(&mut self, enabled: bool)` | Sizes the image, while it has a texture, as its sprite less the crop (`true`) or by its width and height (`false`) from the next render. |
| `fn cUILayerImage::get_effective_size(&self) -> (f32, f32)` | The size the image is laid out and drawn at outside render mode 1: with a texture and crop on the sprite's size less the crop (0 where the crop covers it), otherwise its width and height. |
| `fn cUILayerImage::is_flip_x(&self) -> bool` | Whether the image is mirrored left to right. |
| `fn cUILayerImage::is_flip_y(&self) -> bool` | Whether the image is mirrored top to bottom. |
| `fn cUILayerImage::set_flip_x(&mut self, flip: bool)` | Mirrors the image left to right (`true`) or not (`false`) from the next render. |
| `fn cUILayerImage::set_flip_y(&mut self, flip: bool)` | Mirrors the image top to bottom (`true`) or not (`false`) from the next render. |
| `fn cUILayerImage::set_flip(&mut self, x: bool, y: bool)` | Sets left-to-right (`x`) and top-to-bottom (`y`) mirroring of the image from the next render. |
| `fn cUILayerImage::get_render_mode(&self) -> i32` | How the image draws: 1 at the screen's size, 2 stepping each `Self::get_frame_count` UI ticks through the numbered sprites named like its sprite (while `Self::get_alpha_flag` is 0), any other value its sprite; a tile mode other than 0 draws tiles instead. |
| `fn cUILayerImage::set_render_mode(&mut self, mode: i32)` | Sets how the image draws (1 at the screen's size, 2 through its numbered sprites, other values its sprite) from the next UI tick and render. |
| `fn cUILayerImage::is_fullscreen(&self) -> bool` | Whether render mode is 1, in which the image is laid out at the screen's size instead of its own. |
| `fn cUILayerImage::get_tile_mode(&self) -> i32` | 0 draws the sprite once over the image's size; any other value fills that size with copies of the sprite, one per sprite-sized cell. |
| `fn cUILayerImage::set_tile_mode(&mut self, mode: i32)` | Sets whether the image draws its sprite once (0) or fills its size with sprite-sized copies (other values) from the next render. |
| `fn cUILayerImage::is_tiled(&self) -> bool` | Whether tile mode is not 0, so the image fills its size with sprite-sized copies of its sprite. |
| `fn cUILayerImage::get_frame_count(&self) -> i32` | In render mode 2, how many UI ticks each numbered sprite stays before the next one shows. |
| `fn cUILayerImage::set_frame_count(&mut self, count: i32)` | Sets how many UI ticks each numbered sprite stays in render mode 2; values below 1 become 1. |
| `fn cUILayerImage::get_anim_speed(&self) -> f32` |  |
| `fn cUILayerImage::set_anim_speed(&mut self, speed: f32)` |  |
| `fn cUILayerImage::is_animated(&self) -> bool` | Whether the frame count is above 1, so a render-mode-2 image keeps each numbered sprite for more than one UI tick; it does not tell whether the image changes sprites. |
| `fn cUILayerImage::get_texture_hash(&self) -> u32` | The hash of the atlas texture the UI file names; the texture is looked up from it when the UI is created and whenever the sprite changes. |
| `fn cUILayerImage::get_sprite_id(&self) -> u32` | The id of the sprite the UI file names on that texture; it stays when sprite keys or a render-mode-2 series show other sprites. |
| `fn cUILayerImage::has_texture(&self) -> bool` | Whether the layer holds a texture; without one it draws a stand-in texture whole and, outside render mode 1, is sized by its width and height. |
| `fn cUILayerImage::texture_raw(&self) -> *mut cTexture` | Raw pointer to the texture currently bound to the layer, or null when none is bound. |
| `fn cUILayerImage::set_texture_raw(&mut self, tex: *mut cTexture)` | Points the layer at `tex` (null for none) from the next render, keeping the atlas offset and source size of the previous picture; nothing keeps `tex` alive. |
| `fn cUILayerImage::set_runtime_texture(&mut self, tex: *mut cTexture, width: f32, height: f32)` | Point the layer at a runtime texture of the given pixel size and make it sample the whole texture (source size = texture size, no atlas offset or crop) so UVs resolve to 0..1. Use for a full-frame runtime surface. |
| `fn cUILayerImage::get_atlas_offset(&self) -> (f32, f32)` | Where the picture's region starts on the texture, in texture pixels. |
| `fn cUILayerImage::set_atlas_offset(&mut self, x: f32, y: f32)` | Moves the start of the picture's region on the texture, in texture pixels, from the next render. |
| `fn cUILayerImage::get_alpha_flag(&self) -> u8` | Non-zero: each UI tick takes the sprite from the playing animation's sprite keys (the UI file's sprite where none applies) instead of from a render-mode-2 series. |
| `fn cUILayerImage::set_alpha_flag(&mut self, flag: u8)` | Makes each UI tick take the sprite from the playing animation's sprite keys (non-zero) or leave it to the render mode (0). |
| `fn cUILayerImage::get_texture_flags(&self) -> u32` |  |
| `fn cUILayerImage::set_texture_flags(&mut self, flags: u32)` |  |
| `fn cUILayerImage::calc_uvs(&self) -> (f32, f32, f32, f32)` |  |
| `fn cUILayerImage::calc_anchor_offset_x(&self) -> f32` | The x offset of the image's left edge from the part's position for its anchor: 0, minus half or minus all of the width of `Self::get_effective_size` for anchor 0, 1 or 2. |
| `fn cUILayerImage::calc_anchor_offset_y(&self) -> f32` | The y offset of the image's top edge from the part's position for its anchor: 0, minus half or minus all of the height of `Self::get_effective_size` for anchor 0, 1 or 2. |

## `nierbindings::gameext::ui::layers::loc`

Source: [loc.rs](../../../../nams/nierbindings/src/gameext/ui/layers/loc.rs)

| Item | What it does |
| --- | --- |
| `fn cUILayerLocator::apply_file_data(&mut self, data: &LOCLayerData)` | Puts the values of a LOC entry of a UI file into the layer, the name cut at 16 bytes; the embedded UI is not created again. |
| `fn cUILayerLocator::to_file_data(&self) -> LOCLayerData` | The layer's values as a LOC entry of a UI file, the name cut at 16 bytes. |
| `fn cUILayerLocator::get_uid_name(&self) -> &str` | The name of the UI archive the layer embeds a UI file from, up to its first NUL. |
| `fn cUILayerLocator::set_uid_name(&mut self, name: &str)` | Sets the name of the UI archive to embed a UI file from, cut to 31 bytes; it is read only when the UI is created. |
| `fn cUILayerLocator::get_part_index(&self) -> u8` | The low byte of the number of the UID file the layer embeds from its archive (`<archive><number as 4 hex digits>.uid`); `Self::get_flags` are its upper bytes. |
| `fn cUILayerLocator::set_part_index(&mut self, index: u8)` | Sets the low byte of the number of the UID file to embed from the archive; it is read only when the UI is created. |
| `fn cUILayerLocator::get_default_anim_index(&self) -> i32` | The animation the embedded UI starts playing when it is created; a negative value starts none. |
| `fn cUILayerLocator::set_default_anim_index(&mut self, index: i32)` | Sets the animation the embedded UI starts playing when it is created (negative for none); it is read only then. |
| `fn cUILayerLocator::get_flags(&self) -> (u8, u8, u8)` | The second, third and fourth byte, low to high, of the number of the UID file the layer embeds; `Self::get_part_index` is the first. |
| `fn cUILayerLocator::set_flags(&mut self, flag2: u8, flag3: u8, flag4: u8)` | Sets the second, third and fourth byte of the number of the UID file to embed; they are read only when the UI is created. |
| `fn cUILayerLocator::is_loaded(&self) -> bool` | Whether the embedded UI exists: `false` when its UID file was not found or did not parse. |
| `fn cUILayerLocator::get_impl(&self) -> Option<&cUICtrlImpl>` | The controller of the embedded UI, `None` when it does not exist. |
| `fn cUILayerLocator::get_impl_mut(&mut self) -> Option<&mut cUICtrlImpl>` | The controller of the embedded UI for changes, `None` when it does not exist. |

## `nierbindings::gameext::ui::layers::msg`

Source: [msg.rs](../../../../nams/nierbindings/src/gameext/ui/layers/msg.rs)

| Item | What it does |
| --- | --- |
| `struct MessageLayout` | What a message layer laid out from the messages in its slots: the sizes it measured and the glyphs it batched per texture, which is what it draws from. |
| `fn cUILayerMessage::layout(&self) -> MessageLayout` | What the layer measured and batched at its last layout, which every render and bounds query redoes; `line_widths` and `line_heights` hold each slot's width and height in turn, and `multiple_lines` is whether a slot after the first holds a message. |
| `fn cUILayerMessage::apply_file_data(&mut self, data: &MSGLayerData)` |  |
| `fn cUILayerMessage::to_file_data(&self) -> MSGLayerData` |  |
| `fn cUILayerMessage::get_anchor(&self) -> (i32, i32)` | Where the text sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there; along x each line is placed on its own unless a slot after the first holds a message. |
| `fn cUILayerMessage::get_letter_spacing(&self) -> f32` | The extra space after every letter but the last of a line. |
| `fn cUILayerMessage::get_line_spacing(&self) -> f32` | The extra space between two lines of a slot. |
| `fn cUILayerMessage::get_shadow_offset(&self) -> (f32, f32)` | Where the shadow pass (pass 0) draws, relative to the main pass (pass 1). |
| `fn cUILayerMessage::get_total_size(&self) -> (f32, f32)` | The width and height of the text at its last layout, which every render and bounds query redoes, before the part's scale: the slots' widths side by side with their spacing, and the height of the first slot's lines. |
| `fn cUILayerMessage::get_max_line_height(&self) -> f32` |  |
| `fn cUILayerMessage::get_line_count(&self) -> i32` | The number of lines all slots laid out at the last layout. |
| `fn cUILayerMessage::get_visible_letter_count(&self) -> u32` | How many letters the layer draws, all of them when the top bit is set; while `Self::get_alpha_flag` is 0 each UI tick sets it from the part's letter-by-letter reveal, or to `u32::MAX` without one. |
| `fn cUILayerMessage::uses_event_ids(&self) -> bool` | Whether the slots name their messages by event hash (`Self::get_event_ids`) instead of by sequence number (`Self::get_seq_numbers`). |
| `fn cUILayerMessage::get_event_ids(&self) -> &[u32; 8]` | The event hash each of the eight slots names in the UI file, turned into the slots' messages when the layer gets its message controller while `Self::uses_event_ids` is on; loading a message into a slot leaves them as they are. |
| `fn cUILayerMessage::get_seq_numbers(&self) -> &[u32; 8]` | The message sequence number each of the eight slots names in the UI file, turned into the slots' messages when the layer gets its message controller while `Self::uses_event_ids` is off. |
| `fn cUILayerMessage::get_slot_spacing(&self) -> &[f32; 8]` | Per slot, the space `Self::get_total_size`'s width adds before that slot's text; the first entry is unused and loads as 0. |
| `fn cUILayerMessage::get_paragraph_index(&self) -> i32` | Which paragraph of each slot's message the layer shows. |
| `fn cUILayerMessage::get_alpha_flag(&self) -> i32` | Non-zero: each UI tick sets the letter and line spacing from the playing animation's keys where it has some; 0: each UI tick sets `Self::get_visible_letter_count` from the part's letter-by-letter reveal. |
| `fn cUILayerMessage::has_multiple_lines(&self) -> bool` | Whether a slot after the first held a message at the last layout, which also keeps lines from being placed one by one; one slot of several lines gives `false`. |
| `fn cUILayerMessage::get_line_widths(&self) -> &[f32; 8]` | The width and height of slots 0 to 3 at the last layout, interleaved `[w0, h0, w1, h1, w2, h2, w3, h3]`: the widest line, and the lines' heights with the line spacing between them. |
| `fn cUILayerMessage::get_line_heights(&self) -> &[f32; 8]` | The width and height of slots 4 to 7 at the last layout, interleaved `[w4, h4, w5, h5, w6, h6, w7, h7]`: the widest line, and the lines' heights with the line spacing between them. |
| `fn cUILayerMessage::get_letter_counts(&self) -> &[i32; 8]` | How many letters each of the eight slots laid out at the last layout. |
| `fn cUILayerMessage::get_color(&self, slot: usize) -> Option<(f32, f32, f32, f32)>` | The RGBA color, 0 to 1 per channel, of pass `slot`: 0 the shadow pass drawn at the shadow offset, 1 the main pass; `None` for any other value. |
| `fn cUILayerMessage::get_render_params(&self, slot: usize) -> Option<&MSGRenderParams>` | The draw settings of pass `slot` (0 the shadow pass, 1 the main pass), `None` for any other value: `alignMode` is the pass's pivot blend mode, and `unknown_0x4` and `unknown_0x8` are read as integers, its blend state and texture flags. |
| `fn cUILayerMessage::set_anchor(&mut self, x: i32, y: i32)` | Sets where the text sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render. |
| `fn cUILayerMessage::set_letter_spacing(&mut self, spacing: f32)` | Sets the extra space after every letter but the last of a line from the next layout; while `Self::get_alpha_flag` is non-zero the playing animation's keys overwrite it each UI tick. |
| `fn cUILayerMessage::set_line_spacing(&mut self, spacing: f32)` | Sets the extra space between two lines of a slot from the next layout; while `Self::get_alpha_flag` is non-zero the playing animation's keys overwrite it each UI tick. |
| `fn cUILayerMessage::set_shadow_offset(&mut self, x: f32, y: f32)` | Sets where the shadow pass (pass 0) draws relative to the main pass from the next render. |
| `fn cUILayerMessage::set_alpha_flag(&mut self, flag: i32)` | Makes each UI tick set the letter and line spacing from the playing animation's keys (non-zero), or set the visible letter count from the part's letter-by-letter reveal (0). |
| `fn cUILayerMessage::set_paragraph_index(&mut self, index: i32)` | Picks which paragraph of each slot's message the layer shows from the next layout; a slot whose message has no such paragraph shows nothing. |
| `fn cUILayerMessage::set_visible_letter_count(&mut self, count: u32)` | Sets how many letters the layer draws (all with the top bit set); while `Self::get_alpha_flag` is 0 the next UI tick replaces it. |
| `fn cUILayerMessage::set_color(&mut self, slot: usize, r: f32, g: f32, b: f32, a: f32)` | Sets the RGBA color, 0 to 1 per channel, of pass `slot` (0 the shadow pass, 1 the main pass) from the next render; any other `slot` does nothing. |
| `fn cUILayerMessage::set_align_mode(&mut self, slot: usize, mode: i32)` | Sets the pivot blend mode of pass `slot` (0 the shadow pass, 1 the main pass) from the next render, the pass drawing only for 0, 1 and 2; any other `slot` does nothing. |
| `fn cUILayerMessage::get_mcd_name(&self) -> Option<&str>` | The name of the message file whose controller the layer got when the UI was created; `None` when it is not UTF-8. |
| `fn cUILayerMessage::get_msg_ctrl(&self) -> Option<&cMsgCtrl>` | The message controller the layer takes its messages and glyphs from, `None` without one. |
| `fn cUILayerMessage::get_msg_ctrl_mut(&mut self) -> Option<&mut cMsgCtrl>` | The message controller the layer takes its messages and glyphs from, for changes; `None` without one. |
| `fn cUILayerMessage::load_string_by_hash(&mut self, slot: u32, event_hash: u32) -> bool` | Shows in slot `slot` (0 to 7) the message of the event hashing to `event_hash` from the next layout; `false` changing nothing without a message controller or for a slot past 7, and `false` with the slot emptied when no message has that event. |
| `fn cUILayerMessage::load_string(&mut self, event_hash: u32) -> bool` | Shows in slot 0 the message of the event hashing to `event_hash`; `Self::load_string_by_hash` gives the cases. |
| `fn cUILayerMessage::get_total_letter_count(&self) -> i32` | How many letters all slots laid out at the last layout. |
| `fn cUILayerMessage::get_typewriter_progress(&self) -> f32` | The visible letter count over the letters laid out at the last layout, 1 without letters; far above 1 while the count holds the all-letters value. |
| `fn cUILayerMessage::set_typewriter_progress(&mut self, progress: f32)` | Sets the visible letter count to `progress` (clamped to 0..1) of the letters laid out at the last layout; while `Self::get_alpha_flag` is 0 the next UI tick replaces it. |
| `fn cUILayerMessage::show_all_text(&mut self)` | Sets the visible letter count to the letters laid out at the last layout; while `Self::get_alpha_flag` is 0 the next UI tick replaces it. |
| `fn cUILayerMessage::hide_all_text(&mut self)` | Sets the visible letter count to 0 so no letter draws; while `Self::get_alpha_flag` is 0 the next UI tick replaces it. |
| `fn cUILayerMessage::is_text_complete(&self) -> bool` | Whether the visible letter count reaches the letters laid out at the last layout, the all-letters value included. |
| `fn cUILayerMessage::mcd(&self) -> Option<McdFile>` | The message file the layer's controller holds, as the layout reads it. |
| `fn cUILayerMessage::get_text(&self, slot: usize) -> Option<String>` | The lines of the paragraph the layer shows for `slot`, from the message loaded into it; `None` while the slot holds no message or the paragraph is not plain text of its font. |
| `fn cUILayerMessage::get_text_slot0(&self) -> Option<String>` | The text the layer shows for slot 0; `None` in the cases `Self::get_text` lists. |
| `fn cUILayerMessage::get_all_text(&self) -> Option<String>` | The texts of every slot that holds a message, in slot order, one per line. |
| `fn cUILayerMessage::has_text(&self) -> bool` | Whether the layer has a message controller and laid out at least one letter at its last layout. |

## `nierbindings::gameext::ui::layers::msk`

Source: [msk.rs](../../../../nams/nierbindings/src/gameext/ui/layers/msk.rs)

| Item | What it does |
| --- | --- |
| `fn cUILayerMask::apply_file_data(&mut self, data: &MSKLayerData)` | Puts the values of an MSK entry of a UI file into the layer. |
| `fn cUILayerMask::to_file_data(&self) -> MSKLayerData` | The layer's values as an MSK entry of a UI file. |
| `fn cUILayerMask::get_mask_size(&self) -> (f32, f32)` | The width and height of a rectangle mask before the part's scale; a texture mask does not use them. |
| `fn cUILayerMask::set_mask_size(&mut self, width: f32, height: f32)` | Sets the width and height of a rectangle mask before the part's scale, from the next render. |
| `fn cUILayerMask::get_anchor(&self) -> (i32, i32)` | Where a rectangle mask sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there. |
| `fn cUILayerMask::set_anchor(&mut self, x: i32, y: i32)` | Sets where a rectangle mask sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render. |
| `fn cUILayerMask::is_rect_mask(&self) -> bool` | Masks with a rectangle; otherwise with the mask texture. |
| `fn cUILayerMask::set_rect_mask(&mut self, rect: bool)` | Makes the layer mask with a rectangle (`true`) or with its mask texture (`false`) from the next render. |
| `fn cUILayerMask::uses_full_alpha(&self) -> bool` | Masks with the full color, alpha included; otherwise with the color alone. |
| `fn cUILayerMask::set_full_alpha(&mut self, full_alpha: bool)` | Turns full alpha on or off from the next render; a texture mask then draws with alpha 255 or 0. |
| `fn cUILayerMask::get_mask_color(&self) -> u32` | The mask color the prim draws with. |
| `fn cUILayerMask::get_texture_index(&self) -> i32` | Which mask texture a texture mask uses. |
| `fn cUILayerMask::set_texture_index(&mut self, index: i32)` | Picks the mask texture a texture mask uses from the next render. |

## `nierbindings::gameext::ui::layers::nine_grid`

Source: [nine_grid.rs](../../../../nams/nierbindings/src/gameext/ui/layers/nine_grid.rs)

| Item | What it does |
| --- | --- |
| `fn cUILayer9Grid::apply_file_data(&mut self, data: &NineGDLayerData)` | Puts the values of a 9GD entry of a UI file into the layer; its texture and sprite are not looked up again. |
| `fn cUILayer9Grid::to_file_data(&self) -> NineGDLayerData` | The layer's values as a 9GD entry of a UI file. |
| `fn cUILayer9Grid::get_center_size(&self) -> (f32, f32)` | The width and height of the grid's middle before the part's scale; the sprite's size takes its place while sprite size is on and the layer has a texture. |
| `fn cUILayer9Grid::set_center_size(&mut self, width: f32, height: f32)` | Sets the width and height of the grid's middle before the part's scale, from the next render. |
| `fn cUILayer9Grid::get_border_size(&self) -> (f32, f32)` | The width of the left and right edges and the height of the top and bottom edges; the grid's bounds count them without the part's scale. |
| `fn cUILayer9Grid::set_border_size(&mut self, width: f32, height: f32)` | Sets the width of the left and right edges and the height of the top and bottom edges from the next render. |
| `fn cUILayer9Grid::get_anchor(&self) -> (i32, i32)` | Where the grid sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there. |
| `fn cUILayer9Grid::set_anchor(&mut self, x: i32, y: i32)` | Sets where the grid sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render. |
| `fn cUILayer9Grid::get_blend_state_index(&self) -> i32` | The blend state the slices draw with. |
| `fn cUILayer9Grid::set_blend_state_index(&mut self, index: i32)` | Sets the blend state the slices draw with from the next render; 1, 2 and 3 each pick their own, every other value the same default one. |
| `fn cUILayer9Grid::get_pivot_blend_mode(&self) -> i32` | 0, 1 or 2: how the texture blends at the pivot. |
| `fn cUILayer9Grid::set_pivot_blend_mode(&mut self, mode: i32)` | Sets the pivot blend mode from the next render; the grid is drawn only for 0, 1 and 2 and skipped for any other value. |
| `fn cUILayer9Grid::is_flip_x(&self) -> bool` | Whether the grid's picture is mirrored left to right. |
| `fn cUILayer9Grid::is_flip_y(&self) -> bool` | Whether the grid's picture is mirrored top to bottom. |
| `fn cUILayer9Grid::set_flip_x(&mut self, flip: bool)` | Mirrors the grid's picture left to right (`true`) or not (`false`) from the next render. |
| `fn cUILayer9Grid::set_flip_y(&mut self, flip: bool)` | Mirrors the grid's picture top to bottom (`true`) or not (`false`) from the next render. |
| `fn cUILayer9Grid::set_flip(&mut self, x: bool, y: bool)` | Sets left-to-right (`x`) and top-to-bottom (`y`) mirroring of the grid's picture from the next render. |
| `fn cUILayer9Grid::get_scale_mode(&self) -> u8` | 0: the edges are added around the scaled middle; any other value: the grid covers only the scaled middle, with the edges inside it. |
| `fn cUILayer9Grid::set_scale_mode(&mut self, mode: u8)` | Sets whether the edges are added around the scaled middle (0) or sit inside it (other values) from the next render. |
| `fn cUILayer9Grid::is_fixed_border_mode(&self) -> bool` | Whether scale mode is 0, in which the grid covers its scaled middle plus an edge on each side. |
| `fn cUILayer9Grid::is_proportional_mode(&self) -> bool` | Whether scale mode is not 0, in which the grid covers only its scaled middle and the edges sit inside it. |
| `fn cUILayer9Grid::uses_sprite_size(&self) -> bool` | Whether the middle takes the sprite's size instead of the center size while the layer has a texture. |
| `fn cUILayer9Grid::set_use_sprite_size(&mut self, use_sprite: bool)` | Makes the middle take the sprite's size (`true`) or the center size (`false`) while the layer has a texture, from the next render. |
| `fn cUILayer9Grid::get_source_size(&self) -> (f32, f32)` | The size in texture pixels of the region the grid takes from its texture (its sprite's, or a custom region), 100 x 100 when its texture was not found. |
| `fn cUILayer9Grid::get_texture_hash(&self) -> u32` | The hash of the atlas texture the UI file names; the texture is looked up from it when the UI is created and whenever the sprite changes. |
| `fn cUILayer9Grid::get_sprite_id(&self) -> u32` | The id of the sprite the UI file names on that texture; it stays when sprite keys show other sprites. |
| `fn cUILayer9Grid::has_texture(&self) -> bool` | Whether the layer holds a texture; without one the middle takes the center size even with sprite size on. |
| `fn cUILayer9Grid::texture_raw(&self) -> *mut cTexture` | Raw pointer to the texture currently bound to the layer, or null when none is bound. |
| `fn cUILayer9Grid::get_atlas_offset(&self) -> (f32, f32)` | Where the picture's region starts on the texture, in texture pixels. |
| `fn cUILayer9Grid::set_atlas_offset(&mut self, x: f32, y: f32)` | Moves the start of the picture's region on the texture, in texture pixels, from the next render. |
| `fn cUILayer9Grid::get_texture_flags(&self) -> u8` |  |
| `fn cUILayer9Grid::set_texture_flags(&mut self, flags: u8)` |  |
| `fn cUILayer9Grid::get_alpha_flag(&self) -> u8` | Non-zero: each UI tick takes the grid's sprite from the playing animation's sprite keys, the UI file's sprite where none applies. |
| `fn cUILayer9Grid::set_alpha_flag(&mut self, flag: u8)` | Makes each UI tick take the grid's sprite from the playing animation's sprite keys (non-zero) or leave it (0). |
| `fn cUILayer9Grid::get_effective_center_size(&self) -> (f32, f32)` | The size of the grid's middle before the part's scale: the sprite's size with a texture and sprite size on, otherwise the center size. |
| `fn cUILayer9Grid::get_total_size(&self) -> (f32, f32)` | The size the grid covers at a part scale of 1: the middle alone in a scale mode other than 0, the middle plus an edge on each side in scale mode 0. |
| `fn cUILayer9Grid::calc_size_at_scale(&self, scale_x: f32, scale_y: f32) -> (f32, f32)` | The size the grid covers at a part scale of `scale_x` x `scale_y`: the scaled middle, plus an unscaled edge on each side in scale mode 0. |
| `fn cUILayer9Grid::get_quad_count(&self) -> i32` | The number of quads the grid sets up to draw, counted per axis from the center and border sizes (sprite size not used): 3 when both are non-zero, 1 with only the center, 2 with only the border, 0 with neither. |
| `fn cUILayer9Grid::calc_anchor_offset_x(&self, total_width: f32) -> f32` | The x offset of the left edge of a grid `total_width` wide from the part's position for the grid's anchor: 0, minus half or minus all of it for anchor 0, 1 or 2. |
| `fn cUILayer9Grid::calc_anchor_offset_y(&self, total_height: f32) -> f32` | The y offset of the top edge of a grid `total_height` tall from the part's position for the grid's anchor: 0, minus half or minus all of it for anchor 0, 1 or 2. |

## `nierbindings::gameext::ui::layers::str`

Source: [str.rs](../../../../nams/nierbindings/src/gameext/ui/layers/str.rs)

| Item | What it does |
| --- | --- |
| `fn cUILayerString::apply_file_data(&mut self, data: &STRLayerData)` | Puts the values of an STR entry of a UI file into the layer, the stored pivot blend modes turned into the ones the layer holds; the text and its message controller stay. |
| `fn cUILayerString::to_file_data(&self) -> STRLayerData` | The layer's values as an STR entry of a UI file, the pivot blend modes turned back into the stored ones. |
| `fn cUILayerString::get_anchor(&self) -> (i32, i32)` | Where the text sits on the part's position per axis: 0 starts there, 1 is centered on it, 2 ends there. |
| `fn cUILayerString::set_anchor(&mut self, h: i32, v: i32)` | Sets where the text sits on the part's position per axis (0 starts there, 1 centered on it, 2 ends there) from the next render. |
| `fn cUILayerString::get_letter_spacing(&self) -> f32` | The extra space after every letter but the last. |
| `fn cUILayerString::set_letter_spacing(&mut self, spacing: f32)` | Sets the extra space after every letter but the last from the next render; while `Self::get_alpha_flag` is non-zero the playing animation's keys overwrite it each UI tick. |
| `fn cUILayerString::get_font_id(&self) -> u32` | The glyph set of the message font the digits come from. |
| `fn cUILayerString::set_font_id(&mut self, font_id: u32)` | Picks the glyph set of the message font the layer's characters come from, from the next render. |
| `fn cUILayerString::get_shadow_offset(&self) -> (f32, f32)` | Where the shadow pass draws, relative to the main pass. |
| `fn cUILayerString::set_shadow_offset(&mut self, x: f32, y: f32)` | Sets where the shadow pass draws relative to the main pass from the next render. |
| `fn cUILayerString::get_total_size(&self) -> (f32, f32)` | The width and height of the text at its last layout, which every render and bounds query redoes, before the part's scale. |
| `fn cUILayerString::get_alpha_flag(&self) -> i32` | Non-zero: each UI tick sets the letter spacing, and the unnamed value stored after it, from the playing animation's keys where it has some. |
| `fn cUILayerString::set_alpha_flag(&mut self, flag: i32)` | Makes each UI tick set the letter spacing, and the unnamed value stored after it, from the playing animation's keys (non-zero) or leave them (0). |
| `fn cUILayerString::get_shadow_params(&self) -> &STRRenderParams` | The pivot blend mode, blend state, texture flags and color of the shadow pass, which draws first, at the shadow offset. |
| `fn cUILayerString::get_shadow_params_mut(&mut self) -> &mut STRRenderParams` | The pivot blend mode, blend state, texture flags and color of the shadow pass for changes, read at every render. |
| `fn cUILayerString::get_main_params(&self) -> &STRRenderParams` | The pivot blend mode, blend state, texture flags and color of the main pass, which draws after the shadow pass at the part's position. |
| `fn cUILayerString::get_main_params_mut(&mut self) -> &mut STRRenderParams` | The pivot blend mode, blend state, texture flags and color of the main pass for changes, read at every render. |
| `fn cUILayerString::get_shadow_color(&self) -> (f32, f32, f32, f32)` | The RGBA color of the shadow pass, 0 to 1 per channel. |
| `fn cUILayerString::set_shadow_color(&mut self, r: f32, g: f32, b: f32, a: f32)` | Sets the RGBA color of the shadow pass, 0 to 1 per channel, from the next render. |
| `fn cUILayerString::get_main_color(&self) -> (f32, f32, f32, f32)` | The RGBA color of the main pass, 0 to 1 per channel. |
| `fn cUILayerString::set_main_color(&mut self, r: f32, g: f32, b: f32, a: f32)` | Sets the RGBA color of the main pass, 0 to 1 per channel, from the next render. |
| `fn cUILayerString::get_string(&self) -> String` | The text the layer holds, each byte read as one character; with the number placeholder on, laying it out may have turned a `1` in it into `#`. |
| `fn cUILayerString::set_string(&mut self, s: &str)` | Puts `s` into the layer and counts its glyphs; characters past the buffer are dropped, and a text holding a NUL changes nothing. |
| `fn cUILayerString::get_string_length(&self) -> usize` | The number of characters of the text, counted when it was set. |
| `fn cUILayerString::get_non_space_char_count(&self) -> u32` | The number of characters of the text other than spaces, counted when it was set. |
| `fn cUILayerString::has_string(&self) -> bool` | Whether the layer holds any text. |
| `fn cUILayerString::uses_number_placeholder(&self) -> bool` | Whether laying out the text turns its first `1` into `#` when the text holds no `#`, no digit comes before that `1` and it is not the last character. |
| `fn cUILayerString::set_use_number_placeholder(&mut self, use_placeholder: bool)` | Turns on or off the `1` to `#` replacement `Self::uses_number_placeholder` describes, from the next layout. |
| `fn cUILayerString::get_shadow_pivot_blend_mode(&self) -> i32` | The pivot blend mode of the shadow pass, as the layer holds it. |
| `fn cUILayerString::set_shadow_pivot_blend_mode(&mut self, mode: i32)` | Sets the pivot blend mode of the shadow pass from the next render; the pass draws only for 0, 1 and 2. |
| `fn cUILayerString::get_main_pivot_blend_mode(&self) -> i32` | The pivot blend mode of the main pass, as the layer holds it; the pass draws only for 0, 1 and 2. |
| `fn cUILayerString::set_main_pivot_blend_mode(&mut self, mode: i32)` | Sets the pivot blend mode of the main pass from the next render; the pass draws only for 0, 1 and 2. |
| `fn cUILayerString::is_shadow_enabled(&self) -> bool` | Whether the shadow pass's pivot blend mode is not 0; the pass draws for 0, 1 and 2 and is skipped for any other value, so this does not tell whether it draws. |
| `fn cUILayerString::is_main_enabled(&self) -> bool` | Whether the main pass's pivot blend mode is not 0; the pass draws for 0, 1 and 2 and is skipped for any other value, so this does not tell whether it draws. |

## `nierbindings::gameext::ui::layers::txt`

Source: [txt.rs](../../../../nams/nierbindings/src/gameext/ui/layers/txt.rs)

| Item | What it does |
| --- | --- |
| `fn cUILayerText::apply_file_data(&mut self, data: &TXTLayerData)` |  |
| `fn cUILayerText::to_file_data(&self) -> TXTLayerData` |  |
| `fn cUILayerText::get_text(&self) -> Option<String>` | The characters of the layer's text layout up to the first NUL, each UTF-16 unit taken alone (surrogate halves dropped); `None` without a layout, empty when it has no character data. |
| `fn cUILayerText::get_char_count(&self) -> usize` | The number of characters in the layer's text layout, 0 without a layout. |
| `fn cUILayerText::get_line_count(&self) -> u16` | The number of lines in the layer's text layout, 0 without a layout. |
| `fn cUILayerText::get_text_bounds(&self) -> Option<(u32, u32)>` | The width and height the layer's bounds take from its text layout, before the part's scale; `None` without a layout. |
| `fn cUILayerText::get_total_bounds(&self) -> Option<(u32, u32)>` | The width and height covering every character of the layer's text layout; `None` without a layout. |
| `fn cUILayerText::has_text(&self) -> bool` | Whether the layer holds a finished text layout. |

## `nierbindings::gameext::ui::logmess`

The notification log: the lines that appear when the player obtains an item or a quest moves on.

Source: [logmess.rs](../../../../nams/nierbindings/src/gameext/ui/logmess.rs)

| Item | What it does |
| --- | --- |
| `fn sLogCtrl::new(time_in_frames: f32, msg: &str, typ: sLogCtrlType) -> Self` | Constructor prototype, msg has a max length of 16 or 17 |

## `nierbindings::gameext::ui::map`

Minimap, world map markers, waypoints, and pause-map inspection and control.

Source: [map.rs](../../../../nams/nierbindings/src/gameext/ui/map.rs)

| Item | What it does |
| --- | --- |
| `enum MapMarkerBucket` | Marker storage bucket inside the map marker manager. |
| `enum MapIconCategory` | Filterable world-map and minimap icon category. |
| `const fn MapIconCategory::from_raw(raw: u32) -> Option<Self>` | Converts a raw category index (`1..=11`) to a `MapIconCategory`. |
| `const fn MapIconCategory::raw(self) -> u32` | Raw numeric category index. |
| `enum PauseMapState` | State of the 3D pause-map controller. |
| `const fn PauseMapState::from_raw(raw: i32) -> Option<Self>` | Converts a raw state value into a `PauseMapState`. |
| `enum PauseMapRequest` | Pending mode request for the 3D pause-map controller. |
| `const fn PauseMapRequest::from_raw(raw: i32) -> Option<Self>` | Converts a raw request value into a `PauseMapRequest`. |
| `enum MinimapVisibilityState` | Visibility state machine step of the HUD minimap. |
| `const fn MinimapVisibilityState::from_raw(raw: i32) -> Option<Self>` | Converts a raw visibility state value into a `MinimapVisibilityState`. |
| `struct MapMarkerSnapshot` | Owned snapshot of a map marker entry. |
| `const fn MapMarkerSnapshot::is_area(&self) -> bool` | Whether this marker renders as an area circle rather than a point icon. |
| `const fn MapMarkerSnapshot::is_fast_travel_unlocked(&self) -> bool` | Whether the fast-travel unlocked bit is set on this marker. |
| `struct MapWaypointSnapshot` | Owned snapshot of the custom map waypoint. |
| `struct MapMarkerRef` | Read-only view of one map marker entry, valid while the `Scene` token is borrowed. |
| `fn MapMarkerRef::position(self) -> cVec3` | World-space position of this marker. |
| `fn MapMarkerRef::puid_id(self) -> u32` | Owner identifier stored in this marker's Puid. |
| `fn MapMarkerRef::has_owner(self) -> bool` | Whether this marker references an action owner mixin. |
| `fn MapMarkerRef::mark_state(self) -> i32` | Save-backed marker state (`0` hidden, non-zero active). |
| `fn MapMarkerRef::is_active(self) -> bool` | Whether this marker is currently active. |
| `fn MapMarkerRef::radius(self) -> f32` | Area circle radius, or `<= 0.0` for a point icon. |
| `fn MapMarkerRef::is_area(self) -> bool` | Whether this marker renders as an area circle. |
| `fn MapMarkerRef::visibility_flags(self) -> i32` | Visibility and fast-travel flag bits on this marker. |
| `fn MapMarkerRef::is_fast_travel_unlocked(self) -> bool` | Whether the fast-travel unlocked bit is set on this marker. |
| `fn MapMarkerRef::is_bunker_only(self) -> bool` | Whether this marker is restricted to the Bunker map. |
| `fn MapMarkerRef::snapshot(self) -> MapMarkerSnapshot` | Copies this marker entry into an owned snapshot. |
| `struct MapMarkersRef` | Read-only view of the map marker manager, scoped to the scene thread. |
| `fn MapMarkersRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the map marker manager for read-only inspection on the scene thread. |
| `fn MapMarkersRef::bucket_len(self, bucket: MapMarkerBucket) -> usize` | Number of markers currently stored in `bucket`. |
| `fn MapMarkersRef::marker(self, bucket: MapMarkerBucket, index: usize) -> Option<MapMarkerRef<'t>>` | Returns the marker at `index` in `bucket`, or `None` if out of bounds. |
| `fn MapMarkersRef::bucket(self, bucket: MapMarkerBucket) -> impl ExactSizeIterator<Item = MapMarkerRef<'t>>` | Iterates over all markers currently stored in `bucket`. |
| `fn MapMarkersRef::item_scan_handles(self) -> &'t [EntityHandle]` | Collectible entity handles tracked by the Item Scan chip. |
| `fn MapMarkersRef::emil_handle(self) -> Option<EntityHandle>` | Entity handle of Emil's roaming shop, if active. |
| `fn MapMarkersRef::active_purpose_index(self) -> Option<i32>` | Active story objective index, or `None` when unset. |
| `fn MapMarkersRef::waypoint_raw(self) -> MapWaypointSnapshot` | Snapshot of the custom waypoint, including inactive state. |
| `fn MapMarkersRef::waypoint(self) -> Option<MapWaypointSnapshot>` | Active custom waypoint snapshot, or `None` when no waypoint is placed. |
| `struct MapMarkersMut` | Write view of the map marker manager, scoped to the scene thread. |
| `fn MapMarkersMut::of(scene: &'t mut Scene<'_>) -> Self` | Borrows the map marker manager for mutation on the scene thread. |
| `fn MapMarkersMut::as_ref(&self) -> MapMarkersRef<'_>` | A read view that cannot outlive this write view. |
| `fn MapMarkersMut::add_custom_marker(&mut self, bucket: MapMarkerBucket, id: u32, position: cVec3, radius: f32, bunker_only: bool) -> bool` | Inserts a non-action custom marker with `id` into `bucket`; returns `false` if full or duplicate. |
| `fn MapMarkersMut::remove_custom_marker(&mut self, bucket: MapMarkerBucket, id: u32) -> bool` | Removes the non-action custom marker matching `id` from `bucket`. |
| `fn MapMarkersMut::clear_bucket(&mut self, bucket: MapMarkerBucket)` | Removes all markers from `bucket`. |
| `fn MapMarkersMut::set_marker_position(&mut self, bucket: MapMarkerBucket, index: usize, position: cVec3) -> bool` | Updates the world position of the marker at `index` in `bucket`. |
| `fn MapMarkersMut::refill_from_progress(&mut self)` | Rebuilds marker buckets from current story progress and active actions. |
| `fn MapMarkersMut::refresh_travel_points(&mut self)` | Refreshes access-point and event-marker travel point entries from fast-travel state. |
| `fn MapMarkersMut::clear_waypoint(&mut self)` | Clears the stored custom waypoint and persists the cleared state to save data. |
| `fn MapMarkersMut::reload_waypoint_from_save(&mut self)` | Reloads the custom waypoint from the currently loaded save data. |
| `struct MinimapRef` | Read-only view of the HUD minimap manager, scoped to the scene thread. |
| `fn MinimapRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the HUD minimap manager for read-only inspection on the scene thread. |
| `fn MinimapRef::visibility_state(self) -> Option<MinimapVisibilityState>` | Current visibility state machine step, if recognized. |
| `fn MinimapRef::raw_visibility_state(self) -> i32` | Raw visibility state machine value. |
| `fn MinimapRef::flags(self) -> u16` | Raw minimap control flags bitfield. |
| `fn MinimapRef::wants_visible(self) -> bool` | Whether the minimap is requested to be visible. |
| `fn MinimapRef::is_forced_visible(self) -> bool` | Whether the force-show flag is set on the minimap. |
| `fn MinimapRef::is_area_transform_active(self) -> bool` | Whether an area-space inverse transform is active on the minimap. |
| `fn MinimapRef::is_blocked_by_message_window(self) -> bool` | Whether a message window currently suppresses the minimap. |
| `fn MinimapRef::map_yaw(self) -> f32` | Current minimap rotation yaw in radians. |
| `fn MinimapRef::area_zoom_param(self) -> f32` | Current area zoom parameter. |
| `fn MinimapRef::player_pos_in_area(self) -> cVec3` | Player position transformed into the active minimap area space. |
| `fn MinimapRef::area_inv_matrix(self) -> &'t Matrix4x4f` | Active inverse transform matrix mapping world coordinates into minimap area space. |
| `fn MinimapRef::zoom_scale(self) -> f32` | Current global minimap zoom scale factor. |
| `fn MinimapRef::area_reach(self) -> Option<f32>` | Current minimap area reach radius, if the minimap widget is allocated. |
| `fn MinimapRef::picture_scale(self) -> Option<f32>` | Current minimap picture scale, if the minimap widget is allocated. |
| `fn MinimapRef::active_icon_count(self) -> usize` | Number of projected icons currently held by the minimap multi-icon widget. |
| `fn MinimapRef::active_sos_count(self) -> usize` | Number of active SOS widget slots on the minimap. |
| `fn MinimapRef::active_in_anim_count(self) -> usize` | Number of active in-animation target widget slots on the minimap. |
| `struct MinimapMut` | Write view of the HUD minimap manager, scoped to the scene thread. |
| `fn MinimapMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the HUD minimap manager for mutation on the scene thread. |
| `fn MinimapMut::as_ref(&self) -> MinimapRef<'_>` | A read view that cannot outlive this write view. |
| `fn MinimapMut::can_show(&mut self) -> bool` | Evaluates whether the minimap can currently be shown and updates its message-window block bit. |
| `fn MinimapMut::set_force_show(&mut self, force: bool)` | Sets or clears the force-show flag on the minimap manager. |
| `fn MinimapMut::set_zoom_scale(&mut self, scale: f32)` | Sets the global minimap zoom scale factor. |
| `fn MinimapMut::add_entity(&mut self, mut handle: EntityHandle) -> bool` | Registers `handle` in the minimap tracked entity list if not already present. |
| `struct PauseMapRef` | Read-only view of the 3D pause map and map-page UI managers, scoped to the scene thread. |
| `fn PauseMapRef::of(_scene: &'t Scene<'_>) -> Self` | Borrows the pause-map managers for read-only inspection on the scene thread. |
| `fn PauseMapRef::state(self) -> Option<PauseMapState>` | Current state of the 3D pause-map controller, if recognized. |
| `fn PauseMapRef::raw_state(self) -> i32` | Raw state value of the 3D pause-map controller. |
| `fn PauseMapRef::next_state(self) -> i32` | Pending next state of the 3D pause-map controller. |
| `fn PauseMapRef::sub_state(self) -> i32` | Current sub-state step of the 3D pause-map controller. |
| `fn PauseMapRef::request(self) -> Option<PauseMapRequest>` | Pending mode request on the 3D pause-map controller, if recognized. |
| `fn PauseMapRef::is_3d_map_active(self) -> bool` | Whether the interactive 3D world map is currently active. |
| `fn PauseMapRef::is_unit_data_viewer_active(self) -> bool` | Whether the unit-data enemy model viewer is currently active. |
| `fn PauseMapRef::can_show(self) -> bool` | Whether the 3D pause map is permitted to open in the current room and scene state. |
| `fn PauseMapRef::is_ready_to_draw(self) -> bool` | Whether the 3D map is ready to draw. |
| `fn PauseMapRef::is_category_hidden(self, category: MapIconCategory) -> bool` | Whether `category` is currently hidden in the map icon filter. |
| `fn PauseMapRef::is_entry_visible(self, category: MapIconCategory, entry_id: i32) -> bool` | Whether the specific `entry_id` within `category` is visible in the map icon filter. |
| `fn PauseMapRef::player_marker_handle(self) -> Option<EntityHandle>` | Entity handle of the player marker mesh on the 3D map, if spawned. |
| `fn PauseMapRef::waypoint_marker_handle(self) -> Option<EntityHandle>` | Entity handle of the custom waypoint marker mesh on the 3D map, if spawned. |
| `fn PauseMapRef::map_mesh_handles(self) -> &'t [EntityHandle]` | Entity handles of the active 3D map terrain meshes. |
| `fn PauseMapRef::are_3d_objectives_visible(self) -> bool` | Whether 3D objective effects are currently visible on the pause map. |
| `fn PauseMapRef::ui_state(self) -> u32` | Current state of the pause-menu map page UI state machine. |
| `fn PauseMapRef::is_free_cursor_active(self) -> bool` | Whether the free-cursor map inspection mode is active. |
| `fn PauseMapRef::is_cursor_snapped(self) -> bool` | Whether the map cursor is currently snapped onto an icon or waypoint. |
| `fn PauseMapRef::is_cursor_on_waypoint(self) -> bool` | Whether the map cursor is currently hovering over the custom waypoint. |
| `fn PauseMapRef::hovered_icon_type(self) -> Option<i32>` | Hovered icon category type when the map cursor is snapped. |
| `fn PauseMapRef::hovered_world_pos(self) -> Option<cVec3>` | World position of the hovered icon when the map cursor is snapped. |
| `fn PauseMapRef::selected_category(self) -> Option<MapIconCategory>` | Currently selected iconlist category on the map page, if any. |
| `fn PauseMapRef::active_ui_icon_count(self) -> usize` | Number of projected icons currently collected by the map-page UI. |
| `struct PauseMapMut` | Write view of the 3D pause map and map-page UI managers, scoped to the scene thread. |
| `fn PauseMapMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the pause-map managers for mutation on the scene thread. |
| `fn PauseMapMut::as_ref(&self) -> PauseMapRef<'_>` | A read view that cannot outlive this write view. |
| `fn PauseMapMut::set_request(&mut self, request: PauseMapRequest)` | Writes a pending mode request to the 3D pause-map controller. |
| `fn PauseMapMut::set_category_hidden(&mut self, category: MapIconCategory, hidden: bool)` | Shows or hides all icons in `category` in the map icon filter. |
| `fn PauseMapMut::set_entry_hidden(&mut self, category: MapIconCategory, entry_id: i32, hidden: bool)` | Shows or hides a single `entry_id` within `category` in the map icon filter. |
| `fn PauseMapMut::set_waypoint(&mut self, mut position: cVec3)` | Places the custom map waypoint at `position` and persists it to save data. |
| `fn PauseMapMut::set_waypoint_at_camera_target(&mut self)` | Places the custom map waypoint at the current map camera target with ground raycast snap. |
| `fn PauseMapMut::clear_waypoint(&mut self)` | Clears the custom map waypoint, persists the clear to save data, and destroys its 3D marker entity. |
| `fn PauseMapMut::set_3d_objectives_visible(&mut self, visible: bool)` | Shows or hides 3D objective effects on the pause map. |
| `fn cUIMinimapManager::set_goal(&mut self, goal_id: i32)` | Sets the active minimap goal identifier. |
| `fn cUIMinimapManager::reset_goal(&mut self)` | Clears the active minimap goal marker and identifier. |
| `fn PauseMapManager::set_radar_visible(&mut self, bit_idx: u32, enable: bool)` | Toggles radar map visibility bit `bit_idx`. |

## `nierbindings::gameext::ui::menu_input`

Source: [menu_input.rs](../../../../nams/nierbindings/src/gameext/ui/menu_input.rs)

| Item | What it does |
| --- | --- |
| `fn MenuInputState::was_prev_page_pressed(&mut self, pad_index: i32, trigger: MenuInputTrigger, play_sound: bool) -> bool` | LB on the pad. |
| `fn MenuInputState::was_next_page_pressed(&mut self, pad_index: i32, trigger: MenuInputTrigger, play_sound: bool) -> bool` | RB on the pad. |
| `fn MenuInputState::was_button_pressed(&mut self, buttons: GamePadButton, pad_index: i32) -> bool` | Whether any of `buttons` was pressed this frame: pad bits, and for the four directions the bound movement keys and the arrow keys too. |
| `fn MenuInputState::play_erase_sound(&mut self)` | Plays the save-data erase sound, `core_save_erasure`. |
| `fn MenuInputState::is_mouse_button_held(&self, buttons: GamePadButton) -> bool` | Whether a mouse button or wheel direction of `buttons` is held. |
| `fn MenuInputState::was_left_input_pressed(&mut self, pad_index: i32, trigger: MenuInputTrigger, play_sound: bool) -> bool` | Whether left went down this frame (`TRIGGER_PRESS`) or went down or repeats (`TRIGGER_REPEAT`) on the d-pad or left stick of pad `pad_index`, the bound move-left key or the left arrow key; false while the horizontal latch holds, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_right_input_pressed(&mut self, pad_index: i32, trigger: MenuInputTrigger, play_sound: bool) -> bool` | Whether right went down this frame (`TRIGGER_PRESS`) or went down or repeats (`TRIGGER_REPEAT`) on the d-pad or left stick of pad `pad_index`, the bound move-right key or the right arrow key; false while the horizontal latch holds, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_cancel_pressed_or_right_clicked(&mut self, pad_index: i32, play_sound: bool) -> bool` | Whether Escape, the right mouse button or a cancel button of pad `pad_index` went down this frame; `play_sound` plays the cancel sound on true. |
| `fn MenuInputState::was_cancel_pressed_or_right_clicked_silent(&mut self, pad_index: i32) -> bool` | Whether Escape, the right mouse button or a cancel button of pad `pad_index` went down this frame, without a sound. |
| `fn MenuInputState::mouse_pos_x_normalized(&mut self) -> f32` | The cursor's x in the window, from 0 at the left to 1 at the right. |
| `fn MenuInputState::mouse_pos_y_normalized(&mut self) -> f32` | The cursor's y in the window, from 0 at the top to 1 at the bottom. |
| `fn MenuInputState::mouse_move_x_normalized(&mut self) -> f32` | How far the mouse moved this frame, in window widths. |
| `fn MenuInputState::mouse_move_y_normalized(&mut self) -> f32` | How far the mouse moved this frame, in window heights. |
| `fn MenuInputState::was_confirm_pressed(&mut self, pad_index: i32, play_sound: bool) -> bool` | Confirm on the keyboard or pad, or a left click unless that click made the mouse the active device. |
| `fn MenuInputState::was_confirm_pressed_or_target_clicked(&mut self, pad_index: i32, play_sound: bool, pointer_on_target: bool) -> bool` | Confirm on the keyboard or pad, or a left click while `pointer_on_target`. |
| `fn MenuInputState::was_cancel_pressed(&mut self, pad_index: i32, play_sound: bool, accept_right_click: bool) -> bool` | Whether Escape or a cancel button of pad `pad_index` went down this frame, or the right mouse button when `accept_right_click`; `play_sound` plays the cancel sound on true. |
| `fn MenuInputState::was_up_input_pressed(&mut self, pad_index: i32, trigger: MenuInputTrigger, play_sound: bool) -> bool` | Whether up went down this frame (`TRIGGER_PRESS`) or went down or repeats (`TRIGGER_REPEAT`) on the d-pad or left stick of pad `pad_index`, the bound move-forward key, the up arrow key or the mouse wheel; false while the vertical latch holds, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_down_input_pressed(&mut self, pad_index: i32, trigger: MenuInputTrigger, play_sound: bool) -> bool` | Whether down went down this frame (`TRIGGER_PRESS`) or went down or repeats (`TRIGGER_REPEAT`) on the d-pad or left stick of pad `pad_index`, the bound move-back key, the down arrow key or the mouse wheel; false while the vertical latch holds, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_up_input_pressed_silent(&mut self, pad_index: i32, trigger: MenuInputTrigger) -> bool` | `Self::was_up_input_pressed` without a sound. |
| `fn MenuInputState::was_down_input_pressed_silent(&mut self, pad_index: i32, trigger: MenuInputTrigger) -> bool` | `Self::was_down_input_pressed` without a sound. |
| `fn MenuInputState::was_navigation_up_pressed(&mut self, is_at_first_item: bool, play_sound: bool) -> bool` | Whether the cursor moves up this frame by pad 0, the keyboard or the wheel: only a fresh press counts when `is_at_first_item`, a press or repeat otherwise; false while down is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_navigation_down_pressed(&mut self, is_at_last_item: bool, play_sound: bool) -> bool` | Whether the cursor moves down this frame by pad 0, the keyboard or the wheel: only a fresh press counts when `is_at_last_item`, a press or repeat otherwise; false while up is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_navigation_left_pressed(&mut self, is_at_first_item: bool, play_sound: bool) -> bool` | Whether the cursor moves left this frame by pad 0 or the keyboard: only a fresh press counts when `is_at_first_item`, a press or repeat otherwise; false while right is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_navigation_right_pressed(&mut self, is_at_last_item: bool, play_sound: bool) -> bool` | Whether the cursor moves right this frame by pad 0 or the keyboard: only a fresh press counts when `is_at_last_item`, a press or repeat otherwise; false while left is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_navigation_up_pressed_not_at_start(&mut self, is_at_first_item: bool, play_sound: bool) -> bool` | Whether up went down this frame by pad 0, the keyboard or the wheel, repeats not counted; false when `is_at_first_item` or while down is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true. |
| `fn MenuInputState::was_navigation_down_pressed_not_at_end(&mut self, is_at_last_item: bool, play_sound: bool) -> bool` | Whether down went down this frame by pad 0, the keyboard or the wheel, repeats not counted; false when `is_at_last_item` or while up is pressed or repeats, always reads the shared menu input rather than `self`, and `play_sound` plays the cursor sound on true. |
| `fn GameGlobals::screen_height(&self) -> i32` | The screen height in pixels, the scale menus multiply the normalized cursor height by. |
| `fn GameGlobals::is_mouse_left_pressed(&self) -> bool` | Whether the left mouse button went down this frame, as opposed to being held from before. |
| `fn GameGlobals::did_mouse_move_without_click(&self) -> bool` | Whether the mouse moved this frame while the left button did not go down. |
| `fn GameGlobals::keep_cursor_free(&mut self)` | Keeps the cursor free and shown this frame while the keyboard and mouse are in use; a menu that takes the mouse calls it every tick, else the cursor is held in the window's center. |
| `fn GameGlobals::menu_input(&self) -> &MenuInputState` | The shared menu input state. |
| `fn GameGlobals::menu_input_mut(&mut self) -> &mut MenuInputState` | The shared menu input state, writable. |
| `struct MenuPress` | One direction or button of a menu in one tick. |
| `enum MenuDevice` | The device the player used last. |
| `struct MenuInput` | The menu input of one tick. A direction holds the pad's d-pad and left stick, the bound movement key, the arrow key, and for up and down the mouse wheel. |
| `fn MenuInputState::read(&mut self) -> MenuInput` | The menu input of this tick, read without sounds. |
| `fn MenuInputState::latch(&mut self, latch: MenuInputLatch)` | Blocks the directions of `latch` until they are let go, as a menu does when its selection wraps around, so a held direction does not wrap on. |
| `fn MenuInputState::release_latches(&mut self)` | Lifts the latches whose directions are no longer held; a menu calls it first every tick. |
| `fn MenuInputState::clear_frame_edges(&mut self)` | Clears this frame's mouse, wheel, and pointer-movement edges so underlying menus stay idle. |
| `fn PartRef::contains_pointer(&self, pointer: (f32, f32)) -> bool` | Whether `pointer`, as `MenuInput::pointer` gives it, lies on the part's rect. |
| `enum MenuSound` | The sounds menus play. |
| `fn MenuSound::play(self)` | Plays the sound menus play for this event: `core_main_cursor`, `core_main_disicion` or `core_main_cancel`. |

## `nierbindings::gameext::ui::menu_tabs`

Read views for the pause menu skill, item, and quest tab managers.

Source: [menu_tabs.rs](../../../../nams/nierbindings/src/gameext/ui/menu_tabs.rs)

| Item | What it does |
| --- | --- |
| `struct SkillMenuRef` | Read view of the skills and plug-in chips menu tab, valid while a UI token is borrowed. |
| `fn SkillMenuRef::of(_ui: &'t impl CanTouchUi) -> Self` | Borrows the skills menu manager for reading on a UI-capable thread. |
| `fn SkillMenuRef::menu_phase(self) -> i32` | Current top-level state phase of the skills menu. |
| `fn SkillMenuRef::selected_root_tab(self) -> i32` | Selected top-level section index within the skills menu. |
| `fn SkillMenuRef::active_chip_set(self) -> i32` | Currently active plug-in chip set index (0..3). |
| `fn SkillMenuRef::edited_chip_set(self) -> i32` | Plug-in chip set index currently being inspected or edited. |
| `fn SkillMenuRef::selected_index(self) -> i32` | Selected list row index within the active skill or chip list. |
| `fn SkillMenuRef::selected_pod_slot(self) -> i32` | Selected pod slot index in the pod programs list. |
| `fn SkillMenuRef::selected_equipped_chip_row(self) -> i32` | Selected row index within the currently equipped chips column. |
| `fn SkillMenuRef::owned_pod_programs(self) -> &'t [EPodProgram]` | Owned pod programs currently listed by the skills menu. |
| `fn SkillMenuRef::filtered_chip_indices(self) -> &'t [i32]` | Inventory indices of plug-in chips matching the active category filter. |
| `fn SkillMenuRef::equipped_chip_indices(self) -> &'t [i32]` | Inventory indices of plug-in chips equipped in the inspected chip set. |
| `fn SkillMenuRef::max_chip_capacity(self) -> i32` | Maximum plug-in chip storage capacity shown by the menu. |
| `fn SkillMenuRef::chip_bar_cursor_cost(self) -> i32` | Cumulative storage cost up to the chip bar cursor position. |
| `fn SkillMenuRef::preview_chip_cost(self) -> i32` | Storage cost previewed for the highlighted chip. |
| `fn SkillMenuRef::has_any_plugin_chip(self) -> bool` | Whether the player owns at least one plug-in chip. |
| `fn SkillMenuRef::chip_sort_mode(self) -> i32` | Active sort mode index for the plug-in chip list. |
| `fn SkillMenuRef::skill_item_id(self) -> EItemId` | Active pod program item identifier tracked by the menu. |
| `fn SkillMenuRef::item_chip_id(self) -> EItemId` | Highlighted plug-in chip item identifier tracked by the menu. |
| `struct ItemMenuRef` | Read view of the inventory items menu tab, valid while a UI token is borrowed. |
| `fn ItemMenuRef::of(_ui: &'t impl CanTouchUi) -> Self` | Borrows the items menu manager for reading on a UI-capable thread. |
| `fn ItemMenuRef::menu_phase(self) -> i32` | Current top-level state phase of the items menu. |
| `fn ItemMenuRef::sub_state(self) -> i32` | Current sub-state within the active items menu phase. |
| `fn ItemMenuRef::selected_category_index(self) -> i32` | Selected category tab index within the items menu. |
| `fn ItemMenuRef::category_count(self) -> i32` | Number of item category tabs available in the items menu. |
| `fn ItemMenuRef::list_scroll_offset(self) -> i32` | Top visible scroll offset in the item list. |
| `fn ItemMenuRef::discard_quantity(self) -> i32` | Selected quantity in the discard confirmation selector. |
| `fn ItemMenuRef::items(self) -> &'t [EItemId]` | Slice of item identifiers listed in the currently filtered item view. |
| `fn ItemMenuRef::selected_index(self) -> Option<usize>` | Zero-based index of the currently highlighted item row, or `None` when out of bounds. |
| `fn ItemMenuRef::selected_item(self) -> Option<EItemId>` | Item identifier at the currently highlighted row, or `None` when none is selected. |
| `fn ItemMenuRef::is_scrollbar_dragging(self) -> bool` | Whether the user is currently dragging the item list scrollbar. |
| `fn ItemMenuRef::active_dialog_id(self) -> i32` | Handle of the active confirmation dialog opened by the items menu, or negative when none. |
| `struct QuestStatsSnapshot` | Owned snapshot of quest completion counts cached by the quest menu. |
| `struct QuestMenuRef` | Read view of the pause menu quests tab, valid while a UI token is borrowed. |
| `fn QuestMenuRef::of(_ui: &'t impl CanTouchUi) -> Self` | Borrows the quest menu manager for reading on a UI-capable thread. |
| `fn QuestMenuRef::state(self) -> QuestMenuState` | Current interaction state of the quests menu. |
| `fn QuestMenuRef::selected_category(self) -> QuestCategory` | Currently selected quest category tab. |
| `fn QuestMenuRef::selected_quest_index(self) -> i32` | Currently highlighted quest index in the filtered list. |
| `fn QuestMenuRef::list_scroll_offset(self) -> i32` | Top visible scroll offset in the quest list. |
| `fn QuestMenuRef::active_quest_id(self) -> QuestID` | Quest identifier currently displayed in the details pane. |
| `fn QuestMenuRef::stats(self) -> QuestStatsSnapshot` | Snapshot of quest completion counters cached by the quest menu. |
| `fn QuestMenuRef::detail_objective(self) -> String` | Formatted objective text currently buffered for the selected quest. |
| `fn QuestMenuRef::detail_description(self) -> String` | Formatted description text currently buffered for the selected quest. |
| `fn request_menu_tab(tab: MainMenuTab)` | Requests that the pause menu switch to `tab`. |

## `nierbindings::gameext::ui::message_windows`

Message windows: the text windows of `cUIMessageWindowManager` that scripts write lines and selections to.

Source: [message_windows.rs](../../../../nams/nierbindings/src/gameext/ui/message_windows.rs)

| Item | What it does |
| --- | --- |
| `enum MessageWindowKind` | A message window managed by `cUIMessageWindowManager`. |
| `fn MessageWindowKind::prompt_type(self) -> PromptType` | The window type scripts name this window with. |
| `const fn MessageWindowKind::name(self) -> &'static str` | Lowercase identifier for this message window. |
| `enum SelectionWindow` | A window that can hold a selection. |
| `struct OpenSelection` | A selection that waits for an answer. |
| `fn SelectionWindow::prompt_type(self) -> PromptType` | The window type scripts name this window with. |
| `fn message_windows(_ui: &impl CanTouchUi) -> &cUIMessageWindowManager` | The message windows, readable while the token is borrowed. |
| `fn line_name(params: &DynamicArray<pair<HashedString, Variant>>) -> Option<String>` | The name of the line a script puts with `params`: the message symbol as the script wrote it. `None` for a line the script gave as plain text. |
| `fn cUIMessageWindowManager::is_open(&self, kind: MessageWindowKind) -> bool` | Whether `kind` is currently open. |
| `fn cUIMessageWindowManager::open_windows(&self) -> Vec<MessageWindowKind>` | Every message window whose state is not closed. |
| `fn cUIMessageWindowManager::all_idle(&self) -> bool` | Whether all blocking message windows are closed and have no pending fade or close state. |
| `fn cUIMessageWindowManager::open_selection(&self) -> Option<OpenSelection>` | The selection that waits for an answer; `None` while no window holds one. |
| `fn cUIMessageWindowManager::window_state(&self, kind: MessageWindowKind) -> eUIMessageWindowState` | Current display state of message window `kind`. |
| `fn cUIMessageWindowManager::choice_count(&self, kind: MessageWindowKind) -> u32` | Number of selection choices currently offered by `kind`, or 0 when none. |
| `fn cUIMessageWindowManager::selected_choice(&self, window: SelectionWindow) -> i32` | Zero-based selected choice index of selection `window`. |
| `fn cUIMessageWindowManager::pod_talk_speaker(&self) -> SpeakerIndex` | Active speaker portrait index shown by the pod talk window. |
| `fn cUIMessageWindowManager::pod_talk_fade_id(&self) -> i32` | Active fade identifier of the pod talk window. |
| `fn cUIMessageWindowManager::has_window_work(&self, kind: MessageWindowKind) -> bool` | Whether message window `kind` currently owns an allocated UI work object. |
| `fn cUIMessageWindowManager::abort_all_windows(&mut self)` | Aborts all six managed message windows (talk, playable, hacking, center, novel, and pod talk). |
| `fn cUIMessageWindowManager::clear_window(&mut self, prompt_type: PromptType)` | Clears the text inside the message window matching `prompt_type`. |
| `fn cUIMessageWindowManager::is_busy(&mut self, prompt_type: PromptType) -> bool` | Whether the message window matching `prompt_type` is busy. |
| `fn cUIMessageWindowManager::has_prompt(&mut self, prompt_type: PromptType) -> bool` | Whether the message window matching `prompt_type` has an active prompt. |
| `fn cUIMessageWindowManager::begin_choice_select(&mut self, prompt_type: PromptType, choice_count: i32) -> bool` | Starts choice selection with `choice_count` rows on the matching selection window. |
| `fn cUIMessageWindowManager::set_talk_range(&mut self, talk_range: f32)` | Sets the prompt talk range on this manager. |
| `fn cUIMessageWindowManager::set_default_talk_range(&mut self)` | Resets the prompt talk range on this manager to its default value. |
| `fn cUIMessageWindowManager::fade(&mut self, white: bool, frames: u32)` | Triggers a black (`white == false`) or white (`white == true`) prompt fade over `frames`. |
| `fn cUIMessageWindowManager::kill_pod_talk(&mut self)` | Terminates any active pod talk window. |
| `fn cUIMessageWindowManager::pod_noise_appear(&mut self)` | Prepares the pod talk noise overlay for appearance. |
| `fn cUIMessageWindowManager::pod_noise_disappear(&mut self)` | Closes an active pod talk window if needed and runs the noise disappear transition. |
| `fn cUIMessageWindow::window_kind(&self) -> Option<MessageWindowKind>` | Which message window subclass this window is. |
| `fn cUIMessageWindow::selection_window(&self) -> Option<SelectionWindow>` | Which selection window this window is; `None` for windows that hold no selection. |
| `fn cUIMessageWindow::takes_choice(&self) -> bool` | Whether the window waits in its selection state and its input lock has run out. |
| `fn cUIMessageWindow::waits_advance(&self) -> bool` | Whether a non-selection message line has finished revealing and awaits advance input. |
| `fn cUIMessageWindow::set_choice(&mut self, choice: u32) -> bool` | Puts the cursor on row `choice` of the selection, counted from its first row; `false` when the selection has no such row. The highlight on screen does not follow. |
| `fn cUIMessageWindow::window_state(&self) -> eUIMessageWindowState` | Current display state of this message window. |
| `fn cUIMessageWindow::glyph_count(&self) -> i32` | Number of visible glyphs parsed for the active message line. |
| `fn cUIMessageWindow::language_index(&self) -> u32` | Language index used to format the active message line. |
| `fn cUIMessageWindow::choice_count(&self) -> i32` | Number of choices in the active selection, or 0 when none. |
| `fn cUIMessageWindow::choice_cursor(&self) -> i32` | Current highlighted row index inside the choice list. |
| `fn cUIMessageWindow::selected_choice(&self) -> i32` | Zero-based selected choice index relative to the first choice row. |
| `fn cUIMessageWindow::input_lock_remaining(&self) -> f32` | Remaining seconds before advance or selection input is accepted. |
| `fn cUIMessageWindow::is_hold_active(&self) -> bool` | Whether a hold-to-skip or hold-to-confirm gesture is currently active. |
| `fn cUIMessageWindow::hold_frames(&self) -> i32` | Accumulated hold frames for the current hold gesture. |
| `fn cUIMessageWindow::hold_threshold(&self) -> i32` | Frame threshold required to complete the hold gesture. |
| `fn cUIMessageWindow::cancel_closes_choice_window(&self) -> bool` | Whether pressing cancel closes the active choice window. |
| `fn cUIMessageWindow::is_abort_locked(&self) -> bool` | Whether aborting or skipping this message window is currently locked. |
| `fn cUIMessageWindow::is_blocked_by_fade(&mut self) -> bool` | Whether active screen fade animations are currently blocking this message window. |
| `fn cUIMessageWindow::is_work_active(&mut self) -> Option<bool>` | Whether this window's UI work is allocated and has non-idle state flags; `None` for novel windows. |
| `fn cUIMessageWindow::set_window_alpha(&mut self, alpha: f32) -> bool` | Sets the talk, playable, or center window opacity in `0.0..=1.0`; false for non-finite values or other window kinds. |
| `fn cUIPlayableMessageWindow::has_subtitle_work(&self) -> bool` | Whether the playable subtitle widget work is currently allocated. |
| `fn cUIPlayableMessageWindow::commu_model_ids(&self) -> [i32; 2]` | Communication character model identifiers requested for this playable message window. |
| `fn cUIPlayableMessageWindow::commu_model_count(&self) -> u32` | Number of communication models active for this playable message window. |
| `fn cUIPlayableMessageWindow::is_commu_request_started(&self) -> bool` | Whether a communication portrait load request has started. |
| `fn cUIPlayableMessageWindow::commu_display_mode(&self) -> i32` | Display mode index for the communication portrait overlay. |
| `fn cUIPodTalkWindow::window_state(&self) -> eUIMessageWindowState` | Current display state of the pod talk window. |
| `fn cUIPodTalkWindow::speaker(&self) -> SpeakerIndex` | Speaker portrait index displayed in the pod talk window. |
| `fn cUIPodTalkWindow::fade_id(&self) -> i32` | Active fade identifier of the pod talk window. |
| `fn cUIPodTalkWindow::choice_count(&self) -> i32` | Number of choices offered by the pod talk window. |
| `fn cUIPodTalkWindow::selected_choice(&self) -> i32` | Zero-based selected choice index of the pod talk window. |
| `fn cUIPodTalkWindow::frame_time(&self) -> f32` | Elapsed frame time tracked by the pod talk window. |
| `fn cUINovelWindow::window_state(&self) -> eUIMessageWindowState` | Current display state of the novel window. |
| `fn cUINovelWindow::choice_count(&self) -> i32` | Number of choices offered by the novel window. |
| `fn cUINovelWindow::selected_choice(&self) -> i32` | Zero-based selected choice index of the novel window. |
| `fn cUINovelWindow::has_sub_window(&self) -> bool` | Whether the novel window has an active secondary sub-window widget. |
| `fn cUINovelWindow::bg_image_load_state(&self) -> i32` | Current background image asynchronous load state. |
| `fn cUINovelWindow::pending_bg_image_id(&self) -> i32` | Background image identifier queued for loading, or negative when none. |
| `fn cUINovelWindow::loaded_bg_image_ids(&self) -> [i32; 2]` | Background image identifiers currently held in the two double-buffered slots. |
| `fn cUINovelWindow::active_bg_slot(&self) -> Option<usize>` | Zero-based index of the active background slot, or `None` when no background is displayed. |
| `fn cUINovelWindow::bg_transition_state(&self) -> i32` | Current background image cross-fade transition state. |
| `fn cUINovelWindow::is_novel_play_mode(&self) -> bool` | Whether the novel window is running in menu novel playback mode. |
| `fn cUINovelWindow::has_work(&self) -> bool` | Whether the novel window currently owns its active UI work widget. |

## `nierbindings::gameext::ui::options_menu`

The options menu wrapper code.

Source: [options_menu.rs](../../../../nams/nierbindings/src/gameext/ui/options_menu.rs)

| Item | What it does |
| --- | --- |
| `fn settings_menu(_ui: &impl CanTouchUi) -> &UISettingsMenuManager` | The settings menu manager, readable while the token is borrowed. |
| `fn set_menu_title(key: &CStr, msg_table: i32)` | Sets the title of the open menu to text `key` of message table `msg_table`. |
| `fn UISettingsMenuManager::option_menu(&self) -> Option<&UIOptionMenu>` | The options menu widget, `None` while the menu is not built. |
| `fn UISettingsMenuManager::option_menu_mut(&mut self) -> Option<&mut UIOptionMenu>` | The options menu widget, `None` while the menu is not built. |
| `fn UISettingsMenuManager::refresh_visible_rows(&mut self, category: OptionCategory, first_row: i32)` | Fills the eight visible rows of `category` from row `first_row` and scrolls the scrollbar there. |
| `fn UISettingsMenuManager::update_row_help_text(&mut self)` | Shows the help text of the selected row; does nothing when that row does not exist. |
| `fn UISettingsMenuManager::enter_category(&mut self, category: OptionCategory)` | Shows the rows of `category` from its first row, as confirming the category does. |
| `fn UISettingsMenuManager::apply_option(&mut self, option_id: OptionId)` | Applies the current value of `option_id`. |
| `fn UISettingsMenuManager::was_decide_pressed(&mut self, allow: bool) -> bool` | Whether confirm was pressed this frame; a click counts only on the selected entry. |
| `fn UISettingsMenuManager::was_cancel_pressed(&mut self, allow: bool) -> bool` | Whether cancel or a right click was pressed this frame; `false` ignores the press. |
| `fn UISettingsMenuManager::was_up_pressed(&mut self, allow: bool, use_queued: bool) -> bool` | Whether up was pressed or repeats this frame, or a queued up press waits. |
| `fn UISettingsMenuManager::was_down_pressed(&mut self, allow: bool, use_queued: bool) -> bool` | Whether down was pressed or repeats this frame, or a queued down press waits. |
| `fn UIOptionMenuItemCategory::new_boxed() -> Box<Self>` | A category tile on the heap, built by its constructor and linked to no part yet. |
| `fn UIOptionMenuItemCategory::destroy_boxed(mut tile: Box<Self>)` | Runs the destructor of a tile from `Self::new_boxed` and frees it. |
| `fn UIOptionMenuItemCategory::on_load(&mut self) -> bool` | Readies the tile in its linked part as closed and unselected; `false` when that failed. |
| `fn UIOptionMenuItemCategory::tick(&mut self)` | Runs one frame of the tile: show and hide, highlight, open pose and label reveal. |
| `fn UIOptionMenu::set_row_count(&mut self, row_count: i32)` | Shows `row_count` row slots, at most eight, and sets the scrollbar for `row_count` rows. |
| `fn UIOptionMenu::snap_cursor_to_slot(&mut self, slot: i32)` | Puts the cursor on visible row `slot` without the moving animation. |
| `fn UISettingsMenuManager::is_wakeup_active(&self) -> bool` | Whether the wakeup setup sequence is currently running. |
| `fn UISettingsMenuManager::wakeup_step_ready(&self, step: i32, windows: &cUIMessageWindowManager) -> bool` | Whether wakeup setup is active, idle on `step`, and ready for input. |
| `fn UISettingsMenuManager::is_active_sub_state(&self, sub_state: SettingsMenuSubState) -> bool` | Whether the settings menu is active in `sub_state`. |
| `fn UISettingsMenuManager::value(&self, id: OptionId) -> i32` | The value the menu shows for `id`. |
| `fn UISettingsMenuManager::set_value(&mut self, id: OptionId, value: i32)` | Sets the value the menu shows for `id`. |
| `fn UISettingsMenuManager::is_option_enabled(&self, id: OptionId) -> bool` | Whether the row of `id` can be edited in this menu. |
| `fn UISettingsMenuManager::set_option_enabled(&mut self, id: OptionId, enabled: bool)` | Lets the row of `id` be edited, or greys it out and refuses the confirm on it. |
| `fn UIOptionMenuItemHead::set_widget_type(&mut self, widget_type: OptionWidgetType)` | Shows the row as a list, a slider, a scroll list or a button. |
| `fn UIOptionMenuItemHead::set_slider_value(&mut self, value: i32, step_count: i32, default_value: i32)` | Shows `value` of `step_count` steps on the slider; a `default_value` below 0 hides the default mark. |
| `fn UIOptionMenuItemHead::show_slider_bar(&mut self, show: bool)` | Shows or hides the slider bar. |
| `fn UIOptionMenuItemHead::set_enabled(&mut self, enabled: bool)` | Greys the row out when `false`. |
| `fn UIOptionMenuItemHead::set_label(&mut self, label: crc, msg_table: i32, extra_width: f32)` | Sets the row's name to text `label` of message table `msg_table`; `extra_width` takes that much more room from the name. |
| `fn UIOptionMenuItemHead::set_hidden(&mut self, hidden: bool)` | Hides the row, or shows it again. |

## `nierbindings::gameext::ui::shop`

Read and write views for the active shop menu.

Source: [shop.rs](../../../../nams/nierbindings/src/gameext/ui/shop.rs)

| Item | What it does |
| --- | --- |
| `struct ShopMenuRef` | Read view of the shop menu, valid while a UI token is borrowed. |
| `fn ShopMenuRef::of(_ui: &'t impl CanTouchUi) -> Self` | Borrows the shop menu for reading on a UI-capable thread. |
| `fn ShopMenuRef::mode(self) -> ShopMenuMode` | Active shop interaction mode. |
| `fn ShopMenuRef::is_item_list_active(self) -> bool` | Whether the shop item list is currently active. |
| `fn ShopMenuRef::shop_type(self) -> i32` | Identifier of the active shop vendor type. |
| `fn ShopMenuRef::shop_category(self) -> i32` | Active shop tab or category filter index. |
| `fn ShopMenuRef::items(self) -> &'t [EItemId]` | Slice of item identifiers currently listed in the shop. |
| `fn ShopMenuRef::selected_index(self) -> Option<usize>` | Zero-based index of the currently highlighted shop row, or `None` when out of bounds. |
| `fn ShopMenuRef::selected_item(self) -> Option<EItemId>` | Item identifier at the currently highlighted shop row, or `None` when none is selected. |
| `fn ShopMenuRef::first_visible_index(self) -> usize` | Index of the top visible row in the shop scroll list. |
| `fn ShopMenuRef::transaction_quantity(self) -> i32` | Quantity currently chosen in the buy or sell quantity selector. |
| `fn ShopMenuRef::is_confirm_dialog_open(self) -> bool` | Whether the transaction confirmation dialog is open. |
| `fn ShopMenuRef::is_quantity_select_active(self) -> bool` | Whether the transaction quantity selector is active. |
| `fn ShopMenuRef::is_confirm_pending(self) -> bool` | Whether a transaction confirmation response is pending. |
| `fn ShopMenuRef::pod_item_ids(self) -> [EItemId; 3]` | Item identifiers for the three upgradeable pods tracked by the shop. |
| `fn ShopMenuRef::fuse_stage(self) -> i32` | Current stage of plug-in chip fusion. |
| `fn ShopMenuRef::fuse_base_chip_index(self) -> i32` | Inventory index of the base chip selected for fusion. |
| `fn ShopMenuRef::fuse_material_chip_index(self) -> i32` | Inventory index of the material chip selected for fusion. |
| `fn ShopMenuRef::price_rate_percent(self) -> i32` | Price percentage multiplier applied to items in this shop (100 is base price). |
| `fn ShopMenuRef::shop_name(self) -> String` | Internal name of the currently active shop. |
| `fn ShopMenuRef::discounted_price(self, item_id: EItemId) -> i32` | Discounted price in G for `item_id` in achievement or maintenance shop modes. |
| `fn ShopMenuRef::can_transact_item(self, item_id: EItemId) -> bool` | Whether `item_id` can be bought or sold under the active shop mode and player inventory. |
| `fn ShopMenuRef::max_affordable_buy_count(self, item_id: EItemId) -> i32` | Maximum quantity of `item_id` the player can afford and hold in the current shop mode. |
| `fn ShopMenuRef::can_upgrade_pod(self, pod_idx: u32) -> bool` | Whether pod `pod_idx` (0..3) has the funds and materials required for its next upgrade. |
| `fn ShopMenuRef::can_upgrade_weapon(self, weapon_id: i32) -> bool` | Whether weapon `weapon_id` has the funds and materials required for its next upgrade. |
| `struct ShopMenuMut` | Write view of the shop menu, valid while the scene token is borrowed exclusively. |
| `fn ShopMenuMut::of(_scene: &'t mut Scene<'_>) -> Self` | Borrows the shop menu for changes on the scene thread. |
| `fn ShopMenuMut::as_ref(&self) -> ShopMenuRef<'_>` | A read view that cannot outlive this write view. |
| `fn ShopMenuMut::set_price_rate_percent(&mut self, percent: i32)` | Sets the price percentage multiplier applied to shop items, clamped at zero. |
| `fn ShopMenuMut::request_refresh(&mut self)` | Marks the shop item list and detail widgets to refresh on the next update. |
| `fn ShopMenu::can_transact_item(&mut self, item_id: EItemId) -> bool` | Whether `item_id` can be transacted under this shop menu's current mode and quantity. |
| `fn ShopMenu::add_item_or_chip(&mut self, item_id: EItemId)` | Completes the buy or sell transaction for `item_id` through this shop menu. |
| `fn open_shop_by_name(name: &CStr)` | Opens the shop menu identified by `name`. |

## `nierbindings::gameext::ui::subtitles`

Source: [subtitles.rs](../../../../nams/nierbindings/src/gameext/ui/subtitles.rs)

| Item | What it does |
| --- | --- |
| `fn UIPhaseEventList::get() -> &'static mut UIPhaseEventList` | The event subtitle list. |
| `fn UIPhaseEventList::in_cutscene() -> bool` | Whether a cutscene, event or soft event is running. |
| `fn UIPhaseEventList::subtitle(&mut self) -> Option<&'static mut UISubtitleEvent>` | The active subtitle element, or `None` while no caption is on screen. Valid only for the current caption. |
| `fn UIPhaseEventList::subtitle_uis(&self, ui: &impl CanTouchUi) -> Vec<UIHandle>` | The caption windows, event and movie, that are live or parked. |
| `fn UIPhaseEventList::has_subtitle(&self) -> bool` | Whether a caption is currently on screen. |
| `fn UIPhaseEventList::set_subtitle_visible(&mut self, visible: bool)` | Shows or hides the subtitle immediately, creating it if needed. |
| `fn UIPhaseEventList::set_subtitle_visible_animated(&mut self, visible: bool)` | Shows or hides the subtitle through its fade animation. Does nothing while no caption is on screen. |
| `fn UIPhaseEventList::show_subtitle(&mut self, weak: bool)` | Creates or reveals the subtitle caption and increments its normal or weak reference count. |

## `nierbindings::gameext::ui::system_work`

Read views for loading screen UI work and modal black system dialogs.

Source: [system_work.rs](../../../../nams/nierbindings/src/gameext/ui/system_work.rs)

| Item | What it does |
| --- | --- |
| `struct UiWorkManagerRef` | Read view of loading screen, saving icon, and screen overlay UI state. |
| `fn UiWorkManagerRef::of(_ui: &'t impl CanTouchUi) -> Self` | Borrows the UI work manager for reading on a UI-capable thread. |
| `fn UiWorkManagerRef::of_frame(_frame: &'t Frame<'_>) -> Self` | Borrows the UI work manager for reading after update and draw finish. |
| `fn UiWorkManagerRef::main_state(self) -> UIWorkMainState` | Current top-level loading and transition state. |
| `fn UiWorkManagerRef::sub_state(self) -> UIWorkSubState` | Current sub-state of the active UI work transition. |
| `fn UiWorkManagerRef::icon_state(self) -> UIWorkIconState` | Display state of the corner loading and saving icons. |
| `fn UiWorkManagerRef::overlay_state(self) -> UIWorkOverlayState` | Display state of the dark screen transition overlay. |
| `fn UiWorkManagerRef::loading_screen_state(self) -> UIWorkOverlayState` | Display state of the full loading screen UI. |
| `fn UiWorkManagerRef::is_loading_overlay_shown(self) -> bool` | Whether the loading screen overlay is flagged to show. |
| `fn UiWorkManagerRef::is_load_screen_active(self) -> bool` | Whether the loading screen is currently active. |
| `fn UiWorkManagerRef::is_loading_complete(self) -> bool` | Whether the loading complete signal has been raised. |
| `fn UiWorkManagerRef::is_quick_save(self) -> bool` | Whether a quick-save indicator cycle is active. |
| `fn UiWorkManagerRef::is_language_reload_pending(self) -> bool` | Whether a UI language reload is pending. |
| `fn UiWorkManagerRef::force_full_loading_screen(self) -> bool` | Whether the full loading screen is forced for the active transition. |
| `fn UiWorkManagerRef::loading_wait_duration(self) -> f32` | Configured minimum wait duration in seconds for the loading screen. |
| `fn UiWorkManagerRef::loading_wait_timer(self) -> f32` | Elapsed wait time in seconds on the loading screen. |
| `fn UiWorkManagerRef::loading_delay_duration(self) -> f32` | Configured delay duration in seconds before dismissing the loading overlay. |
| `fn UiWorkManagerRef::loading_delay_timer(self) -> f32` | Elapsed delay timer in seconds before dismissing the loading overlay. |
| `fn UiWorkManagerRef::has_loading_ui(self) -> bool` | Whether the full loading screen widget is allocated. |
| `fn UiWorkManagerRef::has_loading_spinner(self) -> bool` | Whether the corner loading spinner widget is allocated. |
| `fn UiWorkManagerRef::has_saving_icon(self) -> bool` | Whether the corner saving icon widget is allocated. |
| `fn UiWorkManagerRef::has_dark_overlay(self) -> bool` | Whether the dark transition overlay widget is allocated. |
| `struct ModalDialogRef` | Read view of the modal black system dialog, valid while a UI token is borrowed. |
| `fn ModalDialogRef::of(_ui: &'t impl CanTouchUi) -> Self` | Borrows the modal black dialog state for reading on a UI-capable thread. |
| `fn ModalDialogRef::is_open(self) -> bool` | Whether the modal black dialog is currently open or transitioning. |
| `fn ModalDialogRef::is_ready_for_input(self) -> bool` | Whether the modal black dialog is ready to accept confirm or cancel input. |
| `fn ModalDialogRef::state(self) -> u32` | Current lifecycle state of the modal black dialog. |
| `fn ModalDialogRef::sub_state(self) -> i32` | Current sub-state within the active modal dialog lifecycle phase. |
| `fn ModalDialogRef::dialog_mode(self) -> i32` | Presentation and button layout mode of the modal dialog. |
| `fn ModalDialogRef::default_selection(self) -> DialogResult` | Default button choice selected when the dialog opened. |
| `fn ModalDialogRef::current_selection(self) -> DialogResult` | Currently highlighted button choice in the modal dialog. |
| `fn ModalDialogRef::final_answer(self) -> DialogResult` | Final confirmed answer recorded by the modal dialog. |
| `fn ModalDialogRef::is_confirmed_yes(self) -> bool` | Whether the user confirmed the affirmative option. |
| `fn ModalDialogRef::input_delay_remaining(self) -> f32` | Remaining input lockout delay in seconds before buttons respond. |
| `fn ModalDialogRef::title(self) -> Option<String>` | Title text currently loaded in the modal dialog, or `None` when absent. |
| `fn ModalDialogRef::body(self) -> Option<String>` | Body text currently loaded in the modal dialog, or `None` when absent. |

## `nierbindings::gameext::ui::text`

Source: [text.rs](../../../../nams/nierbindings/src/gameext/ui/text.rs)

| Item | What it does |
| --- | --- |
| `const MENU_LOC_SLOT` | The localization slot menu and dialog strings are looked up in. |
| `fn localize(hash: u32) -> Option<String>` | Resolve a localized string by its hash into an owned Rust `String`. Returns `None` if the hash has no entry in the current language. |
| `fn TextLoadManager::localize(&mut self, hash: u32, bank: u32) -> Option<String>` | The text with key hash `hash` in loaded text table `bank`, 0 to 37; `None` for a hash of 0, a bank past 37, a table not loaded or a key the table lacks. |
| `fn TextLoadManager::misc_texture_ptr(&mut self, handle: u32) -> Option<NonNull<cTexture>>` | Returns the loaded misc texture for `handle`, or `None` when unloaded or evicting. |
| `fn misc_texture_ptr(handle: u32) -> Option<NonNull<cTexture>>` | Returns the loaded misc texture for `handle`, or `None` when unloaded or evicting. |
| `fn localize_dat(name: &str) -> Option<String>` | Resolve a localized string by its DAT string id (e.g. `"CORE_PSV_SKILL_HELP_999"`). |
| `fn format_body(text: &str) -> String` | `text` run through the dialog body formatter, which wraps words and fits lines. The buffer it writes into is large enough that it cannot overflow. |
| `fn spawn_message_dialog(text: &str, dialog_type: i32) -> i32` | Spawn a menu message dialog showing `text` and return its dialog handle. `dialog_type` selects the button-set (e.g. `1` = OK-only). |
| `fn dialog_result(dialog_id: i32) -> DialogResult` | Read the current result of a spawned dialog by its handle. |
| `fn is_dialog_open() -> bool` | Whether any modal UI dialog is open or queued. |
| `fn is_dialog_ready_for_input() -> bool` | Whether the active modal UI dialog is ready to accept confirm or cancel input. |
| `const STR_MAX_LEN` |  |
| `const TXT_MAX_UNITS` | The UTF-16 units a TXT layer takes: the font system keeps the count with the terminator in 16 bits. |
| `const STR_ALLOWED_CHARS` |  |
| `struct NumericString` |  |
| `fn NumericString::new(s: &str) -> Self` | Create a new NumericString with validation. |
| `fn NumericString::from_i32(value: i32) -> Self` | `value` in decimal digits, with a leading `-` when negative. |
| `fn NumericString::from_f32(value: f32, decimals: usize) -> Self` | `value` rounded to `decimals` digits after the point and cut to 31 characters; the characters are not checked against `STR_ALLOWED_CHARS`, so NaN and infinity give `NaN` and `inf`. |
| `fn NumericString::as_bytes(&self) -> &[u8]` | The characters, without the terminating zero byte. |
| `fn NumericString::as_bytes_with_null(&self) -> &[u8]` | The characters followed by their terminating zero byte. |
| `fn NumericString::len(&self) -> usize` | The number of characters, at most 31, without the terminating zero byte. |
| `fn NumericString::is_empty(&self) -> bool` | Whether the string holds no characters. |
| `fn NumericString::as_ptr(&self) -> *const u8` | A pointer to the zero-terminated characters, valid while this value lives and is not moved. |
| `fn PartMut::set_text(&mut self, text: &str)` | Renders `text` on a TXT part. |
| `fn PartMut::load_string_by_hash(&mut self, hash: u32, slot: u32)` | Loads the localized string `hash` into slot `slot` of a MSG part. |
| `fn PartMut::render_numeric_string(&mut self, text: &NumericString)` | Renders a numeric string on a STR part. |
| `fn PartMut::set_visible_char_count(&mut self, count: i32)` | How many characters of the part's text are shown; the reveal counts up to it. |
| `fn message_index(_ui: &impl CanTouchUi, name: &str) -> Option<i32>` | The index of the message controller of the UI archive named `name`, which `message_table` and the game's own text setters take; `None` while that archive is not loaded. |
| `fn loaded_messages(_ui: &impl CanTouchUi, name: &str) -> Option<McdFile>` | The message file loaded for the UI archive named `name`, as the message layers naming it read it, texts the host added included; `None` while that archive is not loaded. |
| `fn PartMut::set_string(&mut self, text: &str)` | Puts `text` on a STR part through the layer's own setter, which counts the glyphs; the text is taken as it is, not as a format. |
| `fn PartRef::text(&self) -> Option<String>` | The text the part shows: a TXT part's laid-out text, a STR part's characters, a MSG part's messages one per line. `None` for other parts and for a MSG part whose messages are not plain text. |
| `fn PartRef::has_message(&self, event_hash: u32) -> bool` | Whether the message file a MSG part reads holds the event hashing to `event_hash`. |
| `fn PartRef::message_texts(&self) -> Vec<Option<String>>` | The text of each of the eight message slots of a MSG part, `None` for an empty slot; empty for other parts. |
| `fn PartRef::shown_event(&self, slot: usize) -> Option<McdEvent>` | The event naming the message slot `slot` of a MSG part shows, as the message file its controller holds has it; `None` for other parts, an empty slot or a message no event names. |
| `fn PartRef::messages(&self) -> Option<McdFile>` | The message file the controller of a MSG part holds, texts the host added included; `None` for other parts. |
| `fn PartRef::message_paragraph(&self, slot: usize) -> Option<McdParagraph>` | The paragraph the message in slot `slot` of a MSG part shows, as the message file its controller holds has it; `None` for other parts and an empty slot. |
| `fn PartRef::message_layout(&self) -> Option<MessageLayout>` | The layout a MSG part made of its messages; `None` for other parts. |
| `fn PartRef::text_bounds(&self) -> Option<(u32, u32)>` | Visible width and height of the laid-out text of a TXT part. |
| `fn PartRef::total_bounds(&self) -> Option<(u32, u32)>` | Total width and height of the laid-out text of a TXT part. |
| `fn cUIParts::set_text(&mut self, text: &str)` | Set text on a TXT layer. |
| `fn cUIParts::set_text_scaled(&mut self, text: &str, scale_param: &mut TextScaleParam)` | Set text on a TXT layer with scale parameters |
| `fn cUIParts::load_string_by_hash(&mut self, hash: u32, slot: u32)` | Load a localized string by its hash on a MSG layer |
| `fn cUIParts::load_localized_string(&mut self, hash: u32)` | Load a localized string by hash into the default slot |
| `fn cUIParts::is_text_layer(&self) -> bool` | Whether the part is a TXT, MSG or STR layer. |
| `fn cUIParts::render_numeric_string(&mut self, text: &NumericString)` | Render dynamic numeric text on a STR layer |

## `nierbindings::gameext::ui::transform`

Source: [transform.rs](../../../../nams/nierbindings/src/gameext/ui/transform.rs)

| Item | What it does |
| --- | --- |
| `fn PartRef::translation(&self) -> (f32, f32, f32)` | The runtime translation (x, y, z), which each transform update adds to the layout translation. |
| `fn PartRef::layout_translation(&self) -> (f32, f32, f32)` | The translation the part's UID file gives it, sampled from the file again every tick. |
| `fn PartRef::layout_value(&self, channel: Channel) -> Option<f32>` | The value the part's UID file gives `channel` this tick: the layer's own value, or, with the channel's tracks switched on, its last track of `channel` sampled at the part's clock. `None` for a text channel. |
| `fn PartRef::scale(&self) -> (f32, f32)` | The runtime scale (x, y), which each transform update multiplies with the layout scale. |
| `fn PartRef::color(&self) -> (f32, f32, f32, f32)` | The runtime color (r, g, b, a), which each transform update multiplies with the layout color. |
| `fn PartRef::global_alpha(&self) -> f32` |  |
| `fn PartMut::set_translation(&mut self, x: f32, y: f32, z: f32)` | Runtime translation, added on top of the layout position. |
| `fn PartMut::set_translation_y(&mut self, y: f32)` | Sets the y of the runtime translation, which each transform update adds to the layout translation. |
| `fn PartMut::set_scale(&mut self, x: f32, y: f32)` | Sets the runtime scale, which each transform update multiplies with the layout scale; (1, 1) keeps the layout's. |
| `fn PartMut::set_color(&mut self, r: f32, g: f32, b: f32, a: f32)` | Sets the runtime color, which each transform update multiplies with the layout color; all 1 keeps the layout's. |
| `fn PartMut::set_color_alpha(&mut self, alpha: f32)` | Sets the runtime alpha, which each transform update multiplies with the layout alpha; 1 keeps the layout's. |
| `fn PartMut::set_global_alpha(&mut self, alpha: f32)` |  |
| `fn cUIParts::get_translation(&self) -> (f32, f32, f32)` | The runtime translation (x, y, z), which each transform update adds to the layout translation. |
| `fn cUIParts::set_translation(&mut self, x: f32, y: f32, z: f32)` | Sets the runtime translation, which each transform update adds to the layout translation; (0, 0, 0) keeps the layout's. |
| `fn cUIParts::get_translation_x(&self) -> f32` | The x of the runtime translation, which each transform update adds to the layout translation. |
| `fn cUIParts::get_translation_y(&self) -> f32` | The y of the runtime translation, which each transform update adds to the layout translation. |
| `fn cUIParts::get_translation_z(&self) -> f32` | The z of the runtime translation, which each transform update adds to the layout translation. |
| `fn cUIParts::set_translation_x(&mut self, x: f32)` | Sets the x of the runtime translation, which each transform update adds to the layout translation. |
| `fn cUIParts::set_translation_y(&mut self, y: f32)` | Sets the y of the runtime translation, which each transform update adds to the layout translation. |
| `fn cUIParts::set_translation_z(&mut self, z: f32)` | Sets the z of the runtime translation, which each transform update adds to the layout translation. |
| `fn cUIParts::get_rotation(&self) -> (f32, f32, f32)` | The runtime rotation (x, y, z) in radians, which each transform update adds to the layout rotation. |
| `fn cUIParts::set_rotation(&mut self, x: f32, y: f32, z: f32)` | Sets the runtime rotation in radians, which each transform update adds to the layout rotation; (0, 0, 0) keeps the layout's. |
| `fn cUIParts::get_rotation_x(&self) -> f32` | The x of the runtime rotation in radians, which each transform update adds to the layout rotation. |
| `fn cUIParts::get_rotation_y(&self) -> f32` | The y of the runtime rotation in radians, which each transform update adds to the layout rotation. |
| `fn cUIParts::get_rotation_z(&self) -> f32` | The z of the runtime rotation in radians, which each transform update adds to the layout rotation. |
| `fn cUIParts::set_rotation_x(&mut self, x: f32)` | Sets the x of the runtime rotation in radians, which each transform update adds to the layout rotation. |
| `fn cUIParts::set_rotation_y(&mut self, y: f32)` | Sets the y of the runtime rotation in radians, which each transform update adds to the layout rotation. |
| `fn cUIParts::set_rotation_z(&mut self, z: f32)` | Sets the z of the runtime rotation in radians, which each transform update adds to the layout rotation. |
| `fn cUIParts::get_scale(&self) -> (f32, f32)` | The runtime scale (x, y), which each transform update multiplies with the layout scale. |
| `fn cUIParts::set_scale(&mut self, x: f32, y: f32)` | Sets the runtime scale, which each transform update multiplies with the layout scale; (1, 1) keeps the layout's. |
| `fn cUIParts::set_uniform_scale(&mut self, scale: f32)` | Sets both runtime scale factors to `scale`, which each transform update multiplies with the layout scale. |
| `fn cUIParts::get_scale_x(&self) -> f32` | The x of the runtime scale, which each transform update multiplies with the layout scale. |
| `fn cUIParts::get_scale_y(&self) -> f32` | The y of the runtime scale, which each transform update multiplies with the layout scale. |
| `fn cUIParts::set_scale_x(&mut self, x: f32)` | Sets the x of the runtime scale, which each transform update multiplies with the layout scale. |
| `fn cUIParts::set_scale_y(&mut self, y: f32)` | Sets the y of the runtime scale, which each transform update multiplies with the layout scale. |
| `fn cUIParts::get_color(&self) -> (f32, f32, f32, f32)` | The runtime color (r, g, b, a), which each transform update multiplies with the layout color. |
| `fn cUIParts::set_color(&mut self, r: f32, g: f32, b: f32, a: f32)` | Sets the runtime color, which each transform update multiplies with the layout color; all 1 keeps the layout's. |
| `fn cUIParts::set_color_rgb(&mut self, r: f32, g: f32, b: f32)` | Sets the red, green and blue of the runtime color and keeps its alpha; each transform update multiplies them with the layout color. |
| `fn cUIParts::get_color_r(&self) -> f32` | The red of the runtime color, which each transform update multiplies with the layout red. |
| `fn cUIParts::get_color_g(&self) -> f32` | The green of the runtime color, which each transform update multiplies with the layout green. |
| `fn cUIParts::get_color_b(&self) -> f32` | The blue of the runtime color, which each transform update multiplies with the layout blue. |
| `fn cUIParts::get_color_alpha(&self) -> f32` | The runtime alpha, which each transform update multiplies with the layout alpha. |
| `fn cUIParts::set_color_r(&mut self, r: f32)` | Sets the red of the runtime color, which each transform update multiplies with the layout red. |
| `fn cUIParts::set_color_g(&mut self, g: f32)` | Sets the green of the runtime color, which each transform update multiplies with the layout green. |
| `fn cUIParts::set_color_b(&mut self, b: f32)` | Sets the blue of the runtime color, which each transform update multiplies with the layout blue. |
| `fn cUIParts::set_color_alpha(&mut self, a: f32)` | Sets the runtime alpha, which each transform update multiplies with the layout alpha; 1 keeps the layout's. |
| `fn cUIParts::get_global_alpha(&self) -> f32` |  |
| `fn cUIParts::set_global_alpha(&mut self, alpha: f32)` |  |
| `fn cUIParts::get_affine_unit(&self, index: usize) -> Option<&crate::bindings::UI::cUIAffineUnit>` | Affine unit `index` of the part, `None` past 3: 0 holds the values the UID file gives the part, 1 the runtime values each transform update adds to or multiplies with them, 2 the world values that update leaves. |
| `fn cUIParts::get_affine_unit_mut(&mut self, index: usize) -> Option<&mut crate::bindings::UI::cUIAffineUnit>` | Affine unit `index` of the part, writable, `None` past 3; the units are those of `Self::get_affine_unit`. |
| `fn cUIParts::copy_layout_into_runtime(&mut self)` | Copies the layout translation, rotation, scale and color into the runtime unit and leaves its gradient color; each transform update then adds the layout translation and rotation twice and multiplies the layout scale and color by themselves. |

## `nierbindings::gameext::ui::tree`

Source: [tree.rs](../../../../nams/nierbindings/src/gameext/ui/tree.rs)

| Item | What it does |
| --- | --- |
| `fn cUIParts::get_parent(&self) -> Option<&cUIParts>` | The part this one hangs under in the same controller, `None` for a root part. |
| `fn cUIParts::get_parent_mut(&mut self) -> Option<&mut cUIParts>` | The part this one hangs under in the same controller, writable, `None` for a root part. |
| `fn cUIParts::get_first_child(&self) -> Option<&cUIParts>` | The first of the part's children in part order, `None` when it has none. |
| `fn cUIParts::get_first_child_mut(&mut self) -> Option<&mut cUIParts>` | The first of the part's children in part order, writable, `None` when it has none. |
| `fn cUIParts::get_next_sibling(&self) -> Option<&cUIParts>` | The next part under the same parent in part order, or for a root part the next root part; `None` for the last. |
| `fn cUIParts::get_next_sibling_mut(&mut self) -> Option<&mut cUIParts>` | The next part under the same parent in part order, or for a root part the next root part, writable; `None` for the last. |
| `fn cUIParts::has_children(&self) -> bool` | Whether any part hangs under this one. |
| `fn cUIParts::has_parent(&self) -> bool` | Whether the part hangs under another part of its controller. |
| `fn cUIParts::is_root(&self) -> bool` | Whether the part is a root part of its controller, hanging under no other part. |
| `fn cUIParts::is_leaf(&self) -> bool` | Whether no part hangs under this one. |
| `fn cUIParts::iter_children(&self) -> impl Iterator<Item = &cUIParts>` | The parts hanging directly under this one, in part order. |
| `fn cUIParts::children_count(&self) -> usize` | The number of parts hanging directly under this one. |
| `fn cUIParts::get_depth(&self) -> usize` | The number of parts above this one up to its root part, 0 for a root part. |
| `fn cUIParts::get_root(&self) -> &cUIParts` | The root part above this one, the part itself when it is a root part. |
| `fn cUIParts::is_ancestor_of(&self, other: &cUIParts) -> bool` | Whether this part is among the parts above `other`; `false` for `other` itself. |
| `fn cUIParts::is_descendant_of(&self, other: &cUIParts) -> bool` | Whether `other` is among the parts above this one; `false` for this part itself. |
| `fn cUIParts::get_ancestors(&self) -> Vec<&cUIParts>` | The parts above this one, its parent first and its root part last; empty for a root part. |
| `fn cUIParts::visit_tree<F>(&self, mut visitor: F)` | Calls `visitor` on this part and every part below it, each before its children and children in part order, with its depth below this part, 0 for this part. |
| `struct PartWithDepth` |  |
| `fn cUICtrlImpl::iter_parts_tree(&self) -> Vec<PartWithDepth<'_>>` | Every part reachable from the controller's root parts, each before its children, roots and children in part order, with its depth below the roots; empty before the parse. |
| `fn cUICtrlImpl::get_root_parts(&self) -> Vec<&cUIParts>` | The controller's parts that hang under no other part, in part order; empty before the parse. |
| `fn cUICtrlImpl::get_leaf_parts(&self) -> Vec<&cUIParts>` | The controller's parts with nothing hanging under them, in part order; empty before the parse. |
| `fn cUICtrlImpl::get_max_depth(&self) -> usize` | The largest `cUIParts::get_depth` among the controller's parts, 0 when it has none or before the parse. |
| `fn cUICtrlImpl::get_parts_at_depth(&self, depth: usize) -> Vec<&cUIParts>` | The controller's parts with `depth` parts above them, in part order; empty before the parse. |
| `fn cUICtrlImpl::find_part<F>(&self, predicate: F) -> Option<&cUIParts>` | The first part in the order of `Self::iter_parts_tree` that `predicate` accepts. |

## `nierbindings::gameext::ui::uid`

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/ui/uid/mod.rs)

| Item | What it does |
| --- | --- |
| `const MAX_LAYERS` | Layer ids are listed as bytes by the animations, and `0xff` marks an unused entry. |
| `const MIN_LAYER_ID` | A layer id of 0 means the layer has none. |
| `const MAX_LAYER_ID` | The parser's id lookup covers ids up to 99. |
| `const MAX_DEPTH` | The parser refuses a layer nested deeper. |
| `const MAX_LOOKUP_INDEX` | The last layer index the controller's id lookup can hold: it stores entry indices as signed bytes, so a layer with an id, or one an animation moves, past this is treated as missing. |
| `const MAX_CHANNEL` | The highest track channel the parser knows: 0 to 15 move the affine unit, 16 to 18 the text of a message or counter layer. |
| `enum UidError` |  |
| `enum Channel` | One animated value of a part: 0 to 15 in the order of the part's affine unit, 16 to 18 the text spacing of a message or counter layer. |
| `const fn Channel::from_index(index: u32) -> Self` | The channel a track names by `index`, `Other` for an index past 18. |
| `const fn Channel::index(self) -> u32` | The index a track names the channel by; `Other` gives back its own number. |
| `fn Channel::of_field(name: FieldName, component: u8) -> Option<Self>` | The channel that moves component `component` of the layer field `name`, which the sampler copies from the entry into the affine unit before it applies the tracks. |
| `const fn Channel::animate_group(self) -> Option<u8>` | The component of the layer's `Animate` field that switches the channel's tracks on; the sampler skips a track whose component is off. Text channels have none. |

### `build.rs`

Source: [build.rs](../../../../nams/nierbindings/src/gameext/ui/uid/build.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `fn UidFile::validate(&self) -> Result<(), UidError>` | Checks what the parser refuses or would read wrongly. |
| `fn UidFile::build(&self) -> Result<Vec<u8>, UidError>` | Writes the `.uid` in the order the shipped files use: header, entries, then per layer its type data, extension words and tracks, then the id table of the layers with an id, then the animations. |

### `compat.rs`

Source: [compat.rs](../../../../nams/nierbindings/src/gameext/ui/uid/compat.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `enum Incompatibility` | A way a file would stop the class built on the original from finding what it addresses. Classes reach layers by id and animations by index, so these are the parts of the original that have to stay. |
| `fn UidFile::compatible_with(&self, original: &UidFile) -> Vec<Incompatibility>` | What the class built on `original` could no longer find in this file: every layer id, its type, extension and embedded UI, and every animation index of `original` have to be present. Layers without an id, new ids and new animations are free. |

### `fields.rs`

Source: [fields.rs](../../../../nams/nierbindings/src/gameext/ui/uid/fields.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `enum FieldGroup` |  |
| `enum FieldKind` |  |
| `const fn FieldKind::size(self) -> usize` | The bytes one component of this kind takes; a text takes one per character. |
| `const fn FieldKind::is_text(self) -> bool` | Whether the kind holds a string, `Text` or `Chars`, rather than a number. |
| `enum Place` | Where a field lives: in the layer's entry, in its type data or in its extension words. |
| `struct LayerSet` | The layer types that carry a field. |
| `const fn LayerSet::of(kind: LayerType) -> Self` | The set holding only `kind`; empty for `Unknown`. |
| `const fn LayerSet::contains(self, kind: LayerType) -> bool` | Whether `kind` is in the set; never for `Unknown`. |
| `enum FieldName` |  |
| `struct FieldDef` | One value of a layer: where it lives and how it is stored. Its index in `FIELDS` names it. |
| `const fn FieldDef::live(&self) -> bool` | Whether a change reaches a part that is already on screen: the layout values of the part are read again every tick and render, a layer's values every render, an extension's words through its parser. What the parser resolves into other objects when the UI is created (embedded UIs, textures, fonts, message texts), the random units, the tracks and the text layer's font layout change only when the UI is created again. |
| `fn FieldDef::applies(&self, layer: &UidLayer) -> bool` | Whether `layer` carries this field. |
| `fn FieldDef::get(&self, layer: &UidLayer, component: u8) -> Option<f64>` | Component `component` as a number, `None` for a text, a layer without the field or a component past the last. |
| `fn FieldDef::text(&self, layer: &UidLayer) -> Option<String>` | The text of a text field, `None` for a number or a layer without the field. |
| `fn FieldDef::text_capacity(&self) -> usize` | The longest text the field takes. |
| `const FIELDS` |  |

### `file.rs`

Source: [file.rs](../../../../nams/nierbindings/src/gameext/ui/uid/file.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `struct UidAnimation` | An animation a controller can play: a window in seconds and the layers it moves. |
| `struct UidPiece` | A layer cut out of a file with every layer below it, and the animations that move any of them, each listing only those. |
| `fn UidPiece::layers(&self) -> &[UidLayer]` | The piece's layers in file order, the cut layer first and without a parent; parents are indices into this list. |
| `fn UidPiece::animations(&self) -> &[UidAnimation]` | The animations that move any layer of the piece, each listing only the piece's layer ids. |
| `enum Problem` | What a file carries that the parser skips without effect. |
| `struct UidFile` | A UID file as a document: its layers in file order, parents by index, and its animations. |
| `fn UidFile::new() -> Self` | An empty file with a frame time of 1/60 s and the alignment flags 0x11. |
| `fn UidFile::layers(&self) -> &[UidLayer]` | The layers in file order; parents are indices into this list. |
| `fn UidFile::animations(&self) -> &[UidAnimation]` | The animations in file order. |
| `fn UidFile::layer(&self, index: usize) -> Result<&UidLayer, UidError>` | The layer at `index`; `NoSuchLayer` past the last. |
| `fn UidFile::layer_mut(&mut self, index: usize) -> Result<&mut UidLayer, UidError>` | The layer at `index`, writable; `NoSuchLayer` past the last. |
| `fn UidFile::layer_by_id(&self, layer_id: u32) -> Option<usize>` | The layer with id `layer_id`; 0 names none. |
| `fn UidFile::next_layer_id(&self) -> Option<u32>` | The lowest layer id not in use, `None` when every id is taken. |
| `fn UidFile::set_layer_id(&mut self, index: usize, layer_id: u32) -> Result<(), UidError>` | Gives the layer at `index` the id `layer_id`, 0 for none, and renames it in every animation that lists it. |
| `fn UidFile::depth(&self, index: usize) -> u32` | Nesting depth below the roots; a parent chain longer than the layer count is a cycle and counts as depth 0. |
| `fn UidFile::depth_or_cycle(&self, index: usize) -> Option<u32>` | Nesting depth below the roots, `None` when the parent chain never reaches a root. |
| `fn UidFile::children(&self, index: usize) -> Vec<usize>` | The indices of the layers whose parent is the layer at `index`, in file order; empty when none is. |
| `fn UidFile::insert_layer(&mut self, at: usize, mut layer: UidLayer) -> Result<usize, UidError>` | Puts `layer` at `at`. Its parent index refers to the layers before the insert and has to come before `at`; an id already in use is replaced by the lowest free one. |
| `fn UidFile::remove_layer(&mut self, index: usize) -> Result<UidLayer, UidError>` | Takes the layer at `index` out; a layer with children stays. |
| `fn UidFile::duplicate_layer(&mut self, index: usize) -> Result<usize, UidError>` | A copy of the layer at `index` right after it, with the same parent and, when the layer has an id, the lowest free id. |
| `fn UidFile::move_layer(&mut self, from: usize, to: usize) -> Result<(), UidError>` | Moves the layer at `from` to `to`; parents keep coming before their children. |
| `fn UidFile::set_parent(&mut self, index: usize, parent: Option<usize>) -> Result<(), UidError>` | Hangs the layer at `index` under `parent`, which has to come before it, or makes it a root with `None`. |
| `fn UidFile::set_extension(&mut self, index: usize, kind: Option<ExtensionType>) -> Result<(), UidError>` | Gives the layer at `index` an extension of `kind` with every word zero, or none. Only an extension that draws the layer's type is taken. |
| `fn UidFile::problems(&self) -> Vec<Problem>` | What the parser would skip: animations naming layer ids no layer has. |
| `fn UidFile::animation(&self, index: usize) -> Result<&UidAnimation, UidError>` | The animation at position `index` in file order, not the one carrying slot index `index`; `NoSuchAnimation` past the last. |
| `fn UidFile::animation_mut(&mut self, index: usize) -> Result<&mut UidAnimation, UidError>` | The animation at position `index` in file order, writable; `NoSuchAnimation` past the last. |
| `fn UidFile::add_animation(&mut self, animation: UidAnimation) -> Result<usize, UidError>` | Appends `animation` and returns its position; `LayerRefsFull` when it lists more layers than an animation holds. Its slot index and layer ids are not checked. |
| `fn UidFile::remove_animation(&mut self, index: usize) -> Result<UidAnimation, UidError>` | Takes out the animation at position `index`; `NoSuchAnimation` past the last. |
| `fn UidFile::next_animation_index(&self) -> u32` | The index after the highest one the file's animations have. |
| `fn UidFile::piece(&self, index: usize) -> Result<UidPiece, UidError>` | The layer at `index` with every layer below it, and the animations that move any of them. |
| `fn UidFile::insert_piece(&mut self, piece: UidPiece, parent: Option<usize>, at: usize) -> Result<usize, UidError>` | Puts `piece` at `at`, its first layer under `parent`, which has to come before `at`. A layer id the file has already gives way to the lowest free one, in the piece's animations too. The animations come after the file's, each keeping its index unless an animation of the file has it. Returns where the first layer went. |
| `fn UidFile::track(&self, layer: usize, track: usize) -> Result<&Track, UidError>` | Track `track` of the layer at `layer`; `NoSuchLayer` or `NoSuchTrack` when either is missing. |
| `fn UidFile::track_mut(&mut self, layer: usize, track: usize) -> Result<&mut Track, UidError>` | Track `track` of the layer at `layer`, writable; `NoSuchLayer` or `NoSuchTrack` when either is missing. |
| `fn UidFile::add_track(&mut self, layer: usize, track: Track) -> Result<usize, UidError>` | Appends `track` as the last track of the layer at `layer` and returns its index; `NoSuchLayer` past the last layer. |
| `fn UidFile::remove_track(&mut self, layer: usize, track: usize) -> Result<Track, UidError>` | Takes track `track` out of the layer at `layer`; `NoSuchLayer` or `NoSuchTrack` when either is missing. |
| `fn UidFile::add_key(&mut self, layer: usize, track: usize, time: f32, value: f32) -> Result<usize, UidError>` | Puts a key at `time` into the track, keeping the keys in time order; `value` is rounded to the track's range. |
| `fn UidFile::set_key(&mut self, layer: usize, track: usize, key: usize, time: f32, value: f32) -> Result<usize, UidError>` | Changes a key and returns where it sits once the keys are in time order again. |
| `fn UidFile::remove_key(&mut self, layer: usize, track: usize, key: usize) -> Result<Key, UidError>` | Takes key `key` out of track `track` of the layer at `layer`; an error when the layer, track or key is missing. |

### `layer.rs`

Source: [layer.rs](../../../../nams/nierbindings/src/gameext/ui/uid/layer.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `struct UidExtension` | The extension a layer carries: its type id and the fourteen words that type's parser reads. |
| `fn UidExtension::kind(&self) -> ExtensionType` | The extension type the type id names; `Unknown` for an id no type has. |
| `struct Key` | One key of a track: a time in seconds and the value as a fraction of the track's range. |
| `struct Track` | The keys of one channel of a layer, sampled at the part's clock in seconds. A key's value is a 16-bit fraction of the range `min..=max`. Outside the keys the value clamps to the first or last key; with `wrap` the sampled time wraps into `start..=end` instead. |
| `fn Track::new(channel: Channel, min: f32, max: f32, start: f32, end: f32) -> Self` | An empty track of `channel` with the range `min..=max` and the window `start..=end` in seconds, not wrapping. |
| `fn Track::min(&self) -> f32` | The low end of the range, the value of fraction 0. |
| `fn Track::max(&self) -> f32` | The high end of the range, the value of fraction 65535. |
| `fn Track::set_range(&mut self, min: f32, max: f32)` | Changes the range; the keys keep their fractions, so their values move with it. |
| `fn Track::value(&self, key: &Key) -> f32` | The value `key` stands for: its fraction of this track's range. |
| `fn Track::fraction_of(&self, value: f32) -> u16` | The nearest fraction of the range to `value`, clamped to the range. |
| `fn Track::sample_time(&self, time: f32) -> f32` | The time the sampler reads the track at for a part whose clock shows `time`. Without `wrap`, or inside `start..=end`, that is `time`. Past the end it is folded back into the window by whole windows; before the start it lands in the window only when it is less than one window early. |
| `fn Track::include(&mut self, value: f32)` | Grows the range to hold `value`; the keys keep their values to the nearest step of the grown range. |
| `fn Track::sample(&self, clock: f32) -> Option<f32>` | The value the track gives a part whose clock shows `clock`: the first key's up to its time, the last key's from its time on, and between two keys a straight line. For the z rotation, two keys more than half a turn apart are each brought into `0..TAU` first. `None` for a track without keys. |
| `struct UidLayer` | One layer of a UID file: its entry and type data as stored, its extension words and tracks. |
| `fn UidLayer::blank(kind: LayerType) -> Option<Self>` | A layer of `kind` with neutral values, without parent and without id. |
| `fn UidLayer::extension(&self) -> Option<&UidExtension>` | The layer's extension, `None` when it has none. |
| `fn UidLayer::layer_id(&self) -> u32` | The id animations and embedded lookups name the layer by; 0 for none. |
| `fn UidLayer::parent(&self) -> Option<usize>` | The index of the parent layer in the file, `None` for a root. |
| `fn UidLayer::set_parent(&mut self, parent: Option<usize>)` | Points the layer at another layer as its parent, or at none; the file's `UidFile::set_parent` checks the order, this does not. |
| `fn UidLayer::layer_type(&self) -> LayerType` | The layer type the entry names; `Unknown` for a type value no layer type has. |
| `fn UidLayer::embeds_uid(&self) -> bool` | Whether a container layer names a UID file it embeds. |
| `fn UidLayer::visible(&self) -> bool` | Whether the entry's visible word is non-zero, the condition for a part created from the layer to start with its visible flag set. |
| `fn UidLayer::z_order(&self) -> f32` |  |
| `fn UidLayer::field(&self, name: FieldName) -> Option<usize>` | The index in `FIELDS` of the field `name` as this layer carries it. |
| `fn UidLayer::value(&self, field: usize, component: u8) -> Option<f64>` | Component `component` of field `field` of `FIELDS`, `None` for a field this layer does not carry. |
| `fn UidLayer::set_value(&mut self, field: usize, component: u8, value: f64) -> Result<(), UidError>` | Sets component `component` of field `field` of `FIELDS` to `value`; an error for an index past `FIELDS`, a text field, a field this layer does not carry, a component past the last or a value the field's type cannot hold unchanged. |
| `fn UidLayer::get(&self, name: FieldName, component: u8) -> Option<f64>` | Component `component` of the field `name` as this layer carries it. |
| `fn UidLayer::set(&mut self, name: FieldName, component: u8, value: f64) -> Result<(), UidError>` | Sets component `component` of the field `name` as this layer carries it, with the errors of `Self::set_value`; `NotOnThisLayer` when the layer carries no such field. |
| `fn UidLayer::key_at(&mut self, channel: Channel, time: f32, value: f32) -> Result<(), UidError>` | Keys `channel` to `value` for a part whose clock shows `time`, and switches the channel's tracks on. The key goes into the channel's last track, which the sampler applies over the others, or into a new one, at the time the sampler reads that track at; a key less than half a tick from that time takes the value instead. The track's range grows to hold `value`. |
| `fn UidLayer::animates(&self, channel: Channel) -> bool` | Whether a track of the layer moves `channel`: the layer has one, and the channel's tracks are switched on. Always `false` for a text channel. |
| `fn UidLayer::value_at(&self, channel: Channel, clock: f32) -> Option<f32>` | The value the layer's tracks give `channel` for a part whose clock shows `clock`: that of the last of them, each laid over the one before. `None` when no track moves `channel`. |
| `fn UidLayer::text(&self, field: usize) -> Option<String>` | The text of a text field of `FIELDS`, `None` for a field this layer does not carry. |
| `fn UidLayer::set_text(&mut self, field: usize, text: &str) -> Result<(), UidError>` | Sets text field `field` of `FIELDS` to `text`, plain ASCII without NUL up to the field's capacity; an empty embedded UID name drops a container's type data, and a non-empty one gives it type data when it has none. |

### `live.rs`

Source: [live.rs](../../../../nams/nierbindings/src/gameext/ui/uid/live.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `enum ApplyError` | Why a layer could not be put into a part on screen. |
| `fn PartRef::accepts(&self, layer: &UidLayer) -> Result<(), ApplyError>` | Whether `PartMut::apply_layer` would take `layer`: the part has the layer's type, parent, layer id and extension. |
| `fn PartMut::apply_layer(&mut self, layer: &UidLayer) -> Result<(), ApplyError>` | Puts the values of `layer` that reach a part on screen (`FieldDef::live`) into the part: the layout transform and colors, visibility and the ignore-parent flags, gradient, anchors, pivot mode and z order, the type data, and the extension's words through its parser. Parent, layer id, random units and tracks stay as parsed. Nothing changes on an error. |
| `unsafe fn PartMut::read_embedded_from(&mut self, header: NonNull<UIDHeader>, file: &UidFile) -> Result<(), ApplyError>` | Points every part of the UI this container part embeds at `header`, which holds `file`, so each tick samples them from it, and fills that UI's animation slots from `file` when it holds as many as `file` has animations. Nothing changes unless every embedded part takes its layer and all of them read one file. Safety: `header` is the start of a UID file with `file`'s bytes that stays allocated and unchanged while any part points into it. |
| `fn UiMut::apply_layers(&mut self, file: &UidFile) -> Result<(), ApplyError>` | Puts every layer of `file` into the part at its index with `PartMut::apply_layer`; nothing changes unless every part takes its layer. |
| `unsafe fn UiMut::read_from(&mut self, header: NonNull<UIDHeader>, file: &UidFile) -> Result<(), ApplyError>` | Points every part of the UI at `header`, which holds `file`, so each tick samples the parts' transforms, colors and tracks from it instead of the file the UI was built from, and fills the controller's animation slots from `file` when it holds as many as `file` has animations; a slot takes effect when it is next played. Nothing changes unless every part takes its layer and all parts read one file. Safety: `header` is the start of a UID file with `file`'s bytes that stays allocated and unchanged while any part points into it. |

### `parse.rs`

Source: [parse.rs](../../../../nams/nierbindings/src/gameext/ui/uid/parse.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `fn UidFile::open(bytes: &[u8]) -> Result<Self, UidError>` | Reads a `.uid`. |

### `source.rs`

Source: [source.rs](../../../../nams/nierbindings/src/gameext/ui/uid/source.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `enum UidSourceError` |  |
| `struct UiLocation` | Where a UI's archive sits in the mounted archives. Finding it asks the file system, reading it afterwards is plain file access. |
| `fn UiLocation::find(_ui: &impl CanTouchUi, name: &str) -> Result<Self, UidSourceError>` | The archive `ui/ui_<name><language>.dat` of the current language, looked up in the order the UI system tries the language suffixes in. |
| `fn UiLocation::path(&self) -> &str` | The archive's path, `ui/ui_<name><suffix>.dat` with the language suffix it was found under. |
| `fn UiLocation::read(&self) -> Result<UiArchive, UidSourceError>` | Reads the archive from where it was found; `Unreadable` when the read fails, `NotAnArchive` when the bytes are no `.dat` archive. |
| `struct UiArchive` | A UI archive read out of the mounted archives: the UID files of one UI name, one per part. |
| `fn UiArchive::open(ui: &impl CanTouchUi, name: &str) -> Result<Self, UidSourceError>` | The archive of the UI named `name`, found and read in one go. |
| `fn UiArchive::name(&self) -> &str` | The UI name the archive was opened for. |
| `fn UiArchive::path(&self) -> &str` | The path the archive was read from, `ui/ui_<name><suffix>.dat` with the language suffix it was found under. |
| `fn UiArchive::parts(&self) -> Vec<u32>` | The part indices the archive holds a UID file for, ascending. |
| `fn UiArchive::uid(&self, part_index: u32) -> Result<Vec<u8>, UidSourceError>` | The bytes of `<name><part_index:04x>.uid`. |
| `fn UiArchive::messages(&self) -> Result<McdFile, UidSourceError>` | The archive's message file, `mess<name>.mcd`, as it ships; message layers name it by the archive's name. |
| `fn UiArchive::sprites(&self) -> Result<SpriteTable, UidSourceError>` | The archive's sprite table, `<name>.uvd`: its atlas textures and the sprites image and nine-grid layers name. |
| `struct UiCatalogEntry` | A UI the resource registry names. |
| `fn UiCatalogEntry::class(&self, ui: &impl CanTouchUi, part_index: u32) -> Option<&'static str>` | The class behind `<name><part_index:04x>.uid`. |
| `fn UiCatalogEntry::classes(&self, ui: &impl CanTouchUi) -> BTreeMap<u32, &'static str>` | Every registered part index of this UI paired with its runtime class name. |
| `struct UiCatalog` | The UIs the resource registry names. |
| `fn UiCatalog::read(_ui: &impl CanTouchUi) -> Vec<UiCatalogEntry>` | Every UI the resource registry names, in registry order. |

### `sprites.rs`

Source: [sprites.rs](../../../../nams/nierbindings/src/gameext/ui/uid/sprites.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `enum SpriteError` |  |
| `struct Sprite` | A rectangle of an atlas texture that image and nine-grid layers name by sprite id. |
| `fn Sprite::uv(&self) -> [f32; 4]` | The sprite's rectangle in texture coordinates: left, top, right, bottom. |
| `struct SpriteRect` | A sprite's rectangle on its atlas texture in pixels, and the texture coordinates per pixel, as the sprite lookup of image and nine-grid layers returns them. |
| `fn SpriteRect::uv(&self) -> [f32; 4]` | The rectangle in texture coordinates: left, top, right, bottom. |
| `struct AtlasTexture` | An atlas texture of a UI archive, by its texture id. |
| `struct SpriteTable` | The `.uvd` of a UI archive: its atlas textures and the sprites on them, in ascending order of texture id and sprite id. |
| `fn SpriteTable::open(bytes: &[u8]) -> Result<Self, SpriteError>` | Reads a `.uvd`. |
| `fn SpriteTable::sprites(&self) -> &[Sprite]` | The sprites in ascending order of texture id, then sprite id, as the file has to store them. |
| `fn SpriteTable::textures(&self) -> &[AtlasTexture]` | The atlas textures in file order. |
| `fn SpriteTable::find(&self, texture_id: u32, sprite_id: u32) -> Option<&Sprite>` | The sprite `sprite_id` on atlas texture `texture_id`, found as an image or nine-grid layer naming both finds it. |

### `typed.rs`

Source: [typed.rs](../../../../nams/nierbindings/src/gameext/ui/uid/typed.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `trait LayerBytes` | The bytes of one layer a field view reads: its entry, its type data and its extension words. |
| `trait LayerBytesMut` | The bytes of one layer a field view writes. |
| `struct LoadedLayer` | A part's layer in the UID file it was parsed from, read while the token borrow lasts. |
| `struct LoadedLayerMut` | A part's layer in the UID file it was parsed from, written through a write view of the part. The file is shared: every UI parsed from it later reads what was written. |
| `struct EntryFields` | The fields of the entry every layer has. |

### `xml.rs`

Readable XML representation for UID layouts, round-tripping through `UidFile`.

Source: [xml.rs](../../../../nams/nierbindings/src/gameext/ui/uid/xml.rs) (re-exported from `nierbindings::gameext::ui::uid`)

| Item | What it does |
| --- | --- |
| `enum UidXmlError` | Failure while converting a `UidFile` to or from `.uid.xml`. |
| `fn UidFile::to_xml(&self) -> Result<String, UidXmlError>` | Serializes the file as a readable `.uid.xml` document. |
| `fn UidFile::to_xml_with_sprites(&self, sprites: &[&SpriteTable]) -> Result<String, UidXmlError>` | Serializes the file as `.uid.xml`, adding sprite and texture name annotations from `sprites`. |
| `fn UidFile::from_xml(xml: &str) -> Result<Self, UidXmlError>` | Parses a `.uid.xml` document into a `UidFile`. |
| `fn UidFile::from_xml_bytes(bytes: &[u8]) -> Result<Self, UidXmlError>` | Parses UTF-8 `.uid.xml` bytes into a `UidFile`. |
| `fn UidFile::open_any(bytes: &[u8]) -> Result<Self, UidXmlError>` | Reads either binary `.uid` or text `.uid.xml` bytes. |

## `nierbindings::gameext::ui::uid_builder`

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/ui/uid_builder/mod.rs)

| Item | What it does |
| --- | --- |
| `enum Anchor` |  |
| `struct RandomUnit` | Procedural random animation on one property channel. Active when duration, cycles and amplitude are all positive; mode (0 linear, 1 catmull-rom, 2 step) only applies to channels 0..=7. |
| `struct EntryCommon` | Shared transform/color/visibility for any layer entry. |
| `enum LayerData` | Per-type layer payloads. |
| `struct Extension` |  |
| `struct Layer` | One layer: shared entry fields + its typed payload. |
| `struct AnimKeyframe` | Accumulates layers, then serializes a `.uid` byte buffer. |
| `struct AnimProperty` |  |
| `struct Animation` |  |
| `struct UidBuilder` |  |
| `fn UidBuilder::new() -> Self` | A builder with no layers and no animations whose header carries a frame time of 1/60 s and the alignment flags 0x11. |
| `fn UidBuilder::with_alignment(mut self, flags: u32) -> Self` | Sets the alignment flags the header carries; `Self::new` starts with 0x11. |
| `fn UidBuilder::add_animation(&mut self, anim: Animation)` | Register an animation playable via `cUICtrl::play_animation(index)`. |
| `fn UidBuilder::add(&mut self, common: EntryCommon, data: LayerData) -> i32` | Add a layer; returns its 0-based index for use as a `parent`. |
| `fn UidBuilder::add_ext(&mut self, common: EntryCommon, data: LayerData, extension: Extension) -> i32` | Add a layer with an attached effect extension; returns its 0-based index. |
| `fn UidBuilder::add_container(&mut self, parent: i32, z_order: f32) -> i32` | Container (LOC) with no sub-UID. |
| `fn UidBuilder::add_runtime_image(&mut self, parent: i32, z_order: f32, width: f32, height: f32, anchor_x: Anchor, anchor_y: Anchor, translation: [f32; 3]) -> i32` | IMG in No-Texture Mode (`texture_hash = 0`): the layer's `->texture` is set at runtime. |
| `fn UidBuilder::add_fullscreen_image(&mut self, parent: i32, z_order: f32) -> i32` | IMG in fullscreen render mode (renderMode = 1): the game draws it at SCREEN_WIDTH x SCREEN_HEIGHT and ignores anchor/position. |
| `fn UidBuilder::build(&self) -> Vec<u8>` | Serialize the `.uid`: UIDHeader \| EntryUILayer[] \| Entry2[] \| (no animations) \| LayerData blobs All internal offsets are relative to offset 0. |

### `animations.rs`

Source: [animations.rs](../../../../nams/nierbindings/src/gameext/ui/uid_builder/animations.rs) (re-exported from `nierbindings::gameext::ui::uid_builder`)

| Item | What it does |
| --- | --- |
| `struct AnimationBuilder` |  |
| `fn AnimationBuilder::new(index: u32, start_time: f32, end_time: f32) -> Self` | An animation for slot `index` with the window `start_time..end_time` in seconds, no tracks, no target layers and not looping. |
| `fn AnimationBuilder::with_alpha_track(mut self, layer: i32, keys: Vec<AnimKeyframe>) -> Self` | Adds an alpha track with the range 0..1 to the layer at index `layer`, spanning the times of the first and last of `keys`; nothing for empty `keys`. |
| `fn AnimationBuilder::with_target_layer(mut self, layer: i32) -> Self` | Adds the layer at index `layer` to the layers the animation moves, ignored outside 0..=253; an animation without any moves the layers its tracks key. |
| `fn AnimationBuilder::build(self) -> Animation` | The finished animation, for `UidBuilder::add_animation`. |
| `fn AnimKeyframe::smoothstep(start_time: f32, end_time: f32, from: f32, to: f32, steps: usize) -> Vec<Self>` | `steps + 1` keys evenly spaced from `start_time` to `end_time`, their values eased from `from` to `to` by smoothstep; `steps` 0 counts as 1. |

### `components.rs`

Source: [components.rs](../../../../nams/nierbindings/src/gameext/ui/uid_builder/components.rs) (re-exported from `nierbindings::gameext::ui::uid_builder`)

| Item | What it does |
| --- | --- |
| `struct ComponentBuilder` |  |
| `fn ComponentBuilder::container() -> Self` | A container layer that embeds no UID file, with default animation index 0. |
| `fn ComponentBuilder::group() -> Self` | A container layer that embeds no UID file, with default animation index -1. |
| `fn ComponentBuilder::image(width: f32, height: f32) -> Self` | An image layer `width` by `height` with texture hash 0, sprite id 0 and both anchors `Start`. |
| `fn ComponentBuilder::rectangle(width: f32, height: f32) -> Self` | A nine-grid layer naming sprite `0x7f346b96` on texture `0x0dcd0e51` with the size 411 by 64, which `Self::build` scales to `width` by `height`. |
| `fn ComponentBuilder::text(horizontal: Anchor, vertical: Anchor) -> Self` | A string layer anchored `horizontal` and `vertical`, with a white main color and a black shadow color. |
| `fn ComponentBuilder::with_parent(mut self, parent: i32) -> Self` | Hangs the layer under the layer at index `parent`; -1, the default, makes it a root. |
| `fn ComponentBuilder::with_position(mut self, x: f32, y: f32) -> Self` | Sets the x and y of the layer's translation and keeps its z. |
| `fn ComponentBuilder::with_scale(mut self, x: f32, y: f32) -> Self` | Sets the layer's x and y scale, 1 by default; `Self::build` multiplies a rectangle's size factor in. |
| `fn ComponentBuilder::with_uniform_scale(self, scale: f32) -> Self` | Sets both scales of the layer to `scale`, as `Self::with_scale` does. |
| `fn ComponentBuilder::with_opacity(mut self, opacity: f32) -> Self` | Sets the layer's alpha, 1 by default. |
| `fn ComponentBuilder::with_color(mut self, rgba: [f32; 4]) -> Self` | Sets the layer's color from the first three of `rgba` and its alpha from the fourth. |
| `fn ComponentBuilder::with_rgb(mut self, rgb: [f32; 3]) -> Self` | Sets the layer's color and keeps its alpha. |
| `fn ComponentBuilder::with_z_order(mut self, order: f32) -> Self` | Sets the z order value written into the layer's entry, 0 by default. |
| `fn ComponentBuilder::build(mut self, builder: &mut UidBuilder) -> i32` | Adds the layer to `builder` with a rectangle's size factor multiplied into its scale, and returns its index for use as a parent. |

### `rows.rs`

Source: [rows.rs](../../../../nams/nierbindings/src/gameext/ui/uid_builder/rows.rs) (re-exported from `nierbindings::gameext::ui::uid_builder`)

| Item | What it does |
| --- | --- |
| `struct HorizontalRowBuilder` |  |
| `fn HorizontalRowBuilder::new(spacing: f32) -> Self` | A row whose layers stand `spacing` apart along x, at (0, 0), under no parent and aligned `Start`. |
| `fn HorizontalRowBuilder::with_parent(mut self, parent: i32) -> Self` | Hangs every layer of the row under the layer at index `parent`; -1, the default, makes them roots. |
| `fn HorizontalRowBuilder::with_position(mut self, x: f32, y: f32) -> Self` | Sets the point the row is aligned on; every layer of the row gets `y`. |
| `fn HorizontalRowBuilder::with_alignment(mut self, alignment: Anchor) -> Self` | Which point of the row sits at its position: the first layer with `Start`, the middle between first and last with `Center`, the last with `End`. |
| `fn HorizontalRowBuilder::build<const N: usize>(self, builder: &mut UidBuilder, components: [ComponentBuilder; N]) -> [i32; N]` | Adds `components` to `builder` in order, under the row's parent and placed `spacing` apart along x by the row's alignment and position, replacing their own parent and x and y, and returns their indices. |

## `nierbindings::gameext::ui::widget`

Source: [widget.rs](../../../../nams/nierbindings/src/gameext/ui/widget.rs)

| Item | What it does |
| --- | --- |
| `trait Widget` | A UI you draw and drive yourself. |
| `enum Tick` | What a widget asks for after its tick. |
| `struct Closed` | The UI was closed; the change did not run. |
| `struct Handle` | Your access to a widget after `UiApi::show`. Copy it freely. |
| `fn Handle::update<F: FnOnce(&mut W) + Send + 'static>(&self, f: F) -> Result<(), Closed>` | Changes the widget's data. `f` runs right before the widget's next tick, on the same thread as the tick; a panic in `f` closes the UI. |
| `fn Handle::is_open(&self) -> bool` | Whether the UI is still on screen. |
| `fn Handle::close(&self)` | Closes the UI and drops the widget. |
| `struct UiApi` | Custom UIs built from `Widget`s, as the host offers them. |
| `fn UiApi::show<W: Widget>(&'static self, widget: W) -> Option<Handle<W>>` | Shows `widget` from the next frame on. `None` when the host could not take it. |
