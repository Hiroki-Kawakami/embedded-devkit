/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the events of a program mean, one item after another, for any way to
 * show them.
 */

use std::fmt;
use std::mem::{replace, take};

use crate::decoder::{Decoder, Level, Log, Message};
use crate::elf_file::ElfFile;
use crate::report::{Line, Report};
use crate::symbols::Symbolizer;
use crate::wire::{Event, Port};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Item {
    Log(Log),
    /// The standard output. An item may end within a line.
    Output(Vec<u8>),
    /// What is in no packet, such as the report of a panic. As `Output`.
    Text(Vec<u8>),
    /// Lines about the calls that led to the report in the `Text` before this.
    Calls(Vec<String>),
    Notice(Notice),
}

/// What the program did not send itself. The text is without the end of a line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Notice {
    Restarted,
    /// The logs from now on are `UnknownLog`.
    OtherBuild,
    UnknownLog { time: u64 },
    DamagedLog,
    LogsDropped(u64),
    BytesDamaged(u32),
    EventsLost(u32),
    PortGone,
    Flashing,
    Ended { status: u8, text: String },
}

impl fmt::Display for Notice {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Restarted => write!(f, "the program started again"),
            Self::OtherBuild => {
                write!(f, "the program that runs is not that of the ELF file: its logs cannot be shown")
            }
            Self::UnknownLog { time } => {
                write!(f, "a log at {}.{:06}, without its ELF file", time / 1_000_000, time % 1_000_000)
            }
            Self::DamagedLog => write!(f, "a log was damaged"),
            Self::LogsDropped(count) => write!(f, "{count} logs were dropped, as they came too fast"),
            Self::BytesDamaged(count) => write!(f, "{count} bytes were damaged"),
            Self::EventsLost(count) => write!(f, "{count} messages were lost, as they came too fast"),
            Self::PortGone => write!(f, "the port is gone; waiting for it"),
            Self::Flashing => write!(f, "another tool writes the flash or resets the board"),
            Self::Ended { text, .. } => write!(f, "{text}"),
        }
    }
}

/// Of logs and the standard output. Everything else is always shown.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Filter {
    /// The least severe one, or all.
    pub level: Option<Level>,
    /// A part of the name of the module.
    pub module: String,
    pub hides_logs: bool,
    pub hides_output: bool,
}

impl Filter {
    pub fn shows(&self, item: &Item) -> bool {
        match item {
            Item::Log(log) => {
                !self.hides_logs
                    && self.level.is_none_or(|level| log.level <= level)
                    && log.module.contains(&self.module)
            }
            Item::Notice(Notice::UnknownLog { .. }) => !self.hides_logs,
            Item::Output(_) => !self.hides_output,
            Item::Text(_) | Item::Calls(_) | Item::Notice(_) => true,
        }
    }
}

/// What a tool that had the port did to the program. The port may be closed
/// while the program says that it starts, so anything from it tells the same.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tool {
    #[default]
    None,
    HasPort,
    /// Nothing came from the program since then.
    IsDone,
    /// It was told that the program started, which may still say so.
    Told,
}

#[derive(Default)]
pub struct Reader {
    decoder: Decoder,
    file: Option<(ElfFile, Symbolizer)>,
    /// The start of a line of what is in no packet.
    line: Vec<u8>,
    /// Of the end of that, what is in no item yet.
    held: Vec<u8>,
    report: Option<Report>,
    has_started: bool,
    /// Whether it was told what the port is.
    has_port: bool,
    tool: Tool,
}

impl Reader {
    /// Without `Item::Calls`.
    pub fn new(decoder: Decoder) -> Self {
        Self { decoder, ..Self::default() }
    }

    /// With the ELF file, which may be built again in the meantime.
    pub fn with_file(mut file: ElfFile, symbolizer: Symbolizer) -> Self {
        Self { decoder: file.decoder(), file: Some((file, symbolizer)), ..Self::default() }
    }

    pub fn decoder(&self) -> &Decoder {
        &self.decoder
    }

