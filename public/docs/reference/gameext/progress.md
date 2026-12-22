# `nierbindings::gameext::progress`

_Generated from the comments in the source._

## `nierbindings::gameext::progress::achievements`

Achievement unlock queries, progress updates, and Steam API metadata.

Source: [achievements.rs](../../../../nams/nierbindings/src/gameext/progress/achievements.rs)

| Item                                                                                      | What it does                                                                                        |
| ----------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `fn has_achievement(_scene: &Scene<'_>, achievement: Achievement_ALL) -> bool`            | Whether `achievement` is currently unlocked for the active user.                                    |
| `fn unlock_achievement(_scene: &mut Scene<'_>, achievement: Achievement_ALL) -> bool`     | Unlocks `achievement` for the active user; returns false when locked out or unavailable.            |
| `fn increment_achievement_progress(_scene: &mut Scene<'_>, achievement: Achievement_ALL)` | Increments the earnable progress counter for `achievement` and unlocks it upon reaching its target. |
| `fn is_secret_achievement(achievement: Achievement_ALL) -> bool`                          | Whether `achievement` is classified as a hidden secret trophy.                                      |
| `fn steam_achievement_api_name(achievement: Achievement_ALL) -> Option<&'static str>`     | Static Steam API achievement name for `achievement`, or `None` when out of range.                   |

## `nierbindings::gameext::progress::chapters`

Chapter select table and chapter jumps.

Source: [chapters.rs](../../../../nams/nierbindings/src/gameext/progress/chapters.rs)

| Item                                                                                                    | What it does                                                                                                                                                                                               |
| ------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `enum ChapterCharacter`                                                                                 | Playable character choice applied before starting a chapter jump.                                                                                                                                          |
| `struct ChapterEntryRef`                                                                                | Borrowed read view of one entry in the loaded chapter table.                                                                                                                                               |
| `fn ChapterEntryRef::index(&self) -> u8`                                                                | Zero-based chapter index stored in this entry.                                                                                                                                                             |
| `fn ChapterEntryRef::major(&self) -> u8`                                                                | Major chapter number (1-based).                                                                                                                                                                            |
| `fn ChapterEntryRef::sub(&self) -> u8`                                                                  | Sub-chapter number.                                                                                                                                                                                        |
| `fn ChapterEntryRef::leaf(&self) -> u8`                                                                 | Leaf chapter number.                                                                                                                                                                                       |
| `fn ChapterEntryRef::route(&self) -> u8`                                                                | Route selector stored on this chapter entry (`1` = B, `3` = C, else A).                                                                                                                                    |
| `fn ChapterEntryRef::characters_mask(&self) -> u32`                                                     | Bitmask of selectable playable characters (bit 0 = 2B, bit 1 = 9S, bit 2 = A2).                                                                                                                            |
| `fn ChapterEntryRef::phase(&self) -> u32`                                                               | Phase group identifier for this chapter.                                                                                                                                                                   |
| `fn ChapterEntryRef::name(&self) -> Option<&'t str>`                                                    | Subphase name of this chapter, or `None` when empty or not valid UTF-8.                                                                                                                                    |
| `fn chapters<'t>(scene: &'t Scene<'_>) -> Vec<ChapterEntryRef<'t>>`                                     | All entries in the loaded chapter table.                                                                                                                                                                   |
| `fn chapter_select_jump(scene: &mut Scene<'_>, chapter_index: u8, character: ChapterCharacter) -> bool` | Performs a full chapter-select jump to `chapter_index` as `character`, updating `PL/*` and `Route/*`, resetting chapter save state and quest items, filtering HAP state, and starting the load transition. |

## `nierbindings::gameext::progress::mail`

Mailbox views, mail reading, and quest reward grants.

Source: [mail.rs](../../../../nams/nierbindings/src/gameext/progress/mail.rs)

| Item                                                                                       | What it does                                                                                                                              |
| ------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `const MAIL_BANK_COUNT`                                                                    | Number of character mailbox banks.                                                                                                        |
| `const MAIL_SLOTS_PER_BANK`                                                                | Number of mail slots per character bank.                                                                                                  |
| `struct MailSlotSnapshot`                                                                  | Owned snapshot of an occupied mailbox slot.                                                                                               |
| `struct MailEntrySpec`                                                                     | Owned definition used to register or update a mail entry in the mail table.                                                               |
| `struct GrantedReward`                                                                     | Items, gold, and experience granted by a quest reward row.                                                                                |
| `fn GrantedReward::grant(_scene: &mut Scene<'_>, reward_id: u32) -> Self`                  | Resolves and grants quest reward row `reward_id` to the player.                                                                           |
| `struct ReadMailOutcome`                                                                   | Outcome of reading a received mail.                                                                                                       |
| `struct MailEntryRef`                                                                      | Read view of a mail table entry, valid while the token is borrowed.                                                                       |
| `fn MailEntryRef::mail_no(self) -> i32`                                                    | Numeric mail identifier.                                                                                                                  |
| `fn MailEntryRef::sender(self) -> Option<String>`                                          | Sender identifier string, if non-empty.                                                                                                   |
| `fn MailEntryRef::quest_id(self) -> Option<i32>`                                           | Associated quest id, if non-negative.                                                                                                     |
| `fn MailEntryRef::attachment_reward_id(self) -> Option<u32>`                               | Attachment quest reward id configured in the table, if non-negative.                                                                      |
| `fn MailEntryRef::has_state_transition(self) -> bool`                                      | Whether reading this mail checks and sets its scene state transition.                                                                     |
| `fn MailEntryRef::state_before(self) -> Option<String>`                                    | Prerequisite scene state checked on read, when transitions are enabled.                                                                   |
| `fn MailEntryRef::state_after(self) -> Option<String>`                                     | Scene state set on read, when transitions are enabled.                                                                                    |
| `struct MailSlotRef`                                                                       | Read view of an occupied mailbox slot, valid while the token is borrowed.                                                                 |
| `fn MailSlotRef::bank(self) -> u8`                                                         | Character mailbox bank index (`0..4`).                                                                                                    |
| `fn MailSlotRef::slot_index(self) -> u8`                                                   | Slot index within the character bank (`0..128`).                                                                                          |
| `fn MailSlotRef::mail_no(self) -> i32`                                                     | Numeric mail identifier stored in this slot.                                                                                              |
| `fn MailSlotRef::is_read(self) -> bool`                                                    | Whether this slot is marked read.                                                                                                         |
| `fn MailSlotRef::is_hidden(self) -> bool`                                                  | Whether this slot is suppressed from visible mail listings.                                                                               |
| `fn MailSlotRef::received_hour(self) -> u16`                                               | Local hour recorded when this mail was delivered.                                                                                         |
| `fn MailSlotRef::received_minute(self) -> u16`                                             | Local minute recorded when this mail was delivered.                                                                                       |
| `fn MailSlotRef::reward_id(self) -> Option<u32>`                                           | Unclaimed attachment quest reward id, if present.                                                                                         |
| `fn MailSlotRef::entry(self) -> Option<MailEntryRef<'t>>`                                  | Mail table definition matching this slot's mail number, if present.                                                                       |
| `fn MailSlotRef::snapshot(self) -> MailSlotSnapshot`                                       | Copies this slot and its table metadata into an owned snapshot.                                                                           |
| `struct MailSystemRef`                                                                     | Read view of the mail manager, valid while the `Scene` token is borrowed.                                                                 |
| `fn MailSystemRef::get(_scene: &'t Scene<'_>) -> Option<Self>`                             | Returns a read view when the mail manager is initialized and its mailbox buffer is bound.                                                 |
| `fn MailSystemRef::entries(self) -> impl Iterator<Item = MailEntryRef<'t>>`                | All mail definitions loaded in the mail table.                                                                                            |
| `fn MailSystemRef::entry(self, mail_no: i32) -> Option<MailEntryRef<'t>>`                  | Looks up a mail table definition by `mail_no`.                                                                                            |
| `fn MailSystemRef::slot(self, bank: u32, slot_index: u32) -> Option<MailSlotRef<'t>>`      | Returns an occupied slot at `(bank, slot_index)`, or `None` if empty or out of range.                                                     |
| `fn MailSystemRef::bank_slots(self, bank: u32) -> impl Iterator<Item = MailSlotRef<'t>>`   | Occupied mailbox slots in character bank `bank` (`0..4`).                                                                                 |
| `fn MailSystemRef::slots(self) -> impl Iterator<Item = MailSlotRef<'t>>`                   | Occupied mailbox slots across all character banks.                                                                                        |
| `fn MailSystemRef::find_mail(self, mail_no: i32) -> Option<MailSlotRef<'t>>`               | First occupied slot matching `mail_no` across all character banks.                                                                        |
| `fn MailSystemRef::visible_count(self, bank: u32) -> i32`                                  | Number of visible mails in character bank `bank` (`0..4`).                                                                                |
| `fn MailSystemRef::is_read(self, mail_no: i32) -> bool`                                    | Whether mail `mail_no` is present and marked read in any bank.                                                                            |
| `struct MailSystemMut`                                                                     | Write view of the mail manager, valid while the `Scene` token is borrowed exclusively.                                                    |
| `fn MailSystemMut::get(scene: &'t mut Scene<'_>) -> Option<Self>`                          | Returns a write view when the mail manager is initialized and its mailbox buffer is bound.                                                |
| `fn MailSystemMut::as_ref(&self) -> MailSystemRef<'_>`                                     | A read view that cannot outlive this write view.                                                                                          |
| `fn MailSystemMut::send(&mut self, mail_no: i32)`                                          | Delivers mail `mail_no` into the target character banks defined in the mail table.                                                        |
| `fn MailSystemMut::register_entry(&mut self, spec: &MailEntrySpec) -> bool`                | Registers or replaces a mail table entry by `spec.mail_no`, keeping the table sorted for lookups.                                         |
| `fn MailSystemMut::mark_unread(&mut self, mail_no: i32, time: Option<(u16, u16)>) -> bool` | Marks every received slot for `mail_no` unread and visible, refreshing its timestamp (`(hour, minute)` or local system time when `None`). |
| `fn MailSystemMut::grant_reward(&mut self, reward_id: u32) -> GrantedReward`               | Resolves and grants quest reward row `reward_id` to the player.                                                                           |
| `fn MailSystemMut::read(&mut self, mail_no: i32) -> Option<ReadMailOutcome>`               | Claims any attachment on received mail `mail_no`, marks it read across all banks, and runs its read state transition.                     |
| `fn register_char_name(_scene: &mut Scene<'_>, key: &str, display_name: &str) -> bool`     | Registers or replaces a character display name alias for `key` across all initialized language buckets.                                   |

## `nierbindings::gameext::progress::novel`

The novel player.

Source: [novel.rs](../../../../nams/nierbindings/src/gameext/progress/novel.rs)

| Item                                                                                                          | What it does                                                                                                                                                                                                                                                  |
| ------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `fn Player::create(slot: &mut *mut Player, data: &mut c_str, size: u64, options: &mut PlayerOptions) -> bool` | Frees the novel player in `slot`, which clears and closes its message window, and puts a new one there with `options`, over the `size` bytes of novel text at `data`, which it reads in place and does not copy; false when indexing the text's labels fails. |
| `fn Player::tick(slot: &mut *mut Player) -> bool`                                                             | Runs the novel player in `slot` for one frame, holding while its wait counter runs down or the message window is busy; false when the slot is empty or the novel no longer runs.                                                                              |

## `nierbindings::gameext::progress::phase`

Phases: the chapter the story is in, and the point inside it.

Source: [phase.rs](../../../../nams/nierbindings/src/gameext/progress/phase.rs)

