/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What a program sends, line by line.
 */

use std::io::{self, Write};

use crate::decoder::{Decoder, Level, Message};
use crate::elf_file::ElfFile;
use crate::symbols::{Register, Symbolizer};
use crate::wire::{Event, Port};

const RESET: &str = "\x1b[0m";
const DIM: &str = "\x1b[2m";

pub fn color(level: Level) -> &'static str {
    match level {
        Level::Error => "\x1b[31m",
        Level::Warn => "\x1b[33m",
        Level::Info => "",
        Level::Debug | Level::Trace => DIM,
    }
}

/// Of logs and the standard output. Everything else is always printed.
#[derive(Default)]
pub struct Filter {
    /// The least severe one, or all.
    pub level: Option<Level>,
    /// A part of the name of the module.
    pub module: String,
    pub hides_logs: bool,
    pub hides_output: bool,
}

impl Filter {
    fn shows(&self, message: &Message) -> bool {
        match message {
            Message::Log(log) => {
                !self.hides_logs
                    && self.level.is_none_or(|level| log.level <= level)
                    && log.module.contains(&self.module)
            }
            Message::Unknown { .. } => !self.hides_logs,
            Message::Output(_) => !self.hides_output,
            Message::Dropped(_) | Message::Status { .. } | Message::Damaged => true,
        }
    }
}

pub struct Printer<W> {
    out: W,
    decoder: Decoder,
    file: Option<(ElfFile, Symbolizer)>,
    filter: Filter,
    /// The start of a line of what is in no packet.
    text: Vec<u8>,
    has_color: bool,
    /// Whether the last line has not ended yet.
    is_inside: bool,
    has_started: bool,
    /// Whether it was told what the port is.
    has_port: bool,
}

impl<W: Write> Printer<W> {
    pub fn new(out: W, decoder: Decoder, has_color: bool) -> Self {
        Self {
            out,
            decoder,
            file: None,
            filter: Filter::default(),
            text: Vec::new(),
            has_color,
            is_inside: false,
            has_started: false,
            has_port: false,
        }
    }

    /// Decodes with the file from now on, and tells where a fault was.
    pub fn with_file(mut self, mut file: ElfFile, symbolizer: Symbolizer) -> Self {
        self.decoder = file.decoder();
        self.file = Some((file, symbolizer));
        self
    }

    pub fn with_filter(mut self, filter: Filter) -> Self {
        self.filter = filter;
        self
    }

    pub fn out(&mut self) -> &mut W {
        &mut self.out
    }

    pub fn event(&mut self, event: &Event) -> io::Result<()> {
        if let Some((file, _)) = &mut self.file {
            file.update(&mut self.decoder, event);
        }
        match event {
            Event::Packet { kind, content } => match self.decoder.decode(*kind, content) {
                Some(message) if self.filter.shows(&message) => self.message(&message)?,
                _ => return Ok(()),
            },
            Event::Raw(bytes) => self.raw(bytes)?,
            Event::Damaged(count) => self.notice(&format!("{count} bytes were damaged"))?,
            Event::Lost(count) => self.notice(&format!("{count} messages were lost, as they came too fast"))?,
            Event::Port(port) => {
                let is_first = !std::mem::replace(&mut self.has_port, true);
                match port {
                    Port::Open => {}
                    Port::Gone => self.notice("the port is gone; waiting for it")?,
                    // By whoever started this, if it was so from the start.
                    Port::Flashing if is_first => {}
                    Port::Flashing => self.notice("the flash is being written")?,
                }
            }
            Event::Ended { text, .. } => self.notice(text)?,
            Event::Hello(_) | Event::Answer { .. } => return Ok(()),
        }
        self.out.flush()
    }

    /// On a line of its own.
    pub fn notice(&mut self, text: &str) -> io::Result<()> {
        self.line(DIM, &format!("--- {text}"))
    }

    fn message(&mut self, message: &Message) -> io::Result<()> {
        match message {
            Message::Output(bytes) => self.bytes(bytes),
            Message::Log(log) => self.line(color(log.level), &log.to_string()),
            Message::Unknown { .. } | Message::Dropped(_) | Message::Damaged => self.notice(&describe(message)),
            Message::Status { is_start, matches } => {
                if *is_start && std::mem::replace(&mut self.has_started, true) {
                    self.notice("the program started again")?;
                }
                if *matches { Ok(()) } else { self.notice(OTHER_BUILD) }
            }
        }
    }

