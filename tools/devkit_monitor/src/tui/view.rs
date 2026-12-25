/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What came so far, and which of it is shown.
 */

use std::collections::VecDeque;
use std::ops::Range;

use devkit_console::decoder::{Level, Log, Message};
use devkit_console::printer::{OTHER_BUILD, describe};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

const MAX_ENTRIES: usize = 100_000;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Stream {
    #[default]
    Both,
    Logs,
    Output,
}

enum Content {
    Log(Log),
    /// `continues` the line of the output before it.
    Output { text: String, continues: bool },
    /// For every stream.
    Other { text: String, style: Style },
}

#[derive(Default)]
pub struct View {
    entries: VecDeque<Content>,
    first: u64,
    /// The last entry that is shown, if it is not the last one there is.
    paused: Option<u64>,
    /// Whether the last output has no end of its line.
    is_inside: bool,
    /// Whether the last entry is text that has no end of its line.
    is_in_text: bool,
    /// The start of a character whose rest is still to come.
    cut: Vec<u8>,
    escape: Escape,
    has_started: bool,
    dropped: u64,
    stream: Stream,
    level: Option<Level>,
    module: String,
    pattern: String,
    size: (u16, u16),
}

/// Of the sequences that control a terminal, which would disturb this one.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Escape {
    #[default]
    None,
    Start,
    Sequence,
}

impl View {
    pub fn message(&mut self, message: Message) {
        match message {
            Message::Output(bytes) => self.output(&bytes),
            Message::Log(log) => self.push(Content::Log(log)),
            Message::Unknown { .. } | Message::Damaged => self.notice(&describe(&message)),
            Message::Dropped(count) => self.lost(count),
            Message::Status { is_start, matches } => {
                if is_start && std::mem::replace(&mut self.has_started, true) {
                    self.notice("the program started again");
                }
                if !matches {
                    self.notice(OTHER_BUILD);
                }
            }
        }
    }

    pub fn lost(&mut self, count: u64) {
        self.dropped += count;
        self.notice(&describe(&Message::Dropped(count)));
    }

    /// Not of the standard output, but from a bootloader or a panic.
    pub fn text(&mut self, bytes: &[u8]) {
        for line in self.clean(bytes).split_inclusive('\n') {
            let has_ended = line.ends_with('\n');
            let line = line.trim_end_matches('\n');
            match self.entries.back_mut() {
                Some(Content::Other { text, .. }) if self.is_in_text => text.push_str(line),
                _ => self.other(line, Style::new()),
            }
            self.is_in_text = !has_ended;
        }
    }

    fn output(&mut self, bytes: &[u8]) {
        for line in self.clean(bytes).split_inclusive('\n') {
            let has_ended = line.ends_with('\n');
            let line = line.trim_end_matches('\n');
            match self.entries.back_mut() {
                Some(Content::Output { text, .. }) if self.is_inside => text.push_str(line),
                _ => self.push(Content::Output { text: line.into(), continues: self.is_inside }),
            }
            self.is_inside = !has_ended;
        }
    }

    pub fn notice(&mut self, text: &str) {
        self.other(&format!("--- {text}"), Style::new().fg(Color::DarkGray));
    }

    pub fn error(&mut self, text: &str) {
        self.other(&format!("--- {text}"), Style::new().fg(Color::Red));
    }

    pub fn typed(&mut self, text: &str) {
        self.other(text, Style::new().fg(Color::Cyan));
    }

    fn other(&mut self, text: &str, style: Style) {
        self.push(Content::Other { text: text.into(), style });
    }

    fn push(&mut self, content: Content) {
        self.is_in_text = false;
        self.entries.push_back(content);
        if self.entries.len() > MAX_ENTRIES {
            self.entries.pop_front();
            self.first += 1;
            self.paused = self.paused.map(|last| last.max(self.first));
        }
    }

    fn clean(&mut self, bytes: &[u8]) -> String {
        let mut bytes = [&std::mem::take(&mut self.cut), bytes].concat();
        if let Err(error) = str::from_utf8(&bytes)
            && error.error_len().is_none()
        {
            self.cut = bytes.split_off(error.valid_up_to());
        }
        let mut text = String::new();
        for c in String::from_utf8_lossy(&bytes).chars() {
            match (self.escape, c) {
                (Escape::None, '\x1b') => self.escape = Escape::Start,
                (Escape::None, '\t') => text.push_str("    "),
                (Escape::None, c) if c == '\n' || !c.is_control() => text.push(c),
                (Escape::None, _) => {}
                (Escape::Start, '[') => self.escape = Escape::Sequence,
                (Escape::Start, _) | (Escape::Sequence, '@'..='~') => self.escape = Escape::None,
                (Escape::Sequence, _) => {}
            }
        }
        text
    }

