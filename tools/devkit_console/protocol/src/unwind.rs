/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The calls that a stack has, found with the call frame information of DWARF
 * (chapter 6.4) in the ELF file: .debug_frame, or .eh_frame of the LSB.
 */

use std::collections::BTreeMap;

use crate::elf::Elf;

/// Of the machines in ELF files.
const ARM: usize = 40;
const RISCV: usize = 243;

/// The most registers of a machine that are followed. Others, such as those of
/// an FPU, have higher numbers.
const REGISTERS: usize = 32;

const DW_EH_PE_PCREL: u8 = 0x10;

/// By their DWARF numbers. `None` if it is not known.
pub type Registers = [Option<u32>; REGISTERS];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Machine {
    stack_pointer: usize,
    return_address: usize,
    /// What points to that of the caller, with the return address after it, in
    /// all functions that call others.
    frame_pointer: Option<usize>,
    names: &'static [(&'static str, usize)],
}

const ARM_NAMES: &[(&str, usize)] = &[
    ("R0", 0), ("R1", 1), ("R2", 2), ("R3", 3), ("R4", 4), ("R5", 5), ("R6", 6), ("R7", 7), ("R8", 8), ("R9", 9),
    ("R10", 10), ("R11", 11), ("R12", 12), ("SP", 13), ("LR", 14),
];
const RISCV_NAMES: &[(&str, usize)] = &[
    ("RA", 1), ("SP", 2), ("S0", 8), ("S1", 9), ("S2", 18), ("S3", 19), ("S4", 20), ("S5", 21), ("S6", 22),
    ("S7", 23), ("S8", 24), ("S9", 25), ("S10", 26), ("S11", 27),
];

impl Machine {
    pub fn of(elf: &Elf) -> Option<Self> {
        match elf.machine() {
            ARM => Some(Self { stack_pointer: 13, return_address: 14, frame_pointer: Some(7), names: ARM_NAMES }),
            RISCV => Some(Self { stack_pointer: 2, return_address: 1, frame_pointer: None, names: RISCV_NAMES }),
            _ => None,
        }
    }

    pub fn number(&self, name: &str) -> Option<usize> {
        self.names.iter().find(|(known, _)| *known == name).map(|(_, number)| *number)
    }

    pub fn stack_pointer(&self, state: &State) -> Option<u32> {
        state.registers[self.stack_pointer]
    }
}

/// What a program was doing, as it reported.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct State {
    pub pc: Option<u32>,
    pub registers: Registers,
    /// Words, by their addresses.
    pub stack: BTreeMap<u32, u32>,
}

/// Where a function is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Call {
    pub address: u32,
    /// Within the instruction that it is at. A return address is after that of
    /// the call, which may be the end of the function.
    pub inside: u32,
}

// The lowest bit of an address may only tell the kind of the code.
impl Call {
    fn at(pc: u32) -> Self {
        Self { address: pc & !1, inside: pc & !1 }
    }

    fn before(return_address: u32) -> Option<Self> {
        let address = return_address & !1;
        (address != 0).then(|| Self { address, inside: address - 1 })
    }
}

/// From the innermost on, which is where the PC is, or a caller of that if it is
/// not known. Leaves the state of the outermost one.
pub fn calls(elf: &Elf, machine: Machine, state: &mut State) -> Vec<Call> {
    /// Beyond that, it is a recursion that nobody reads to its end.
    const MOST: usize = 64;
    let entries = Entries::of(elf);
    let first = match state.pc {
        Some(pc) => Some(Call::at(pc)),
        None => step_by_frame_pointer(machine, state).and_then(Call::before).filter(|call| elf.has(call.inside)),
    };
    let mut calls: Vec<_> = first.into_iter().collect();
    while let Some(&Call { inside, .. }) = calls.last()
        && calls.len() < MOST
    {
        let caller = match entries.find(inside) {
            Some(entry) => step(&entry, inside, machine, state),
            // A jump to where no code is, or a function in assembly that may
            // not have called others.
            None if calls.len() == 1 && state.pc.is_some() => state.registers[machine.return_address].take(),
            None => None,
        };
        let Some(caller) = caller.and_then(Call::before) else { break };
        calls.push(caller);
    }
    calls
}

