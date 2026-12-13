use std::collections::BTreeMap;
use std::mem::size_of;
use std::num::NonZeroU64;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null, read_unaligned};
use std::slice::from_raw_parts;
use std::str::from_utf8;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use arc_swap::ArcSwapOption;
use crossbeam_queue::SegQueue;

use crate::abi::Abi;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::gameext::effects::{Attach, EffectName, HangRequest, HungSource, Lasts};

use super::{arg, shared_state};

/// A change to the effects the host keeps on entities.
pub enum HangCommand {
    Hang {
        id: NonZeroU64,
        entity: EntityHandle,
        source: HungSource,
        attach: Attach,
        lasts: Lasts,
    },
    /// Takes effect `id` off: fading over the seconds given, or at once.
    Release { id: NonZeroU64, fade: Option<f32> },
}

/// The numbers the names play under in the editor bank, also by the id a seq file names them by.
struct EffectNumbers {
    by_name: BTreeMap<EffectName, i32>,
    /// By [`EffectName::seq_id`]; of two names with the same id, the one first in order keeps it.
    by_seq_id: BTreeMap<u32, i32>,
}

/// A run of bytes as it crosses to the host; null for none.
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct RawBytes {
    pub ptr: *const u8,
    pub len: usize,
}

impl RawBytes {
    pub const NONE: Self = Self {
        ptr: null(),
        len: 0,
    };

    pub fn of(bytes: &[u8]) -> Self {
        Self {
            ptr: bytes.as_ptr(),
            len: bytes.len(),
        }
    }

    /// # Safety
    /// `ptr` points at `len` readable bytes, or is null.
    pub(super) unsafe fn read(&self) -> Option<&[u8]> {
        if self.ptr.is_null() || self.len > isize::MAX as usize {
            return None;
        }
        Some(unsafe { from_raw_parts(self.ptr, self.len) })
    }

    /// # Safety
    /// As [`Self::read`].
    unsafe fn text(&self) -> Option<&str> {
        from_utf8(unsafe { self.read() }?).ok()
    }
}

/// A change to the host's effects, as it crosses to the host.
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct EffectCommand {
    pub size: u32,
    pub kind: u32,
    pub name: RawBytes,
    pub bytes: RawBytes,
    pub no: i32,
    pub flags: u32,
    pub id: u64,
    pub fade_seconds: f32,
    pub _pad: u32,
    pub hang: HangRequest,
}

impl EffectCommand {
    pub const KIND_PROVIDE: u32 = 1;
    pub const KIND_PATCH: u32 = 2;
    pub const KIND_HANG: u32 = 3;
    pub const KIND_RELEASE: u32 = 4;
    pub const KIND_OVERRIDE: u32 = 5;
    pub const FLAG_AT_ONCE: u32 = 1;

    const EMPTY: Self = Self {
        size: size_of::<Self>() as u32,
        kind: 0,
        name: RawBytes::NONE,
        bytes: RawBytes::NONE,
        no: 0,
        flags: 0,
        id: 0,
        fade_seconds: 0.0,
        _pad: 0,
        hang: HangRequest::EMPTY,
    };
}

/// The effect changes of every image, each waiting for the host tick that takes it.
pub struct EffectState {
    files: SegQueue<(EffectName, Vec<u8>)>,
    patches: SegQueue<(EffectName, i32, Vec<u8>)>,
    overrides: SegQueue<(String, i32, Option<Vec<u8>>)>,
    hangs: SegQueue<HangCommand>,
    numbers: ArcSwapOption<EffectNumbers>,
    last_hang_id: AtomicU64,
}

impl EffectState {
    pub(super) const fn new() -> Self {
        Self {
            files: SegQueue::new(),
            patches: SegQueue::new(),
            overrides: SegQueue::new(),
            hangs: SegQueue::new(),
            numbers: ArcSwapOption::const_empty(),
            last_hang_id: AtomicU64::new(0),
        }
    }

