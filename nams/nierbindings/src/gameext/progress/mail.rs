//! Mailbox views, mail reading, and quest reward grants.
#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
use std::mem::zeroed;
use std::ptr::NonNull;

use crate::bindings::{BOOL, GameGlobals};
use crate::bindings::UI::RewardData;
use crate::bindings::app::QuestManager::{
    MailEntry, MailManager, MailSendTarget, MailSlotEntry, MailSlotFlags,
};
use crate::bindings::cModel::Behavior::BAB::EItemId;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetSystemTimeWrapper, GiveQuestReward, MailManager_GetMailSlotEntry,
    MailManager_GetVisibleMailCount, MailManager_IsReadMail, MailManager_OnMailRead,
    MailManager_SendMail, hap_AliasNameMap_UpsertEntry,
};
use crate::gameext::HashedStr;
use crate::gameext::progress::scenestate::crc32_ci;
use crate::gameext::threads::Scene;
use crate::{CCharArrayExt, c_char, game_globals};

/// Number of character mailbox banks.
pub const MAIL_BANK_COUNT: usize = 4;

/// Number of mail slots per character bank.
pub const MAIL_SLOTS_PER_BANK: usize = 128;

/// Owned snapshot of an occupied mailbox slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailSlotSnapshot {
    pub bank: u8,
    pub slot_index: u8,
    pub mail_no: i32,
    pub read: bool,
    pub hidden: bool,
    pub received_hour: u16,
    pub received_minute: u16,
    pub reward_id: Option<u32>,
    pub sender: Option<String>,
    pub quest_id: Option<i32>,
    pub state_before: Option<String>,
    pub state_after: Option<String>,
}

/// Owned definition used to register or update a mail entry in the mail table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailEntrySpec {
    pub mail_no: i32,
    pub send_target_flags: MailSendTarget,
    pub attachment_reward_id: Option<u32>,
    pub sender: String,
    pub quest_id: Option<i32>,
    pub state_before: String,
    pub state_after: String,
}

/// Items, gold, and experience granted by a quest reward row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantedReward {
    pub items: Vec<EItemId>,
    pub gold: i32,
    pub exp: i32,
}

impl GrantedReward {
    /// Resolves and grants quest reward row `reward_id` to the player.
    pub fn grant(_scene: &mut Scene<'_>, reward_id: u32) -> Self {
        // SAFETY: `&mut Scene` guarantees exclusive scene-task access.
        unsafe { grant_reward_unchecked(reward_id) }
    }
}

/// Outcome of reading a received mail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadMailOutcome {
    pub reward: Option<GrantedReward>,
}

/// Read view of a mail table entry, valid while the token is borrowed.
#[derive(Clone, Copy)]
pub struct MailEntryRef<'t> {
    ptr: NonNull<MailEntry>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> MailEntryRef<'t> {
    /// Numeric mail identifier.
    pub fn mail_no(self) -> i32 {
        // SAFETY: the mail table entry lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).mailNo }
    }

    /// Sender identifier string, if non-empty.
    pub fn sender(self) -> Option<String> {
        // SAFETY: the mail table entry lives for `'t`.
        non_empty_cstr(unsafe { &(*self.ptr.as_ptr()).sender })
    }

    /// Associated quest id, if non-negative.
    pub fn quest_id(self) -> Option<i32> {
        // SAFETY: the mail table entry lives for `'t`.
        let id = unsafe { (*self.ptr.as_ptr()).questId };
        (id >= 0).then_some(id)
    }

    /// Attachment quest reward id configured in the table, if non-negative.
    pub fn attachment_reward_id(self) -> Option<u32> {
        // SAFETY: the mail table entry lives for `'t`.
        let raw = i32::from(unsafe { (*self.ptr.as_ptr()).attachment });
        (raw >= 0).then_some(raw as u32)
    }

    /// Whether reading this mail checks and sets its scene state transition.
    pub fn has_state_transition(self) -> bool {
        // SAFETY: the mail table entry lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).stateFlag != 0 }
    }

    /// Prerequisite scene state checked on read, when transitions are enabled.
    pub fn state_before(self) -> Option<String> {
        if !self.has_state_transition() {
            return None;
        }
        // SAFETY: the mail table entry lives for `'t`.
        non_empty_cstr(unsafe { &(*self.ptr.as_ptr()).stateBefore })
    }

    /// Scene state set on read, when transitions are enabled.
    pub fn state_after(self) -> Option<String> {
        if !self.has_state_transition() {
            return None;
        }
        // SAFETY: the mail table entry lives for `'t`.
        non_empty_cstr(unsafe { &(*self.ptr.as_ptr()).stateAfter })
    }
}