| Item                                                                                     | What it does                                                                     |
| ---------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `fn cPhaseAbstract::start(&mut self)`                                                    |                                                                                  |
| `fn GlobalPhase::current() -> Self`                                                      | Snapshot of the currently active phase.                                          |
| `fn GlobalPhase::group(&mut self) -> i32`                                                | Phase group (`0x100` = route A, `0x200` = route B, `0x300` = routes C/D).        |
| `fn GlobalPhase::is_in_phase_group(&mut self, phase_group: i32) -> bool`                 | Whether this phase belongs to `phase_group`.                                     |
| `fn GlobalPhase::is_current_subphase(&mut self, subphase: &CStr) -> bool`                | Whether the active subphase equals `subphase`.                                   |
| `fn GlobalPhase::matches_phase_and_subphase(&self, phase: i32, subphase: &CStr) -> bool` | Whether this phase belongs to `phase` and its active subphase equals `subphase`. |
| `fn GlobalPhase::subphase_in_range(&mut self, start: &CStr, end: &CStr) -> bool`         | Whether the active subphase lies in `[start, end]`.                              |
| `fn GlobalPhase::has_reached_subphase(&mut self, subphase: &CStr) -> bool`               | Whether progression has reached `subphase`.                                      |
| `fn GlobalPhase::has_passed_subphase(&mut self, subphase: &CStr) -> bool`                | Returns whether the current phase has strictly passed `subphase` (exclusive).    |
| `fn GlobalPhase::subphase_index(&mut self) -> u32`                                       | Index of this phase's subphase within its phase group.                           |
| `struct PhaseRef`                                                                        | Read view of the active global phase, valid while the scene token is borrowed.   |
| `fn PhaseRef::current(_scene: &'t Scene<'_>) -> Self`                                    | Borrows the currently active phase on the scene thread.                          |
| `fn PhaseRef::group(self) -> i32`                                                        | Phase group id (`0x100` = route A, `0x200` = route B, `0x300` = routes C/D).     |
| `fn PhaseRef::subphase_name(self) -> &'t str`                                            | Subphase label string.                                                           |
| `fn PhaseRef::is_in_phase_group(self, phase_group: i32) -> bool`                         | Whether the active phase belongs to `phase_group`.                               |
| `fn PhaseRef::is_current_subphase(self, subphase: &CStr) -> bool`                        | Whether the active subphase equals `subphase`.                                   |
| `fn PhaseRef::subphase_in_range(self, start: &CStr, end: &CStr) -> bool`                 | Whether the active subphase lies in `[start, end]`.                              |
| `fn PhaseRef::has_reached_subphase(self, subphase: &CStr) -> bool`                       | Whether progression has reached `subphase`.                                      |
| `fn PhaseRef::subphase_index(self) -> u32`                                               | Index of the active subphase within its phase group.                             |
| `fn PhaseRef::snapshot(self) -> GlobalPhase`                                             | Owned copy of the active global phase.                                           |

## `nierbindings::gameext::progress::phasegroups`

Phase groups and subphases from `PhaseInfo.bxm`.

Source: [phasegroups.rs](../../../../nams/nierbindings/src/gameext/progress/phasegroups.rs)

| Item                                                                                 | What it does                                                                                                                                                                                                                                       |
| ------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `enum PhaseJumpMode`                                                                 | Controls whether a phase jump resets the scene with a loading screen, without one, or in place.                                                                                                                                                    |
| `struct Subphase`                                                                    | Subphase identifier inside a phase group.                                                                                                                                                                                                          |
| `fn Subphase::phasejump(&self)`                                                      | Starts a full-reset phase jump with the short loading screen.                                                                                                                                                                                      |
| `fn Subphase::phasejump_with_mode(&self, mode: PhaseJumpMode)`                       | Starts a phase jump using `mode`.                                                                                                                                                                                                                  |
| `fn phase_jump(subphase: &Subphase)`                                                 | Starts a full-reset phase jump to `subphase` with the short loading screen.                                                                                                                                                                        |
| `fn phase_jump_with_settings(subphase: &Subphase, settings: &mut PhaseJumpSettings)` | Starts a phase jump to `subphase` using `settings`.                                                                                                                                                                                                |
| `fn phase_jump_with_mode(subphase: &Subphase, mode: PhaseJumpMode)`                  | Starts a phase jump to `subphase` using `mode`.                                                                                                                                                                                                    |
| `struct PhaseGroupInfo`                                                              | Phase group and its subphases.                                                                                                                                                                                                                     |
| `fn all_phase_groups() -> &'static [PhaseGroupInfo]`                                 | Every phase group of the phase table built from `PhaseInfo.bxm`, named `p` plus its id in three hex digits, with its subphases; cached at the first non-empty read, so later changes to the table are not seen, and empty before the table exists. |
| `fn find_subphase(pg: u32, name: &str) -> Option<Subphase>`                          | Finds a single subphase by its phasegroup id and name.                                                                                                                                                                                             |

## `nierbindings::gameext::progress::save`

Source: [save.rs](../../../../nams/nierbindings/src/gameext/progress/save.rs)

| Item                                               | What it does                                                                            |
| -------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `fn current_difficulty(_scene: &Scene<'_>) -> i32` | Active combat difficulty level (`0` = Easy, `1` = Normal, `2` = Hard, `3` = Very Hard). |

### `data.rs`

Top-level read and write views of a save slot's `SaveData`.

Source: [data.rs](../../../../nams/nierbindings/src/gameext/progress/save/data.rs) (re-exported from `nierbindings::gameext::progress::save`)

| Item                                                                                               | What it does                                                                        |
| -------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `struct SaveDataRef`                                                                               | Read view of the loaded save data, valid while the token is borrowed.               |
| `fn SaveDataRef::of(_token: &'t impl CanTouchEntities) -> Self`                                    | Borrows the loaded save data for read-only inspection.                              |
| `fn SaveDataRef::player(self) -> SavePlayerRef<'t>`                                                | Read view of player progression, cosmetics, pod, and encyclopedia flags.            |
| `fn SaveDataRef::extras(self) -> SaveExtrasRef<'t>`                                                | Read view of network, corpse body, tutorial, radar, and colosseum save fields.      |
| `fn SaveDataRef::phase(self) -> SavePhaseRef<'t>`                                                  | Read view of saved phase, transporter, spawn transform, and area progress flags.    |
| `fn SaveDataRef::settings(self) -> SaveSettingsRef<'t>`                                            | Read view of active gameplay, camera, and audio settings.                           |
| `fn SaveDataRef::wakeup_saved_settings(self) -> SaveSettingsRef<'t>`                               | Read view of backup settings captured during Bunker wakeup setup.                   |
| `fn SaveDataRef::controller_keybinds(self) -> SaveKeybindsRef<'t>`                                 | Read view of the controller button-to-input mapping table.                          |
| `fn SaveDataRef::signature(self) -> u16`                                                           | Save file format signature.                                                         |
| `fn SaveDataRef::version(self) -> u16`                                                             | Save file format version.                                                           |
| `fn SaveDataRef::save_timestamp_minutes(self) -> u32`                                              | Save timestamp in minutes since 2016-01-01 00:00.                                   |
| `fn SaveDataRef::last_played_at(self) -> LastPlayedAt`                                             | Calendar date when this save was last written.                                      |
| `fn SaveDataRef::played_time_seconds(self) -> u64`                                                 | Total elapsed playtime in seconds.                                                  |
| `fn SaveDataRef::chapter(self) -> i32`                                                             | Last recorded chapter index, or negative when unset.                                |
| `fn SaveDataRef::endings_mask(self) -> u32`                                                        | Bitmask of completed endings recorded in the save header.                           |
| `fn SaveDataRef::has_ending_bit(self, bit: u32) -> bool`                                           | Whether the given ending bit index is set in the save header.                       |
| `fn SaveDataRef::name(self) -> String`                                                             | Player-chosen save slot name decoded from UTF-16.                                   |
| `fn SaveDataRef::slot_flags(self) -> u32`                                                          | Header flags describing route state and area transfer state.                        |
| `fn SaveDataRef::has_slot_flag(self, bit: u32) -> bool`                                            | Whether a given header flag bit is set.                                             |
| `fn SaveDataRef::hap_state_text(self) -> &'t str`                                                  | Serialized HAP state text buffer stored in the save.                                |
| `fn SaveDataRef::wakeup_input_records(self) -> &'t [u32; 256]`                                     | Recorded Bunker wakeup setup input events.                                          |
| `fn SaveDataRef::shortsless_playtime_9s(self) -> f32`                                              | Accumulated 9S shortsless playtime counter in seconds.                              |
| `fn SaveDataRef::cumulative_riding_distance(self) -> f32`                                          | Cumulative animal riding distance for trophy progress.                              |
| `fn SaveDataRef::trophy_fish_bitmask(self) -> [u32; 2]`                                            | Trophy fish caught bitmask words.                                                   |
| `fn SaveDataRef::is_trophy_fish_caught(self, index: usize) -> bool`                                | Whether a trophy fish bit index is marked caught.                                   |
| `fn SaveDataRef::keyboard_key_slot(self, action: EKeyboardAction) -> Option<i32>`                  | Key table index bound to a keyboard action, or `None` if out of range.              |
| `fn SaveDataRef::controller_keybind_preset(self) -> i32`                                           | Selected controller keybind preset index.                                           |
| `struct SaveDataMut`                                                                               | Write view of the loaded save data, valid while the token is borrowed exclusively.  |
| `fn SaveDataMut::of(_token: &'t mut impl CanTouchEntities) -> Self`                                | Borrows the loaded save data for exclusive mutation.                                |
| `fn SaveDataMut::as_ref(&self) -> SaveDataRef<'_>`                                                 | A read view that cannot outlive this write view.                                    |
| `fn SaveDataMut::player(&self) -> SavePlayerRef<'_>`                                               | Read view of player progression, cosmetics, pod, and encyclopedia flags.            |
| `fn SaveDataMut::player_mut(&mut self) -> SavePlayerMut<'_>`                                       | Write view of player progression, cosmetics, pod, and encyclopedia flags.           |
| `fn SaveDataMut::extras(&self) -> SaveExtrasRef<'_>`                                               | Read view of network, corpse body, tutorial, radar, and colosseum save fields.      |
| `fn SaveDataMut::extras_mut(&mut self) -> SaveExtrasMut<'_>`                                       | Write view of network, corpse body, tutorial, radar, and colosseum save fields.     |
| `fn SaveDataMut::phase(&self) -> SavePhaseRef<'_>`                                                 | Read view of saved phase, transporter, spawn transform, and area progress flags.    |
| `fn SaveDataMut::phase_mut(&mut self) -> SavePhaseMut<'_>`                                         | Write view of saved phase, transporter, spawn transform, and area progress flags.   |
| `fn SaveDataMut::settings(&self) -> SaveSettingsRef<'_>`                                           | Read view of active gameplay, camera, and audio settings.                           |
| `fn SaveDataMut::settings_mut(&mut self) -> SaveSettingsMut<'_>`                                   | Write view of active gameplay, camera, and audio settings.                          |
| `fn SaveDataMut::wakeup_saved_settings(&self) -> SaveSettingsRef<'_>`                              | Read view of backup settings captured during Bunker wakeup setup.                   |
| `fn SaveDataMut::wakeup_saved_settings_mut(&mut self) -> SaveSettingsMut<'_>`                      | Write view of backup settings captured during Bunker wakeup setup.                  |
| `fn SaveDataMut::controller_keybinds(&self) -> SaveKeybindsRef<'_>`                                | Read view of the controller button-to-input mapping table.                          |
| `fn SaveDataMut::controller_keybinds_mut(&mut self) -> SaveKeybindsMut<'_>`                        | Write view of the controller button-to-input mapping table.                         |
| `fn SaveDataMut::load_slot(&mut self, slot: SaveSlot) -> bool`                                     | Loads `slot` from disk into memory, returning `false` if the save device is absent. |
| `fn SaveDataMut::reset(&mut self)`                                                                 | Resets the loaded save data in memory to a freshly constructed state.               |
| `fn SaveDataMut::request_rewrite(&mut self)`                                                       | Requests that the save device rewrite the loaded save to its current slot.          |
| `fn SaveDataMut::set_save_timestamp_minutes(&mut self, minutes: u32)`                              | Sets the save timestamp in minutes since 2016-01-01 00:00.                          |
| `fn SaveDataMut::set_last_played_at(&mut self, date: LastPlayedAt)`                                | Sets the calendar date when this save was last written.                             |
| `fn SaveDataMut::set_played_time_seconds(&mut self, seconds: u64)`                                 | Sets the total elapsed playtime in seconds.                                         |
| `fn SaveDataMut::set_chapter(&mut self, chapter: i32)`                                             | Sets the recorded chapter index.                                                    |
| `fn SaveDataMut::set_endings_mask(&mut self, mask: u32)`                                           | Sets the completed endings bitmask in the save header.                              |
| `fn SaveDataMut::set_ending_bit(&mut self, bit: u32, unlocked: bool)`                              | Sets or clears a single ending bit index in the save header.                        |
| `fn SaveDataMut::set_name(&mut self, name: &str)`                                                  | Writes the player-chosen save slot name as null-terminated UTF-16.                  |
| `fn SaveDataMut::set_slot_flags(&mut self, flags: u32)`                                            | Sets the header flags word.                                                         |
| `fn SaveDataMut::set_slot_flag(&mut self, bit: u32, enabled: bool)`                                | Sets or clears a single header flag bit.                                            |
| `fn SaveDataMut::wakeup_input_records_mut(&mut self) -> &mut [u32; 256]`                           | Mutable recorded Bunker wakeup setup input events.                                  |
| `fn SaveDataMut::set_shortsless_playtime_9s(&mut self, seconds: f32)`                              | Sets the accumulated 9S shortsless playtime counter in seconds.                     |
| `fn SaveDataMut::set_cumulative_riding_distance(&mut self, distance: f32)`                         | Sets the cumulative animal riding distance.                                         |
| `fn SaveDataMut::set_trophy_fish_bitmask(&mut self, mask: [u32; 2])`                               | Replaces the trophy fish caught bitmask words.                                      |
| `fn SaveDataMut::set_trophy_fish_caught(&mut self, index: usize, caught: bool) -> bool`            | Marks or unmarks a trophy fish bit index.                                           |
| `fn SaveDataMut::set_keyboard_key_slot(&mut self, action: EKeyboardAction, key_slot: i32) -> bool` | Binds a keyboard action to a key table index, returning `false` if out of range.    |
| `fn SaveDataMut::set_controller_keybind_preset(&mut self, preset: i32)`                            | Sets the selected controller keybind preset index.                                  |

