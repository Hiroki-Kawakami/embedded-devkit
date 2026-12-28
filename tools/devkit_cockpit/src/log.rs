/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The log: all that the program sends, in the order it comes, and a field for
 * its standard input.
 */

use std::cell::RefCell;
use std::rc::Rc;

use devkit_console_protocol::decoder::{Level, Log as Entry};
use devkit_console_protocol::reader::Filter;
use lorius::kit::{Theme, TooltipExt, button, choice, copy_menu, divider, icons, select, text_field, theme};
use lorius::gfx::{Color, Point};
use lorius::*;

use crate::connection::Connection;
use crate::journal::{Content, Journal, Row, Rows, View};
use crate::look::{bold, header, icon_button, title};
use crate::report::{Call, Calls, Report};

const TIME: f32 = 62.0;
const LEVEL: f32 = 12.0;
const MODULE: f32 = 140.0;

/// Of a window. Clones are the same one.
#[derive(Clone)]
pub struct Log {
    journal: Rc<RefCell<Journal>>,
    rows: State<Rows>,
    view: State<View>,
    is_at_end: State<bool>,
    list: NodeHandle,
}

impl Log {
    /// The module of the filter is what is searched for at first.
    pub fn new(cx: &mut InitCx, filter: Filter) -> Self {
        let text = filter.module.clone();
        let view = View { filter: Filter { module: String::new(), ..filter }, text };
        let mut journal = Journal::default();
        journal.set_view(view.clone());
        Self {
            rows: state(journal.shown()),
            journal: Rc::new(RefCell::new(journal)),
            view: state(view),
            is_at_end: state(true),
            list: cx.node_handle(),
        }
    }

    pub fn change(&self, change: impl FnOnce(&mut Journal)) {
        change(&mut self.journal.borrow_mut());
        self.rows.set(self.journal.borrow().shown());
    }

    /// Adds what the program did not send.
    pub fn put(&self, content: Content) {
        self.change(|journal| journal.put(content));
    }

    fn set_view(&self, change: impl FnOnce(&mut View)) {
        self.view.update(change);
        self.change(|journal| journal.set_view(self.view.get()));
    }
}

pub struct LogView {
    pub log: Log,
    pub connection: Rc<Connection>,
    /// Closes it, while it is below a tool.
    pub on_close: Option<Rc<dyn Fn()>>,
}

impl Component for LogView {
    type State = State<String>;

    fn init(&self, _: &mut InitCx) -> State<String> {
        state(String::new())
    }

    fn view(&self, typed: &State<String>, cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let rows = cx.read(&self.log.rows).0;
        let (seen, list) = (self.log.is_at_end.clone(), self.log.list.clone());
        let newest: Element = if cx.read(&self.log.is_at_end) {
            empty()
        } else {
            let edges = Edges { left: Some(0.0), right: Some(0.0), bottom: Some(12.0), top: None };
            let newest = button("Newest")
                .icon(icons::ARROW_DOWN)
                .radius(14.0)
                .height(28.0)
                .background(theme.colors.float)
                .shadow(Point { x: 0.0, y: 4.0 }, 14.0, theme.gloss.shadow)
                .on_press(move |_| list.scroll_to(ScrollTarget::end()));
            row([newest]).justify(Justify::Center).absolute(edges)
        };
        column([
            self.tools(&theme, cx),
            divider(),
            column([
                collection(rows, ListLayout::fitted_rows(), |row, cx| line(row, cx))
                    .follow_end()
                    .on_scroll(move |at, _| seen.set(at.is_at_end()))
                    .label("Log")
                    .track(&self.log.list)
                    .text_style(theme.mono)
                    .padding_xy(0.0, 6.0)
                    .context_menu(copy_menu)
                    .grow(1.0),
                newest,
            ])
            .background(theme.colors.well)
            .grow(1.0),
            divider(),
            self.input(typed, &theme, cx),
        ])
    }
}

impl LogView {
    fn tools(&self, theme: &Theme, cx: &mut ViewCx) -> Element {
        let View { filter, text } = cx.read(&self.log.view);
        let levels = [
            choice(None, "All levels"),
            choice(Some(Level::Debug), "Debug and up"),
            choice(Some(Level::Info), "Info and up"),
            choice(Some(Level::Warn), "Warnings, errors"),
            choice(Some(Level::Error), "Errors"),
        ];
        let level = filter.level.filter(|level| *level != Level::Trace);
        let toggle = |name: &str, is_on: bool, set: fn(&mut View)| {
            let log = self.log.clone();
            button(name).quiet().selected(is_on).on_press(move |_| log.set_view(set))
        };
        let (by_level, by_text, cleared) = (self.log.clone(), self.log.clone(), self.log.clone());
        let mut shown: Vec<Element> = vec![
            title("Log", theme.text),
            text_field(text)
                .placeholder("Text or module")
                .leading(icon(icons::SEARCH))
                .on_change(move |text, _| by_text.set_view(|view| view.text = text.into()))
                .width(300.0)
                .min_width(80.0)
                .shrink(1000.0),
            spacer(),
            select(level, levels)
                .label("Level")
                .on_change(move |level, _| by_level.set_view(|view| view.filter.level = level))
                .width(128.0),
            toggle("Logs", !filter.hides_logs, |view| view.filter.hides_logs ^= true),
            toggle("Output", !filter.hides_output, |view| view.filter.hides_output ^= true),
            icon_button(icons::TRASH, "Clear the log").on_press(move |_| cleared.change(Journal::clear)),
        ];
        if let Some(close) = self.on_close.clone() {
            shown.push(icon_button(icons::X, "Hide the log here").on_press(move |_| close()));
        }
        header(shown)
    }

