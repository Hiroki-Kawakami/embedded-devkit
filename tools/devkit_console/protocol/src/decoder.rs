/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the packets of a program say, with the text that is in its ELF file.
 */

use std::collections::HashMap;
use std::fmt;

use crate::elf::Elf;
use crate::format::{Value, format};
use crate::packet::{self, RECORD_HEADER, RECORDS, SCHEMAS};
use crate::schema::Schema;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    Error = 1,
    Warn,
    Info,
    Debug,
    Trace,
}

impl Level {
    pub const ALL: [Self; 5] = [Self::Error, Self::Warn, Self::Info, Self::Debug, Self::Trace];

    pub fn name(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
            Self::Trace => "TRACE",
        }
    }
}

/// What a program needs of its ELF file.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Program {
    build_id: Vec<u8>,
    records: Vec<u8>,
    schemas: Vec<u8>,
}

impl Program {
    pub fn parse(elf: &[u8]) -> Result<Self, String> {
        let elf = Elf::parse(elf)?;
        let section = |name| elf.section(name).unwrap_or_default().to_vec();
        Ok(Self { build_id: section(".note.gnu.build-id"), records: section(RECORDS), schemas: section(SCHEMAS) })
    }

    /// The schema at this address.
    pub fn schema(&self, address: u32) -> Option<Schema> {
        let (len, text) = self.schemas.get(address as usize..)?.split_first_chunk()?;
        Schema::parse(str::from_utf8(text.get(..usize::from(u16::from_le_bytes(*len)))?).ok()?)
    }

    /// Those of the commands with this name, which may be several, of which the
    /// program has added one or none.
    pub fn schemas_of(&self, name: &str) -> Vec<Schema> {
        let mut found = Vec::new();
        let mut rest = &self.schemas[..];
        while let Some((len, after)) = rest.split_first_chunk() {
            let Some((text, after)) = after.split_at_checked(u16::from_le_bytes(*len).into()) else { break };
            rest = after;
            found.extend(str::from_utf8(text).ok().and_then(Schema::parse).filter(|schema| schema.name == name));
        }
        found
    }

    fn record(&self, address: u64) -> Option<Record<'_>> {
        let record = self.records.get(usize::try_from(address).ok()?..)?;
        let (header, text) = record.split_at_checked(RECORD_HEADER)?;
        let half = |at: usize| usize::from(u16::from_le_bytes([header[at], header[at + 1]]));
        let (module, format) = text.get(..half(5) + half(7))?.split_at(half(5));
        Some(Record {
            line: u32::from_le_bytes(header[..4].try_into().unwrap()),
            level: *Level::ALL.get(usize::from(header[4]).checked_sub(1)?)?,
            module: str::from_utf8(module).ok()?,
            format: str::from_utf8(format).ok()?,
        })
    }
}

struct Record<'a> {
    line: u32,
    level: Level,
    module: &'a str,
    format: &'a str,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Log {
    /// Since the start of the program, in microseconds.
    pub time: u64,
    pub level: Level,
    pub module: String,
    pub line: u32,
    pub text: String,
}

impl fmt::Display for Log {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (seconds, rest) = (self.time / 1_000_000, self.time % 1_000_000);
        write!(f, "{seconds:4}.{rest:06} {:5} {}: {}", self.level.name(), self.module, self.text)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Message {
    Log(Log),
    /// The text of a log is unknown, as the ELF file is that of another build,
    /// or there is none.
    Unknown { time: u64 },
    Dropped(u64),
    Output(Vec<u8>),
    Status { is_start: bool, matches: bool },
    Damaged,
}

struct Partial {
    next: u8,
    content: Vec<u8>,
}

#[derive(Default)]
pub struct Decoder {
    program: Program,
    /// Of the program that runs, if it said it.
    build_id: Option<Vec<u8>>,
    /// Logs that go on, by their number.
    lines: HashMap<u8, Partial>,
}

impl Decoder {
    pub fn new(program: Program) -> Self {
        Self { program, ..Self::default() }
    }

    pub fn set_program(&mut self, program: Program) {
        self.program = program;
    }

    /// Whether the program that runs is that of the ELF file. `None` until it
    /// says so.
    pub fn matches(&self) -> Option<bool> {
        self.build_id.as_ref().map(|id| *id == self.program.build_id)
    }

    /// Whether `program` is known to be the one that runs.
    pub fn runs(&self, program: &Program) -> bool {
        self.build_id.as_ref() == Some(&program.build_id)
    }

    /// What the ELF file has, if it is that of the program that runs.
    pub fn running(&self) -> Option<&Program> {
        (self.matches() == Some(true)).then_some(&self.program)
    }