/// Read view of an occupied mailbox slot, valid while the token is borrowed.
#[derive(Clone, Copy)]
pub struct MailSlotRef<'t> {
    ptr: NonNull<MailSlotEntry>,
    system: MailSystemRef<'t>,
    bank: u8,
    slot_index: u8,
}

impl<'t> MailSlotRef<'t> {
    /// Character mailbox bank index (`0..4`).
    pub fn bank(self) -> u8 {
        self.bank
    }

    /// Slot index within the character bank (`0..128`).
    pub fn slot_index(self) -> u8 {
        self.slot_index
    }

    /// Numeric mail identifier stored in this slot.
    pub fn mail_no(self) -> i32 {
        // SAFETY: the mailbox slot lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).mailNo }
    }

    /// Whether this slot is marked read.
    pub fn is_read(self) -> bool {
        // SAFETY: the mailbox slot lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).flags.contains(MailSlotFlags::READ) }
    }

    /// Whether this slot is suppressed from visible mail listings.
    pub fn is_hidden(self) -> bool {
        // SAFETY: the mailbox slot lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).flags.contains(MailSlotFlags::HIDDEN) }
    }

    /// Local hour recorded when this mail was delivered.
    pub fn received_hour(self) -> u16 {
        // SAFETY: the mailbox slot lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).receivedHour }
    }

    /// Local minute recorded when this mail was delivered.
    pub fn received_minute(self) -> u16 {
        // SAFETY: the mailbox slot lives for `'t`.
        unsafe { (*self.ptr.as_ptr()).receivedMinute }
    }

    /// Unclaimed attachment quest reward id, if present.
    pub fn reward_id(self) -> Option<u32> {
        // SAFETY: the mailbox slot lives for `'t`.
        let raw = unsafe { (*self.ptr.as_ptr()).rewardId };
        (raw >= 0).then_some(raw as u32)
    }

    /// Mail table definition matching this slot's mail number, if present.
    pub fn entry(self) -> Option<MailEntryRef<'t>> {
        self.system.entry(self.mail_no())
    }

    /// Copies this slot and its table metadata into an owned snapshot.
    pub fn snapshot(self) -> MailSlotSnapshot {
        let entry = self.entry();
        MailSlotSnapshot {
            bank: self.bank,
            slot_index: self.slot_index,
            mail_no: self.mail_no(),
            read: self.is_read(),
            hidden: self.is_hidden(),
            received_hour: self.received_hour(),
            received_minute: self.received_minute(),
            reward_id: self.reward_id(),
            sender: entry.and_then(MailEntryRef::sender),
            quest_id: entry.and_then(MailEntryRef::quest_id),
            state_before: entry.and_then(MailEntryRef::state_before),
            state_after: entry.and_then(MailEntryRef::state_after),
        }
    }
}

/// Read view of the mail manager, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct MailSystemRef<'t> {
    ptr: NonNull<MailManager>,
    _token: PhantomData<(&'t (), *const ())>,
}

