/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The log: all that the program sends, in the order it comes, and a field for
 * its standard input.
 */

use std::cell::RefCell;
use std::rc::Rc;

use devkit_console_protocol::decoder::Level;
use devkit_console_protocol::reader::{Filter, Item};
use lorius::kit::{Theme, TooltipExt, button, checkbox, choice, divider, icons, select, text_field, theme};
use lorius::*;

use crate::connection::Connection;
use crate::journal::{Journal, Row, Rows, View};

const TIME: f32 = 92.0;
const LEVEL: f32 = 44.0;
const MODULE: f32 = 168.0;

/// Of a window. Clones are the same one.
#[derive(Clone)]
pub struct Log {
    journal: Rc<RefCell<Journal>>,
    rows: State<Rows>,
    view: State<View>,
    follows: State<bool>,
    list: NodeHandle,
}

impl Log {
    pub fn new(cx: &mut InitCx, filter: Filter) -> Self {
        let view = View { filter, ..View::default() };
        let mut journal = Journal::default();
        journal.set_view(view.clone());
        Self {
            rows: state(journal.shown()),
            journal: Rc::new(RefCell::new(journal)),
            view: state(view),
            follows: state(true),
            list: cx.node_handle(),
        }
    }

    pub fn change(&self, change: impl FnOnce(&mut Journal)) {
        change(&mut self.journal.borrow_mut());
        self.rows.set(self.journal.borrow().shown());
        self.follow();
    }

    fn set_view(&self, change: impl FnOnce(&mut View)) {
        self.view.update(change);
        self.change(|journal| journal.set_view(self.view.get()));
    }

    fn follow(&self) {
        if self.follows.get() {
            self.list.scroll_to(ScrollTarget::End);
        }
    }
}

pub struct LogView {
    pub log: Log,
    pub connection: Rc<Connection>,
}

impl Component for LogView {
    type State = State<String>;

    fn init(&self, _: &mut InitCx) -> State<String> {
        state(String::new())
    }

    fn view(&self, typed: &State<String>, cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let rows = cx.read(&self.log.rows).0;
        column([
            self.tools(&theme, cx),
            divider(),
            collection(rows, ListLayout::rows(theme.mono.line_height + 4.0), |row, cx| line(row, cx))
                .label("Log")
                .track(&self.log.list)
                .text_style(theme.mono)
                .grow(1.0),
            divider(),
            self.input(typed, &theme, cx),
        ])
    }
}

impl LogView {
    fn tools(&self, theme: &Theme, cx: &mut ViewCx) -> Element {
        let View { filter, text } = cx.read(&self.log.view);
        let levels = Level::ALL.map(|level| choice(Some(level), level.name()));
        let change = |set: fn(&mut View, bool)| {
            let log = self.log.clone();
            move |on: bool, _: &mut EventCx| log.set_view(|view| set(view, on))
        };
        let (by_level, by_module, by_text) = (self.log.clone(), self.log.clone(), self.log.clone());
        let (following, cleared) = (self.log.clone(), self.log.clone());
        row([
            select(filter.level, [choice(None, "All levels")].into_iter().chain(levels))
                .label("Level")
                .on_change(move |level, _| by_level.set_view(|view| view.filter.level = level))
                .width(112.0),
            text_field(filter.module)
                .placeholder("Module")
                .on_change(move |module, _| by_module.set_view(|view| view.filter.module = module.into()))
                .width(120.0),
            text_field(text)
                .placeholder("Search")
                .leading(icon(icons::SEARCH))
                .on_change(move |text, _| by_text.set_view(|view| view.text = text.into()))
                .width(80.0)
                .grow(1.0),
            checkbox("Logs", !filter.hides_logs).on_change(change(|view, on| view.filter.hides_logs = !on)),
            checkbox("Output", !filter.hides_output).on_change(change(|view, on| view.filter.hides_output = !on)),
            button("")
                .quiet()
                .icon(icons::ARROW_BAR_TO_DOWN)
                .label("Follow")
                .tooltip("Keep the newest line in sight")
                .selected(cx.read(&self.log.follows))
                .on_press(move |_| {
                    following.follows.update(|on| *on = !*on);
                    following.follow();
                }),
            button("")
                .quiet()
                .icon(icons::TRASH)
                .label("Clear")
                .tooltip("Clear the log")
                .on_press(move |_| cleared.change(Journal::clear)),
        ])
        .align(Align::Center)
        .gap(theme.gap)
        .padding(theme.gap)
    }

    fn input(&self, typed: &State<String>, theme: &Theme, cx: &mut ViewCx) -> Element {
        let (typing, given) = (typed.clone(), typed.clone());
        let (log, connection) = (self.log.clone(), self.connection.clone());
        let field = text_field(cx.read(typed))
            .placeholder("Standard input")
            .on_change(move |text, _| typing.set(text.into()))
            .on_submit(move |_| {
                let line = given.get();
                given.set(String::new());
                let sent = connection.input(&line);
                log.change(|journal| {
                    journal.remark(&format!("> {line}"));
                    if let Err(error) = sent {
                        journal.remark(&error);
                    }
                });
            });
        row([field.grow(1.0)]).padding(theme.gap)
    }
}

fn line(line: &Row, cx: &mut ViewCx) -> Element {
    let theme = theme(cx);
    let colors = &theme.colors;
    let shown = |content: &str| text(content).max_lines(1);
    let message = shown(&line.text).selectable().grow(1.0);
    let (content, color) = match line.item.as_deref() {
        Some(Item::Log(log)) => {
            let color = match log.level {
                Level::Error => colors.danger,
                Level::Warn => colors.warn,
                Level::Info => colors.ink,
                Level::Debug => colors.ink_secondary,
                Level::Trace => colors.ink_faint,
            };
            let time = format!("{:4}.{:06}", log.time / 1_000_000, log.time % 1_000_000);
            let [time, level, module] =
                [&time, log.level.name(), &log.module].map(|text| shown(if line.is_first { text } else { "" }));
            let time = time.foreground(colors.ink_faint).width(TIME);
            let module = module.foreground(colors.ink_secondary).width(MODULE);
            (row([time, level.width(LEVEL), module, message]), color)
        }
        Some(Item::Output(_) | Item::Text(_)) => (row([message]), colors.ink),
        Some(Item::Calls(_)) => (row([message]), colors.ink_secondary),
        Some(Item::Notice(_)) | None => (row([message]), colors.ink_faint),
    };
    let content = content.align(Align::Center).gap(theme.gap).padding_xy(theme.gap, 0.0).foreground(color);
    if line.is_report { content.background(colors.danger.alpha(0.1)) } else { content }
}
