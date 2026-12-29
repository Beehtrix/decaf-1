//! What a member's code has on the operand stack, as far as it decides whether an
//! instruction can throw (`annotation_values.rs`): one pass over the code, in order,
//! with a [`Slot`] for each stack slot.
use std::collections::BTreeMap;

/// What is known of one stack slot. A `long` or `double` takes two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    /// Not `null`.
    Object,
    /// The array made at `made`, with `length` elements.
    Array {
        made: usize,
        length: i32,
    },
    Int(i32),
    Other,
}

/// The longest array an initializer is taken to make without running out of memory.
const MAX_ARRAY: i32 = i16::MAX as i32;

#[derive(Default)]
pub(super) struct MemberStack {
    slots: Vec<Slot>,
    /// Whether the instruction before runs on into the next.
    live: bool,
    /// Whether a branch was passed.
    branched: bool,
    /// The stack each instruction starts with, those a branch names included.
    starts: BTreeMap<usize, Vec<Slot>>,
}

impl MemberStack {
    pub(super) fn new() -> Self {
        Self {
            live: true,
            ..Self::default()
        }
    }

    /// Starts the instruction at `pc`. `None` when nothing seen before runs on to it.
    pub(super) fn start(&mut self, pc: usize) -> Option<()> {
        if self.live {
            self.join(pc)?;
        }
        self.slots.clone_from(self.starts.get(&pc)?);
        self.live = true;
        Some(())
    }

    /// Whether every run of the member passes here.
    pub(super) fn always_runs(&self) -> bool {
        !self.branched
    }

    fn join(&mut self, pc: usize) -> Option<()> {
        let Some(known) = self.starts.get_mut(&pc) else {
            self.starts.insert(pc, self.slots.clone());
            return Some(());
        };
        if known.len() != self.slots.len() {
            return None;
        }
        for (known, slot) in known.iter_mut().zip(&self.slots) {
            if known != slot {
                *known = Slot::Other;
            }
        }
        Some(())
    }

    /// A branch from `pc` to `target`. A loop must come back with what it began with.
    fn branch(&mut self, pc: usize, target: i64) -> Option<()> {
        self.branched = true;
        let target = usize::try_from(target).ok()?;
        if target > pc {
            return self.join(target);
        }
        let known = self.starts.get(&target)?;
        (known.len() == self.slots.len()
            && known
                .iter()
                .zip(&self.slots)
                .all(|(known, slot)| known == slot || *known == Slot::Other))
        .then_some(())
    }

    pub(super) fn push(&mut self, slot: Slot) {
        self.slots.push(slot);
    }

    pub(super) fn pop(&mut self) -> Option<Slot> {
        self.slots.pop()
    }

    fn take(&mut self, slots: usize) -> Option<()> {
        self.slots.truncate(self.slots.len().checked_sub(slots)?);
        Some(())
    }

    /// Pops a value of the type `descriptor`.
    pub(super) fn take_type(&mut self, descriptor: &str) -> Option<()> {
        self.take(width(descriptor))
    }

    /// Pops the arguments of a call.
    pub(super) fn take_arguments(&mut self, descriptor: &str) -> Option<()> {
        self.take(
            super::descriptor_arguments(descriptor)
                .iter()
                .map(|argument| width(argument))
                .sum(),
        )
    }

    /// Pushes a value of the type `descriptor`, of which nothing else is known.
    pub(super) fn push_type(&mut self, descriptor: &str) {
        self.others(width(descriptor));
    }

    fn others(&mut self, slots: usize) {
        self.slots.extend(std::iter::repeat_n(Slot::Other, slots));
    }

    /// `newarray` and `anewarray` of a length that is known.
    pub(super) fn make_array(&mut self, pc: usize) -> Option<()> {
        let Slot::Int(length @ 0..=MAX_ARRAY) = self.pop()? else {
            return None;
        };
        self.push(Slot::Array { made: pc, length });
        Some(())
    }

    /// Copies the top `count` slots below the `below` slots under them.
    fn duplicate(&mut self, count: usize, below: usize) -> Option<()> {
        let from = self.slots.len().checked_sub(count)?;
        let copies = self.slots[from..].to_vec();
        let at = from.checked_sub(below)?;
        self.slots.splice(at..at, copies);
        Some(())
    }

    /// An element an array initializer stores: into the array it just made, which stays
    /// on the stack, at an index inside it.
    fn store_element(&mut self, value: usize) -> Option<()> {
        self.take(value)?;
        let Slot::Int(index) = self.pop()? else {
            return None;
        };
        let array = self.pop()?;
        let Slot::Array { length, .. } = array else {
            return None;
        };
        ((0..length).contains(&index) && self.slots.last() == Some(&array)).then_some(())
    }