    /// `None` for what is not a message, or only a part of one.
    pub fn decode(&mut self, kind: u8, content: &[u8]) -> Option<Message> {
        Some(match kind {
            packet::LOG => self.log(content),
            packet::LOG_BEGIN => {
                let (&number, content) = content.split_last()?;
                self.lines.insert(number, Partial { next: 1, content: content.to_vec() });
                return None;
            }
            packet::LOG_PART | packet::LOG_END => {
                let [number, part, content @ ..] = content else { return Some(Message::Damaged) };
                // Without one of its parts, which was dropped and is counted.
                let line = self.lines.get_mut(number).filter(|line| line.next == *part)?;
                line.content.extend(content);
                line.next = part.wrapping_add(1).max(1);
                if kind == packet::LOG_PART {
                    return None;
                }
                let line = self.lines.remove(number)?;
                self.log(&line.content)
            }
            packet::DROPPED => varint(&mut &*content).map_or(Message::Damaged, Message::Dropped),
            packet::STDIO => Message::Output(content.to_vec()),
            packet::STATUS => {
                let (&state, mut rest) = content.split_first()?;
                let Some(_) = varint(&mut rest) else { return Some(Message::Damaged) };
                if state == packet::STARTING {
                    self.lines.clear();
                }
                self.build_id = Some(rest.to_vec());
                Message::Status { is_start: state == packet::STARTING, matches: self.matches() == Some(true) }
            }
            _ => return None,
        })
    }