### `extras.rs`

Network, corpse body, tutorial, radar, and colosseum save views.

Source: [extras.rs](../../../../nams/nierbindings/src/gameext/progress/save/extras.rs) (re-exported from `nierbindings::gameext::progress::save`)

| Item                                                                                                                 | What it does                                                                   |
| -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `fn UnkwnSaveData1::has_progress_flag(&self, bit: usize) -> bool`                                                    | Whether a progress or ending unlock flag bit is set.                           |
| `struct SaveExtrasRef`                                                                                               | Read view of network, corpse body, tutorial, radar, and colosseum save data.   |
| `fn SaveExtrasRef::network_setting_chosen(self) -> bool`                                                             | Whether the network connectivity prompt has been answered.                     |
| `fn SaveExtrasRef::network_enabled(self) -> bool`                                                                    | Whether online network features are enabled on this save.                      |
| `fn SaveExtrasRef::has_own_body(self) -> bool`                                                                       | Whether the player currently has an unrecovered body in the world.             |
| `fn SaveExtrasRef::own_body(self) -> SaveBodyRef<'t>`                                                                | Read view of the saved player corpse body record.                              |
| `fn SaveExtrasRef::own_body_id(self) -> i32`                                                                         | Saved identifier of the player's own body.                                     |
| `fn SaveExtrasRef::die_message_mode(self) -> i8`                                                                     | Selected death message composition mode.                                       |
| `fn SaveExtrasRef::die_message_ids(self) -> [i32; 3]`                                                                | Selected death message phrase identifiers.                                     |
| `fn SaveExtrasRef::purpose_index(self) -> i32`                                                                       | Active objective purpose index, or negative when unset.                        |
| `fn SaveExtrasRef::hacked_machine_obj_ids(self) -> &'t [eObj; 32]`                                                   | Hijacked machine object identifiers recorded for the Forest Colosseum.         |
| `fn SaveExtrasRef::hacked_machine_max_levels(self) -> &'t [i32; 32]`                                                 | Maximum hijacked machine levels recorded for the Forest Colosseum.             |
| `fn SaveExtrasRef::hacked_machine_set_type_masks(self) -> &'t [u32; 32]`                                             | Hijacked machine set-type bitmasks recorded for the Forest Colosseum.          |
| `fn SaveExtrasRef::is_tutorial_unlocked(self, bit: usize) -> bool`                                                   | Whether a tutorial bit index is unlocked.                                      |
| `fn SaveExtrasRef::is_tutorial_dialog_seen(self, bit: usize) -> bool`                                                | Whether a tutorial popup dialog bit index has been shown.                      |
| `fn SaveExtrasRef::has_progress_flag(self, bit: usize) -> bool`                                                      | Whether a progress or ending unlock flag bit is set.                           |
| `fn SaveExtrasRef::is_radar_map_area_unlocked(self, area: usize) -> bool`                                            | Whether a radar map area bit index is unlocked.                                |
| `fn SaveExtrasRef::colosseum_record(self, arena: usize, difficulty: usize) -> Option<&'t ColosseumRecord>`           | Colosseum best record for an arena and difficulty index.                       |
| `struct SaveExtrasMut`                                                                                               | Write view of network, corpse body, tutorial, radar, and colosseum save data.  |
| `fn SaveExtrasMut::as_ref(&self) -> SaveExtrasRef<'_>`                                                               | A read view that cannot outlive this write view.                               |
| `fn SaveExtrasMut::own_body(&self) -> SaveBodyRef<'_>`                                                               | Read view of the saved player corpse body record.                              |
| `fn SaveExtrasMut::own_body_mut(&mut self) -> SaveBodyMut<'_>`                                                       | Write view of the saved player corpse body record.                             |
| `fn SaveExtrasMut::set_network_setting_chosen(&mut self, chosen: bool)`                                              | Sets whether the network connectivity prompt has been answered.                |
| `fn SaveExtrasMut::set_network_enabled(&mut self, enabled: bool)`                                                    | Enables or disables online network features on this save.                      |
| `fn SaveExtrasMut::set_has_own_body(&mut self, present: bool)`                                                       | Sets whether the player has an unrecovered body in the world.                  |
| `fn SaveExtrasMut::set_own_body_id(&mut self, id: i32)`                                                              | Sets the identifier of the player's own body.                                  |
| `fn SaveExtrasMut::set_die_message_mode(&mut self, mode: i8)`                                                        | Sets the selected death message composition mode.                              |
| `fn SaveExtrasMut::set_die_message_ids(&mut self, ids: [i32; 3])`                                                    | Sets the selected death message phrase identifiers.                            |
| `fn SaveExtrasMut::set_purpose_index(&mut self, index: i32)`                                                         | Sets the active objective purpose index.                                       |
| `fn SaveExtrasMut::hacked_machine_obj_ids_mut(&mut self) -> &mut [eObj; 32]`                                         | Mutable hijacked machine object identifiers recorded for the Forest Colosseum. |
| `fn SaveExtrasMut::hacked_machine_max_levels_mut(&mut self) -> &mut [i32; 32]`                                       | Mutable maximum hijacked machine levels recorded for the Forest Colosseum.     |
| `fn SaveExtrasMut::hacked_machine_set_type_masks_mut(&mut self) -> &mut [u32; 32]`                                   | Mutable hijacked machine set-type bitmasks recorded for the Forest Colosseum.  |
| `fn SaveExtrasMut::set_tutorial_unlocked(&mut self, bit: usize, unlocked: bool) -> bool`                             | Marks or unmarks a tutorial bit index as unlocked.                             |
| `fn SaveExtrasMut::set_tutorial_dialog_seen(&mut self, bit: usize, seen: bool) -> bool`                              | Marks or unmarks a tutorial popup dialog bit index as shown.                   |
| `fn SaveExtrasMut::set_progress_flag(&mut self, bit: usize, enabled: bool) -> bool`                                  | Sets or clears a progress or ending unlock flag bit.                           |
| `fn SaveExtrasMut::set_radar_map_area_unlocked(&mut self, area: usize, unlocked: bool) -> bool`                      | Marks or unmarks a radar map area bit index as unlocked.                       |
| `fn SaveExtrasMut::colosseum_record_mut(&mut self, arena: usize, difficulty: usize) -> Option<&mut ColosseumRecord>` | Mutable colosseum best record for an arena and difficulty index.               |
| `struct SaveBodyRef`                                                                                                 | Read view of a saved player corpse body record.                                |
| `fn SaveBodyRef::is_network_body(self) -> bool`                                                                      | Whether this body belongs to a remote network player.                          |
| `fn SaveBodyRef::uid(self) -> u64`                                                                                   | Network account identifier for this body.                                      |
| `fn SaveBodyRef::user_name(self) -> &'t str`                                                                         | ASCII account username stored on this body.                                    |
| `fn SaveBodyRef::player_name(self) -> String`                                                                        | UTF-16 player name stored on this body.                                        |
| `fn SaveBodyRef::is_9s(self) -> bool`                                                                                | Whether this body was left by 9S.                                              |
| `fn SaveBodyRef::level(self) -> i32`                                                                                 | Character level stored on this body.                                           |
| `fn SaveBodyRef::grade(self) -> i32`                                                                                 | Grade stored on this body.                                                     |
| `fn SaveBodyRef::exp_delta(self) -> i32`                                                                             | Experience delta stored on this body.                                          |
| `fn SaveBodyRef::weapon_category(self) -> i32`                                                                       | Weapon category identifier stored on this body.                                |
| `fn SaveBodyRef::passive_skill_ids(self) -> [i16; 3]`                                                                | Passive chip skill identifiers stored on this body.                            |
| `fn SaveBodyRef::passive_skill_levels(self) -> [i16; 3]`                                                             | Passive chip skill levels stored on this body.                                 |
| `fn SaveBodyRef::die_message_mode(self) -> i32`                                                                      | Death message composition mode stored on this body.                            |
| `fn SaveBodyRef::die_message_ids(self) -> [i32; 3]`                                                                  | Death message phrase identifiers stored on this body.                          |
| `fn SaveBodyRef::steam_server_time(self) -> u32`                                                                     | Server timestamp recorded when this body was uploaded.                         |
| `fn SaveBodyRef::local_id(self) -> i32`                                                                              | Local body entry identifier.                                                   |
| `fn SaveBodyRef::body_type(self) -> i32`                                                                             | Body kind identifier.                                                          |
| `fn SaveBodyRef::position(self) -> cVec4`                                                                            | World position of this body.                                                   |
| `fn SaveBodyRef::rotation(self) -> cVec4`                                                                            | World rotation of this body.                                                   |
| `struct SaveBodyMut`                                                                                                 | Write view of a saved player corpse body record.                               |
| `fn SaveBodyMut::as_ref(&self) -> SaveBodyRef<'_>`                                                                   | A read view that cannot outlive this write view.                               |
| `fn SaveBodyMut::set_is_network_body(&mut self, is_network: bool)`                                                   | Sets whether this body belongs to a remote network player.                     |
| `fn SaveBodyMut::set_user_name(&mut self, name: &str)`                                                               | Writes the ASCII account username stored on this body.                         |
| `fn SaveBodyMut::set_player_name(&mut self, name: &str)`                                                             | Writes the UTF-16 player name stored on this body.                             |
| `fn SaveBodyMut::set_is_9s(&mut self, is_9s: bool)`                                                                  | Sets whether this body was left by 9S.                                         |
| `fn SaveBodyMut::set_level(&mut self, level: i32)`                                                                   | Sets the character level stored on this body.                                  |
| `fn SaveBodyMut::set_grade(&mut self, grade: i32)`                                                                   | Sets the grade stored on this body.                                            |
| `fn SaveBodyMut::set_exp_delta(&mut self, exp_delta: i32)`                                                           | Sets the experience delta stored on this body.                                 |
| `fn SaveBodyMut::set_weapon_category(&mut self, category: i32)`                                                      | Sets the weapon category identifier stored on this body.                       |
| `fn SaveBodyMut::set_passive_skill_ids(&mut self, ids: [i16; 3])`                                                    | Sets the passive chip skill identifiers stored on this body.                   |
| `fn SaveBodyMut::set_passive_skill_levels(&mut self, levels: [i16; 3])`                                              | Sets the passive chip skill levels stored on this body.                        |
| `fn SaveBodyMut::set_die_message_mode(&mut self, mode: i32)`                                                         | Sets the death message composition mode stored on this body.                   |
| `fn SaveBodyMut::set_die_message_ids(&mut self, ids: [i32; 3])`                                                      | Sets the death message phrase identifiers stored on this body.                 |
| `fn SaveBodyMut::set_position(&mut self, position: cVec4)`                                                           | Sets the world position of this body.                                          |
| `fn SaveBodyMut::set_rotation(&mut self, rotation: cVec4)`                                                           | Sets the world rotation of this body.                                          |