    /// Runs an instruction that names no constant. `None` for one that can throw, or
    /// that is not followed here. `this` is whether local 0 is the object itself.
    pub(super) fn run(&mut self, code: &[u8], pc: usize, this: bool) -> Option<()> {
        let byte = |at: usize| code.get(pc + at).copied();
        let short = |at: usize| Some(i16::from_be_bytes([byte(at)?, byte(at + 1)?]));
        let word = |at: usize| {
            Some(i64::from(i32::from_be_bytes([
                byte(at)?,
                byte(at + 1)?,
                byte(at + 2)?,
                byte(at + 3)?,
            ])))
        };
        let here = i64::try_from(pc).ok()?;
        let opcode = byte(0)?;
        match opcode {
            0x00 | 0x84 => {}
            0x02..=0x08 => self.push(Slot::Int(i32::from(opcode) - 3)),
            0x10 => self.push(Slot::Int(i32::from(byte(1)?.cast_signed()))),
            0x11 => self.push(Slot::Int(short(1)?.into())),
            0x2a if this => self.push(Slot::Object),
            0x19 if this && byte(1)? == 0 => self.push(Slot::Object),
            // `null`, floats and the loads of one slot; then those of two.
            0x01 | 0x0b..=0x0d | 0x15 | 0x17 | 0x19 | 0x1a..=0x1d | 0x22..=0x25 | 0x2a..=0x2d => {
                self.others(1);
            }
            0x09 | 0x0a | 0x0e | 0x0f | 0x16 | 0x18 | 0x1e..=0x21 | 0x26..=0x29 => self.others(2),
            // The stores.
            0x36 | 0x38 | 0x3a | 0x3b..=0x3e | 0x43..=0x46 | 0x4b..=0x4e => self.take(1)?,
            0x37 | 0x39 | 0x3f..=0x42 | 0x47..=0x4a => self.take(2)?,
            0x50 | 0x52 => self.store_element(2)?,
            0x4f..=0x56 => self.store_element(1)?,
            0x57 => self.take(1)?,
            0x58 => self.take(2)?,
            0x59..=0x5b => self.duplicate(1, usize::from(opcode - 0x59))?,
            0x5c..=0x5e => self.duplicate(2, usize::from(opcode - 0x5c))?,
            0x5f => {
                let (top, under) = (self.pop()?, self.pop()?);
                self.push(top);
                self.push(under);
            }
            // `+`, `-` and `*`, then `/` of floats and doubles.
            0x60..=0x6b | 0x6e | 0x6f => {
                let slots = if opcode % 2 == 0 { 1 } else { 2 };
                self.take(2 * slots)?;
                self.others(slots);
            }
            // Negations, shifts, and the operations on bits.
            0x74..=0x83 => {
                let slots = if opcode % 2 == 0 { 1 } else { 2 };
                self.take(match opcode {
                    0x74..=0x77 => slots,
                    0x78..=0x7d => slots + 1,
                    _ => 2 * slots,
                })?;
                self.others(slots);
            }
            0x85..=0x98 => {
                let (from, to) = match opcode {
                    0x85 | 0x87 | 0x8c | 0x8d => (1, 2),
                    0x88 | 0x89 | 0x8e | 0x90 => (2, 1),
                    0x8a | 0x8f => (2, 2),
                    0x95 | 0x96 => (2, 1),
                    0x94 | 0x97 | 0x98 => (4, 1),
                    _ => (1, 1),
                };
                self.take(from)?;
                self.others(to);
            }
            0x99..=0x9e | 0xc6 | 0xc7 => {
                self.take(1)?;
                self.branch(pc, here + i64::from(short(1)?))?;
            }
            0x9f..=0xa6 => {
                self.take(2)?;
                self.branch(pc, here + i64::from(short(1)?))?;
            }
            0xa7 => {
                self.branch(pc, here + i64::from(short(1)?))?;
                self.live = false;
            }
            0xc8 => {
                self.branch(pc, here + word(1)?)?;
                self.live = false;
            }
            0xaa | 0xab => {
                self.take(1)?;
                // The operands start at a multiple of four.
                let table = 4 - pc % 4;
                self.branch(pc, here + word(table)?)?;
                let first = word(table + 4)?;
                let (at, step, count) = if opcode == 0xaa {
                    (table + 12, 4, word(table + 8)? - first + 1)
                } else {
                    (table + 12, 8, first)
                };
                for case in 0..usize::try_from(count).ok()? {
                    self.branch(pc, here + word(at + case * step)?)?;
                }
                self.live = false;
            }
            // The returns.
            0xac..=0xb1 => self.live = false,
            _ => return None,
        }
        Some(())
    }
}

/// The stack slots a value of the type `descriptor` takes.
fn width(descriptor: &str) -> usize {
    match descriptor {
        "J" | "D" => 2,
        "V" => 0,
        _ => 1,
    }
}