/// As `step`, without knowing where the program is.
fn step_by_frame_pointer(machine: Machine, state: &mut State) -> Option<u32> {
    let number = machine.frame_pointer?;
    let frame = state.registers[number]?;
    let mut registers = [None; REGISTERS];
    registers[number] = state.stack.get(&frame).copied();
    registers[machine.stack_pointer] = Some(frame.wrapping_add(8));
    state.registers = registers;
    state.stack.get(&frame.wrapping_add(4)).copied()
}

/// Goes on with the registers as they were in the caller. Returns the address
/// it goes on at.
fn step(entry: &Entry, address: u32, machine: Machine, state: &mut State) -> Option<u32> {
    let row = entry.row(address)?;
    let (register, offset) = row.cfa?;
    let frame = state.registers.get(register).copied()??.wrapping_add_signed(offset);
    // Stacks grow down, so that this also ends.
    if state.registers[machine.stack_pointer].is_none_or(|now| frame < now) {
        return None;
    }
    let mut registers = state.registers;
    for (number, rule) in row.rules.iter().enumerate() {
        registers[number] = match *rule {
            Rule::Same => state.registers[number],
            Rule::Unknown => None,
            Rule::At(offset) => state.stack.get(&frame.wrapping_add_signed(offset)).copied(),
            Rule::Is(offset) => Some(frame.wrapping_add_signed(offset)),
            Rule::In(other) => state.registers.get(other).copied().flatten(),
        };
    }
    registers[machine.stack_pointer] = Some(frame);
    // The call that the caller was in has changed it.
    let caller = registers[entry.common.return_address].take();
    state.registers = registers;
    caller
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rule {
    Same,
    Unknown,
    /// Saved at this offset from the frame.
    At(i32),
    /// The frame with this offset.
    Is(i32),
    In(usize),
}

/// How to find the caller's registers from an address on.
#[derive(Clone, Copy)]
struct Row {
    /// The frame is at an offset from a register.
    cfa: Option<(usize, i32)>,
    rules: [Rule; REGISTERS],
}

struct Common<'a> {
    code_factor: u32,
    data_factor: i32,
    return_address: usize,
    /// How addresses are written.
    encoding: u8,
    /// Whether entries have a part of their own for augmentations.
    has_data: bool,
    program: &'a [u8],
}

/// The information on one function.
struct Entry<'a> {
    common: Common<'a>,
    start: u32,
    program: &'a [u8],
}

impl Entry<'_> {
    fn row(&self, address: u32) -> Option<Row> {
        let empty = Row { cfa: None, rules: [Rule::Same; REGISTERS] };
        let first = self.run(self.common.program, empty, &empty, u32::MAX)?;
        self.run(self.program, first, &first, address)
    }

    /// `None` for what no compiler here makes, or if it is damaged.
    fn run(&self, program: &[u8], mut row: Row, first: &Row, address: u32) -> Option<Row> {
        let mut input = Reader { bytes: program, at: 0 };
        let mut location = self.start;
        let mut kept = Vec::new();
        let data = self.common.data_factor;
        let signed = |value: u32| (value as i32).wrapping_mul(data);
        while !input.is_empty() {
            let byte = input.byte()?;
            let low = usize::from(byte & 0x3f);
            let mut advance = None;
            let mut set = |number: usize, rule: Rule| {
                if let Some(old) = row.rules.get_mut(number) {
                    *old = rule;
                }
            };
            match byte >> 6 {
                1 => advance = Some(low as u32),
                2 => set(low, Rule::At(signed(input.unsigned()?))),
                3 => set(low, *first.rules.get(low).unwrap_or(&Rule::Same)),
                _ => match byte {
                    0x00 => {}
                    0x02 => advance = Some(input.byte()?.into()),
                    0x03 => advance = Some(input.half()?.into()),
                    0x04 => advance = Some(input.word()?),
                    0x05 => set(input.number()?, Rule::At(signed(input.unsigned()?))),
                    0x06 => {
                        let number = input.number()?;
                        set(number, *first.rules.get(number).unwrap_or(&Rule::Same));
                    }
                    0x07 => set(input.number()?, Rule::Unknown),
                    0x08 => set(input.number()?, Rule::Same),
                    0x09 => set(input.number()?, Rule::In(input.number()?)),
                    0x0a => kept.push(row),
                    0x0b => row = kept.pop()?,
                    0x0c => row.cfa = Some((input.number()?, input.unsigned()? as i32)),
                    0x0d => row.cfa = Some((input.number()?, row.cfa?.1)),
                    0x0e => row.cfa = Some((row.cfa?.0, input.unsigned()? as i32)),
                    0x11 => set(input.number()?, Rule::At(input.signed()?.wrapping_mul(data))),
                    0x12 => row.cfa = Some((input.number()?, input.signed()?.wrapping_mul(data))),
                    0x13 => row.cfa = Some((row.cfa?.0, input.signed()?.wrapping_mul(data))),
                    0x14 => set(input.number()?, Rule::Is(signed(input.unsigned()?))),
                    0x15 => set(input.number()?, Rule::Is(input.signed()?.wrapping_mul(data))),
                    _ => return None,
                },
            }
            if let Some(advance) = advance {
                location = location.wrapping_add(advance.wrapping_mul(self.common.code_factor));
                if location > address {
                    break;
                }
            }
        }
        Some(row)
    }
}