### `files.rs`

Disk save-file discovery, offline save file parsers, and live save helpers.

Source: [files.rs](../../../../nams/nierbindings/src/gameext/progress/save/files.rs) (re-exported from `nierbindings::gameext::progress::save`)

| Item                                                                              | What it does                                                                             |
| --------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `fn save_directory() -> Option<PathBuf>`                                          | Active save folder path returned by `GetNieRSavePath`, if available.                     |
| `struct SaveDataFile`                                                             | Owned offline `SlotData_<n>.dat` save buffer exposing `SaveDataRef`.                     |
| `fn SaveDataFile::from_bytes(bytes: &[u8]) -> Option<Self>`                       | Parses and validates an on-disk `SlotData_<n>.dat` byte buffer.                          |
| `fn SaveDataFile::header_word(&self) -> u32`                                      | Leading 32-bit file header word before the SteamID64.                                    |
| `fn SaveDataFile::steam_id(&self) -> u64`                                         | SteamID64 stored in the file header.                                                     |
| `fn SaveDataFile::as_ref(&self) -> SaveDataRef<'_>`                               | Borrowed safe read view of the parsed save data.                                         |
| `struct GameDataFile`                                                             | Owned offline `GameData.dat` buffer exposing `GameDataRef`.                              |
| `fn GameDataFile::from_bytes(bytes: &[u8]) -> Option<Self>`                       | Parses and validates an on-disk `GameData.dat` byte buffer.                              |
| `fn GameDataFile::steam_id(&self) -> u64`                                         | SteamID64 stored in the file header.                                                     |
| `fn GameDataFile::as_ref(&self) -> GameDataRef<'_>`                               | Borrowed safe read view of the parsed global game data.                                  |
| `struct SystemDataFile`                                                           | Owned offline `SystemData.dat` buffer exposing `GraphicsConfigRef`.                      |
| `fn SystemDataFile::from_bytes(bytes: &[u8]) -> Option<Self>`                     | Parses and validates an on-disk `SystemData.dat` byte buffer.                            |
| `fn SystemDataFile::steam_id(&self) -> u64`                                       | SteamID64 stored in the file header.                                                     |
| `fn SystemDataFile::as_ref(&self) -> GraphicsConfigRef<'_>`                       | Borrowed safe read view of the parsed graphics configuration.                            |
| `struct SaveSlotSummarySnapshot`                                                  | Owned snapshot of a save slot summary header.                                            |
| `fn save_data() -> &'static mut SaveData`                                         | Currently loaded save data in memory.                                                    |
| `fn load_save_data(save_slot_id: SaveSlot) -> bool`                               | Loads a save slot from disk into memory, returning `false` if the save device is absent. |
| `fn latest_slot() -> Option<SaveSlot>`                                            | Save slot whose file was modified most recently, or `None` if no slot file exists.       |
| `fn slot_settings(save_slot_id: SaveSlot) -> Option<SettingsExt>`                 | Reads the settings block from a slot file on disk without mutating in-memory state.      |
| `fn slot_file_summary(save_slot_id: SaveSlot) -> Option<SaveSlotSummarySnapshot>` | Reads a snapshot of the slot summary header from a slot file on disk.                    |
| `fn reset_save_data()`                                                            | Resets the loaded save data in memory to a freshly constructed state.                    |
| `fn current_slot() -> Option<SaveSlot>`                                           | Currently active save slot, or `None` when no slot is selected.                          |
| `fn request_slot_rewrite()`                                                       | Requests that the save device rewrite the loaded save to its current slot.               |
| `fn is_save_load_busy() -> bool`                                                  | Whether save or load I/O is currently in progress.                                       |
| `fn set_game_difficulty(_scene: &mut Scene<'_>, difficulty: Difficulty)`          | Sets the active combat difficulty on the current save.                                   |

### `global.rs`

Global game data (`GameData.dat`) and graphics configuration (`SystemData.dat`) views.

Source: [global.rs](../../../../nams/nierbindings/src/gameext/progress/save/global.rs) (re-exported from `nierbindings::gameext::progress::save`)

| Item                                                                                    | What it does                                                                           |
| --------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| `struct SaveSlotSummaryRef`                                                             | Read view of a single save slot summary entry in global game data.                     |
| `fn SaveSlotSummaryRef::last_played_at(self) -> LastPlayedAt`                           | Calendar date when this slot summary was last saved.                                   |
| `fn SaveSlotSummaryRef::played_time_seconds(self) -> u64`                               | Total playtime in seconds recorded in this slot summary.                               |
| `fn SaveSlotSummaryRef::chapter(self) -> i32`                                           | Recorded chapter index in this slot summary.                                           |
| `fn SaveSlotSummaryRef::endings_mask(self) -> u32`                                      | Completed endings bitmask in this slot summary.                                        |
| `fn SaveSlotSummaryRef::name(self) -> String`                                           | Save slot name decoded from UTF-16.                                                    |
| `fn SaveSlotSummaryRef::flags(self) -> u32`                                             | Summary flags word.                                                                    |
| `fn SaveSlotSummaryRef::is_occupied(self) -> bool`                                      | Whether this summary slot contains populated save metadata.                            |
| `fn SaveSlotSummaryRef::snapshot(self) -> SaveSlotSummarySnapshot`                      | Copies this slot summary into an owned snapshot.                                       |
| `struct SaveSlotSummaryMut`                                                             | Write view of a single save slot summary entry in global game data.                    |
| `fn SaveSlotSummaryMut::as_ref(&self) -> SaveSlotSummaryRef<'_>`                        | A read view that cannot outlive this write view.                                       |
| `fn SaveSlotSummaryMut::set_name(&mut self, name: &str)`                                | Writes the save slot name as null-terminated UTF-16.                                   |
| `struct GameDataRef`                                                                    | Read view of global game data holding slot summaries, languages, and online counters.  |
| `fn GameDataRef::of(_token: &'t impl CanTouchEntities) -> Self`                         | Borrows global game data for read-only inspection.                                     |
| `fn GameDataRef::slot(self, slot: SaveSlot) -> Option<SaveSlotSummaryRef<'t>>`          | Read view of summary metadata for a save slot.                                         |
| `fn GameDataRef::has_global_ending_flag(self, bit: usize) -> bool`                      | Whether a global ending flag bit is set across all slots.                              |
| `fn GameDataRef::is_dlc_slot_mounted(self, bit: usize) -> bool`                         | Whether a DLC mount bit is active in global game data.                                 |
| `fn GameDataRef::ending_k_trigger_count(self) -> u32`                                   | Number of times Ending K has been triggered across all saves.                          |
| `fn GameDataRef::voice_language(self) -> CoreLanguage`                                  | Selected voice language.                                                               |
| `fn GameDataRef::text_language(self) -> CoreLanguage`                                   | Selected UI and subtitle text language.                                                |
| `fn GameDataRef::keyboard_layout(self) -> i32`                                          | Selected keyboard layout option value.                                                 |
| `fn GameDataRef::online_stat_prayed(self) -> u32`                                       | Online counter for prayers offered at player bodies.                                   |
| `fn GameDataRef::online_stat_uploaded(self) -> u32`                                     | Online counter for uploaded player body records.                                       |
| `fn GameDataRef::online_stat_corpse_repaired(self) -> u32`                              | Online counter for repaired player bodies.                                             |
| `fn GameDataRef::online_stat_corpse_combat(self) -> u32`                                | Online counter for combat encounters alongside repaired bodies.                        |
| `fn GameDataRef::online_ranking_stats(self) -> [u32; 5]`                                | Online ranking stat counters array.                                                    |
| `fn GameDataRef::save_wipe_count(self) -> u32`                                          | Number of times all save slots have been wiped.                                        |
| `struct GameDataMut`                                                                    | Write view of global game data holding slot summaries, languages, and online counters. |
| `fn GameDataMut::of(_token: &'t mut impl CanTouchEntities) -> Self`                     | Borrows global game data for exclusive mutation.                                       |
| `fn GameDataMut::as_ref(&self) -> GameDataRef<'_>`                                      | A read view that cannot outlive this write view.                                       |
| `fn GameDataMut::slot(&self, slot: SaveSlot) -> Option<SaveSlotSummaryRef<'_>>`         | Read view of summary metadata for a save slot.                                         |
| `fn GameDataMut::slot_mut(&mut self, slot: SaveSlot) -> Option<SaveSlotSummaryMut<'_>>` | Write view of summary metadata for a save slot.                                        |
| `fn GameDataMut::set_global_ending_flag(&mut self, bit: usize, enabled: bool) -> bool`  | Sets or clears a global ending flag bit across all slots.                              |
| `fn GameDataMut::set_dlc_slot_mounted(&mut self, bit: usize, mounted: bool) -> bool`    | Sets or clears a DLC mount bit in global game data.                                    |
| `fn GameDataMut::set_ending_k_trigger_count(&mut self, count: u32)`                     | Sets the global Ending K trigger count.                                                |
| `fn GameDataMut::set_voice_language(&mut self, language: CoreLanguage)`                 | Sets the selected voice language.                                                      |
| `fn GameDataMut::set_text_language(&mut self, language: CoreLanguage)`                  | Sets the selected UI and subtitle text language.                                       |
| `fn GameDataMut::set_keyboard_layout(&mut self, layout: i32)`                           | Sets the selected keyboard layout option value.                                        |
| `struct GraphicsConfigRef`                                                              | Read view of the active graphics configuration persisted in `SystemData.dat`.          |
| `fn GraphicsConfigRef::of(_token: &'t impl CanTouchEntities) -> Self`                   | Borrows the active graphics configuration for read-only inspection.                    |
| `fn GraphicsConfigRef::resolution(self) -> (u32, u32)`                                  | Configured display width and height in pixels.                                         |
| `fn GraphicsConfigRef::window_mode(self) -> WindowMode`                                 | Configured window presentation mode.                                                   |
| `fn GraphicsConfigRef::effects_quality(self) -> i32`                                    | Effects quality tier.                                                                  |
| `fn GraphicsConfigRef::monitor_index(self) -> u32`                                      | Selected display monitor index.                                                        |
| `fn GraphicsConfigRef::vsync_enabled(self) -> bool`                                     | Whether vertical sync is enabled.                                                      |
| `fn GraphicsConfigRef::anti_aliasing(self) -> i32`                                      | Anti-aliasing quality option value.                                                    |
| `fn GraphicsConfigRef::texture_quality(self) -> i32`                                    | Texture filtering quality tier.                                                        |
| `fn GraphicsConfigRef::blur_enabled(self) -> bool`                                      | Whether motion blur is enabled.                                                        |
| `fn GraphicsConfigRef::shadow_quality(self) -> i32`                                     | Shadow quality tier.                                                                   |
| `fn GraphicsConfigRef::ambient_occlusion_enabled(self) -> bool`                         | Whether ambient occlusion is enabled.                                                  |
| `fn GraphicsConfigRef::upscaling_enabled(self) -> bool`                                 | Whether upscaling is enabled.                                                          |
| `fn GraphicsConfigRef::dynamic_resolution_min(self) -> i32`                             | Minimum dynamic resolution scale percentage.                                           |
| `fn GraphicsConfigRef::gi_quality(self) -> i32`                                         | Global illumination quality tier.                                                      |
| `struct GraphicsConfigMut`                                                              | Write view of the active graphics configuration persisted in `SystemData.dat`.         |
| `fn GraphicsConfigMut::of(_token: &'t mut impl CanTouchEntities) -> Self`               | Borrows the active graphics configuration for exclusive mutation.                      |
| `fn GraphicsConfigMut::as_ref(&self) -> GraphicsConfigRef<'_>`                          | A read view that cannot outlive this write view.                                       |
| `fn GraphicsConfigMut::set_resolution(&mut self, width: u32, height: u32)`              | Sets the display width and height in pixels.                                           |
| `fn GraphicsConfigMut::set_window_mode(&mut self, mode: WindowMode)`                    | Sets the window presentation mode.                                                     |
| `fn GraphicsConfigMut::set_effects_quality(&mut self, quality: i32)`                    | Sets the effects quality tier.                                                         |
| `fn GraphicsConfigMut::set_monitor_index(&mut self, monitor: u32)`                      | Sets the selected display monitor index.                                               |
| `fn GraphicsConfigMut::set_vsync_enabled(&mut self, enabled: bool)`                     | Enables or disables vertical sync.                                                     |
| `fn GraphicsConfigMut::set_anti_aliasing(&mut self, mode: i32)`                         | Sets the anti-aliasing quality option value.                                           |
| `fn GraphicsConfigMut::set_texture_quality(&mut self, quality: i32)`                    | Sets the texture filtering quality tier.                                               |
| `fn GraphicsConfigMut::set_blur_enabled(&mut self, enabled: bool)`                      | Enables or disables motion blur.                                                       |
| `fn GraphicsConfigMut::set_shadow_quality(&mut self, quality: i32)`                     | Sets the shadow quality tier.                                                          |
| `fn GraphicsConfigMut::set_ambient_occlusion_enabled(&mut self, enabled: bool)`         | Enables or disables ambient occlusion.                                                 |
| `fn GraphicsConfigMut::set_upscaling_enabled(&mut self, enabled: bool)`                 | Enables or disables upscaling.                                                         |
| `fn GraphicsConfigMut::set_dynamic_resolution_min(&mut self, min_scale: i32)`           | Sets the minimum dynamic resolution scale percentage.                                  |
| `fn GraphicsConfigMut::set_gi_quality(&mut self, quality: i32)`                         | Sets the global illumination quality tier.                                             |