    pub fn next_stream(&mut self) {
        self.stream = match self.stream {
            Stream::Both => Stream::Logs,
            Stream::Logs => Stream::Output,
            Stream::Output => Stream::Both,
        };
    }

    /// From all of them to only errors, and around.
    pub fn next_level(&mut self) {
        self.level = match self.level {
            None => Some(Level::Debug),
            Some(Level::Error) => None,
            Some(level) => Level::ALL.iter().rev().find(|next| **next < level).copied(),
        };
    }

    pub fn module(&self) -> &str {
        &self.module
    }

    pub fn set_module(&mut self, module: String) {
        self.module = module;
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    pub fn set_pattern(&mut self, pattern: String) {
        self.pattern = pattern;
    }

    pub fn toggle_pause(&mut self) {
        self.paused = if self.paused.is_some() || self.entries.is_empty() { None } else { Some(self.end() - 1) };
    }

    pub fn scroll_page(&mut self, pages: isize) {
        let page = usize::from(self.size.1).saturating_sub(1).max(1);
        let last = self.paused.unwrap_or(self.end().saturating_sub(1));
        if pages < 0 {
            let earlier = self.before(last).nth(page - 1);
            // Stays where the first entries fill the screen.
            let fills = |last: &u64| self.collect(*last).len() >= usize::from(self.size.1);
            let first_full = || (last.saturating_sub(page as u64).max(self.first)..=last).find(fills);
            self.paused = earlier.filter(fills).or_else(first_full).or(self.paused);
        } else {
            let after = (last + 1..self.end()).filter(|n| self.is_shown(*n)).nth(page - 1);
            self.paused = after.filter(|n| (n + 1..self.end()).any(|n| self.is_shown(n)));
        }
    }

    /// The number after that of the last entry.
    fn end(&self) -> u64 {
        self.first + self.entries.len() as u64
    }

    fn entry(&self, number: u64) -> &Content {
        &self.entries[(number - self.first) as usize]
    }

    /// Those that are shown, from the last one before `number`.
    fn before(&self, number: u64) -> impl Iterator<Item = u64> {
        (self.first..number).rev().filter(|n| self.is_shown(*n))
    }

    fn is_shown(&self, number: u64) -> bool {
        match self.entry(number) {
            Content::Log(log) => {
                self.stream != Stream::Output
                    && self.level.is_none_or(|level| log.level <= level)
                    && log.module.contains(&self.module)
                    && log.text.contains(&self.pattern)
            }
            Content::Output { text, .. } => self.stream != Stream::Logs && text.contains(&self.pattern),
            Content::Other { .. } => true,
        }
    }

    fn text_of(&self, number: u64) -> (String, Style) {
        match self.entry(number) {
            Content::Log(log) => {
                let style = match log.level {
                    Level::Error => Style::new().fg(Color::Red),
                    Level::Warn => Style::new().fg(Color::Yellow),
                    Level::Info => Style::new(),
                    Level::Debug | Level::Trace => Style::new().fg(Color::DarkGray),
                };
                (log.to_string(), style)
            }
            Content::Output { text, .. } => (text.clone(), Style::new().fg(Color::Green)),
            Content::Other { text, style } => (text.clone(), *style),
        }
    }

    /// The rows that end with the entry `last`, at most as many as fit.
    fn collect(&self, last: u64) -> VecDeque<Line<'static>> {
        let (width, height) = (usize::from(self.size.0), usize::from(self.size.1));
        let mut lines = VecDeque::new();
        let mut rest = String::new();
        for number in self.before(last + 1) {
            let (mut text, style) = self.text_of(number);
            text.push_str(&std::mem::take(&mut rest));
            // Logs that came within the line are not between its parts here.
            if self.stream == Stream::Output && matches!(self.entry(number), Content::Output { continues: true, .. }) {
                rest = text;
                continue;
            }
            for row in rows(&text, width).into_iter().rev() {
                lines.push_front(Line::styled(text[row].to_string(), style));
            }
            if lines.len() >= height {
                break;
            }
        }
        while lines.len() > height {
            lines.pop_front();
        }
        lines
    }