    /// Takes a while at the end of a report, to find the calls.
    pub fn event(&mut self, event: &Event) -> Vec<Item> {
        if let Some((file, _)) = &mut self.file {
            file.update(&mut self.decoder, event);
        }
        let mut items = Vec::new();
        if !matches!(event, Event::Raw(_)) {
            self.end_report(&mut items);
        }
        if matches!(event, Event::Packet { .. } | Event::Raw(_)) && self.tool == Tool::IsDone {
            items.push(Item::Notice(Notice::Restarted));
            self.tool = Tool::Told;
            self.has_started = true;
        }
        let notice = match event {
            Event::Packet { kind, content } => {
                if let Some(message) = self.decoder.decode(*kind, content) {
                    self.message(message, &mut items);
                }
                if self.tool == Tool::Told {
                    self.tool = Tool::None;
                }
                None
            }
            Event::Raw(bytes) => {
                self.raw(bytes, &mut items);
                None
            }
            Event::Damaged(count) => Some(Notice::BytesDamaged(*count)),
            Event::Lost(count) => Some(Notice::EventsLost(*count)),
            Event::Port(port) => {
                let is_first = !replace(&mut self.has_port, true);
                self.tool = match (port, self.tool) {
                    (Port::Flashing, _) if !is_first => Tool::HasPort,
                    (Port::Open, Tool::HasPort) => Tool::IsDone,
                    (_, tool) => tool,
                };
                match port {
                    Port::Open => None,
                    Port::Gone => Some(Notice::PortGone),
                    // By whoever started this, if it was so from the start.
                    Port::Flashing => (!is_first).then_some(Notice::Flashing),
                }
            }
            Event::Ended { status, text } => Some(Notice::Ended { status: *status, text: text.clone() }),
            Event::Hello(_) | Event::Answer { .. } => None,
        };
        items.extend(notice.map(Item::Notice));
        items
    }

    fn message(&mut self, message: Message, items: &mut Vec<Item>) {
        let notice = match message {
            Message::Log(log) => return items.push(Item::Log(log)),
            Message::Output(bytes) => return items.push(Item::Output(bytes)),
            Message::Unknown { time } => Notice::UnknownLog { time },
            Message::Dropped(count) => Notice::LogsDropped(count),
            Message::Damaged => Notice::DamagedLog,
            Message::Status { is_start, matches } => {
                if is_start {
                    let is_again = replace(&mut self.has_started, true) || self.tool == Tool::HasPort;
                    if is_again && self.tool != Tool::Told {
                        items.push(Item::Notice(Notice::Restarted));
                    }
                    self.tool = Tool::None;
                }
                if matches {
                    return;
                }
                Notice::OtherBuild
            }
        };
        items.push(Item::Notice(notice));
    }

    fn raw(&mut self, bytes: &[u8], items: &mut Vec<Item>) {
        for part in bytes.split_inclusive(|&byte| byte == b'\n') {
            self.line.extend(part);
            // The calls are shown instead of the stack.
            let is_held = self.report.as_ref().is_some_and(|report| report.may_be_stack(&self.line));
            if is_held {
                self.held.extend(part);
            } else {
                push_text(items, take(&mut self.held));
                push_text(items, part.to_vec());
            }
            if part.ends_with(b"\n") {
                let line = take(&mut self.line);
                self.report_line(&String::from_utf8_lossy(&line), items);
            }
        }
    }

    fn report_line(&mut self, line: &str, items: &mut Vec<Item>) {
        if !self.report.as_ref().is_some_and(Report::has_stack)
            && let Some(report) = Report::start(line)
        {
            self.report = self.has_file_of_running().then_some(report);
        }
        let Some(report) = &mut self.report else { return };
        match report.line(line) {
            Line::Other if self.held.is_empty() => {}
            Line::Other => self.end_report(items),
            Line::Stack => self.held.clear(),
            Line::End => {
                self.held.clear();
                self.end_report(items);
            }
        }
    }

    fn has_file_of_running(&self) -> bool {
        self.file.as_ref().is_some_and(|(file, _)| file.is_of_running(&self.decoder))
    }

    /// Adds the calls that led to what is reported, if there is a report with a
    /// stack, and what was held back in vain.
    fn end_report(&mut self, items: &mut Vec<Item>) {
        if let Some(report) = self.report.take_if(|report| report.has_stack())
            && let Some((file, symbolizer)) = &self.file
        {
            let calls = report.calls(file.path(), symbolizer).unwrap_or_else(|error| vec![error]);
            items.push(Item::Calls(calls));
        }
        push_text(items, take(&mut self.held));
    }
}