    fn input(&self, typed: &State<String>, theme: &Theme, cx: &mut ViewCx) -> Element {
        let (typing, given) = (typed.clone(), typed.clone());
        let (log, connection) = (self.log.clone(), self.connection.clone());
        let submit = move || {
            let line = given.get();
            given.set(String::new());
            let sent = connection.input(&line);
            log.put(Content::Typed(line));
            if let Err(error) = sent {
                log.put(Content::Notice(error));
            }
            log.list.scroll_to(ScrollTarget::end());
        };
        prompt(cx.read(typed), "Send a line to the program", theme)
            .on_change(move |text, _| typing.set(text.into()))
            .on_submit(move |_| submit())
    }
}

/// A line to type in, at the end of a region.
pub fn prompt(typed: String, placeholder: &str, theme: &Theme) -> Rc<TextInput> {
    text_input(typed)
        .placeholder(placeholder)
        .leading(text(">").foreground(theme.colors.ink_faint).text_style(theme.mono))
        .text_style(theme.mono)
        .placeholder_color(theme.colors.ink_faint)
        .background(theme.colors.well)
        .gap(8.0)
        .padding_xy(12.0, 0.0)
        .height(34.0)
}

fn line(line: &Row, cx: &mut ViewCx) -> Element {
    let theme = theme(cx);
    let colors = &theme.colors;
    match &line.content {
        Content::Log(log) => log_line(log, &theme),
        Content::Output(text) | Content::Text(text) => cells(empty(), "", colors.ink, "", text, colors.ink, &theme),
        Content::Typed(text) => cells(empty(), ">", colors.ink_faint, "", text, colors.accent, &theme),
        Content::Notice(text) => cells(empty(), "", colors.ink, "", text, colors.ink_faint, &theme),
        Content::Break(name) => {
            let side = || row([]).height(1.0).background(colors.line).grow(1.0);
            let name = text(name).foreground(colors.ink_faint).text_style(theme.text).shrink(1.0);
            row([side(), name, side()]).align(Align::Center).gap(10.0).padding_xy(14.0, 6.0)
        }
        Content::Report(report) => component(ReportView(report.clone())),
    }
}

fn log_line(log: &Entry, theme: &Theme) -> Element {
    let colors = &theme.colors;
    let (marked, color) = match log.level {
        Level::Error => (Some(colors.danger), colors.danger),
        Level::Warn => (Some(colors.warn), colors.warn),
        Level::Info => (None, colors.ink),
        Level::Debug => (None, colors.ink_secondary),
        Level::Trace => (None, colors.ink_faint),
    };
    let time = text(format!("{}.{:03}", log.time / 1_000_000, log.time / 1000 % 1000))
        .foreground(colors.ink_faint)
        .tooltip(format!("{}.{:06} s", log.time / 1_000_000, log.time % 1_000_000));
    let name = &log.level.name()[..1].to_uppercase();
    let line = cells(time, name, marked.unwrap_or(colors.ink_faint), &log.module, &log.text, color, theme);
    match marked {
        Some(color) => line.background(color.alpha(0.08)),
        None => line,
    }
}

fn cells(
    time: Element, level: &str, level_color: Color, module: &str, message: &str, color: Color, theme: &Theme,
) -> Rc<Flex> {
    // An empty text would be copied, with a tab after it.
    let filled = |shown: &str, element: Rc<Text>| -> Element { if shown.is_empty() { empty() } else { element } };
    let level = filled(level, text(level).foreground(level_color).text_style(bold(theme.mono)));
    let named = text(module).max_lines(1).foreground(theme.colors.ink_faint).grow(1.0);
    row([
        row([time]).justify(Justify::End).width(TIME),
        row([level]).width(LEVEL),
        row([filled(module, named.tooltip(module))]).width(MODULE).min_width(60.0).shrink(1.0),
        text(message).foreground(color).min_width(200.0).basis(0.0).grow(1.0),
    ])
    .selectable()
    .gap(10.0)
    .padding_insets(Insets { top: 1.0, right: 14.0, bottom: 1.0, left: 8.0 })
}

