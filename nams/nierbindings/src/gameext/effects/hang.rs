use std::fmt;
use std::mem::ManuallyDrop;
use std::num::NonZeroU64;

use crate::abi::Abi;
use crate::bindings::Effect::{EffectContainerId, EffectContainerKind};
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::cVec4;
use crate::bindings::cModel::Entity::EntityHandle;
use crate::gameext::custom_behavior::zero_is_none;
use crate::shared_state::registry;

use super::bank::{Bank, container_of};
use super::{EffectName, EffectRef, ModEffectHandle, Playable};

/// Where a hung effect sits on its entity, how big it plays and what tints it.
#[derive(Debug, Clone, Copy)]
pub struct Attach {
    offset: cVec3,
    scale: f32,
    color: Option<cVec4>,
}

impl Attach {
    /// On the entity, at its own size and in its own colours.
    pub fn entity() -> Self {
        Self {
            offset: cVec3::new(0.0, 0.0, 0.0),
            scale: 1.0,
            color: None,
        }
    }

    /// Tinted with `color` while it runs.
    pub fn color(mut self, color: cVec4) -> Self {
        self.color = Some(color);
        self
    }

    /// The colour set with [`Self::color`], `None` while the effect keeps its own colours.
    pub fn tint(&self) -> Option<cVec4> {
        self.color
    }

    /// Moved up by `height` metres.
    pub fn lifted(mut self, height: f32) -> Self {
        self.offset.y += height;
        self
    }

    /// Moved by `by` metres in the space each record follows.
    pub fn shifted(mut self, by: cVec3) -> Self {
        self.offset.x += by.x;
        self.offset.y += by.y;
        self.offset.z += by.z;
        self
    }

    /// `scale` times its size.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// The offset from the entity that [`Self::lifted`] and [`Self::shifted`] added up, zero for [`Self::entity`].
    pub fn offset(&self) -> cVec3 {
        self.offset
    }

    /// The size factor set with [`Self::scale`], 1.0 for [`Self::entity`].
    pub fn size(&self) -> f32 {
        self.scale
    }
}

/// An effect the host can hang on an entity: one of a bank, or one of NAMS's own.
pub trait Hangable {
    fn source(&self) -> HungSource;
}

impl<B: Bank> Hangable for EffectRef<B> {
    fn source(&self) -> HungSource {
        let container = self.bank().container();
        HungSource::Bank {
            kind: container.kind,
            id: container.id,
            no: self.no(),
        }
    }
}

impl Hangable for ModEffectHandle {
    fn source(&self) -> HungSource {
        HungSource::Mod(self.clone())
    }
}

/// What a hung effect plays.
#[derive(Debug, Clone)]
pub enum HungSource {
    Bank {
        kind: EffectContainerKind,
        id: i32,
        no: i32,
    },
    Mod(ModEffectHandle),
}

impl PartialEq for HungSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                HungSource::Bank { kind, id, no },
                HungSource::Bank {
                    kind: other_kind,
                    id: other_id,
                    no: other_no,
                },
            ) => kind == other_kind && id == other_id && no == other_no,
            (HungSource::Mod(effect), HungSource::Mod(other)) => effect == other,
            _ => false,
        }
    }
}

impl Playable for HungSource {
    fn locate(&self) -> Option<(EffectContainerId, i32)> {
        match self {
            HungSource::Bank { kind, id, no } => Some((container_of(*kind, *id), *no)),
            HungSource::Mod(effect) => effect.locate(),
        }
    }
}

impl fmt::Display for HungSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HungSource::Bank { kind, id, no } => write!(f, "{kind:?} {id} effect {no}"),
            HungSource::Mod(effect) => write!(f, "{}", effect.name()),
        }
    }
}

/// How long the host keeps an effect on its entity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lasts {
    /// Until its guard goes; started again whenever its file runs out.
    Hung,
    /// Until its file runs out.
    Once,
    /// Until its file runs out or `seconds` of the entity's scaled time have passed; then it
    /// fades out over `fade` seconds.
    For { seconds: f32, fade: f32 },
}

/// A request to hang an effect, as it crosses to the host.
#[repr(C)]
#[derive(Clone, Copy, Abi)]
pub struct HangRequest {
    pub size: u32,
    pub entity: EntityHandle,
    pub kind: EffectContainerKind,
    pub id: i32,
    pub no: i32,
    /// `<mod>:<name>` for one of NAMS's own effects; null for a bank's.
    pub name: *const u8,
    pub name_len: usize,
    pub earlier_no: i32,
    pub offset: [f32; 3],
    pub scale: f32,
    /// Read only when `flags & FLAG_COLORED != 0`.
    pub color: [f32; 4],
    pub flags: u32,
    pub lasts_kind: u32,
    pub lasts_seconds: f32,
    pub lasts_fade: f32,
}

impl HangRequest {
    pub const FLAG_COLORED: u32 = 1;
    pub const LASTS_HUNG: u32 = 0;
    pub const LASTS_ONCE: u32 = 1;
    pub const LASTS_FOR: u32 = 2;

    pub const EMPTY: Self = Self {
        size: std::mem::size_of::<Self>() as u32,
        entity: EntityHandle { handle: 0 },
        kind: EffectContainerKind::NONE,
        id: 0,
        no: 0,
        name: std::ptr::null(),
        name_len: 0,
        earlier_no: 0,
        offset: [0.0; 3],
        scale: 1.0,
        color: [0.0; 4],
        flags: 0,
        lasts_kind: Self::LASTS_HUNG,
        lasts_seconds: 0.0,
        lasts_fade: 0.0,
    };