    fn raw(&mut self, bytes: &[u8]) -> io::Result<()> {
        for part in bytes.split_inclusive(|&byte| byte == b'\n') {
            self.bytes(part)?;
            self.text.extend(part);
            if part.ends_with(b"\n") {
                let line = std::mem::take(&mut self.text);
                self.places(&String::from_utf8_lossy(&line))?;
            }
        }
        Ok(())
    }

    /// Where the code is that a line of the report of a fault has addresses of.
    fn places(&mut self, line: &str) -> io::Result<()> {
        let registers = Register::find(line);
        if registers.is_empty() {
            return Ok(());
        }
        let Some((file, symbolizer)) = &self.file else { return Ok(()) };
        let Some(elf) = file.of_running(&self.decoder) else { return Ok(()) };
        let mut lines = Vec::new();
        for register in &registers {
            match symbolizer.frames(elf, register) {
                Ok(frames) => {
                    for (i, frame) in frames.iter().enumerate() {
                        let start = match i {
                            0 => format!("{} {:08x}", register.name, register.value),
                            _ => "  inlined in".into(),
                        };
                        lines.push(format!("{start} {frame}"));
                    }
                }
                Err(error) => {
                    lines.push(error);
                    break;
                }
            }
        }
        lines.iter().try_for_each(|line| self.notice(line))
    }

    fn bytes(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.is_inside = bytes.last().map_or(self.is_inside, |last| *last != b'\n');
        self.out.write_all(bytes)
    }

    fn line(&mut self, color: &str, text: &str) -> io::Result<()> {
        let start = if std::mem::take(&mut self.is_inside) { "\n" } else { "" };
        if self.has_color && !color.is_empty() {
            writeln!(self.out, "{start}{color}{text}{RESET}")
        } else {
            writeln!(self.out, "{start}{text}")
        }
    }
}

pub const OTHER_BUILD: &str = "the program that runs is not that of the ELF file: its logs cannot be shown";

/// Of a message that has no text of its own.
pub fn describe(message: &Message) -> String {
    match message {
        Message::Unknown { time } => {
            format!("a log at {}.{:06}, without its ELF file", time / 1_000_000, time % 1_000_000)
        }
        Message::Dropped(count) => format!("{count} logs were dropped, as they came too fast"),
        _ => "a log was damaged".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decoder::Log;
    use crate::packet;

    #[test]
    fn lines_are_kept_apart() {
        let packet = |kind: u8, content: &[u8]| Event::Packet { kind, content: content.to_vec() };
        let events = [
            Event::Port(Port::Flashing),
            Event::Raw(b"rom\r\n".to_vec()),
            packet(packet::STATUS, &[packet::STARTING, 0]),
            packet(packet::STDIO, b"name? "),
            packet(packet::DROPPED, &[2]),
            Event::Raw(b"text\n".to_vec()),
            packet(packet::STATUS, &[packet::STARTING, 0]),
            Event::Port(Port::Flashing),
            Event::Port(Port::Gone),
        ];
        let print = |has_color| {
            let mut printer = Printer::new(Vec::new(), Decoder::default(), has_color);
            events.iter().for_each(|event| printer.event(event).unwrap());
            String::from_utf8(printer.out).unwrap()
        };
        assert_eq!(
            print(false),
            "rom\r\nname? \n--- 2 logs were dropped, as they came too fast\ntext\n\
             --- the program started again\n--- the flash is being written\n--- the port is gone; waiting for it\n"
        );
        assert!(print(true).ends_with("\x1b[2m--- the port is gone; waiting for it\x1b[0m\n"));
    }

    #[test]
    fn filters_are_for_logs_and_output() {
        let log = |level, module: &str| {
            Message::Log(Log { time: 0, level, module: module.into(), line: 1, text: String::new() })
        };
        let messages =
            [log(Level::Warn, "app::a"), log(Level::Info, "app::b"), Message::Output(vec![1]), Message::Dropped(1)];
        let shown = |filter: Filter| messages.each_ref().map(|message| filter.shows(message));
        assert_eq!(shown(Filter::default()), [true; 4]);
        assert_eq!(shown(Filter { level: Some(Level::Warn), ..Filter::default() }), [true, false, true, true]);
        assert_eq!(shown(Filter { module: "::b".into(), ..Filter::default() }), [false, true, true, true]);
        assert_eq!(shown(Filter { hides_logs: true, ..Filter::default() }), [false, false, true, true]);
        assert_eq!(shown(Filter { hides_output: true, ..Filter::default() }), [true, true, false, true]);
    }
}