/// The sections of an ELF file that have entries.
struct Entries<'a>(Vec<Section<'a>>);

#[derive(Clone, Copy)]
struct Section<'a> {
    bytes: &'a [u8],
    address: u32,
    is_eh: bool,
}

impl<'a> Entries<'a> {
    fn of(elf: &Elf<'a>) -> Self {
        let section = |name, is_eh| {
            let (address, bytes) = elf.section_at(name)?;
            Some(Section { bytes, address, is_eh })
        };
        Self([section(".debug_frame", false), section(".eh_frame", true)].into_iter().flatten().collect())
    }

    fn find(&self, address: u32) -> Option<Entry<'a>> {
        self.0.iter().find_map(|section| section.find(address))
    }
}

impl<'a> Section<'a> {
    fn find(&self, address: u32) -> Option<Entry<'a>> {
        let mut at = 0;
        while let Some((id_at, end)) = self.bounds(at) {
            if let Some(entry) = self.entry(id_at, end, address) {
                return Some(entry);
            }
            at = end;
        }
        None
    }

    /// Where what is at `at` has its ID, and where it ends.
    fn bounds(&self, at: usize) -> Option<(usize, usize)> {
        let len = Reader { bytes: self.bytes, at }.word()? as usize;
        let end = (at + 4).checked_add(len)?;
        (end <= self.bytes.len()).then_some((at + 4, end))
    }

    /// If it is one, and has `address`.
    fn entry(&self, id_at: usize, end: usize, address: u32) -> Option<Entry<'a>> {
        let mut input = Reader { bytes: self.bytes.get(..end)?, at: id_at };
        let id = input.word()?;
        if id == if self.is_eh { 0 } else { u32::MAX } {
            return None;
        }
        let common = self.common(if self.is_eh { id_at.checked_sub(id as usize)? } else { id as usize })?;
        let place = self.address.wrapping_add(input.at as u32);
        let mut start = input.word()?;
        if common.encoding & DW_EH_PE_PCREL != 0 {
            start = start.wrapping_add(place);
        }
        let len = input.word()?;
        // Those of functions that were left out are at 0.
        if start == 0 || address.checked_sub(start).is_none_or(|offset| offset >= len) {
            return None;
        }
        if common.has_data {
            let len = input.unsigned()? as usize;
            input.take(len)?;
        }
        Some(Entry { common, start, program: input.rest() })
    }

    fn common(&self, at: usize) -> Option<Common<'a>> {
        let (id_at, end) = self.bounds(at)?;
        let mut input = Reader { bytes: self.bytes.get(..end)?, at: id_at + 4 };
        let version = input.byte()?;
        let augmentation = input.text()?;
        if version >= 4 {
            input.take(2)?;
        }
        let (code_factor, data_factor) = (input.unsigned()?, input.signed()?);
        let return_address = if version == 1 { input.byte()?.into() } else { input.number()? };
        let mut encoding = 0;
        let has_data = augmentation.first() == Some(&b'z');
        if has_data {
            let len = input.unsigned()? as usize;
            let mut data = Reader { bytes: input.take(len)?, at: 0 };
            match augmentation {
                b"z" => {}
                b"zR" => encoding = data.byte()?,
                _ => return None,
            }
        } else if !augmentation.is_empty() {
            return None;
        }
        // Absolute or relative, of 4 bytes.
        let is_known = matches!(encoding & !DW_EH_PE_PCREL, 0x00 | 0x03 | 0x0b) && return_address < REGISTERS;
        is_known.then(|| Common { code_factor, data_factor, return_address, encoding, has_data, program: input.rest() })
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn is_empty(&self) -> bool {
        self.at >= self.bytes.len()
    }

    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let taken = self.bytes.get(self.at..self.at.checked_add(len)?)?;
        self.at += len;
        Some(taken)
    }

    fn rest(&self) -> &'a [u8] {
        self.bytes.get(self.at..).unwrap_or_default()
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|bytes| bytes[0])
    }

    fn half(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn word(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    /// Up to a zero.
    fn text(&mut self) -> Option<&'a [u8]> {
        let len = self.rest().iter().position(|&byte| byte == 0)?;
        let text = self.take(len);
        self.take(1)?;
        text
    }

    fn number(&mut self) -> Option<usize> {
        self.unsigned().map(|number| number as usize)
    }

    /// An LEB128.
    fn unsigned(&mut self) -> Option<u32> {
        self.leb128().map(|(value, _)| value as u32)
    }

    fn signed(&mut self) -> Option<i32> {
        let (value, bits) = self.leb128()?;
        let shift = 64 - bits.min(64);
        Some(((value << shift) as i64 >> shift) as i32)
    }

    /// With how many bits it has.
    fn leb128(&mut self) -> Option<(u64, u32)> {
        let (mut value, mut bits) = (0, 0);
        loop {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7f).checked_shl(bits).unwrap_or(0);
            bits += 7;
            if byte & 0x80 == 0 {
                return Some((value, bits));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RISCV_MACHINE: Machine =
        Machine { stack_pointer: 2, return_address: 1, frame_pointer: None, names: RISCV_NAMES };

    /// With its length before it, and filled up to a multiple of 4.
    fn part(content: &[&[u8]]) -> Vec<u8> {
        let mut content = content.concat();
        content.resize(content.len().next_multiple_of(4), 0);
        [&(content.len() as u32).to_le_bytes()[..], &content].concat()
    }

    /// The functions are at 0x100, which saves RA and S0 in 16 bytes from its
    /// second instruction on, at 0x200, whose frame is where S0 is, and at
    /// 0x300, which saves nothing.
    fn debug_frame() -> Vec<u8> {
        let word = |value: u32| value.to_le_bytes();
        let common = part(&[&word(u32::MAX), &[4, 0, 4, 0, 1, 0x7c, 1, 0x0c, 2, 0]]);
        let entry = |start, program: &[u8]| part(&[&word(0), &word(start), &word(0x40), program]);
        [
            common,
            entry(0, &[0x0e, 99]),
            entry(0x100, &[0x42, 0x0e, 16, 0x42, 0x81, 1, 0x88, 2, 0x50, 0x0a, 0x0e, 0, 0xc1, 0xc8, 0x42, 0x0b]),
            entry(0x200, &[0x42, 0x0e, 32, 0x81, 1, 0x88, 2, 0x42, 0x0c, 8, 0]),
            entry(0x300, &[]),
        ]
        .concat()
    }

    fn state(pc: u32, ra: u32, sp: u32) -> State {
        let mut registers = [None; REGISTERS];
        (registers[1], registers[2], registers[8]) = (Some(ra), Some(sp), Some(0x8fff));
        State { pc: Some(pc), registers, stack: BTreeMap::new() }
    }

    fn found(section: &[u8], is_eh: bool, address: u32) -> Option<(u32, Row)> {
        let entries = Entries(vec![Section { bytes: section, address: 0, is_eh }]);
        entries.find(address).and_then(|entry| Some((entry.start, entry.row(address)?)))
    }

    #[test]
    fn rows_are_those_of_the_address() {
        let section = debug_frame();
        let row = |address| found(&section, false, address).unwrap().1;
        assert_eq!((row(0x100).cfa, row(0x100).rules[1]), (Some((2, 0)), Rule::Same));
        assert_eq!((row(0x102).cfa, row(0x102).rules[1]), (Some((2, 16)), Rule::Same));
        assert_eq!((row(0x104).cfa, row(0x104).rules[1]), (Some((2, 16)), Rule::At(-4)));
        assert_eq!(row(0x104).rules[8], Rule::At(-8));
        // What was kept comes back after the return in the middle.
        assert_eq!((row(0x114).cfa, row(0x114).rules[1]), (Some((2, 0)), Rule::Same));
        assert_eq!((row(0x116).cfa, row(0x116).rules[1]), (Some((2, 16)), Rule::At(-4)));
        assert_eq!(row(0x204).cfa, Some((8, 0)));
        for address in [0, 0x20, 0x140, 0x2ff] {
            assert!(found(&section, false, address).is_none());
        }
    }

    #[test]
    fn addresses_may_be_relative() {
        let common = part(&[&[0; 4], &[1], b"zR\0", &[1, 0x7c, 1, 1, 0x1b, 0x0c, 2, 0]]);
        let start = common.len() as u32 + 8;
        let relative = 0x4000_0000_u32.wrapping_sub(start);
        let entry = part(&[&(start - 4).to_le_bytes(), &relative.to_le_bytes(), &[8, 0, 0, 0], &[0, 0x0e, 16]]);
        let section = [common, entry, vec![0; 4]].concat();
        let (start, row) = found(&section, true, 0x4000_0004).unwrap();
        assert_eq!((start, row.cfa), (0x4000_0000, Some((2, 16))));
    }

    #[test]
    fn callers_are_followed_through_the_stack() {
        let section = debug_frame();
        let entries = Entries(vec![Section { bytes: &section, address: 0, is_eh: false }]);
        let step = |state: &mut State, address| step(&entries.find(address).unwrap(), address, RISCV_MACHINE, state);
        let mut state = state(0x104, 0xbad, 0x1000);
        // RA and S0 of the function at 0x100, then those of the one at 0x200,
        // whose frame is at 0x1040.
        state.stack = [(0x100c, 0x206), (0x1008, 0x1040), (0x103c, 0x304), (0x1038, 0x77)].into();
        assert_eq!(step(&mut state, 0x104), Some(0x206));
        assert_eq!((state.registers[2], state.registers[8]), (Some(0x1010), Some(0x1040)));
        assert_eq!(step(&mut state, 0x205), Some(0x304));
        assert_eq!((state.registers[2], state.registers[8]), (Some(0x1040), Some(0x77)));
        // It called something, so RA is not what it returns to.
        assert_eq!(step(&mut state, 0x303), None);
    }

    #[test]
    fn frame_pointers_lead_to_the_caller() {
        let machine = Machine { frame_pointer: Some(8), ..RISCV_MACHINE };
        let mut state = state(0, 0xbad, 0x1000);
        state.stack = [(0x8fff, 0x9100), (0x9003, 0x206)].into();
        assert_eq!(step_by_frame_pointer(machine, &mut state), Some(0x206));
        assert_eq!((state.registers[2], state.registers[8]), (Some(0x9007), Some(0x9100)));
        assert_eq!(state.registers[1], None);
        assert_eq!(step_by_frame_pointer(RISCV_MACHINE, &mut state), None);
    }

    #[test]
    fn nothing_is_made_up() {
        let section = debug_frame();
        let entries = Entries(vec![Section { bytes: &section, address: 0, is_eh: false }]);
        let entry = entries.find(0x204).unwrap();
        // The frame would be below the stack pointer, or is not in the stack.
        let mut below = state(0x204, 0, 0x9000);
        assert_eq!(step(&entry, 0x204, RISCV_MACHINE, &mut below), None);
        let mut beyond = state(0x204, 0, 0x1000);
        assert_eq!(step(&entry, 0x204, RISCV_MACHINE, &mut beyond), None);
    }
}