### `phase.rs`

Saved phase, transporter, spawn transform, and area progress views.

Source: [phase.rs](../../../../nams/nierbindings/src/gameext/progress/save/phase.rs) (re-exported from `nierbindings::gameext::progress::save`)

| Item                                                                                        | What it does                                                                      |
| ------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `struct SavePhaseRef`                                                                       | Read view of saved phase, transporter, spawn transform, and area progress flags.  |
| `fn SavePhaseRef::flags(self) -> SaveDataPhaseFlags`                                        | Phase save state flags bitmask.                                                   |
| `fn SavePhaseRef::phase(self) -> u32`                                                       | Numeric phase group identifier.                                                   |
| `fn SavePhaseRef::sub_phase(self) -> &'t str`                                               | Saved subphase name.                                                              |
| `fn SavePhaseRef::transporter(self) -> &'t str`                                             | Saved transporter name for fast travel or reload.                                 |
| `fn SavePhaseRef::player_pos(self) -> cVec4`                                                | Saved player spawn position.                                                      |
| `fn SavePhaseRef::player_rot(self) -> cVec4`                                                | Saved player spawn rotation.                                                      |
| `fn SavePhaseRef::is_travel_point_visible(self) -> bool`                                    | Whether the saved travel point is visible.                                        |
| `fn SavePhaseRef::is_r100_building_broken(self) -> bool`                                    | Whether the collapsed City Ruins building state is active.                        |
| `fn SavePhaseRef::minimap_ui_child_31_enabled(self) -> bool`                                | Whether the first conditional minimap overlay part is enabled.                    |
| `fn SavePhaseRef::minimap_ui_child_32_enabled(self) -> bool`                                | Whether the second conditional minimap overlay part is enabled.                   |
| `fn SavePhaseRef::tower_share_ratio(self) -> f32`                                           | Tower share ratio percentage.                                                     |
| `fn SavePhaseRef::has_dlc_area_progress_flag(self, bit: usize) -> bool`                     | Whether a DLC area progress flag bit is set.                                      |
| `fn SavePhaseRef::has_access_key(self, index: usize) -> bool`                               | Whether a specific Tower access key (`0..3`) is owned.                            |
| `struct SavePhaseMut`                                                                       | Write view of saved phase, transporter, spawn transform, and area progress flags. |
| `fn SavePhaseMut::as_ref(&self) -> SavePhaseRef<'_>`                                        | A read view that cannot outlive this write view.                                  |
| `fn SavePhaseMut::set_flags(&mut self, flags: SaveDataPhaseFlags)`                          | Sets the phase save state flags bitmask.                                          |
| `fn SavePhaseMut::set_phase(&mut self, phase: u32)`                                         | Sets the numeric phase group identifier.                                          |
| `fn SavePhaseMut::set_sub_phase(&mut self, name: &str)`                                     | Sets the saved subphase name.                                                     |
| `fn SavePhaseMut::set_transporter(&mut self, name: &str)`                                   | Sets the saved transporter name.                                                  |
| `fn SavePhaseMut::set_player_pos(&mut self, pos: cVec4)`                                    | Sets the saved player spawn position.                                             |
| `fn SavePhaseMut::set_player_rot(&mut self, rot: cVec4)`                                    | Sets the saved player spawn rotation.                                             |
| `fn SavePhaseMut::set_travel_point_visible(&mut self, visible: bool)`                       | Sets whether the saved travel point is visible.                                   |
| `fn SavePhaseMut::set_r100_building_broken(&mut self, broken: bool)`                        | Sets whether the collapsed City Ruins building state is active.                   |
| `fn SavePhaseMut::set_minimap_ui_child_31_enabled(&mut self, enabled: bool)`                | Sets whether the first conditional minimap overlay part is enabled.               |
| `fn SavePhaseMut::set_minimap_ui_child_32_enabled(&mut self, enabled: bool)`                | Sets whether the second conditional minimap overlay part is enabled.              |
| `fn SavePhaseMut::set_tower_share_ratio(&mut self, ratio: f32)`                             | Sets the Tower share ratio percentage.                                            |
| `fn SavePhaseMut::set_dlc_area_progress_flag(&mut self, bit: usize, enabled: bool) -> bool` | Sets or clears a DLC area progress flag bit.                                      |
| `fn SavePhaseMut::set_access_key(&mut self, index: usize, owned: bool) -> bool`             | Sets ownership of a specific Tower access key (`0..3`).                           |

### `player.rs`

Player progression, inventory, weapon, chip, cosmetic, pod, and encyclopedia save views.

Source: [player.rs](../../../../nams/nierbindings/src/gameext/progress/save/player.rs) (re-exported from `nierbindings::gameext::progress::save`)

