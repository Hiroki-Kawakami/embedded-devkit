/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The report of a panic or a fault, line by line, and the calls that led to it.
 * See docs/console.md for what the lines are.
 */

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::elf::Elf;
use crate::symbols::{Frame, Symbolizer};
use crate::unwind::{Call, Machine, State, calls};

/// What the first line of a stack starts with.
const STACK: &str = "stack ";
/// The function with the panic handler. Those it calls only make the report.
const PANIC_HANDLER: &str = "rust_begin_unwind";

#[derive(PartialEq, Eq, Debug)]
pub enum Line {
    /// Not of a stack.
    Other,
    Stack,
    /// Nothing more of the report comes.
    End,
}

#[derive(Default)]
pub struct Report {
    registers: Vec<(String, u32)>,
    stack: BTreeMap<u32, u32>,
    /// Where what is sent of the stack ends, and the stack itself.
    end: u32,
    limit: u32,
    is_stack: bool,
}

impl Report {
    /// If `line` is one that a report has before its stack.
    pub fn start(line: &str) -> Option<Self> {
        let is_start = line.starts_with("fault in ") || registers(line).any(|(name, _)| name == "PC");
        is_start.then(Self::default)
    }

    /// Whether a line that starts with `text` may be of the stack.
    pub fn may_be_stack(&self, text: &[u8]) -> bool {
        let len = text.len().min(STACK.len());
        self.is_stack || text[..len] == STACK.as_bytes()[..len]
    }

    pub fn has_stack(&self) -> bool {
        self.is_stack
    }

    pub fn line(&mut self, line: &str) -> Line {
        if !self.is_stack {
            let Some([start, end, limit]) = first_of_stack(line) else {
                self.registers.extend(registers(line).map(|(name, value)| (name.into(), value)));
                return Line::Other;
            };
            (self.end, self.limit, self.is_stack) = (end, limit, true);
            return if start < end { Line::Stack } else { Line::End };
        }
        let Some((address, words)) = words(line) else { return Line::Other };
        self.stack.extend((address..).step_by(4).zip(words.iter().copied()));
        if address.saturating_add(4 * words.len() as u32) < self.end { Line::Stack } else { Line::End }
    }

    /// Lines about the calls, from the innermost on.
    pub fn calls(self, path: &Path, symbolizer: &Symbolizer) -> Result<Vec<String>, String> {
        let file = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let elf = Elf::parse(&file)?;
        let machine = Machine::of(&elf).ok_or("the calls are unknown: the ELF file is of another machine")?;
        let pc = self.registers.iter().find(|(name, _)| name == "PC").map(|(_, value)| *value);
        let mut state = State { pc, registers: Default::default(), stack: self.stack };
        for (name, value) in &self.registers {
            if let Some(number) = machine.number(name) {
                state.registers[number] = Some(*value);
            }
        }
        let calls = calls(&elf, machine, &mut state);
        if calls.is_empty() {
            return Err("the calls are unknown: the registers could not be saved".into());
        }
        let mut frames = symbolizer.frames(path, &calls.iter().map(|call| call.inside).collect::<Vec<_>>())?;
        // The debug information also has functions that were left out, at 0.
        let outside = calls.iter().zip(&mut frames).filter(|(call, _)| !elf.has(call.inside));
        outside.for_each(|(_, frames)| frames.clear());
        let mut lines = shown(&calls, &frames);
        if pc.is_none() {
            lines.insert(0, "the PC could not be saved, so that the innermost calls are missing:".into());
        }
        if self.end < self.limit && machine.stack_pointer(&state).is_some_and(|now| now >= self.end) {
            lines.push("the rest of the stack was not sent".into());
        }
        Ok(lines)
    }
}

fn shown(calls: &[Call], frames: &[Vec<Frame>]) -> Vec<String> {
    let is_handler = |frames: &Vec<Frame>| frames.iter().any(|frame| frame.function.ends_with(PANIC_HANDLER));
    let first = frames.iter().position(is_handler).map_or(0, |handler| handler + 1);
    let mut calls = calls.iter().zip(frames).skip(first).peekable();
    let mut lines = Vec::new();
    while let Some((Call { address, .. }, frames)) = calls.next() {
        if frames.is_empty() {
            lines.push(format!("{address:08x} is not in the program"));
        }
        for (i, frame) in frames.iter().enumerate() {
            let start = if i == 0 { format!("{address:08x}") } else { "  inlined in".into() };
            lines.push(format!("{start} {frame}"));
        }
        let mut again = 0;
        while calls.next_if(|(_, next)| *next == frames && !frames.is_empty()).is_some() {
            again += 1;
        }
        if again > 0 {
            lines.push(format!("  and {again} more times"));
        }
    }
    lines
}