    /// Queues `command` for the tick that takes it. Returns the id a hung effect is taken off by,
    /// else 1 when queued and 0 when the command names nothing.
    ///
    /// # Safety
    /// Every [`RawBytes`] of `command` points at its bytes, or is null.
    pub unsafe fn submit(&self, command: &EffectCommand) -> u64 {
        if (command.size as usize) < size_of::<EffectCommand>() {
            return 0;
        }
        match command.kind {
            EffectCommand::KIND_PROVIDE => {
                let (Some(name), Some(bytes)) =
                    (unsafe { Self::name(&command.name) }, unsafe { command.bytes.read() })
                else {
                    return 0;
                };
                self.files.push((name, bytes.to_vec()));
                1
            }
            EffectCommand::KIND_PATCH => {
                let (Some(name), Some(bytes)) =
                    (unsafe { Self::name(&command.name) }, unsafe { command.bytes.read() })
                else {
                    return 0;
                };
                self.patches.push((name, command.no, bytes.to_vec()));
                1
            }
            EffectCommand::KIND_HANG => {
                let Some((entity, source, attach, lasts)) = (unsafe { command.hang.take() }) else {
                    return 0;
                };
                let next = self.last_hang_id.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
                let id = NonZeroU64::new(next).unwrap_or(NonZeroU64::MIN);
                self.hangs.push(HangCommand::Hang {
                    id,
                    entity,
                    source,
                    attach,
                    lasts,
                });
                id.get()
            }
            EffectCommand::KIND_RELEASE => {
                let Some(id) = NonZeroU64::new(command.id) else {
                    return 0;
                };
                let at_once = command.flags & EffectCommand::FLAG_AT_ONCE != 0;
                self.hangs.push(HangCommand::Release {
                    id,
                    fade: (!at_once).then_some(command.fade_seconds),
                });
                1
            }
            EffectCommand::KIND_OVERRIDE => {
                let Some(bank) = (unsafe { command.name.text() }) else {
                    return 0;
                };
                let bytes = unsafe { command.bytes.read() }.map(<[u8]>::to_vec);
                self.overrides.push((bank.to_owned(), command.no, bytes));
                1
            }
            _ => 0,
        }
    }

    /// # Safety
    /// As [`RawBytes::read`].
    unsafe fn name(name: &RawBytes) -> Option<EffectName> {
        unsafe { name.text() }?.parse().ok()
    }

    /// Queues `bytes` for the editor bank under `name`.
    pub fn provide(&self, name: EffectName, bytes: Vec<u8>) {
        self.files.push((name, bytes));
    }

    /// The next effect file waiting for the editor bank.
    pub fn take_file(&self) -> Option<(EffectName, Vec<u8>)> {
        self.files.pop()
    }

    pub fn has_files(&self) -> bool {
        !self.files.is_empty()
    }

    /// The next in-place overwrite waiting for the editor bank.
    pub fn take_patch(&self) -> Option<(EffectName, i32, Vec<u8>)> {
        self.patches.pop()
    }

    /// The next file waiting to play in place of a bank's effect, or to be taken out again.
    pub fn take_override(&self) -> Option<(String, i32, Option<Vec<u8>>)> {
        self.overrides.pop()
    }

    /// The next change to the hung effects, in the order they were queued.
    pub fn take_hang(&self) -> Option<HangCommand> {
        self.hangs.pop()
    }

    /// Replaces the numbers the names play under in the editor bank.
    pub fn publish_numbers(&self, by_name: BTreeMap<EffectName, i32>) {
        let mut by_seq_id = BTreeMap::new();
        for (name, no) in &by_name {
            if let Some(id) = name.seq_id() {
                by_seq_id.entry(id).or_insert(*no);
            }
        }
        self.numbers
            .store(Some(Arc::new(EffectNumbers { by_name, by_seq_id })));
    }

    /// The number `<mod>:<name>` plays under in the editor bank, once its file is in.
    pub fn number(&self, name: &str) -> Option<i32> {
        self.numbers
            .load()
            .as_ref()
            .and_then(|numbers| numbers.by_name.get(name).copied())
    }

    /// The number the name with seq id `id` plays under in the editor bank, once its file is in.
    pub fn number_by_seq_id(&self, id: u32) -> Option<i32> {
        self.numbers
            .load()
            .as_ref()
            .and_then(|numbers| numbers.by_seq_id.get(&id).copied())
    }
}