fn push_text(items: &mut Vec<Item>, bytes: Vec<u8>) {
    match items.last_mut() {
        _ if bytes.is_empty() => {}
        Some(Item::Text(text)) => text.extend(bytes),
        _ => items.push(Item::Text(bytes)),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::packet;

    fn text(text: &str) -> Item {
        Item::Text(text.into())
    }

    #[test]
    fn calls_come_in_place_of_the_stack() {
        // Without a build ID, as the program that runs says, and of no machine.
        let mut elf = vec![0; 52];
        elf[..6].copy_from_slice(b"\x7fELF\x01\x01");
        let path = std::env::temp_dir().join(format!("devkit-console-reader-{}", std::process::id()));
        fs::write(&path, elf).unwrap();
        let mut reader = Reader::with_file(ElfFile::new(path.clone()), Symbolizer::new("none".into()));
        let mut read = |bytes: &[u8]| reader.event(&Event::Raw(bytes.to_vec()));
        let report = "panicked\nPC 40012a3c\n";
        let stack = "stack 00001000 to 00001008 of 00001008\n00001000: 00000001 00000002\n";

        // Not known to be of the program that runs.
        let all = format!("{report}{stack}");
        assert_eq!(read(all.as_bytes()), [text(&all)]);

        let status = Event::Packet { kind: packet::STATUS, content: vec![packet::STARTING, 0] };
        assert_eq!(reader.event(&status), []);
        let mut read = |bytes: &[u8]| reader.event(&Event::Raw(bytes.to_vec()));
        assert_eq!(read(b"panicked\nPC 4001"), [text("panicked\nPC 4001")]);
        assert_eq!(read(b"2a3c\nst"), [text("2a3c\n")]);
        assert_eq!(read(b"op\nst"), [text("stop\n")]);
        let items = read(&[&stack.as_bytes()[2..], b"after"].concat());
        let [Item::Calls(calls), after] = &items[..] else { panic!("{items:?}") };
        assert!(calls[0].starts_with("the calls are unknown"), "{calls:?}");
        assert_eq!(*after, text("after"));

        // Cut off by something else.
        read(format!("\n{report}{}", &stack[..50]).as_bytes());
        let items = reader.event(&Event::Lost(3));
        let [Item::Calls(_), held, Item::Notice(Notice::EventsLost(3))] = &items[..] else { panic!("{items:?}") };
        assert_eq!(*held, text(&stack[39..50]));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_program_starts_again_once_after_a_tool() {
        let status = |state| Event::Packet { kind: packet::STATUS, content: vec![state, 0] };
        let (starts, runs) = (status(packet::STARTING), status(packet::RUNNING));
        let (lent, open, gone) = (Event::Port(Port::Flashing), Event::Port(Port::Open), Event::Port(Port::Gone));
        let raw = Event::Raw(b"rom\n".to_vec());
        let restarts = |events: &[&Event]| {
            let mut reader = Reader::default();
            let again = Item::Notice(Notice::Restarted);
            let count = |event: &&Event| reader.event(event).iter().filter(|item| **item == again).count();
            events.iter().map(count).collect::<Vec<_>>()
        };
        // The port was closed while it started.
        assert_eq!(restarts(&[&open, &runs, &lent, &gone, &open, &runs, &starts]), [0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(restarts(&[&open, &runs, &lent, &open, &raw, &starts, &starts]), [0, 0, 0, 0, 1, 0, 1]);
        // It was open all the time.
        assert_eq!(restarts(&[&open, &runs, &lent, &raw, &starts, &open, &runs]), [0, 0, 0, 0, 1, 0, 0]);
        // By whoever started this.
        assert_eq!(restarts(&[&lent, &open, &starts, &runs, &starts]), [0, 0, 0, 0, 1]);
    }

    #[test]
    fn filters_are_for_logs_and_output() {
        let log = |level, module: &str| {
            Item::Log(Log { time: 0, level, module: module.into(), line: 1, text: String::new() })
        };
        let items = [
            log(Level::Warn, "app::a"),
            log(Level::Info, "app::b"),
            Item::Notice(Notice::UnknownLog { time: 0 }),
            Item::Output(vec![1]),
            Item::Text(vec![1]),
            Item::Notice(Notice::LogsDropped(1)),
        ];
        let shown = |filter: Filter| items.each_ref().map(|item| filter.shows(item));
        assert_eq!(shown(Filter::default()), [true; 6]);
        let level = Filter { level: Some(Level::Warn), ..Filter::default() };
        assert_eq!(shown(level), [true, false, true, true, true, true]);
        let module = Filter { module: "::b".into(), ..Filter::default() };
        assert_eq!(shown(module), [false, true, true, true, true, true]);
        let no_logs = Filter { hides_logs: true, ..Filter::default() };
        assert_eq!(shown(no_logs), [false, false, false, true, true, true]);
        let no_output = Filter { hides_output: true, ..Filter::default() };
        assert_eq!(shown(no_output), [true, true, true, false, true, true]);
    }
}
