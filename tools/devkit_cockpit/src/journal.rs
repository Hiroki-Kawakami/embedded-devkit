/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the program sent, as rows of a list, and which of them are shown.
 */

use std::rc::Rc;

use devkit_console_protocol::reader::{Filter, Item};
use lorius::Keyed;

/// How many rows are kept, and how many more it takes to drop the oldest.
const KEPT: usize = 50_000;
const SPARE: usize = 5_000;

#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub number: u64,
    /// What it is of, or `None` for a remark of the cockpit itself. The bytes of
    /// output are only in `text`.
    pub item: Option<Rc<Item>>,
    /// Without the end of the line.
    pub text: String,
    /// Whether it is the first line of the item.
    pub is_first: bool,
    /// Whether it is of a panic or a fault, with the calls that led to it.
    pub is_report: bool,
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
    /// A part of the line, in small letters or capitals.
    pub text: String,
}

impl View {
    fn shows(&self, row: &Row) -> bool {
        row.item.as_ref().is_none_or(|item| self.filter.shows(item))
            && (self.text.is_empty() || row.text.to_lowercase().contains(&self.text.to_lowercase()))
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
            Item::Output(bytes) => self.add_bytes(Item::Output(Vec::new()), &bytes),
            Item::Text(bytes) => self.add_bytes(Item::Text(Vec::new()), &bytes),
            Item::Log(log) => {
                let text = log.text.clone();
                self.add_lines(Some(Item::Log(log)), text.split('\n'), false);
            }
            Item::Calls(lines) => {
                self.mark_report();
                let texts = lines.clone();
                self.add_lines(Some(Item::Calls(lines)), texts.iter().map(|line| &line[..]), true);
            }
            Item::Notice(notice) => {
                let text = notice.to_string();
                self.add_lines(Some(Item::Notice(notice)), text.split('\n'), false);
            }
        }
        self.drop_oldest();
    }

    /// Adds a line that the program did not send.
    pub fn remark(&mut self, text: &str) {
        self.add_lines(None, text.split('\n'), false);
        self.drop_oldest();
    }

    fn add_lines<'a>(&mut self, item: Option<Item>, lines: impl Iterator<Item = &'a str>, is_report: bool) {
        self.unfinished = None;
        let item = item.map(Rc::new);
        for (at, line) in lines.enumerate() {
            let text = line.trim_end_matches('\r').into();
            self.push(Row { number: 0, item: item.clone(), text, is_first: at == 0, is_report });
        }
    }

    /// `kind` is what an item of the same kind without bytes is.
    fn add_bytes(&mut self, kind: Item, bytes: &[u8]) {
        let kind = Rc::new(kind);
        for part in bytes.split_inclusive(|&byte| byte == b'\n') {
            let last = self.rows.last().filter(|row| row.item.as_deref() == Some(&kind));
            let goes_on = last.is_some() && self.unfinished.is_some();
            let mut line = self.unfinished.take().filter(|_| goes_on).unwrap_or_default();
            line.extend(part);
            let text = String::from_utf8_lossy(&line).trim_end_matches(['\r', '\n']).to_string();
            let row = Row { number: 0, item: Some(kind.clone()), text, is_first: true, is_report: false };
            if goes_on { self.replace_last(row) } else { self.push(row) }
            self.unfinished = (!part.ends_with(b"\n")).then_some(line);
        }
    }

    fn push(&mut self, row: Row) {
        let row = Rc::new(Row { number: self.next, ..row });
        self.next += 1;
        if self.view.shows(&row) {
            Rc::make_mut(&mut self.shown).push(row.clone());
        }
        self.rows.push(row);
    }

    fn replace_last(&mut self, row: Row) {
        let Some(last) = self.rows.pop() else { return };
        self.next = last.number;
        if self.shown.last().is_some_and(|shown| shown.number == last.number) {
            Rc::make_mut(&mut self.shown).pop();
        }
        self.push(row);
    }

    /// Marks the lines before the calls that a report has led to.
    fn mark_report(&mut self) {
        let is_text = |row: &&mut Rc<Row>| matches!(row.item.as_deref(), Some(Item::Text(_)));
        for row in self.rows.iter_mut().rev().take_while(is_text) {
            Rc::make_mut(row).is_report = true;
        }
        self.show_again();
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

#[cfg(test)]
mod tests {
    use devkit_console_protocol::decoder::{Level, Log};
    use devkit_console_protocol::reader::Notice;

    use super::*;

    pub fn log(level: Level, module: &str, text: &str) -> Item {
        Item::Log(Log { time: 1_500_000, level, module: module.into(), line: 1, text: text.into() })
    }

    fn texts(journal: &Journal) -> Vec<String> {
        journal.shown().0.iter().map(|row| row.text.clone()).collect()
    }

    #[test]
    fn a_row_is_a_line() {
        let mut journal = Journal::default();
        journal.add(Item::Output(b"na".to_vec()));
        let before = journal.shown();
        journal.add(Item::Output(b"me? \xe3\x81".to_vec()));
        journal.add(Item::Output(b"\x82\r\nmore\n".to_vec()));
        assert_eq!(texts(&journal), ["name? \u{3042}", "more"]);
        assert_eq!((before.0.len(), &before.0[0].text[..]), (1, "na"));
        journal.add(Item::Output(b"cut".to_vec()));
        journal.add(log(Level::Info, "app", "one\ntwo"));
        journal.add(Item::Output(b"off\n".to_vec()));
        journal.add(Item::Text(b"raw\n".to_vec()));
        journal.remark("> typed");
        assert_eq!(texts(&journal)[2..], ["cut", "one", "two", "off", "raw", "> typed"]);
        let rows = journal.shown().0;
        assert_eq!(rows.iter().map(|row| row.is_first).collect::<Vec<_>>()[3..5], [true, false]);
        assert!(rows.windows(2).all(|pair| pair[0].number < pair[1].number));
    }

    #[test]
    fn a_view_is_for_what_comes_and_what_is_there() {
        let mut journal = Journal::default();
        let fill = |journal: &mut Journal| {
            journal.add(log(Level::Warn, "app::a", "Hot"));
            journal.add(log(Level::Debug, "app::b", "hot too"));
            journal.add(Item::Output(b"cold\n".to_vec()));
        };
        fill(&mut journal);
        let level = Filter { level: Some(Level::Info), ..Filter::default() };
        journal.set_view(View { filter: level, text: String::new() });
        assert_eq!(texts(&journal), ["Hot", "cold"]);
        journal.set_view(View { filter: Filter::default(), text: "HOT".into() });
        fill(&mut journal);
        assert_eq!(texts(&journal), ["Hot", "hot too"].repeat(2));
        // A line that is only found once there is more of it.
        journal.add(Item::Output(b"h".to_vec()));
        journal.add(Item::Output(b"ot".to_vec()));
        journal.add(Item::Output(b"\n".to_vec()));
        assert_eq!(texts(&journal).len(), 5);
        journal.clear();
        assert_eq!(texts(&journal), [""; 0]);
    }

    #[test]
    fn a_report_is_marked_with_its_calls() {
        let mut journal = Journal::default();
        journal.add(Item::Text(b"boot\n".to_vec()));
        journal.add(Item::Notice(Notice::Restarted));
        journal.add(Item::Text(b"panicked\nPC 0\n".to_vec()));
        journal.add(Item::Calls(vec!["inner".into(), "outer".into()]));
        journal.add(Item::Text(b"after\n".to_vec()));
        let marked = journal.shown().0.iter().map(|row| row.is_report).collect::<Vec<_>>();
        assert_eq!(marked, [false, false, true, true, true, true, false]);
    }

    #[test]
    fn the_oldest_are_dropped() {
        let mut journal = Journal::default();
        (0..=KEPT + SPARE).for_each(|i| journal.add(Item::Output(format!("{i}\n").into_bytes())));
        assert_eq!(texts(&journal).len(), KEPT);
        assert_eq!(texts(&journal)[KEPT - 1], (KEPT + SPARE).to_string());
    }
}
