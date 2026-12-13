use std::borrow::Borrow;
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::str::FromStr;
use std::sync::Arc;

use crate::bindings::Effect::EffectContainerId;
use crate::gameext::custom_behavior::zero_is_none;
use crate::gameext::scenestate::crc32_ci;
use crate::shared_state::registry;

use super::bank::{Bank, GlobalBank};
use super::{EffectError, Playable};

/// The name of one of NAMS's own effects: the mod it comes from and its name there, written
/// `<mod>:<name>`. It plays from the editor bank once a file was provided under it, by a mod's
/// `effects/<name>.est` or by [`Self::provide`]. Cloning it only counts a reference.
#[derive(Clone)]
pub struct EffectName {
    /// `<mod>:<name>`.
    full: Arc<str>,
    /// Where the `:` is.
    colon: usize,
}

impl EffectName {
    /// `None` when either part is empty or holds a `:`.
    pub fn new(mod_name: &str, name: &str) -> Option<Self> {
        let valid = |part: &str| !part.is_empty() && !part.contains(':');
        (valid(mod_name) && valid(name)).then(|| Self {
            full: format!("{mod_name}:{name}").into(),
            colon: mod_name.len(),
        })
    }

    /// The part before the `:`, the mod the effect comes from.
    pub fn mod_name(&self) -> &str {
        &self.full[..self.colon]
    }

    /// The part after the `:`, the effect's name inside its mod.
    pub fn name(&self) -> &str {
        &self.full[self.colon + 1..]
    }

    /// `<mod>:<name>`.
    pub fn as_str(&self) -> &str {
        &self.full
    }

    /// The id a seq file names this effect by, as `EffDataId` with `EffDataType` 4: the
    /// case-insensitive crc32 of `<mod>:<name>`. `None` for a name of 128 bytes or more, which
    /// the hash does not cover.
    pub fn seq_id(&self) -> Option<u32> {
        (self.full.len() < 0x80).then(|| crc32_ci(&self.full))
    }

    /// The effect provided under this name.
    pub fn handle(&self) -> ModEffectHandle {
        ModEffectHandle {
            name: self.clone(),
            earlier_no: NO_EARLIER,
        }
    }

    /// Puts `bytes` into the editor bank under this name at the next safe point. Given again, the
    /// name gets the new file under a new number; effects already playing keep the old one, and
    /// the returned handle plays only the new one.
    pub fn provide(&self, bytes: impl AsRef<[u8]>) -> ModEffectHandle {
        let earlier_no = registry()
            .effects
            .number(self.as_str())
            .unwrap_or(NO_EARLIER);
        registry().effects.provide(self.as_str(), bytes.as_ref());
        ModEffectHandle {
            name: self.clone(),
            earlier_no,
        }
    }
}

impl PartialEq for EffectName {
    fn eq(&self, other: &Self) -> bool {
        self.full == other.full
    }
}

impl Eq for EffectName {}

impl PartialOrd for EffectName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for EffectName {
    fn cmp(&self, other: &Self) -> Ordering {
        self.full.cmp(&other.full)
    }
}

impl Hash for EffectName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.full.hash(state);
    }
}

/// Lets maps keyed by names be looked up with `<mod>:<name>`.
impl Borrow<str> for EffectName {
    fn borrow(&self) -> &str {
        &self.full
    }
}

impl FromStr for EffectName {
    type Err = EffectError;

    /// Reads `<mod>:<name>`.
    fn from_str(full: &str) -> Result<Self, EffectError> {
        full.split_once(':')
            .and_then(|(mod_name, name)| Self::new(mod_name, name))
            .ok_or_else(|| EffectError::InvalidName {
                name: full.to_owned(),
            })
    }
}

impl fmt::Display for EffectName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.full)
    }
}

impl fmt::Debug for EffectName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.full, f)
    }
}

/// One of NAMS's own effects, by its name. Two handles are equal when their names are.
#[derive(Debug, Clone)]
pub struct ModEffectHandle {
    name: EffectName,
    /// The number the name played an earlier file under when this handle provided a new one, or
    /// [`NO_EARLIER`]. Until the new file is in, the bank still plays the earlier one under the
    /// name. A plain number, so the name's pointer stays the only place `None` can go.
    earlier_no: i32,
}

/// No earlier file; the editor bank's numbers start at 0.
const NO_EARLIER: i32 = -1;

const _: () = assert!(zero_is_none::<EffectName>());
const _: () = assert!(zero_is_none::<ModEffectHandle>());

impl ModEffectHandle {
    /// The name the handle plays the effect under.
    pub fn name(&self) -> &EffectName {
        &self.name
    }

    pub(super) fn earlier_no(&self) -> i32 {
        self.earlier_no
    }

    /// Overwrites the file this handle plays with `bytes` at the next safe point, in place:
    /// effects already playing it read the new values from then on, and nothing starts again.
    /// The host takes the bytes only while the file is still the name's and they keep its
    /// records and slots where they are. False when the file is not in the editor bank yet.
    pub fn patch(&self, bytes: impl AsRef<[u8]>) -> bool {
        let Some((_, no)) = self.locate() else {
            return false;
        };
        registry().effects.patch(self.name.as_str(), no, bytes.as_ref());
        true
    }

    /// A handle another image made, rebuilt from its parts.
    pub(super) fn with_earlier(name: EffectName, earlier_no: i32) -> Self {
        Self { name, earlier_no }
    }
}

impl PartialEq for ModEffectHandle {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for ModEffectHandle {}

impl Hash for ModEffectHandle {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl Playable for ModEffectHandle {
    /// The editor bank and the number, once the file under the name is in.
    fn locate(&self) -> Option<(EffectContainerId, i32)> {
        let no = registry()
            .effects
            .number(self.name.as_str())
            .filter(|no| *no != self.earlier_no)?;
        Some((GlobalBank::Edit.container(), no))
    }
}
