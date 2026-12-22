//! Bone expressions: the `.exp` file of a model.
//!
//! An object's archive can carry 1 `.exp` file. When the animation manager is initialised it takes
//! the first one from the object's own archive, unless its version word is 0, and keeps a pointer
//! into it. On each tick that poses the bones, after the clips have posed them and before the bone
//! constraints run, the manager runs the expressions in file order while its update flags allow
//! it; initialisation allows it. An expression writes 1 channel of 1 bone, translation, rotation in
//! degrees or scale, from a formula over constants, the channels of other bones and curves.

use crate::bindings::Animation::{
    AnimationManager, AnimationManagerUpdateFlags, ExpChannel, ExpOperator, ExpTokenType,
};
use crate::gameext::bytes::{Reader, Writer};

const EXP_MAGIC: &[u8; 4] = b"exp\0";
const EXP_VERSION: u32 = 0x2011_0714;
const EXP_HEADER_SIZE: usize = 24;
const EXP_RECORD_SIZE: usize = 12;
const EXP_WORD_SIZE: usize = 8;
const EXP_MAX_ARGS: u8 = 8;
const EXP_MAX_DEPTH: u32 = 64;

/// One 8-byte word of an expression, as stored. A curve call takes 2 words; the second is kept as
/// stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpWord {
    pub kind: ExpTokenType,
    /// The channel of a bone read, or the argument count of a function call.
    pub arg: u8,
    /// The part number of a bone read, the operator, the function or the curve.
    pub value: i16,
    /// A constant's value as raw bits.
    pub bits: u32,
}

impl ExpWord {
    /// The word that ends an expression.
    pub const END: Self = Self {
        kind: ExpTokenType::End,
        arg: 0,
        value: 0,
        bits: 0,
    };

    /// Reads `channel` of bone `part_no`; -1 reads the model's own transform.
    pub fn bone(part_no: i16, channel: ExpChannel) -> Self {
        Self {
            kind: ExpTokenType::BoneChannel,
            arg: channel.to_repr(),
            value: part_no,
            bits: 0,
        }
    }

    /// A constant word holding `value`.
    pub fn constant(value: f32) -> Self {
        Self {
            kind: ExpTokenType::Constant,
            arg: 0,
            value: 0,
            bits: value.to_bits(),
        }
    }

    /// Joins the value so far with the next one. Operators apply strictly left to right.
    pub fn operator(operator: ExpOperator) -> Self {
        Self {
            kind: ExpTokenType::Operator,
            arg: 0,
            value: operator.to_repr() as i16,
            bits: 0,
        }
    }
}

/// One expression of an `.exp` file, as stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpRecord {
    /// The bone written; -1 writes the model's own transform.
    pub part_no: i16,
    pub channel: ExpChannel,
    pub pad: u8,
    /// 2 in every shipped record, read by nothing.
    pub word_0x4: u32,
    /// The expression, up to and including the word it ends at.
    pub words: Vec<ExpWord>,
}

impl ExpRecord {
    /// `channel` of bone `part_no` takes `source_channel` of bone `source_part_no`: the form every
    /// shipped record has.
    pub fn copy_channel(
        part_no: i16,
        channel: ExpChannel,
        source_part_no: i16,
        source_channel: ExpChannel,
    ) -> Self {
        Self {
            part_no,
            channel,
            pad: 0,
            word_0x4: 2,
            words: vec![ExpWord::bone(source_part_no, source_channel), ExpWord::END],
        }
    }
}

/// An `.exp` file: the expressions, run in this order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpFile {
    pub version: u32,
    /// The header word after the curve table offset: 0 in every shipped file, read by nothing.
    pub word_0x14: u32,
    pub records: Vec<ExpRecord>,
    /// The curve table as stored, from its start to the end of the file. Every entry counts the
    /// offset of its keys from itself, so the table moves as 1 block.
    pub curve_table: Vec<u8>,
}

impl Default for ExpFile {
    fn default() -> Self {
        Self {
            version: EXP_VERSION,
            word_0x14: 0,
            records: Vec::new(),
            curve_table: Vec::new(),
        }
    }
}