| Item                                                                                                              | What it does                                                                                      |
| ----------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `struct SavePlayerRef`                                                                                            | Read view of player save progression, cosmetics, pod, and encyclopedia flags.                     |
| `fn SavePlayerRef::money(self) -> i32`                                                                            | Current currency amount stored on this save.                                                      |
| `fn SavePlayerRef::exp(self) -> i32`                                                                              | Total experience points on this save.                                                             |
| `fn SavePlayerRef::save_items(self) -> &'t [InventoryItem; 256]`                                                  | Saved primary inventory item slots.                                                               |
| `fn SavePlayerRef::save_items_ext(self) -> &'t [InventoryItem; 200]`                                              | Saved extended inventory item slots.                                                              |
| `fn SavePlayerRef::unlocked_weapons(self) -> &'t [Weapon; 80]`                                                    | Saved weapon records.                                                                             |
| `fn SavePlayerRef::plugin_chips(self) -> &'t [PluginChip; 300]`                                                   | Saved plug-in chip slots.                                                                         |
| `fn SavePlayerRef::bare_fist_kill_count(self) -> u32`                                                             | Bare-fist accumulated kill count stored in the final weapon record entry.                         |
| `fn SavePlayerRef::has_bought_weapon_at_rc_smith(self) -> bool`                                                   | Whether the player has purchased a weapon at the Resistance Camp smith.                           |
| `fn SavePlayerRef::equipped_weapon(self, is_9s: bool, index: usize) -> Option<EWeapon>`                           | Equipped weapon for a character row (`false` = 2B/A2, `true` = 9S) and weapon slot index.         |
| `fn SavePlayerRef::active_skills(self) -> &'t [ActiveSkillSaveSlot; 32]`                                          | Unlocked active pod program skill entries.                                                        |
| `fn SavePlayerRef::chip_storage_expansions_mask(self) -> u32`                                                     | Purchased chip storage expansion bitmask.                                                         |
| `fn SavePlayerRef::is_chip_obtained(self, item_id: EItemId) -> bool`                                              | Whether a plug-in chip item has ever been obtained.                                               |
| `fn SavePlayerRef::auto_chips_on(self) -> bool`                                                                   | Whether auto-chips are currently enabled.                                                         |
| `fn SavePlayerRef::hacking_stage_status(self, stage: usize) -> Option<u8>`                                        | Hacking game stage status byte (`0` = locked, `1` = cleared/new, `2` = cleared/viewed).           |
| `fn SavePlayerRef::dress_module_state(self, character: PlayerCharacterType) -> Option<u32>`                       | Tri-state dress module state for a character (`0` = destroyed, `1` = intact, `2` = dress module). |
| `fn SavePlayerRef::has_accessory_equipped(self, character: PlayerCharacterType) -> bool`                          | Whether a character currently has an accessory equipped.                                          |
| `fn SavePlayerRef::equipped_accessory(self, character: PlayerCharacterType) -> Option<u32>`                       | Equipped accessory identifier for a character.                                                    |
| `fn SavePlayerRef::equipped_outfit(self, character: PlayerCharacterType) -> Option<u32>`                          | Equipped outfit identifier for a character.                                                       |
| `fn SavePlayerRef::equipped_pod_skin(self, character: PlayerCharacterType) -> Option<i32>`                        | Equipped pod skin identifier for a character (`-1` = default).                                    |
| `fn SavePlayerRef::pod_pet_count(self, character: PlayerCharacterType) -> Option<i32>`                            | Per-character pod petting counter.                                                                |
| `fn SavePlayerRef::equipped_hair_spray(self, character: PlayerCharacterType) -> Option<u8>`                       | Equipped hair spray color index for a character.                                                  |
| `fn SavePlayerRef::gun_skin(self) -> u8`                                                                          | Active pod bullet skin (`0` = default, `1` = skin 1, `2` = skin 2).                               |
| `fn SavePlayerRef::normal_quest_state(self, index: usize) -> Option<QuestStateValue>`                             | Saved state for a normal quest index, including overflow quests.                                  |
| `fn SavePlayerRef::main_quest_unread(self, index: usize) -> bool`                                                 | Unread notification flag for a normal quest index, including overflow quests.                     |
| `fn SavePlayerRef::sub_quest_state(self, index: usize) -> Option<QuestStateValue>`                                | Saved state for a sub-quest table index.                                                          |
| `fn SavePlayerRef::total_items_used(self) -> u32`                                                                 | Total items used on this save.                                                                    |
| `fn SavePlayerRef::item_get_count(self) -> u32`                                                                   | Total items acquired on this save.                                                                |
| `fn SavePlayerRef::hacking_clear_count(self) -> u32`                                                              | Total hacking minigames cleared on this save.                                                     |
| `fn SavePlayerRef::death_count(self) -> u32`                                                                      | Total player deaths on this save.                                                                 |
| `fn SavePlayerRef::gamecenter_rewards_claimed(self) -> i16`                                                       | Number of Game Center milestone rewards claimed.                                                  |
| `fn SavePlayerRef::gamecenter_best_score(self) -> i16`                                                            | Highest Game Center stage or score recorded.                                                      |
| `fn SavePlayerRef::q240_money(self) -> i32`                                                                       | Currency invested in the Half-wit Inventor quest.                                                 |
| `fn SavePlayerRef::total_enemy_kill_count(self) -> i32`                                                           | Total enemies defeated on this save.                                                              |
| `fn SavePlayerRef::total_hacked_count(self) -> u32`                                                               | Total machines remote-controlled via hacking.                                                     |
| `fn SavePlayerRef::total_subjugated_count(self) -> u32`                                                           | Total machines subjugated as allies via hacking.                                                  |
| `fn SavePlayerRef::reward_0x7b_character(self) -> PlayerCharacterType`                                            | Character who claimed the one-time reward record.                                                 |
| `fn SavePlayerRef::death_record_play_time(self) -> u64`                                                           | Playtime in seconds recorded at the last death.                                                   |
| `fn SavePlayerRef::kills_since_death(self) -> u32`                                                                | Enemies killed since the last death.                                                              |
| `fn SavePlayerRef::perfect_evades_since_death(self) -> u32`                                                       | Perfect evades performed since the last death.                                                    |
| `fn SavePlayerRef::qte_count_since_death(self) -> u32`                                                            | Finishing actions performed since the last death.                                                 |
| `fn SavePlayerRef::pod_program_uses_since_death(self) -> u32`                                                     | Pod program uses recorded since the last death.                                                   |
| `fn SavePlayerRef::player_rest(self) -> i32`                                                                      | Debug remaining lives counter stored in player data.                                              |
| `fn SavePlayerRef::reward_counter(self) -> u32`                                                                   | Accumulated quest experience reward counter.                                                      |
| `fn SavePlayerRef::pod_level(self, pod: usize) -> Option<i32>`                                                    | Upgrade level of a Pod (`0` = A, `1` = B, `2` = C).                                               |
| `fn SavePlayerRef::equipped_pod_program(self, pod: usize) -> Option<EPodProgram>`                                 | Equipped program of a Pod (`0` = A, `1` = B, `2` = C).                                            |
| `fn SavePlayerRef::current_map(self) -> i32`                                                                      | Current local map identifier.                                                                     |
| `fn SavePlayerRef::map_area(self) -> u32`                                                                         | Last recorded map area identifier.                                                                |
| `fn SavePlayerRef::enemy_list_unlocked_flags(self) -> [u32; 7]`                                                   | Unit-data enemy unlock bitfield words on this save.                                               |
| `fn SavePlayerRef::is_enemy_unlocked(self, save_id: usize) -> bool`                                               | Whether a unit-data enemy index is unlocked.                                                      |
| `fn SavePlayerRef::is_enemy_viewed(self, save_id: usize) -> bool`                                                 | Whether a unit-data enemy index has been viewed.                                                  |
| `fn SavePlayerRef::is_enemy_intel_unlocked(self, bit: usize) -> bool`                                             | Whether an enemy intel entry bit index is unlocked.                                               |
| `fn SavePlayerRef::is_enemy_intel_read(self, bit: usize) -> bool`                                                 | Whether an enemy intel entry bit index has been read.                                             |
| `fn SavePlayerRef::is_fish_caught(self, bit: usize) -> bool`                                                      | Whether a fish encyclopedia bit index has been caught.                                            |
| `fn SavePlayerRef::is_novel_read(self, bit: usize) -> bool`                                                       | Whether a menu novel bit index has been read.                                                     |
| `struct SavePlayerMut`                                                                                            | Write view of player save progression, cosmetics, pod, and encyclopedia flags.                    |
| `fn SavePlayerMut::as_ref(&self) -> SavePlayerRef<'_>`                                                            | A read view that cannot outlive this write view.                                                  |
| `fn SavePlayerMut::set_money(&mut self, money: i32)`                                                              | Sets the current currency amount stored on this save.                                             |
| `fn SavePlayerMut::set_exp(&mut self, exp: i32)`                                                                  | Sets the total experience points on this save.                                                    |
| `fn SavePlayerMut::set_bare_fist_kill_count(&mut self, count: u32)`                                               | Sets the bare-fist accumulated kill count.                                                        |
| `fn SavePlayerMut::set_has_bought_weapon_at_rc_smith(&mut self, bought: bool)`                                    | Sets whether the player has purchased a weapon at the Resistance Camp smith.                      |
| `fn SavePlayerMut::set_equipped_weapon(&mut self, is_9s: bool, index: usize, weapon: EWeapon) -> bool`            | Sets the equipped weapon for a character row and weapon slot index.                               |
| `fn SavePlayerMut::active_skills_mut(&mut self) -> &mut [ActiveSkillSaveSlot; 32]`                                | Mutable unlocked active pod program skill entries.                                                |
| `fn SavePlayerMut::set_chip_storage_expansions_mask(&mut self, mask: u32)`                                        | Sets the purchased chip storage expansion bitmask.                                                |
| `fn SavePlayerMut::set_chip_obtained(&mut self, item_id: EItemId, obtained: bool) -> bool`                        | Marks or unmarks a plug-in chip item as having been obtained.                                     |
| `fn SavePlayerMut::set_auto_chips_on(&mut self, enabled: bool)`                                                   | Enables or disables auto-chips.                                                                   |
| `fn SavePlayerMut::set_hacking_stage_status(&mut self, stage: usize, status: u8) -> bool`                         | Sets a hacking game stage status byte.                                                            |
| `fn SavePlayerMut::set_dress_module_state(&mut self, character: PlayerCharacterType, state: u32) -> bool`         | Sets the tri-state dress module state for a character.                                            |
| `fn SavePlayerMut::set_has_accessory_equipped(&mut self, character: PlayerCharacterType, equipped: bool) -> bool` | Sets whether a character has an accessory equipped.                                               |
| `fn SavePlayerMut::set_equipped_accessory(&mut self, character: PlayerCharacterType, accessory: u32) -> bool`     | Sets the equipped accessory identifier for a character.                                           |
| `fn SavePlayerMut::set_equipped_outfit(&mut self, character: PlayerCharacterType, outfit: u32) -> bool`           | Sets the equipped outfit identifier for a character.                                              |
| `fn SavePlayerMut::set_equipped_pod_skin(&mut self, character: PlayerCharacterType, skin: i32) -> bool`           | Sets the equipped pod skin identifier for a character.                                            |
| `fn SavePlayerMut::set_pod_pet_count(&mut self, character: PlayerCharacterType, count: i32) -> bool`              | Sets the per-character pod petting counter.                                                       |
| `fn SavePlayerMut::set_equipped_hair_spray(&mut self, character: PlayerCharacterType, color: u8) -> bool`         | Sets the equipped hair spray color index for a character.                                         |
| `fn SavePlayerMut::set_gun_skin(&mut self, skin: u8)`                                                             | Sets the active pod bullet skin (`0` = default, `1` = skin 1, `2` = skin 2).                      |
| `fn SavePlayerMut::set_normal_quest_state(&mut self, index: usize, state: QuestStateValue) -> bool`               | Sets the saved state for a normal quest index, including overflow quests.                         |
| `fn SavePlayerMut::set_main_quest_unread(&mut self, index: usize, unread: bool) -> bool`                          | Sets the unread notification flag for a normal quest index, including overflow quests.            |
| `fn SavePlayerMut::set_sub_quest_state(&mut self, index: usize, state: QuestStateValue) -> bool`                  | Sets the saved state for a sub-quest table index.                                                 |
| `fn SavePlayerMut::set_total_items_used(&mut self, count: u32)`                                                   | Sets the total items used on this save.                                                           |
| `fn SavePlayerMut::set_item_get_count(&mut self, count: u32)`                                                     | Sets the total items acquired on this save.                                                       |
| `fn SavePlayerMut::set_hacking_clear_count(&mut self, count: u32)`                                                | Sets the total hacking minigames cleared on this save.                                            |
| `fn SavePlayerMut::set_death_count(&mut self, count: u32)`                                                        | Sets the total player deaths on this save.                                                        |
| `fn SavePlayerMut::set_gamecenter_rewards_claimed(&mut self, count: i16)`                                         | Sets the number of Game Center milestone rewards claimed.                                         |
| `fn SavePlayerMut::set_gamecenter_best_score(&mut self, score: i16)`                                              | Sets the highest Game Center stage or score recorded.                                             |
| `fn SavePlayerMut::set_q240_money(&mut self, money: i32)`                                                         | Sets the currency invested in the Half-wit Inventor quest.                                        |
| `fn SavePlayerMut::set_total_enemy_kill_count(&mut self, count: i32)`                                             | Sets the total enemies defeated on this save.                                                     |
| `fn SavePlayerMut::set_total_hacked_count(&mut self, count: u32)`                                                 | Sets the total machines remote-controlled via hacking.                                            |
| `fn SavePlayerMut::set_total_subjugated_count(&mut self, count: u32)`                                             | Sets the total machines subjugated as allies via hacking.                                         |
| `fn SavePlayerMut::set_reward_0x7b_character(&mut self, character: PlayerCharacterType)`                          | Sets the character who claimed the one-time reward record.                                        |
| `fn SavePlayerMut::set_death_record_play_time(&mut self, seconds: u64)`                                           | Sets the playtime in seconds recorded at the last death.                                          |
| `fn SavePlayerMut::set_kills_since_death(&mut self, count: u32)`                                                  | Sets the enemies killed since the last death.                                                     |
| `fn SavePlayerMut::set_perfect_evades_since_death(&mut self, count: u32)`                                         | Sets the perfect evades performed since the last death.                                           |
| `fn SavePlayerMut::set_qte_count_since_death(&mut self, count: u32)`                                              | Sets the finishing actions performed since the last death.                                        |
| `fn SavePlayerMut::set_pod_program_uses_since_death(&mut self, count: u32)`                                       | Sets the pod program uses recorded since the last death.                                          |
| `fn SavePlayerMut::set_player_rest(&mut self, rest: i32)`                                                         | Sets the debug remaining lives counter.                                                           |
| `fn SavePlayerMut::set_reward_counter(&mut self, count: u32)`                                                     | Sets the accumulated quest experience reward counter.                                             |
| `fn SavePlayerMut::set_pod_level(&mut self, pod: usize, level: i32) -> bool`                                      | Sets the upgrade level of a Pod (`0` = A, `1` = B, `2` = C).                                      |
| `fn SavePlayerMut::set_equipped_pod_program(&mut self, pod: usize, program: EPodProgram) -> bool`                 | Sets the equipped program of a Pod (`0` = A, `1` = B, `2` = C).                                   |
| `fn SavePlayerMut::set_current_map(&mut self, map_id: i32)`                                                       | Sets the current local map identifier.                                                            |
| `fn SavePlayerMut::set_map_area(&mut self, area: u32)`                                                            | Sets the recorded map area identifier.                                                            |
| `fn SavePlayerMut::set_enemy_list_unlocked_flags(&mut self, flags: [u32; 7])`                                     | Replaces the unit-data enemy unlock bitfield words on this save.                                  |
| `fn SavePlayerMut::set_enemy_unlocked(&mut self, save_id: usize, unlocked: bool) -> bool`                         | Marks or unmarks a unit-data enemy index as unlocked.                                             |
| `fn SavePlayerMut::set_enemy_viewed(&mut self, save_id: usize, viewed: bool) -> bool`                             | Marks or unmarks a unit-data enemy index as viewed.                                               |
| `fn SavePlayerMut::set_enemy_intel_unlocked(&mut self, bit: usize, unlocked: bool) -> bool`                       | Marks or unmarks an enemy intel entry bit index as unlocked.                                      |
| `fn SavePlayerMut::set_enemy_intel_read(&mut self, bit: usize, read: bool) -> bool`                               | Marks or unmarks an enemy intel entry bit index as read.                                          |
| `fn SavePlayerMut::set_fish_caught(&mut self, bit: usize, caught: bool) -> bool`                                  | Marks or unmarks a fish encyclopedia bit index as caught.                                         |
| `fn SavePlayerMut::set_novel_read(&mut self, bit: usize, read: bool) -> bool`                                     | Marks or unmarks a menu novel bit index as read.                                                  |