/// Of a panic or a fault.
struct ReportView(Report);

impl Component for ReportView {
    /// Which parts are unfolded: a group of calls by its place, and the registers
    /// after all of them.
    type State = State<Vec<usize>>;

    fn init(&self, _: &mut InitCx) -> Self::State {
        state(Vec::new())
    }

    fn view(&self, open: &Self::State, cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let colors = &theme.colors;
        let Report { title, message, calls, registers, .. } = &self.0;
        let unfolded = cx.read(open);
        let fold = |at: usize, name: String| {
            let (open, is_open) = (open.clone(), unfolded.contains(&at));
            let shown = if is_open { icons::CHEVRON_DOWN } else { icons::CHEVRON_RIGHT };
            row([icon(shown).size(12.0, 12.0), text(name)])
                .align(Align::Center)
                .gap(5.0)
                .padding_xy(16.0, 2.0)
                .foreground(colors.ink_faint)
                .when(Condition::HOVERED, |v| v.foreground(colors.ink))
                .on_press(move |_| {
                    open.update(|open| match open.iter().position(|other| *other == at) {
                        Some(found) => drop(open.remove(found)),
                        None => open.push(at),
                    })
                })
        };
        let copied = self.0.text();
        let heading = row([
            icon(icons::ALERT_OCTAGON).size(15.0, 15.0),
            text(title).selectable().grow(1.0).shrink(1.0),
            icon_button(icons::COPY, "Copy the report").on_press(move |cx| cx.copy(&copied)),
        ]);
        let heading = heading
            .align(Align::Center)
            .gap(7.0)
            .foreground(colors.danger)
            .text_style(bold(theme.text))
            .padding_insets(Insets { top: 8.0, right: 12.0, bottom: 0.0, left: 12.0 });
        let mut shown: Vec<Element> = vec![heading];
        if !message.is_empty() {
            let insets = Insets { top: 4.0, right: 12.0, bottom: 6.0, left: 34.0 };
            shown.push(text(message).selectable().text_style(bold(theme.mono)).padding_insets(insets));
        }
        for (at, group) in calls.iter().enumerate() {
            match group {
                Calls::One(call) => shown.push(call_line(call, &theme)),
                Calls::Library(name, calls) => {
                    let word = if calls.len() == 1 { "call" } else { "calls" };
                    shown.push(fold(at, format!("{} {word} in {name}", calls.len())));
                    if unfolded.contains(&at) {
                        shown.extend(calls.iter().map(|call| call_line(call, &theme)));
                    }
                }
                Calls::Remark(remark) => {
                    shown.push(text(remark).selectable().foreground(colors.ink_secondary).padding_xy(34.0, 2.0));
                }
            }
        }
        if !registers.is_empty() {
            shown.push(fold(calls.len(), "Registers".into()));
            if unfolded.contains(&calls.len()) {
                let registers = text(registers.join("\n")).selectable().text_style(theme.mono);
                shown.push(registers.foreground(colors.ink_secondary).padding_xy(34.0, 4.0));
            }
        }
        let end = Insets { bottom: 8.0, ..Insets::ZERO };
        let body = column([]).children(shown).padding_insets(end).grow(1.0).shrink(1.0);
        row([row([]).width(2.0).background(colors.danger), body.background(colors.danger.alpha(0.07))])
            .role("group")
            .label("Report")
            .text_style(theme.text)
            .padding_insets(Insets { top: 6.0, right: 14.0, bottom: 8.0, left: 8.0 })
    }
}

fn call_line(call: &Call, theme: &Theme) -> Element {
    let colors = &theme.colors;
    let mark: Element = if call.is_inlined { text("↳").foreground(colors.ink_faint) } else { empty() };
    row([
        mark,
        text(&call.function).max_lines(1).tooltip(&call.function).grow(1.0).shrink(1.0),
        text(&call.place).max_lines(1).foreground(colors.ink_faint).shrink(0.0),
    ])
    .selectable()
    .gap(8.0)
    .text_style(theme.mono)
    .padding_insets(Insets { top: 2.0, right: 12.0, bottom: 2.0, left: 34.0 })
    .when(Condition::HOVERED, |v| v.background(colors.strip))
}

#[cfg(test)]
mod tests {
    use lorius::automation::open;

    use super::*;

    #[test]
    fn a_report_is_copied_as_it_came() {
        let lines = ["fault in `main`".to_string(), "PC 40012a3c SP 800059d0".into()];
        let report = Report::new(&lines, &["40012a3c app::main at src/main.rs:5".into()]);
        let mut app = open(ReportView(report.clone()), 600.0, 300.0);
        app.find("button 'Copy the report'").click();
        assert_eq!(app.clipboard(), Some(report.text()));
    }
}