impl<'t> MailSystemRef<'t> {
    /// Returns a read view when the mail manager is initialized and its mailbox buffer is bound.
    pub fn get(_scene: &'t Scene<'_>) -> Option<Self> {
        // SAFETY: `GameGlobals::ptr()` points to initialized globals and `&Scene` prevents concurrent mutation.
        let ptr = NonNull::new(unsafe { (*GameGlobals::ptr()).g_MailManager.as_ptr() })?;
        // SAFETY: `ptr` is the live mail manager for `'t`.
        let (initialized, has_buffer) = unsafe {
            let mgr = ptr.as_ptr();
            ((*mgr).initialized.get(), !(*mgr).mailbox_buffer.is_null())
        };
        (initialized && has_buffer).then_some(Self {
            ptr,
            _token: PhantomData,
        })
    }

    /// All mail definitions loaded in the mail table.
    pub fn entries(self) -> impl Iterator<Item = MailEntryRef<'t>> {
        // SAFETY: the token keeps the mail table unchanged for `'t`.
        let entries: &'t [MailEntry] = unsafe { (*self.ptr.as_ptr()).mails.as_slice() };
        entries.iter().map(|entry| MailEntryRef {
            ptr: NonNull::from(entry),
            _token: PhantomData,
        })
    }

    /// Looks up a mail table definition by `mail_no`.
    pub fn entry(self, mail_no: i32) -> Option<MailEntryRef<'t>> {
        self.entries().find(|entry| entry.mail_no() == mail_no)
    }

    /// Returns an occupied slot at `(bank, slot_index)`, or `None` if empty or out of range.
    #[allow(deprecated)]
    pub fn slot(self, bank: u32, slot_index: u32) -> Option<MailSlotRef<'t>> {
        if bank as usize >= MAIL_BANK_COUNT || slot_index as usize >= MAIL_SLOTS_PER_BANK {
            return None;
        }
        // SAFETY: `self.ptr` has a non-null mailbox buffer, indices are in range, and the token lives for `'t`.
        let ptr = NonNull::new(unsafe {
            MailManager_GetMailSlotEntry(self.ptr.as_ptr(), slot_index, bank)
        })?;
        // SAFETY: `ptr` points into the initialized mailbox buffer for `'t`.
        if unsafe { (*ptr.as_ptr()).mailNo } < 0 {
            return None;
        }
        Some(MailSlotRef {
            ptr,
            system: self,
            bank: bank as u8,
            slot_index: slot_index as u8,
        })
    }

    /// Occupied mailbox slots in character bank `bank` (`0..4`).
    pub fn bank_slots(self, bank: u32) -> impl Iterator<Item = MailSlotRef<'t>> {
        let count = if (bank as usize) < MAIL_BANK_COUNT {
            MAIL_SLOTS_PER_BANK
        } else {
            0
        };
        (0..count).filter_map(move |slot_index| self.slot(bank, slot_index as u32))
    }

    /// Occupied mailbox slots across all character banks.
    pub fn slots(self) -> impl Iterator<Item = MailSlotRef<'t>> {
        (0..MAIL_BANK_COUNT as u32).flat_map(move |bank| self.bank_slots(bank))
    }

    /// First occupied slot matching `mail_no` across all character banks.
    pub fn find_mail(self, mail_no: i32) -> Option<MailSlotRef<'t>> {
        if mail_no < 0 {
            return None;
        }
        self.slots().find(|slot| slot.mail_no() == mail_no)
    }

    /// Number of visible mails in character bank `bank` (`0..4`).
    #[allow(deprecated)]
    pub fn visible_count(self, bank: u32) -> i32 {
        if bank as usize >= MAIL_BANK_COUNT {
            return 0;
        }
        // SAFETY: `self.ptr` has a non-null mailbox buffer and the token prevents concurrent mutation.
        unsafe { MailManager_GetVisibleMailCount(self.ptr.as_ptr(), bank) }
    }

    /// Whether mail `mail_no` is present and marked read in any bank.
    #[allow(deprecated)]
    pub fn is_read(self, mail_no: i32) -> bool {
        if mail_no < 0 {
            return false;
        }
        // SAFETY: `self.ptr` has a non-null mailbox buffer and the token prevents concurrent mutation.
        unsafe { MailManager_IsReadMail(self.ptr.as_ptr(), mail_no) }.get()
    }
}