### `settings.rs`

Saved gameplay, camera, audio settings, and controller keybind views.

Source: [settings.rs](../../../../nams/nierbindings/src/gameext/progress/save/settings.rs) (re-exported from `nierbindings::gameext::progress::save`)

| Item                                                                                   | What it does                                                                     |
| -------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `struct SaveSettingsRef`                                                               | Read view of saved gameplay, camera, and audio settings.                         |
| `fn SaveSettingsRef::difficulty(self) -> Difficulty`                                   | Selected combat difficulty.                                                      |
| `fn SaveSettingsRef::partner_combat_style(self) -> BuddyCombatStyle`                   | Selected partner AI combat style.                                                |
| `fn SaveSettingsRef::minimap_rotation(self) -> bool`                                   | Whether minimap rotation follows the camera.                                     |
| `fn SaveSettingsRef::suicide_enabled(self) -> bool`                                    | Whether self-destruct input is enabled.                                          |
| `fn SaveSettingsRef::vibration(self) -> i32`                                           | Controller vibration setting value.                                              |
| `fn SaveSettingsRef::music_volume(self) -> u32`                                        | Background music volume slider value.                                            |
| `fn SaveSettingsRef::sfx_volume(self) -> u32`                                          | Sound effects volume slider value.                                               |
| `fn SaveSettingsRef::voice_volume(self) -> u32`                                        | Voice volume slider value.                                                       |
| `fn SaveSettingsRef::audio_output(self) -> u32`                                        | Audio output device mode.                                                        |
| `fn SaveSettingsRef::voice_effect_level(self) -> i32`                                  | Voice changer effect level.                                                      |
| `fn SaveSettingsRef::screen_brightness(self) -> u32`                                   | Screen brightness setting value.                                                 |
| `fn SaveSettingsRef::vertical_orientation(self) -> u32`                                | Vertical camera control orientation setting.                                     |
| `fn SaveSettingsRef::horizontal_orientation(self) -> u32`                              | Horizontal camera control orientation setting.                                   |
| `fn SaveSettingsRef::vertical_map_controls(self) -> u32`                               | Vertical map control inversion setting.                                          |
| `fn SaveSettingsRef::horizontal_map_controls(self) -> u32`                             | Horizontal map control inversion setting.                                        |
| `fn SaveSettingsRef::left_stick_map_controls(self) -> u32`                             | Left-stick map pan orientation setting.                                          |
| `fn SaveSettingsRef::cam_distance_standard(self) -> i32`                               | Standard camera follow distance slider value.                                    |
| `fn SaveSettingsRef::cam_distance_combat(self) -> i32`                                 | Combat camera follow distance slider value.                                      |
| `fn SaveSettingsRef::vertical_rotation_speed(self) -> i32`                             | Vertical camera rotation speed slider value.                                     |
| `fn SaveSettingsRef::horizontal_rotation_speed(self) -> i32`                           | Horizontal camera rotation speed slider value.                                   |
| `fn SaveSettingsRef::vertical_auto_adjust(self) -> i32`                                | Vertical camera auto-adjust speed slider value.                                  |
| `fn SaveSettingsRef::horizontal_auto_adjust(self) -> i32`                              | Horizontal camera auto-adjust speed slider value.                                |
| `fn SaveSettingsRef::free_enemy_tracking(self) -> i32`                                 | Free-camera enemy tracking slider value.                                         |
| `fn SaveSettingsRef::zoom_speed(self) -> i32`                                          | Camera zoom speed slider value.                                                  |
| `fn SaveSettingsRef::pursuit_speed(self) -> i32`                                       | Camera pursuit speed slider value.                                               |
| `fn SaveSettingsRef::locked_enemy_tracking(self) -> i32`                               | Locked-on enemy tracking slider value.                                           |
| `fn SaveSettingsRef::camera_auto_enemy_tracking(self) -> i32`                          | Automatic camera enemy tracking value.                                           |
| `fn SaveSettingsRef::play_in_background(self) -> bool`                                 | Whether simulation continues while the window is unfocused.                      |
| `fn SaveSettingsRef::sound_in_background(self) -> bool`                                | Whether audio continues while the window is unfocused.                           |
| `struct SaveSettingsMut`                                                               | Write view of saved gameplay, camera, and audio settings.                        |
| `fn SaveSettingsMut::as_ref(&self) -> SaveSettingsRef<'_>`                             | A read view that cannot outlive this write view.                                 |
| `fn SaveSettingsMut::set_difficulty(&mut self, difficulty: Difficulty)`                | Sets the selected combat difficulty.                                             |
| `fn SaveSettingsMut::set_partner_combat_style(&mut self, style: BuddyCombatStyle)`     | Sets the selected partner AI combat style.                                       |
| `fn SaveSettingsMut::set_minimap_rotation(&mut self, enabled: bool)`                   | Sets whether minimap rotation follows the camera.                                |
| `fn SaveSettingsMut::set_suicide_enabled(&mut self, enabled: bool)`                    | Enables or disables self-destruct input.                                         |
| `fn SaveSettingsMut::set_vibration(&mut self, value: i32)`                             | Sets the controller vibration setting value.                                     |
| `fn SaveSettingsMut::set_music_volume(&mut self, value: u32)`                          | Sets the background music volume slider value.                                   |
| `fn SaveSettingsMut::set_sfx_volume(&mut self, value: u32)`                            | Sets the sound effects volume slider value.                                      |
| `fn SaveSettingsMut::set_voice_volume(&mut self, value: u32)`                          | Sets the voice volume slider value.                                              |
| `fn SaveSettingsMut::set_audio_output(&mut self, mode: u32)`                           | Sets the audio output device mode.                                               |
| `fn SaveSettingsMut::set_voice_effect_level(&mut self, level: i32)`                    | Sets the voice changer effect level.                                             |
| `fn SaveSettingsMut::set_screen_brightness(&mut self, value: u32)`                     | Sets the screen brightness setting value.                                        |
| `fn SaveSettingsMut::set_vertical_orientation(&mut self, value: u32)`                  | Sets the vertical camera control orientation setting.                            |
| `fn SaveSettingsMut::set_horizontal_orientation(&mut self, value: u32)`                | Sets the horizontal camera control orientation setting.                          |
| `fn SaveSettingsMut::set_vertical_map_controls(&mut self, value: u32)`                 | Sets the vertical map control inversion setting.                                 |
| `fn SaveSettingsMut::set_horizontal_map_controls(&mut self, value: u32)`               | Sets the horizontal map control inversion setting.                               |
| `fn SaveSettingsMut::set_left_stick_map_controls(&mut self, value: u32)`               | Sets the left-stick map pan orientation setting.                                 |
| `fn SaveSettingsMut::set_cam_distance_standard(&mut self, value: i32)`                 | Sets the standard camera follow distance slider value.                           |
| `fn SaveSettingsMut::set_cam_distance_combat(&mut self, value: i32)`                   | Sets the combat camera follow distance slider value.                             |
| `fn SaveSettingsMut::set_vertical_rotation_speed(&mut self, value: i32)`               | Sets the vertical camera rotation speed slider value.                            |
| `fn SaveSettingsMut::set_horizontal_rotation_speed(&mut self, value: i32)`             | Sets the horizontal camera rotation speed slider value.                          |
| `fn SaveSettingsMut::set_vertical_auto_adjust(&mut self, value: i32)`                  | Sets the vertical camera auto-adjust speed slider value.                         |
| `fn SaveSettingsMut::set_horizontal_auto_adjust(&mut self, value: i32)`                | Sets the horizontal camera auto-adjust speed slider value.                       |
| `fn SaveSettingsMut::set_free_enemy_tracking(&mut self, value: i32)`                   | Sets the free-camera enemy tracking slider value.                                |
| `fn SaveSettingsMut::set_zoom_speed(&mut self, value: i32)`                            | Sets the camera zoom speed slider value.                                         |
| `fn SaveSettingsMut::set_pursuit_speed(&mut self, value: i32)`                         | Sets the camera pursuit speed slider value.                                      |
| `fn SaveSettingsMut::set_locked_enemy_tracking(&mut self, value: i32)`                 | Sets the locked-on enemy tracking slider value.                                  |
| `fn SaveSettingsMut::set_camera_auto_enemy_tracking(&mut self, value: i32)`            | Sets the automatic camera enemy tracking value.                                  |
| `fn SaveSettingsMut::set_play_in_background(&mut self, enabled: bool)`                 | Sets whether simulation continues while the window is unfocused.                 |
| `fn SaveSettingsMut::set_sound_in_background(&mut self, enabled: bool)`                | Sets whether audio continues while the window is unfocused.                      |
| `struct SaveKeybindsRef`                                                               | Read view of the saved controller button-to-input mapping table.                 |
| `fn SaveKeybindsRef::binding(self, button: usize) -> Option<InputIndex>`               | Logical input bound to a physical controller button index, or `None` if unbound. |
| `struct SaveKeybindsMut`                                                               | Write view of the saved controller button-to-input mapping table.                |
| `fn SaveKeybindsMut::as_ref(&self) -> SaveKeybindsRef<'_>`                             | A read view that cannot outlive this write view.                                 |
| `fn SaveKeybindsMut::set_binding(&mut self, button: usize, input: InputIndex) -> bool` | Binds a physical controller button index to a logical input.                     |
| `fn SaveKeybindsMut::clear_binding(&mut self, button: usize) -> bool`                  | Clears the binding for a physical controller button index.                       |

## `nierbindings::gameext::progress::scenario`

Scenario flags and variables: the named switches and numbers the story keeps. The names are declared in the hap's documents, scripts read and write them by name, and changed values are saved.

Source: [scenario.rs](../../../../nams/nierbindings/src/gameext/progress/scenario.rs)

| Item                                                    | What it does                                                                                                                                                           |
| ------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `fn subphase_name_for_id(id: i32) -> Option<String>`    | The name of the subphase in `all_phase_groups` whose name has `id` as its case-insensitive 31-bit crc, `None` when none has.                                           |
| `fn Variant::int_mut(&mut self) -> Option<&mut i32>`    | The number this variant holds, converted to an int first if it holds another type. `None` when it holds nothing convertible.                                           |
| `fn scenario_flag(name: &str) -> Option<bool>`          | Reads a scenario flag declared in the game's (or a mod's) `ScenarioFlag` document. `None` when no flag of that name exists.                                            |
| `fn scenario_flags() -> Vec<(String, bool)>`            | Every scenario flag once, with the value scripts read.                                                                                                                 |
| `fn scenario_fingerprint() -> u64`                      | A 64-bit hash of the scenario flags and variables, built from their counts, each flag's name crc and value and each variable's name crc and int value, in table order. |
| `fn scenario_vars() -> Vec<(String, i32)>`              | Every scenario variable whose value reads as an int, with its name and that value, in table order.                                                                     |
| `fn set_scenario_flag(name: &str, value: bool) -> bool` | Switches a scenario flag on or off. Returns `false` when no flag of that name exists — the game only knows the flags its documents declare.                            |
| `fn scenario_var(name: &str) -> Option<i32>`            | Reads a scenario variable. `None` when no variable of that name exists.                                                                                                |
| `fn set_scenario_var(name: &str, value: i32) -> bool`   | Writes a scenario variable. Returns `false` when no variable of that name exists.                                                                                      |
| `fn add_scenario_var(name: &str, delta: i32) -> bool`   | Adds to a scenario variable, like the `var_add` a script would call.                                                                                                   |

