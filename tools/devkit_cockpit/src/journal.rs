/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the program sent, as rows of a list, and which of them are shown.
 */

use std::rc::Rc;

use devkit_console_protocol::decoder::Log;
use devkit_console_protocol::reader::{Filter, Item, Notice};
use lorius::Keyed;

use crate::report::Report;

/// How many rows are kept, and how many more it takes to drop the oldest.
const KEPT: usize = 50_000;
const SPARE: usize = 5_000;

/// The texts are without the end of the line.
#[derive(Clone, PartialEq, Debug)]
pub enum Content {
    Log(Log),
    /// Of the standard output.
    Output(String),
    /// What is in no packet.
    Text(String),
    /// What the user gave the program.
    Typed(String),
    Report(Report),
    /// What happened to the program or its port.
    Break(String),
    /// What the program did not send.
    Notice(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub number: u64,
    pub content: Content,
}

impl Keyed for Row {
    type Key = u64;

    fn key(&self) -> u64 {
        self.number
    }
}

/// Of the rows shown. Another one is there after each change.
#[derive(Clone)]
pub struct Rows(pub Rc<Vec<Rc<Row>>>);

impl PartialEq for Rows {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone, PartialEq, Default)]
pub struct View {
    pub filter: Filter,
    /// A part of the line or the module, in small letters or capitals.
    pub text: String,
}

impl View {
    fn shows(&self, row: &Row) -> bool {
        let has = |text: &str| self.text.is_empty() || text.to_lowercase().contains(&self.text.to_lowercase());
        match &row.content {
            Content::Log(log) => {
                let is_severe = self.filter.level.is_none_or(|level| log.level <= level);
                !self.filter.hides_logs && is_severe && (has(&log.text) || has(&log.module))
            }
            Content::Output(text) => !self.filter.hides_output && has(text),
            Content::Text(text) | Content::Typed(text) | Content::Notice(text) => has(text),
            Content::Report(report) => has(&report.text()),
            Content::Break(_) => true,
        }
    }
}

#[derive(Default)]
pub struct Journal {
    rows: Vec<Rc<Row>>,
    shown: Rc<Vec<Rc<Row>>>,
    view: View,
    next: u64,
    /// The bytes of the last row, if its line goes on.
    unfinished: Option<Vec<u8>>,
}

impl Journal {
    pub fn shown(&self) -> Rows {
        Rows(self.shown.clone())
    }

    pub fn set_view(&mut self, view: View) {
        if view != self.view {
            self.view = view;
            self.show_again();
        }
    }

    pub fn clear(&mut self) {
        self.rows.clear();
        self.unfinished = None;
        self.show_again();
    }

    pub fn add(&mut self, item: Item) {
        match item {
            Item::Output(bytes) => self.add_bytes(Content::Output, &bytes),
            Item::Text(bytes) => self.add_bytes(Content::Text, &bytes),
            Item::Log(log) => self.put(Content::Log(log)),
            Item::Calls(lines) => self.add_report(&lines),
            Item::Notice(Notice::Restarted) => self.put(Content::Break("Started again".into())),
            Item::Notice(notice @ (Notice::Flashing | Notice::PortGone | Notice::Ended { .. })) => {
                self.put(Content::Break(capitalized(&notice.to_string())));
            }
            Item::Notice(notice) => self.put(Content::Notice(notice.to_string())),
        }
    }

    /// Adds what the program did not send.
    pub fn put(&mut self, content: Content) {
        self.unfinished = None;
        self.push(content);
        self.drop_oldest();
    }

    fn add_bytes(&mut self, kind: fn(String) -> Content, bytes: &[u8]) {
        let is_same_kind = |content: &Content| {
            std::mem::discriminant(content) == std::mem::discriminant(&kind(String::new()))
        };
        for part in bytes.split_inclusive(|&byte| byte == b'\n') {
            let goes_on = self.unfinished.is_some() && self.rows.last().is_some_and(|row| is_same_kind(&row.content));
            let mut line = self.unfinished.take().filter(|_| goes_on).unwrap_or_default();
            line.extend(part);
            let text = String::from_utf8_lossy(&line).trim_end_matches(['\r', '\n']).to_string();
            if goes_on {
                self.take_last();
            }
            self.push(kind(text));
            self.unfinished = (!part.ends_with(b"\n")).then_some(line);
        }
        self.drop_oldest();
    }

    /// Takes the place of the text that led to the `calls`.
    fn add_report(&mut self, calls: &[String]) {
        let texts = self.rows.iter().rev().map_while(|row| match &row.content {
            Content::Text(text) => Some(text.clone()),
            _ => None,
        });
        let mut texts: Vec<_> = texts.collect();
        texts.reverse();
        let start = Report::start(&texts).unwrap_or(texts.len());
        let report = Report::new(&texts[start..], calls);
        (start..texts.len()).for_each(|_| self.take_last());
        self.put(Content::Report(report));
    }