    fn new(entity: EntityHandle, source: &HungSource, attach: Attach, lasts: Lasts) -> Self {
        let (lasts_kind, lasts_seconds, lasts_fade) = match lasts {
            Lasts::Hung => (Self::LASTS_HUNG, 0.0, 0.0),
            Lasts::Once => (Self::LASTS_ONCE, 0.0, 0.0),
            Lasts::For { seconds, fade } => (Self::LASTS_FOR, seconds, fade),
        };
        let mut request = Self {
            size: std::mem::size_of::<Self>() as u32,
            entity,
            kind: EffectContainerKind::NONE,
            id: 0,
            no: 0,
            name: std::ptr::null(),
            name_len: 0,
            earlier_no: 0,
            offset: [attach.offset.x, attach.offset.y, attach.offset.z],
            scale: attach.scale,
            color: attach.color.map_or([0.0; 4], |c| [c.x, c.y, c.z, c.w]),
            flags: if attach.color.is_some() {
                Self::FLAG_COLORED
            } else {
                0
            },
            lasts_kind,
            lasts_seconds,
            lasts_fade,
        };
        match source {
            HungSource::Bank { kind, id, no } => {
                request.kind = *kind;
                request.id = *id;
                request.no = *no;
            }
            HungSource::Mod(effect) => {
                let name = effect.name().as_str();
                request.name = name.as_ptr();
                request.name_len = name.len();
                request.earlier_no = effect.earlier_no();
            }
        }
        request
    }

    /// What the request plays, where and for how long; `None` when its name is not
    /// `<mod>:<name>` or the request header is invalid.
    ///
    /// # Safety
    ///
    /// `name` points at `name_len` bytes, or is null.
    pub unsafe fn take(&self) -> Option<(EntityHandle, HungSource, Attach, Lasts)> {
        if (self.size as usize) < std::mem::size_of::<Self>() {
            return None;
        }
        let lasts = match self.lasts_kind {
            Self::LASTS_HUNG => Lasts::Hung,
            Self::LASTS_ONCE => Lasts::Once,
            Self::LASTS_FOR => Lasts::For {
                seconds: self.lasts_seconds,
                fade: self.lasts_fade,
            },
            _ => return None,
        };
        let source = if self.name.is_null() {
            HungSource::Bank {
                kind: self.kind,
                id: self.id,
                no: self.no,
            }
        } else {
            if self.name_len > isize::MAX as usize {
                return None;
            }
            let bytes = unsafe { std::slice::from_raw_parts(self.name, self.name_len) };
            let name: EffectName = std::str::from_utf8(bytes).ok()?.parse().ok()?;
            HungSource::Mod(ModEffectHandle::with_earlier(name, self.earlier_no))
        };
        let [x, y, z] = self.offset;
        let [r, g, b, a] = self.color;
        let colored = self.flags & Self::FLAG_COLORED != 0;
        let attach = Attach {
            offset: cVec3::new(x, y, z),
            scale: self.scale,
            color: colored.then(|| cVec4::new(r, g, b, a)),
        };
        Some((self.entity, source, attach, lasts))
    }
}

/// An effect the host keeps on an entity: it starts again whenever its file runs out, fades
/// once the entity dies and ends once the entity is gone. The host plays it in its own scene
/// tick, so it can be hung from any thread. Dropping it takes the effect off at once;
/// [`fade_out`](Self::fade_out) lets it fade first.
#[must_use = "the effect is taken off again when this is dropped"]
#[derive(Debug)]
pub struct HungEffect {
    id: NonZeroU64,
}

const _: () = assert!(zero_is_none::<HungEffect>());

impl HungEffect {
    /// Fades the effect out over `seconds`; the host keeps it until the fade has run down.
    /// `fade_out(0.0)` takes it off with its records' own fade times.
    pub fn fade_out(self, seconds: f32) {
        let this = ManuallyDrop::new(self);
        registry().effects.release(this.id.get(), Some(seconds));
    }
}

impl Drop for HungEffect {
    fn drop(&mut self) {
        registry().effects.release(self.id.get(), None);
    }
}

/// An entity effects can be hung on.
pub trait HangOn {
    /// Hangs `effect` on this entity until the guard is dropped or faded out. Like the plays
    /// below, it only queues the request; the host starts the effect from its next scene tick.
    fn hang(&self, effect: &impl Hangable, attach: Attach) -> HungEffect;

    /// Plays `effect` once; the host keeps it until its file runs out.
    fn play_once(&self, effect: &impl Hangable, attach: Attach);

    /// Plays `effect` once for at most `seconds` of this entity's scaled time, so slow motion
    /// stretches it; then the host fades it out over `fade` seconds.
    fn play_for(&self, effect: &impl Hangable, attach: Attach, seconds: f32, fade: f32);
}

impl HangOn for EntityHandle {
    fn hang(&self, effect: &impl Hangable, attach: Attach) -> HungEffect {
        HungEffect {
            id: queue(*self, effect, attach, Lasts::Hung),
        }
    }

    fn play_once(&self, effect: &impl Hangable, attach: Attach) {
        queue(*self, effect, attach, Lasts::Once);
    }

    fn play_for(&self, effect: &impl Hangable, attach: Attach, seconds: f32, fade: f32) {
        queue(*self, effect, attach, Lasts::For { seconds, fade });
    }
}

/// Queues `effect` on `entity` with the host; the id it keeps the effect under.
fn queue(entity: EntityHandle, effect: &impl Hangable, attach: Attach, lasts: Lasts) -> NonZeroU64 {
    let source = effect.source();
    let request = HangRequest::new(entity, &source, attach, lasts);
    NonZeroU64::new(registry().effects.hang(request))
        .expect("the host reads every request an `EffectName` builds")
}