## `nierbindings::gameext::progress::scenestate`

Scene state related methods like `crc32` calculation

Source: [scenestate.rs](../../../../nams/nierbindings/src/gameext/progress/scenestate.rs)

| Item                                                                                                             | What it does                                                                                                                                                                                                                                        |
| ---------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `const fn crc32(text: &str) -> u32`                                                                              | The standard CRC32 of `text`.                                                                                                                                                                                                                       |
| `const fn crc32_bytes(bytes: &[u8]) -> u32`                                                                      | The standard CRC32 of `bytes`.                                                                                                                                                                                                                      |
| `const fn crc32_state(text: &str) -> crc`                                                                        | `crc32` in the typed form the scene-state / hap APIs take.                                                                                                                                                                                          |
| `const fn crc32_ci(text: &str) -> u32`                                                                           | The game's `crc32_ci`: case-insensitive 31-bit CRC32 of `text`. Returns 0 if `text` is 128 bytes or longer.                                                                                                                                         |
| `fn crc32_ci_bytes(bytes: impl IntoIterator<Item = u8>) -> u32`                                                  | The case-insensitive 31-bit CRC32 of `bytes` (ASCII letters lowered), 0 for 128 bytes or more; the byte form of `crc32_ci`.                                                                                                                         |
| `trait CrcFromText`                                                                                              |                                                                                                                                                                                                                                                     |
| `fn decimal_digits(value: u32, width: usize) -> impl Iterator<Item = u8>`                                        | The decimal digits of `value` as ASCII bytes, zero-padded on the left to at least `width` digits (at most 32).                                                                                                                                      |
| `fn hex_digits(value: u32, width: usize) -> impl Iterator<Item = u8>`                                            | The lowercase hex digits of `value` as ASCII bytes, zero-padded on the left to at least `width` digits (at most 32).                                                                                                                                |
| `struct SceneStateSystemRef`                                                                                     | Read view of the scene state system, valid while the `Scene` token is borrowed.                                                                                                                                                                     |
| `fn SceneStateSystemRef::of(_scene: &'t Scene<'_>) -> Self`                                                      | Borrows the global scene state system for read-only inspection.                                                                                                                                                                                     |
| `fn SceneStateSystemRef::has(self, state: &str) -> bool`                                                         | Whether the scene state named `state` is currently active.                                                                                                                                                                                          |
| `fn SceneStateSystemRef::has_crc(self, state: crc) -> bool`                                                      | Whether an active scene state matches the combined `name/state` CRC `state`.                                                                                                                                                                        |
| `fn SceneStateSystemRef::active_states(self) -> &'t [SceneState]`                                                | Slice of all currently active scene states.                                                                                                                                                                                                         |
| `fn SceneStateSystemRef::defined_states(self) -> &'t [SceneState]`                                               | Slice of all defined scene states.                                                                                                                                                                                                                  |
| `struct SceneStateSystemMut`                                                                                     | Write view of the scene state system, valid while the `Scene` token is borrowed exclusively.                                                                                                                                                        |
| `fn SceneStateSystemMut::of(_scene: &'t mut Scene<'_>) -> Self`                                                  | Borrows the global scene state system for exclusive mutation.                                                                                                                                                                                       |
| `fn SceneStateSystemMut::as_ref(&self) -> SceneStateSystemRef<'_>`                                               | A read view that cannot outlive this write view.                                                                                                                                                                                                    |
| `fn SceneStateSystemMut::rebuild(&mut self)`                                                                     | Re-reads the `SceneState` document into `all_scene_states` and re-evaluates group tokens.                                                                                                                                                           |
| `fn SceneStateSystemMut::set(&mut self, state: &str) -> bool`                                                    | Activates the scene state named `state` (`"name/state"`). Returns whether it was set.                                                                                                                                                               |
| `fn SceneStateSystemMut::clear(&mut self, state: &str) -> bool`                                                  | Deactivates the scene state named `state`. Returns whether a matching state was removed.                                                                                                                                                            |
| `fn SceneStateSystemMut::clear_group(&mut self, group: &str)`                                                    | Clears every active scene state belonging to `group` (for example `"PL"`).                                                                                                                                                                          |
| `fn SceneStateSystemMut::clear_all(&mut self)`                                                                   | Clears all active scene states and refreshes HAP state evaluation.                                                                                                                                                                                  |
| `fn SceneStateSystemMut::has(&self, state: &str) -> bool`                                                        | Whether the scene state named `state` is currently active.                                                                                                                                                                                          |
| `fn SceneStateSystemMut::has_crc(&self, state: crc) -> bool`                                                     | Whether an active scene state matches the combined `name/state` CRC `state`.                                                                                                                                                                        |
| `fn SceneStateSystemMut::active_states(&self) -> &[SceneState]`                                                  | Slice of all currently active scene states.                                                                                                                                                                                                         |
| `fn SceneStateSystemMut::defined_states(&self) -> &[SceneState]`                                                 | Slice of all defined scene states.                                                                                                                                                                                                                  |
| `fn rebuild_scene_states()`                                                                                      | Re-reads the `SceneState` document into `all_scene_states` and re-evaluates the group tokens.                                                                                                                                                       |
| `fn rebuild_all_documents()`                                                                                     | Notifies every document listener, so all injected records are re-read.                                                                                                                                                                              |
| `fn set_scene_state(state: &str) -> bool`                                                                        | Activate the scene state named `state`. Returns whether it was set.                                                                                                                                                                                 |
| `fn clear_scene_state(state: &str)`                                                                              | Deactivate (reset) the scene state named `state`.                                                                                                                                                                                                   |
| `fn clear_scene_state_group(group: &str)`                                                                        | Clears every active scene state belonging to `group` (for example `"PL"`).                                                                                                                                                                          |
| `fn activate_scene_state(name: &str, state: &str) -> bool`                                                       | Directly activates a scene state by finding it in all_scene_states by name+state and inserting it into active_scene_states.                                                                                                                         |
| `fn has_scene_state(state: &str) -> bool`                                                                        | True if a scene state with this name is currently **active** (in the active set). Matches by hashed key. Use `scene_state_defined` to test whether it merely exists as a definition.                                                                |
| `fn has_scene_state_crc(state: crc) -> bool`                                                                     | Whether the active scene states hold one whose combined name `name/state` has the crc `state`, found by a binary search over the active list.                                                                                                       |
| `fn has_scene_state_with_prefix(prefix: &str) -> bool`                                                           | True if any active scene state's combined name (`"name/state"`) starts with `prefix`. Useful for quest-scoped predicates like `"q450/"`.                                                                                                            |
| `fn has_scene_state_exact(name: &str) -> bool`                                                                   | True if an active scene state's combined name (`"name/state"`) is exactly `name`. Distinct from `has_scene_state`, which matches by hashed key.                                                                                                     |
| `fn scene_state_defined(name: &str) -> bool`                                                                     | True if a scene state with this name is _defined_ in `all_scene_states` (whether or not it is currently active). Use `has_scene_state` to test for the active set instead.                                                                          |
| `fn has_scene_state_by_crc(combined_crc: crc) -> bool`                                                           | True if an active scene state matches `combined_crc` (the CRC of the combined `"name/state"`). The CRC variant of `has_scene_state`.                                                                                                                |
| `fn active_scene_state_for_name(name: &str) -> Option<String>`                                                   | Find the active scene state whose `name` hashes to the same CRC as `name` and return its `state` string (e.g. `"DONE"`, `"RUN_3"`). Returns `None` if no active state matches.                                                                      |
| `fn active_scene_state_crc_for_name(name: &str) -> Option<u32>`                                                  | Like `active_scene_state_for_name` but returns the matched state's CRC instead of its string. `None` if no active state matches or its string is empty.                                                                                             |
| `fn with_active_scene_state<R>(name_crc: u32, read: impl FnOnce(&SceneState) -> R) -> Option<R>`                 | Runs `read` on the first active scene state whose name hashes to `name_crc`. The active states move whenever one is set or cleared, so the state is only lent for the call.                                                                         |
| `struct SceneStateEntry`                                                                                         | A scene state: its name and the state it is in, e.g. `q020` and `RUN_1`.                                                                                                                                                                            |
| `fn active_scene_states() -> Vec<SceneStateEntry>`                                                               | Every active scene state.                                                                                                                                                                                                                           |
| `fn defined_scene_states() -> Vec<SceneStateEntry>`                                                              | Every defined scene state, active or not.                                                                                                                                                                                                           |
| `fn State::from_crc(crc: u32) -> Self`                                                                           | Builds a zeroed `State` and initialises it from a raw CRC. The inner `HashedString` releases its refcount automatically on drop.                                                                                                                    |
| `fn SceneState::empty() -> Self`                                                                                 | Returns an empty `SceneState` with null string handles and zero indices.                                                                                                                                                                            |
| `fn SceneState::from_parts(name: &str, state: &str) -> Option<Self>`                                             | Builds a `SceneState` value from group `name` and `state` without registering it.                                                                                                                                                                   |
| `fn SceneState::parse(combined: &str) -> Option<Self>`                                                           | Parses a combined `"name/state"` (or ungrouped `"state"`) string into a `SceneState` value.                                                                                                                                                         |
| `fn SceneState::name_str(&self) -> Option<String>`                                                               | Group name part (for example `"q085"`), if present.                                                                                                                                                                                                 |
| `fn SceneState::state_str(&self) -> Option<String>`                                                              | State value part (for example `"RUN_1"`), if present.                                                                                                                                                                                               |
| `fn SceneState::combined_str(&self) -> Option<String>`                                                           | Combined `"name/state"` string, if present.                                                                                                                                                                                                         |
| `fn SceneState::name_crc(&self) -> u32`                                                                          | CRC-32 of the group name, or `0` when empty.                                                                                                                                                                                                        |
| `fn SceneState::state_crc(&self) -> u32`                                                                         | CRC-32 of the state value, or `0` when empty.                                                                                                                                                                                                       |
| `fn SceneState::combined_crc(&self) -> u32`                                                                      | CRC-32 of the combined `"name/state"` string, or `0` when empty.                                                                                                                                                                                    |
| `fn SceneState::new(name: &str, state: &str) -> Option<()>`                                                      | Creates and inserts a custom `SceneState` into the global Scene State System.                                                                                                                                                                       |
| `fn SceneState::get_combined_name_as_string(&self) -> String`                                                    | The scene state's combined name `name/state`, such as `q020/RUN_1`; `[NO HASHEDSTRING]` when it has none.                                                                                                                                           |
| `unsafe fn create_scene_state_name_from_quest_name_buffer(out_scene_state: &mut SceneState, name_buffer: &CStr)` | Sets only the `name` of `out_scene_state` to the interned `name_buffer`, overwriting the old name without releasing it. Safety: The hashed string pool must be initialized; `out_scene_state.name` should be empty to avoid leaking a prior handle. |
| `fn get_string_from_crc(crc: u32) -> String`                                                                     | The text of the interned string whose crc is `crc`, else the combined name of the defined scene state with that crc; empty for 0 and `[Unknown CRC]` when neither exists.                                                                           |
| `fn action_state_text(state: hap_action_state) -> Option<String>`                                                | Text of the hashed string whose crc is `state`, `None` when no hashed string has it.                                                                                                                                                                |
| `fn active_scene_state_fingerprint() -> u64`                                                                     | A 64-bit hash of the active scene states, built from their count and the crc of each combined name, in list order.                                                                                                                                  |
| `fn scene_state_tokens(_scene: &Scene<'_>, ids: &[u32]) -> BTreeMap<u32, (String, bool)>`                        | For each of `ids` that is the crc of a defined scene state's combined name, that name and whether the state is active; other ids are left out.                                                                                                      |
| `fn defined_scene_state_name_by_combined_crc(crc: u32) -> Option<String>`                                        | Mirrors `hap::scene_state::SceneStateSystem::TokenCategory::getTokenMatchStatus`: a group token's id resolves against `all_scene_states` (the definitions), not the active set.                                                                     |