/// C view of [`EffectState`].
#[repr(C)]
#[derive(Abi)]
pub struct EffectsApi {
    pub size: u32,
    /// The number `<mod>:<name>` plays under in the editor bank, or -1 while its file is not in.
    pub number: extern "C" fn(name: *const u8, name_len: usize) -> i32,
    /// Queues a change to the effects. Returns the id a hung effect is taken off by, else 1 when
    /// queued and 0 when the command names nothing.
    pub command: extern "C" fn(command: *const EffectCommand) -> u64,
}

impl EffectsApi {
    pub(super) const TABLE: Self = Self {
        size: size_of::<Self>() as u32,
        number: number_impl,
        command: command_impl,
    };

    /// The number `<mod>:<name>` plays under in the editor bank, once its file is in.
    pub fn number(&self, name: &str) -> Option<i32> {
        let no = (self.number)(name.as_ptr(), name.len());
        (no >= 0).then_some(no)
    }

    /// Queues `command` with the host; it takes it on its next tick for that kind of change.
    pub fn command(&self, command: &EffectCommand) -> u64 {
        (self.command)(command)
    }

    /// Queues `bytes` for the editor bank under `<mod>:<name>`; they go in at the next safe point.
    pub fn provide(&self, name: &str, bytes: &[u8]) {
        self.command(&EffectCommand {
            kind: EffectCommand::KIND_PROVIDE,
            name: RawBytes::of(name.as_bytes()),
            bytes: RawBytes::of(bytes),
            ..EffectCommand::EMPTY
        });
    }

    /// Queues `bytes` to overwrite effect `no` of `<mod>:<name>` in place at the next safe point.
    /// The host takes them only while `no` is still the name's number and the bytes keep the
    /// file's layout.
    pub fn patch(&self, name: &str, no: i32, bytes: &[u8]) {
        self.command(&EffectCommand {
            kind: EffectCommand::KIND_PATCH,
            name: RawBytes::of(name.as_bytes()),
            no,
            bytes: RawBytes::of(bytes),
            ..EffectCommand::EMPTY
        });
    }

    /// Hangs an effect on an entity; returns its id, or 0 when the request names no effect.
    pub fn hang(&self, request: HangRequest) -> u64 {
        self.command(&EffectCommand {
            kind: EffectCommand::KIND_HANG,
            hang: request,
            ..EffectCommand::EMPTY
        })
    }

    /// Takes hung effect `id` off, fading over `fade` seconds, or at once with `None`.
    pub fn release(&self, id: u64, fade: Option<f32>) {
        self.command(&EffectCommand {
            kind: EffectCommand::KIND_RELEASE,
            id,
            fade_seconds: fade.unwrap_or(0.0),
            flags: if fade.is_none() {
                EffectCommand::FLAG_AT_ONCE
            } else {
                0
            },
            ..EffectCommand::EMPTY
        });
    }

    /// Queues `bytes` to play in place of effect `no` of the bank named `bank` from the next
    /// safe point on; `None` takes the file out again.
    pub fn set_override(&self, bank: &str, no: i32, bytes: Option<&[u8]>) {
        self.command(&EffectCommand {
            kind: EffectCommand::KIND_OVERRIDE,
            name: RawBytes::of(bank.as_bytes()),
            no,
            bytes: bytes.map_or(RawBytes::NONE, RawBytes::of),
            ..EffectCommand::EMPTY
        });
    }
}

extern "C" fn number_impl(name: *const u8, name_len: usize) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(name) = (unsafe { arg(name, name_len) }) else {
            return -1;
        };
        shared_state().effects.number(name).unwrap_or(-1)
    }))
    .unwrap_or(-1)
}

extern "C" fn command_impl(command: *const EffectCommand) -> u64 {
    catch_unwind(AssertUnwindSafe(|| {
        if command.is_null() || !command.is_aligned() {
            return 0;
        }
        let reported = unsafe { read_unaligned(command.cast::<u32>()) } as usize;
        if reported < size_of::<EffectCommand>() {
            return 0;
        }
        let command = unsafe { &*command };
        unsafe { shared_state().effects.submit(command) }
    }))
    .unwrap_or(0)
}