/// Write view of the mail manager, valid while the `Scene` token is borrowed exclusively.
pub struct MailSystemMut<'t> {
    inner: MailSystemRef<'t>,
}

impl<'t> MailSystemMut<'t> {
    /// Returns a write view when the mail manager is initialized and its mailbox buffer is bound.
    pub fn get(scene: &'t mut Scene<'_>) -> Option<Self> {
        MailSystemRef::get(&*scene).map(|inner| Self { inner })
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> MailSystemRef<'_> {
        self.inner
    }

    /// Delivers mail `mail_no` into the target character banks defined in the mail table.
    #[allow(deprecated)]
    pub fn send(&mut self, mail_no: i32) {
        if mail_no < 0 {
            return;
        }
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` has a non-null mailbox buffer.
        unsafe { MailManager_SendMail(self.inner.ptr.as_ptr(), mail_no) };
    }

    /// Registers or replaces a mail table entry by `spec.mail_no`, keeping the table sorted for lookups.
    pub fn register_entry(&mut self, spec: &MailEntrySpec) -> bool {
        if spec.mail_no < 0 {
            return false;
        }
        // SAFETY: `MailEntry` is plain-old-data and every field is populated below.
        let mut entry: MailEntry = unsafe { zeroed() };
        entry.mailNo = spec.mail_no;
        entry.send_target_flags = spec.send_target_flags;
        entry.attachment = match spec.attachment_reward_id {
            // SAFETY: `EItemId` is a transparent `i32` newtype holding a quest reward id here.
            Some(id) => unsafe { EItemId::new_unchecked(id as i32) },
            None => EItemId::invalid,
        };
        entry.sender.set_from_str(&spec.sender);
        entry.questId = spec.quest_id.unwrap_or(-1);
        entry.stateBefore.set_from_str(&spec.state_before);
        entry.stateAfter.set_from_str(&spec.state_after);
        entry.stateFlag = i32::from(!spec.state_before.is_empty() && !spec.state_after.is_empty());

        // SAFETY: `&mut Scene` guarantees exclusive access to the mail manager.
        let mgr = unsafe { &mut *self.inner.ptr.as_ptr() };
        if let Some(existing) = mgr
            .mails
            .as_mut_slice()
            .iter_mut()
            .find(|item| item.mailNo == spec.mail_no)
        {
            *existing = entry;
            return true;
        }
        if mgr.mails.arr.mvt.is_null() {
            return false;
        }
        let inserted = mgr.mails.insert(&entry);
        if inserted {
            mgr.mails.sort_by(|a, b| a.mailNo.cmp(&b.mailNo));
        }
        inserted
    }

    /// Marks every received slot for `mail_no` unread and visible, refreshing its timestamp (`(hour, minute)` or local system time when `None`).
    #[allow(deprecated)]
    pub fn mark_unread(&mut self, mail_no: i32, time: Option<(u16, u16)>) -> bool {
        if mail_no < 0 {
            return false;
        }
        let (hour, minute) = match time {
            Some((h, m)) => (h, m),
            None => {
                let mut sys_time = [0u16; 8];
                // SAFETY: `GetSystemTimeWrapper` writes 8 `u16` `SYSTEMTIME` fields into `sys_time`.
                unsafe { GetSystemTimeWrapper(sys_time.as_mut_ptr()) };
                (sys_time[4], sys_time[5])
            }
        };
        let clear_mask = MailSlotFlags::READ | MailSlotFlags::READ_BIT31 | MailSlotFlags::HIDDEN;
        let mut found = false;
        for bank in 0..MAIL_BANK_COUNT {
            for slot_index in 0..MAIL_SLOTS_PER_BANK {
                // SAFETY: `&mut Scene` is held exclusively, mailbox buffer is non-null, and indices are in range.
                let slot = unsafe {
                    &mut *MailManager_GetMailSlotEntry(
                        self.inner.ptr.as_ptr(),
                        slot_index as u32,
                        bank as u32,
                    )
                };
                if slot.mailNo == mail_no {
                    slot.flags.set_flag(clear_mask, false);
                    slot.receivedHour = hour;
                    slot.receivedMinute = minute;
                    found = true;
                }
            }
        }
        if found {
            // SAFETY: `&mut Scene` guarantees exclusive access to the mail manager.
            unsafe { (*self.inner.ptr.as_ptr()).dirty = BOOL::TRUE };
        }
        found
    }

    /// Resolves and grants quest reward row `reward_id` to the player.
    pub fn grant_reward(&mut self, reward_id: u32) -> GrantedReward {
        // SAFETY: `self` holds `&mut Scene` exclusively.
        unsafe { grant_reward_unchecked(reward_id) }
    }

    /// Claims any attachment on received mail `mail_no`, marks it read across all banks, and runs its read state transition.
    #[allow(deprecated)]
    pub fn read(&mut self, mail_no: i32) -> Option<ReadMailOutcome> {
        if mail_no < 0 {
            return None;
        }
        let mut found = false;
        let mut pending_reward: Option<u32> = None;
        for slot in self.inner.slots() {
            if slot.mail_no() == mail_no {
                found = true;
                if pending_reward.is_none() {
                    pending_reward = slot.reward_id();
                }
            }
        }
        if !found {
            return None;
        }
        let reward = pending_reward.map(|reward_id| {
            let granted = self.grant_reward(reward_id);
            for bank in 0..MAIL_BANK_COUNT {
                for slot_index in 0..MAIL_SLOTS_PER_BANK {
                    // SAFETY: `&mut Scene` is held exclusively, `self.inner.ptr` has a non-null buffer, and indices are in range.
                    let slot = unsafe {
                        &mut *MailManager_GetMailSlotEntry(
                            self.inner.ptr.as_ptr(),
                            slot_index as u32,
                            bank as u32,
                        )
                    };
                    if slot.mailNo == mail_no {
                        slot.rewardId = -1;
                        break;
                    }
                }
            }
            granted
        });
        // SAFETY: `&mut Scene` is held exclusively and `self.inner.ptr` has a non-null mailbox buffer.
        unsafe { MailManager_OnMailRead(self.inner.ptr.as_ptr(), mail_no) };
        Some(ReadMailOutcome { reward })
    }
}

/// Registers or replaces a character display name alias for `key` across all initialized language buckets.
#[allow(deprecated)]
pub fn register_char_name(_scene: &mut Scene<'_>, key: &str, display_name: &str) -> bool {
    let mut crc = crc32_ci(key);
    if crc == 0 {
        return false;
    }
    let Some(mut value) = HashedStr::new(display_name).map(HashedStr::into_handle) else {
        return false;
    };
    let mut updated = false;
    for bucket in &mut game_globals().g_CharNameMap.buckets {
        if bucket.entries.arr.mvt.is_null() {
            continue;
        }
        // SAFETY: `&mut Scene` ensures exclusive access, `bucket.entries` has a live vtable, and `value` is a valid handle.
        unsafe {
            hap_AliasNameMap_UpsertEntry(&mut bucket.entries, &mut crc, &mut value);
        }
        updated = true;
    }
    updated
}

/// # Safety
/// The caller must hold exclusive scene-task access (`&mut Scene`).
#[allow(deprecated)]
unsafe fn grant_reward_unchecked(reward_id: u32) -> GrantedReward {
    // SAFETY: `RewardData` is plain-old-data (`[EItemId; 20]`, `i32`, `i32`); invalid sentinels are written before the call.
    let mut data: RewardData = unsafe { zeroed() };
    data.items.fill(EItemId::invalid);
    // SAFETY: caller upholds exclusive scene-task access and `data` is initialized.
    unsafe { GiveQuestReward(&mut data, reward_id) };
    let items = data
        .items
        .into_iter()
        .filter(|&item| item != EItemId::invalid)
        .collect();
    GrantedReward {
        items,
        gold: data.gold,
        exp: data.exp,
    }
}

fn non_empty_cstr(buf: &[c_char]) -> Option<String> {
    let text = buf.to_string_acp();
    (!text.is_empty()).then_some(text)
}
