/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What a program sends, line by line.
 */

use std::io::{self, Write};

use crate::decoder::{Decoder, Level};
use crate::reader::{Filter, Item, Reader};
use crate::wire::Event;

const RESET: &str = "\x1b[0m";
const DIM: &str = "\x1b[2m";

fn color(level: Level) -> &'static str {
    match level {
        Level::Error => "\x1b[31m",
        Level::Warn => "\x1b[33m",
        Level::Info => "",
        Level::Debug | Level::Trace => DIM,
    }
}

pub struct Printer<W> {
    out: W,
    reader: Reader,
    filter: Filter,
    has_color: bool,
    /// Whether the last line has not ended yet.
    is_inside: bool,
}

impl<W: Write> Printer<W> {
    pub fn new(out: W, reader: Reader, has_color: bool) -> Self {
        Self { out, reader, filter: Filter::default(), has_color, is_inside: false }
    }

    pub fn with_filter(mut self, filter: Filter) -> Self {
        self.filter = filter;
        self
    }

    pub fn out(&mut self) -> &mut W {
        &mut self.out
    }

    pub fn event(&mut self, event: &Event) -> io::Result<()> {
        for item in self.reader.event(event) {
            if self.filter.shows(&item) {
                self.item(&item)?;
            }
        }
        self.out.flush()
    }

    pub fn decoder(&self) -> &Decoder {
        self.reader.decoder()
    }

    /// On a line of its own.
    pub fn notice(&mut self, text: &str) -> io::Result<()> {
        self.line(DIM, &format!("--- {text}"))
    }

    fn item(&mut self, item: &Item) -> io::Result<()> {
        match item {
            Item::Log(log) => self.line(color(log.level), &log.to_string()),
            Item::Output(bytes) | Item::Text(bytes) => self.bytes(bytes),
            Item::Calls(lines) => lines.iter().try_for_each(|line| self.notice(line)),
            Item::Notice(notice) => self.notice(&notice.to_string()),
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet;
    use crate::wire::Port;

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
            let mut printer = Printer::new(Vec::new(), Reader::default(), has_color);
            events.iter().for_each(|event| printer.event(event).unwrap());
            String::from_utf8(printer.out).unwrap()
        };
        assert_eq!(
            print(false),
            "rom\r\nname? \n--- 2 logs were dropped, as they came too fast\ntext\n\
             --- the program started again\n--- another tool writes the flash or resets the board\n--- the port is gone; waiting for it\n"
        );
        assert!(print(true).ends_with("\x1b[2m--- the port is gone; waiting for it\x1b[0m\n"));
    }
}