/// Names and values, as in `PC 40012a3c`.
fn registers(line: &str) -> impl Iterator<Item = (&str, u32)> {
    let names = line.split_whitespace();
    let values = names.clone().skip(1);
    names.zip(values).filter_map(|(name, value)| Some((name, word(value)?)))
}

/// `stack 4ff3dcb0 to 4ff3ecb0 of 4ff3f000`
fn first_of_stack(line: &str) -> Option<[u32; 3]> {
    let mut words = line.strip_prefix(STACK)?.split_whitespace();
    let start = word(words.next()?)?;
    let end = words.next().filter(|to| *to == "to").and_then(|_| word(words.next()?))?;
    let limit = words.next().filter(|of| *of == "of").and_then(|_| word(words.next()?))?;
    Some([start, end, limit])
}

/// `4ff3dcb0: 00000000 4001d9e6`
fn words(line: &str) -> Option<(u32, Vec<u32>)> {
    let (address, words) = line.split_once(':')?;
    Some((word(address)?, words.split_whitespace().map(word).collect::<Option<_>>()?))
}

fn word(text: &str) -> Option<u32> {
    (text.len() == 8).then(|| u32::from_str_radix(text, 16).ok())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_of_a_report_are_told_apart() {
        assert!(Report::start("text\r\n").is_none() && Report::start("the PC is there").is_none());
        let mut report = Report::start("fault in thread `main`").unwrap();
        assert_eq!(report.line("exception 5: PC 40012a3c RA 40011f08 MTVAL 00000000\r\n"), Line::Other);
        assert_eq!(report.line("S0 00000001 S1 12"), Line::Other);
        let register = |name: &str, value| (name.to_string(), value);
        let expected = [("PC", 0x4001_2a3c), ("RA", 0x4001_1f08), ("MTVAL", 0), ("S0", 1)];
        assert_eq!(report.registers, expected.map(|(name, value)| register(name, value)));
        assert!(report.may_be_stack(b"st") && report.may_be_stack(b"stack 1") && !report.may_be_stack(b"sp"));
        assert_eq!(report.line("stack 00001000 to 00001028 of 00001028\r\n"), Line::Stack);
        assert!(report.may_be_stack(b"0000"));
        assert_eq!(report.line("00001000: 00000001 00000002 3 4"), Line::Other);
        assert_eq!(report.line("00001000: 00000001 00000002\r\n"), Line::Stack);
        // Even if some were lost.
        assert_eq!(report.line("00001020: 0000000a 0000000b"), Line::End);
        assert_eq!(report.stack, [(0x1000, 1), (0x1004, 2), (0x1020, 10), (0x1024, 11)].into());
        let mut empty = Report::start("PC 00000000").unwrap();
        assert_eq!(empty.line("stack 00001000 to 00001000 of 00001000"), Line::End);
    }

    #[test]
    fn calls_are_shown_from_the_one_that_panicked_on() {
        let frame = |function: &str| Frame { function: function.into(), place: None };
        let frames = [
            vec![frame("report")],
            vec![frame("__rustc::rust_begin_unwind")],
            vec![frame("inner"), frame("outer")],
            vec![frame("deep")],
            vec![frame("deep")],
            vec![frame("deep")],
            vec![],
        ];
        let calls = [0x10, 0x22, 0x32, 0x42, 0x42, 0x42, 0x52].map(|address| Call { address, inside: address - 1 });
        let expected = [
            "00000032 inner", "  inlined in outer", "00000042 deep", "  and 2 more times",
            "00000052 is not in the program",
        ];
        assert_eq!(shown(&calls, &frames), expected);
        assert_eq!(shown(&calls[..1], &frames[..1]), ["00000010 report"]);
    }
}