impl ExpFile {
    /// `None` also when an expression runs past the bytes or never ends.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let r = Reader::new(bytes);
        if r.bytes_at(0, 4)? != EXP_MAGIC {
            return None;
        }
        let records_at = r.u32_at(8)? as usize;
        let count = r.u32_at(12)? as usize;
        let curves_at = r.u32_at(16)? as usize;
        if !r.fits(records_at, count, EXP_RECORD_SIZE) {
            return None;
        }
        let records = (0..count)
            .map(|i| {
                let at = records_at + i * EXP_RECORD_SIZE;
                let start = at.checked_add(r.u32_at(at + 8)? as usize)?;
                let end = expression_end(&r, start, 0)?.checked_add(EXP_WORD_SIZE)?;
                if end > bytes.len() {
                    return None;
                }
                Some(ExpRecord {
                    part_no: r.i16_at(at)?,
                    channel: unsafe { ExpChannel::new_unchecked(r.u8_at(at + 2)?) },
                    pad: r.u8_at(at + 3)?,
                    word_0x4: r.u32_at(at + 4)?,
                    words: (start..end)
                        .step_by(EXP_WORD_SIZE)
                        .map(|p| exp_word(&r, p))
                        .collect::<Option<_>>()?,
                })
            })
            .collect::<Option<_>>()?;
        Some(Self {
            version: r.u32_at(4)?,
            word_0x14: r.u32_at(20)?,
            records,
            curve_table: bytes.get(curves_at..)?.to_vec(),
        })
    }

    /// The file, laid out like the shipped ones: the records, their expressions in record order,
    /// then the curve table.
    pub fn to_bytes(&self) -> Vec<u8> {
        let count = self.records.len();
        let words_at = EXP_HEADER_SIZE + count * EXP_RECORD_SIZE;
        let curves_at = words_at
            + self
                .records
                .iter()
                .map(|record| record.words.len() * EXP_WORD_SIZE)
                .sum::<usize>();
        let mut w = Writer::new();
        w.bytes(EXP_MAGIC)
            .u32(self.version)
            .u32(EXP_HEADER_SIZE as u32)
            .u32(u32::try_from(count).expect("too many exp records"))
            .u32(u32::try_from(curves_at).expect("exp file over 4 GiB"))
            .u32(self.word_0x14);
        let mut at = words_at;
        for (i, record) in self.records.iter().enumerate() {
            let record_at = EXP_HEADER_SIZE + i * EXP_RECORD_SIZE;
            w.i16(record.part_no)
                .u8(record.channel.to_repr())
                .u8(record.pad)
                .u32(record.word_0x4)
                .u32((at - record_at) as u32);
            at += record.words.len() * EXP_WORD_SIZE;
        }
        for word in self.records.iter().flat_map(|record| &record.words) {
            w.u8(word.kind.to_repr())
                .u8(word.arg)
                .i16(word.value)
                .u32(word.bits);
        }
        w.bytes(&self.curve_table);
        w.finish()
    }
}

fn exp_word(r: &Reader, at: usize) -> Option<ExpWord> {
    Some(ExpWord {
        kind: word_kind(r, at)?,
        arg: r.u8_at(at + 1)?,
        value: r.i16_at(at + 2)?,
        bits: r.u32_at(at + 4)?,
    })
}

fn word_kind(r: &Reader, at: usize) -> Option<ExpTokenType> {
    Some(unsafe { ExpTokenType::new_unchecked(r.u8_at(at)?) })
}

/// Where the expression at `at` stops: the position of the end or close word it stops at.
fn expression_end(r: &Reader, at: usize, depth: u32) -> Option<usize> {
    if depth > EXP_MAX_DEPTH {
        return None;
    }
    let mut at = operand_end(r, at, depth)?;
    loop {
        let kind = word_kind(r, at)?;
        if kind == ExpTokenType::End || kind == ExpTokenType::CloseParen {
            return Some(at);
        }
        let start = at;
        if kind == ExpTokenType::Operator {
            at += EXP_WORD_SIZE;
        }
        at = operand_end(r, at, depth)?;
        // Neither an operator nor a value: the evaluator would stay on this word for ever.
        if at == start {
            return None;
        }
    }
}

/// Where the value at `at` ends. A word that is no value ends it where it starts.
fn operand_end(r: &Reader, at: usize, depth: u32) -> Option<usize> {
    match word_kind(r, at)? {
        ExpTokenType::OpenParen => {
            Some(expression_end(r, at + EXP_WORD_SIZE, depth + 1)? + EXP_WORD_SIZE)
        }
        ExpTokenType::BoneChannel | ExpTokenType::Constant => Some(at + EXP_WORD_SIZE),
        ExpTokenType::Function => {
            let args = r.u8_at(at + 1)?;
            if !(1..=EXP_MAX_ARGS).contains(&args) {
                return Some(at);
            }
            // Each argument is 1 word, its expression and the word it ends at; 1 word follows.
            let mut next = at + EXP_WORD_SIZE;
            for _ in 0..args {
                next = expression_end(r, next + EXP_WORD_SIZE, depth + 1)? + EXP_WORD_SIZE;
            }
            Some(next + EXP_WORD_SIZE)
        }
        ExpTokenType::Curve => {
            Some(expression_end(r, at + 2 * EXP_WORD_SIZE, depth + 1)? + 2 * EXP_WORD_SIZE)
        }
        _ => Some(at),
    }
}

impl AnimationManager {
    /// Whether this manager runs its bone expressions on the ticks it poses the bones.
    pub fn exp_enabled(&self) -> bool {
        self.update_flags
            .contains(AnimationManagerUpdateFlags::ApplyExp)
    }

    /// Lets this manager run its bone expressions, or stops it; the bones keep what they were
    /// last given until something else writes them.
    pub fn set_exp_enabled(&mut self, enabled: bool) {
        self.update_flags
            .set_flag(AnimationManagerUpdateFlags::ApplyExp, enabled);
    }
}