    pub fn lines(&mut self, width: u16, height: u16) -> Vec<Line<'static>> {
        self.size = (width, height);
        if self.entries.is_empty() {
            return Vec::new();
        }
        self.collect(self.paused.unwrap_or(self.end() - 1)).into()
    }

    pub fn status(&self) -> String {
        let stream = match self.stream {
            Stream::Both => "logs and stdout",
            Stream::Logs => "logs",
            Stream::Output => "stdout",
        };
        let mut status = String::from(stream);
        if let Some(level) = self.level {
            status.push_str(&format!(" | {} and up", level.name()));
        }
        for (name, filter) in [("module", &self.module), ("text", &self.pattern)] {
            if !filter.is_empty() {
                status.push_str(&format!(" | {name} `{filter}`"));
            }
        }
        if self.dropped != 0 {
            status.push_str(&format!(" | {} dropped", self.dropped));
        }
        if let Some(last) = self.paused {
            status.push_str(&format!(" | paused, {} more", self.end() - 1 - last));
        }
        status
    }
}

/// The parts of `text` that fit into rows of `width`: one, if it is empty.
pub fn rows(text: &str, width: usize) -> Vec<Range<usize>> {
    let mut rows = Vec::new();
    let (mut start, mut used) = (0, 0);
    for (at, c) in text.char_indices() {
        let len = if c.is_ascii() { 1 } else { Span::raw(&text[at..at + c.len_utf8()]).width() };
        if used + len > width && at != start {
            rows.push(start..at);
            (start, used) = (at, 0);
        }
        used += len;
    }
    rows.push(start..text.len());
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log(level: Level, module: &str, text: &str) -> Message {
        Message::Log(Log { time: 0, level, module: module.into(), line: 1, text: text.into() })
    }

    fn shown(view: &mut View, height: u16) -> Vec<String> {
        view.lines(80, height).iter().map(|line| line.to_string().replace("   0.000000 ", "")).collect()
    }

    #[test]
    fn lines_are_cut_into_rows() {
        let cut = |text: &'static str, width| rows(text, width).into_iter().map(|row| &text[row]).collect::<Vec<_>>();
        assert_eq!(cut("", 3), [""]);
        assert_eq!(cut("abcdefg", 3), ["abc", "def", "g"]);
        assert_eq!(cut("あいう", 4), ["あい", "う"]);
        assert_eq!(cut("あ", 1), ["あ"]);
    }

    #[test]
    fn streams_and_filters() {
        let mut view = View::default();
        view.message(Message::Output(b"na\x1b[1mme".to_vec()));
        view.message(log(Level::Info, "app::a", "one"));
        view.message(Message::Output(b"? \r\nx".to_vec()));
        view.message(log(Level::Error, "app::b", "two"));
        let all = ["name", "INFO  app::a: one", "? ", "x", "ERROR app::b: two"];
        assert_eq!(shown(&mut view, 9), all);
        assert_eq!(shown(&mut view, 2), all[3..]);
        view.next_stream();
        assert_eq!(shown(&mut view, 9), [all[1], all[4]]);
        view.set_module("::b".into());
        assert_eq!(shown(&mut view, 9), [all[4]]);
        view.set_module(String::new());
        view.set_pattern("one".into());
        assert_eq!(shown(&mut view, 9), [all[1]]);
        view.set_pattern(String::new());
        view.next_level();
        view.next_level();
        view.next_level();
        assert_eq!(shown(&mut view, 9), [all[4]]);
        view.next_stream();
        assert_eq!(shown(&mut view, 9), ["name? ", "x"]);
    }

    #[test]
    fn text_is_put_together() {
        let mut view = View::default();
        for piece in "panicked: あ\nmore".as_bytes().chunks(4) {
            view.text(piece);
        }
        view.notice("gone");
        view.text(b"next");
        assert_eq!(shown(&mut view, 9), ["panicked: あ", "more", "--- gone", "next"]);
    }

    #[test]
    fn a_paused_view_stays() {
        let mut view = View::default();
        for n in 0..20 {
            view.text(format!("{n}\n").as_bytes());
        }
        assert_eq!(shown(&mut view, 3), ["17", "18", "19"]);
        view.toggle_pause();
        view.text(b"20\n");
        assert_eq!(shown(&mut view, 3), ["17", "18", "19"]);
        view.scroll_page(-1);
        assert_eq!(shown(&mut view, 3), ["15", "16", "17"]);
        for _ in 0..20 {
            view.scroll_page(-1);
        }
        assert_eq!(shown(&mut view, 3), ["0", "1", "2"]);
        view.scroll_page(1);
        assert_eq!(shown(&mut view, 3), ["2", "3", "4"]);
        for _ in 0..20 {
            view.scroll_page(1);
        }
        view.text(b"21\n");
        assert_eq!(shown(&mut view, 3), ["19", "20", "21"]);
    }
}