    fn push(&mut self, content: Content) {
        let row = Rc::new(Row { number: self.next, content });
        self.next += 1;
        if self.view.shows(&row) {
            Rc::make_mut(&mut self.shown).push(row.clone());
        }
        self.rows.push(row);
    }

    /// The next row gets its number.
    fn take_last(&mut self) {
        let Some(last) = self.rows.pop() else { return };
        self.next = last.number;
        if self.shown.last().is_some_and(|shown| shown.number == last.number) {
            Rc::make_mut(&mut self.shown).pop();
        }
    }

    fn drop_oldest(&mut self) {
        if self.rows.len() > KEPT + SPARE {
            self.rows.drain(..self.rows.len() - KEPT);
            let first = self.rows[0].number;
            Rc::make_mut(&mut self.shown).retain(|row| row.number >= first);
        }
    }

    fn show_again(&mut self) {
        self.shown = Rc::new(self.rows.iter().filter(|row| self.view.shows(row)).cloned().collect());
    }
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

#[cfg(test)]
mod tests {
    use devkit_console_protocol::decoder::Level;

    use super::*;

    fn log(level: Level, module: &str, text: &str) -> Item {
        Item::Log(Log { time: 1_500_000, level, module: module.into(), line: 1, text: text.into() })
    }

    fn texts(journal: &Journal) -> Vec<String> {
        let text = |row: &Rc<Row>| match &row.content {
            Content::Log(log) => log.text.clone(),
            Content::Report(report) => report.title.clone(),
            Content::Output(text) | Content::Text(text) | Content::Typed(text) => text.clone(),
            Content::Break(text) | Content::Notice(text) => text.clone(),
        };
        journal.shown().0.iter().map(text).collect()
    }

    #[test]
    fn a_row_of_output_is_a_line() {
        let mut journal = Journal::default();
        journal.add(Item::Output(b"na".to_vec()));
        let before = journal.shown();
        journal.add(Item::Output(b"me? \xe3\x81".to_vec()));
        journal.add(Item::Output(b"\x82\r\nmore\n".to_vec()));
        assert_eq!(texts(&journal), ["name? \u{3042}", "more"]);
        assert_eq!(before.0[0].content, Content::Output("na".into()));
        journal.add(Item::Output(b"cut".to_vec()));
        journal.add(log(Level::Info, "app", "one\ntwo"));
        journal.add(Item::Output(b"off\n".to_vec()));
        journal.add(Item::Text(b"raw\n".to_vec()));
        journal.put(Content::Typed("typed".into()));
        assert_eq!(texts(&journal)[2..], ["cut", "one\ntwo", "off", "raw", "typed"]);
        assert!(journal.shown().0.windows(2).all(|pair| pair[0].number < pair[1].number));
    }

    #[test]
    fn a_view_is_for_what_comes_and_what_is_there() {
        let mut journal = Journal::default();
        let fill = |journal: &mut Journal| {
            journal.add(log(Level::Warn, "app::a", "Hot"));
            journal.add(log(Level::Debug, "app::hot", "warm"));
            journal.add(Item::Output(b"cold\n".to_vec()));
        };
        fill(&mut journal);
        let level = Filter { level: Some(Level::Info), ..Filter::default() };
        journal.set_view(View { filter: level, text: String::new() });
        assert_eq!(texts(&journal), ["Hot", "cold"]);
        journal.set_view(View { filter: Filter::default(), text: "HOT".into() });
        fill(&mut journal);
        assert_eq!(texts(&journal), ["Hot", "warm"].repeat(2));
        // A line that is only found once there is more of it.
        journal.add(Item::Output(b"h".to_vec()));
        journal.add(Item::Output(b"ot".to_vec()));
        journal.add(Item::Output(b"\n".to_vec()));
        assert_eq!(texts(&journal).len(), 5);
        journal.clear();
        assert_eq!(texts(&journal), [""; 0]);
    }

    #[test]
    fn a_report_takes_the_place_of_its_text() {
        let mut journal = Journal::default();
        journal.add(Item::Text(b"boot\n".to_vec()));
        journal.add(Item::Text(b"panicked at src/main.rs:5:9:\nfull\nPC 00000000\n".to_vec()));
        journal.add(Item::Calls(vec!["00000000 app::main at src/main.rs:5".into()]));
        journal.add(Item::Text(b"after\n".to_vec()));
        journal.add(Item::Notice(Notice::Restarted));
        assert_eq!(texts(&journal), ["boot", "Panicked at src/main.rs:5", "after", "Started again"]);
        journal.set_view(View { text: "app::main".into(), ..View::default() });
        assert_eq!(texts(&journal), ["Panicked at src/main.rs:5", "Started again"]);
    }

    #[test]
    fn the_oldest_are_dropped() {
        let mut journal = Journal::default();
        (0..=KEPT + SPARE).for_each(|i| journal.add(Item::Output(format!("{i}\n").into_bytes())));
        assert_eq!(texts(&journal).len(), KEPT);
        assert_eq!(texts(&journal)[KEPT - 1], (KEPT + SPARE).to_string());
    }
}
