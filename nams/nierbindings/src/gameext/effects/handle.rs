use crate::bindings::Effect::EffectContainerId;

use super::EffectError;
use super::bank::Bank;

/// One effect of a bank, by its number there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EffectRef<B> {
    bank: B,
    no: i32,
}

impl<B: Bank> EffectRef<B> {
    /// Effect `no` of `bank`; nothing is checked until it is read or played.
    pub const fn new(bank: B, no: i32) -> Self {
        Self { bank, no }
    }

    /// The bank the effect is in.
    pub const fn bank(&self) -> &B {
        &self.bank
    }

    /// The effect's number in its bank.
    pub const fn no(&self) -> i32 {
        self.no
    }
}

/// Where the bytes of an effect file come from.
pub trait Readable {
    fn read(&self) -> Result<Vec<u8>, EffectError>;
}

/// An effect that can be played: the bank it is in and its number there.
pub trait Playable {
    /// The bank and the number, or `None` while the effect cannot be played yet.
    fn locate(&self) -> Option<(EffectContainerId, i32)>;
}

impl<B: Bank> Readable for EffectRef<B> {
    /// Reads the file from the bank's archive without touching the engine.
    fn read(&self) -> Result<Vec<u8>, EffectError> {
        self.bank.read_est(self.no)
    }
}

impl<B: Bank> Playable for EffectRef<B> {
    fn locate(&self) -> Option<(EffectContainerId, i32)> {
        Some((self.bank.container(), self.no))
    }
}

impl Readable for [u8] {
    fn read(&self) -> Result<Vec<u8>, EffectError> {
        Ok(self.to_vec())
    }
}

impl Readable for Vec<u8> {
    fn read(&self) -> Result<Vec<u8>, EffectError> {
        Ok(self.clone())
    }
}