    fn log(&self, mut content: &[u8]) -> Message {
        let (Some(record), Some(time)) = (varint(&mut content), varint(&mut content)) else { return Message::Damaged };
        // Of a program that has not said what it is, the ELF file is as good as
        // any.
        if self.matches() == Some(false) || self.program.records.is_empty() {
            return Message::Unknown { time };
        }
        let text = self.program.record(record).and_then(|r| Some((format(r.format, values(content)?)?, r)));
        match text {
            Some((text, Record { line, level, module, .. })) => {
                Message::Log(Log { time, level, module: module.into(), line, text })
            }
            None => Message::Damaged,
        }
    }
}

fn varint(bytes: &mut &[u8]) -> Option<u64> {
    let mut value = 0;
    for shift in (0..64).step_by(7) {
        let byte = bytes.split_off_first()?;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

pub(crate) fn values(mut content: &[u8]) -> Option<Vec<Value>> {
    let mut values = Vec::new();
    while let Some(&kind) = content.split_off_first() {
        let signed = |content: &mut &[u8]| varint(content).map(packet::unzigzag);
        values.push(match kind {
            packet::ARG_TEXT | packet::ARG_STR => {
                let end = content.iter().position(|&byte| byte == packet::ARG_END)?;
                let text = String::from_utf8_lossy(content.split_off(..end)?).into_owned();
                content.split_off_first();
                if kind == packet::ARG_TEXT { Value::Text(text) } else { Value::Str(text) }
            }
            packet::ARG_FALSE => Value::Bool(false),
            packet::ARG_TRUE => Value::Bool(true),
            packet::ARG_CHAR => Value::Char(char::from_u32(varint(&mut content)?.try_into().ok()?)?),
            packet::ARG_UNSIGNED => Value::Unsigned(varint(&mut content)?),
            packet::ARG_I8 => Value::I8(signed(&mut content)?.try_into().ok()?),
            packet::ARG_I16 => Value::I16(signed(&mut content)?.try_into().ok()?),
            packet::ARG_I32 => Value::I32(signed(&mut content)?.try_into().ok()?),
            packet::ARG_I64 => Value::I64(signed(&mut content)?),
            packet::ARG_F32 => Value::F32(f32::from_le_bytes(content.split_off(..4)?.try_into().unwrap())),
            packet::ARG_F64 => Value::F64(f64::from_le_bytes(content.split_off(..8)?.try_into().unwrap())),
            _ => return None,
        });
    }
    Some(values)
}

#[cfg(test)]
impl Program {
    /// One with these schemas, and the address of each.
    pub fn with_schemas(texts: &[&str]) -> (Self, Vec<u32>) {
        let (mut schemas, mut addresses) = (Vec::new(), Vec::new());
        for text in texts {
            addresses.push(schemas.len() as u32);
            schemas.extend((text.len() as u16).to_le_bytes());
            schemas.extend(text.as_bytes());
        }
        (Self { schemas, ..Self::default() }, addresses)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(level: u8, line: u32, module: &str, format: &str) -> Vec<u8> {
        let lens = [module.len() as u16, format.len() as u16].map(u16::to_le_bytes).concat();
        [&line.to_le_bytes()[..], &[level], &lens, module.as_bytes(), format.as_bytes()].concat()
    }

    fn decoder() -> Decoder {
        let records = [record(3, 7, "app", "a {} {:?}"), record(1, 300, "app::b", "{:.2}")].concat();
        let schemas = b"\0\0\x0b\0a\n\nb text\n\n".to_vec();
        Decoder::new(Program { build_id: b"id".to_vec(), records, schemas })
    }

    #[test]
    fn schemas_are_those_of_the_program_that_runs() {
        let mut decoder = decoder();
        assert_eq!(decoder.running(), None);
        decoder.decode(packet::STATUS, b"\0\0id");
        let program = decoder.running().unwrap();
        assert_eq!(program.schema(2).unwrap().usage(), "a B");
        assert_eq!([0, 3, 100].map(|address| program.schema(address)), [None, None, None]);
        decoder.decode(packet::STATUS, b"\0\0other");
        assert_eq!(decoder.running(), None);
    }

    #[test]
    fn schemas_are_found_by_their_names() {
        let (mut program, _) = Program::with_schemas(&["a\nx:1\n\n", "ab\n\n\n", "a\ny:2\nb text\n\n"]);
        let places = |program: &Program, name| -> Vec<_> {
            program.schemas_of(name).into_iter().map(|schema| schema.place).collect()
        };
        assert_eq!(places(&program, "a"), ["x:1", "y:2"]);
        assert_eq!((places(&program, "ab").len(), places(&program, "b").len()), (1, 0));
        program.schemas.pop();
        assert_eq!(places(&program, "a"), ["x:1"]);
    }

    fn log(time: u64, level: Level, module: &str, line: u32, text: &str) -> Option<Message> {
        Some(Message::Log(Log { time, level, module: module.into(), line, text: text.into() }))
    }

    #[test]
    fn logs_have_the_text_of_the_elf_file() {
        let mut decoder = decoder();
        let content = [0, 0xac, 2, packet::ARG_I8, 3, packet::ARG_STR, b'x', packet::ARG_END];
        let expected = log(300, Level::Info, "app", 7, "a -2 \"x\"");
        assert_eq!(decoder.decode(packet::LOG, &content), expected);
        let second = record(3, 7, "app", "a {} {:?}").len() as u8;
        let content = [&[second, 5, packet::ARG_F32][..], &1.5f32.to_le_bytes()].concat();
        assert_eq!(decoder.decode(packet::LOG, &content), log(5, Level::Error, "app::b", 300, "1.50"));
        for damaged in [&[0, 5][..], &[1, 5], &[200, 1, 5], &[0, 5, 99], &[0x80]] {
            assert_eq!(decoder.decode(packet::LOG, damaged), Some(Message::Damaged));
        }
    }

    #[test]
    fn long_logs_are_put_together() {
        let mut decoder = decoder();
        let content = [&[0, 5, packet::ARG_TRUE, packet::ARG_STR][..], b"long", &[packet::ARG_END]].concat();
        let part = |part: u8, content: &[u8]| [&[9, part], content].concat();
        let send = |decoder: &mut Decoder| {
            assert_eq!(decoder.decode(packet::LOG_BEGIN, &[&content[..3], &[9]].concat()), None);
            assert_eq!(decoder.decode(packet::LOG_PART, &part(1, &content[3..6])), None);
        };
        send(&mut decoder);
        let expected = log(5, Level::Info, "app", 7, "a true \"long\"");
        assert_eq!(decoder.decode(packet::LOG_END, &part(2, &content[6..])), expected);
        assert_eq!(decoder.decode(packet::LOG_END, &part(2, &content[6..])), None);
        send(&mut decoder);
        assert_eq!(decoder.decode(packet::LOG_END, &part(3, &content[6..])), None);
    }

    #[test]
    fn logs_of_another_build_are_not_guessed() {
        let mut decoder = decoder();
        assert_eq!(decoder.matches(), None);
        let status = |state: u8, id: &[u8]| [&[state, 0x80, 1], id].concat();
        let other = decoder.decode(packet::STATUS, &status(packet::STARTING, b"other"));
        assert_eq!(other, Some(Message::Status { is_start: true, matches: false }));
        assert_eq!(decoder.decode(packet::LOG, &[0, 5]), Some(Message::Unknown { time: 5 }));
        let same = decoder.decode(packet::STATUS, &status(packet::RUNNING, b"id"));
        assert_eq!(same, Some(Message::Status { is_start: false, matches: true }));
        assert_eq!(decoder.decode(packet::DROPPED, &[3]), Some(Message::Dropped(3)));
    }
}
