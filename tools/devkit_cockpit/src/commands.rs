/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The commands of the program and of what runs it: a form for each, a line to
 * type them in, and what they answered.
 */

use std::rc::Rc;

use devkit_console_protocol::schema::{Argument, HELP, Kind, Schema};
use lorius::kit::{Theme, button, choice, copy_menu, divider, icons, select, text_field, theme};
use lorius::*;

use crate::connection::{self, Answered, Ask, Update, is_blank};
use crate::log::prompt;
use crate::look::{bold, header, icon_button, title};

/// Those that test programs have in common, whoever carries them out.
const TESTING: [&str; 6] = ["capture", "down", "move", "reset", "tap", "up"];
const KEPT: usize = 200;
const PICTURE: f32 = 132.0;

#[derive(Clone, PartialEq)]
struct Answer {
    text: String,
    kind: Option<String>,
    data: Rc<Vec<u8>>,
    picture: Option<Image>,
}

#[derive(Clone, PartialEq)]
struct Entry {
    number: u64,
    line: String,
    /// `None` until it is there.
    result: Option<Result<Answer, String>>,
}

impl Keyed for Entry {
    type Key = u64;

    fn key(&self) -> u64 {
        self.number
    }
}

fn answer(answered: Answered) -> Answer {
    let Answered { text, kind, data } = answered;
    let is_picture = kind.as_deref().is_some_and(|kind| kind.starts_with("image/")) && !data.is_empty();
    let picture = is_picture.then(|| Image::encoded(data.clone()));
    Answer { text, kind, data: Rc::new(data), picture }
}

/// What a file of this media type is called.
fn file_name(command: &str, kind: &str) -> String {
    let end = match kind.rsplit_once('/').map_or(kind, |(_, end)| end) {
        "jpeg" => "jpg",
        "plain" => "txt",
        "svg+xml" => "svg",
        end if end.bytes().all(|byte| byte.is_ascii_alphanumeric()) => end,
        _ => "bin",
    };
    format!("{}.{end}", command.split_whitespace().next().unwrap_or("data"))
}

/// Of a window. Clones are the same one.
#[derive(Clone)]
pub struct Console {
    commands: connection::Commands,
    schemas: State<Result<Rc<Vec<Schema>>, String>>,
    /// Whether another program may have other ones.
    is_stale: State<bool>,
    chosen: State<Option<String>>,
    values: State<Vec<String>>,
    history: State<Rc<Vec<Entry>>>,
    next: State<u64>,
    is_scripted: State<bool>,
    /// The number of the last screenshot that was asked for, and what it answered.
    screenshot: State<Option<u64>>,
    taken: State<Option<(String, Rc<Vec<u8>>)>>,
    pub is_saving: State<bool>,
}

impl Console {
    pub fn new(commands: connection::Commands) -> Self {
        Self {
            commands,
            schemas: state(Ok(Rc::default())),
            is_stale: state(true),
            chosen: state(None),
            values: state(Vec::new()),
            history: state(Rc::default()),
            next: state(0),
            is_scripted: state(false),
            screenshot: state(None),
            taken: state(None),
            is_saving: state(false),
        }
    }

    pub fn expect_other_commands(&self) {
        self.is_stale.set(true);
    }

    /// Asks for the commands, if they may be others.
    pub fn refresh(&self) {
        if self.is_stale.get() {
            self.is_stale.set(false);
            self.commands.ask(Ask::List);
        }
    }

    fn number(&self) -> u64 {
        self.next.update(|next| *next += 1);
        self.next.get()
    }

    fn run(&self, line: String) {
        if is_blank(&line) {
            return;
        }
        let number = self.number();
        self.add(Entry { number, line: line.clone(), result: None });
        self.commands.ask(Ask::Line(number, line));
    }

    fn run_script(&self, file: &FileHandle) {
        let Some(path) = file.path() else { return };
        self.is_scripted.set(true);
        self.commands.ask(Ask::Script(path.into()));
    }

    /// Asks where to save it once it is there.
    pub fn take_screenshot(&self) {
        let number = self.number();
        self.screenshot.set(Some(number));
        self.commands.ask(Ask::Line(number, "capture".into()));
    }

    /// The error to tell apart from the commands, if there is one.
    pub fn hear(&self, update: Update) -> Option<String> {
        match update {
            Update::Listed(listed) => {
                let listed = listed.map(|mut schemas| {
                    schemas.retain(|schema| schema.name != HELP.name);
                    schemas.sort_by(|a, b| a.name.cmp(&b.name));
                    Rc::new(schemas)
                });
                let is_there = |name: &String| {
                    listed.as_ref().is_ok_and(|schemas| schemas.iter().any(|schema| schema.name == *name))
                };
                if !self.chosen.get().as_ref().is_some_and(is_there) {
                    let first = listed.as_ref().ok().and_then(|schemas| groups(schemas).first()?.1.first().cloned());
                    self.choose(first.map(|schema| schema.name.clone()));
                }
                self.schemas.set(listed);
            }
            Update::Answered(number, result) if self.screenshot.get() == Some(number) => {
                self.screenshot.set(None);
                match result {
                    Ok(Answered { kind: Some(kind), data, .. }) if !data.is_empty() => {
                        self.taken.set(Some((file_name("screenshot", &kind), Rc::new(data))));
                        self.is_saving.set(true);
                    }
                    Ok(_) => return Some("no screenshot: `capture` answered no picture".into()),
                    Err(error) => return Some(format!("no screenshot: {error}")),
                }
            }
            Update::Answered(number, result) => {
                let result = result.map(answer);
                self.history.update(|history| {
                    if let Some(entry) = Rc::make_mut(history).iter_mut().find(|entry| entry.number == number) {
                        entry.result = Some(result);
                    }
                });
            }
            Update::ScriptLine(line, result) => {
                self.add(Entry { number: self.number(), line, result: Some(result.map(answer)) });
            }
            Update::ScriptEnded(result) => {
                self.is_scripted.set(false);
                let result = result.map(|()| answer(Answered { text: "Done".into(), kind: None, data: Vec::new() }));
                self.add(Entry { number: self.number(), line: "# the script".into(), result: Some(result) });
            }
            _ => {}
        }
        None
    }

    /// The newest is the first.
    fn add(&self, entry: Entry) {
        self.history.update(|history| {
            let history = Rc::make_mut(history);
            history.insert(0, entry);
            history.truncate(KEPT);
        });
    }

    fn choose(&self, name: Option<String>) {
        if name != self.chosen.get() {
            self.chosen.set(name);
            self.values.set(Vec::new());
        }
    }

    pub fn save_screenshot(&self) -> SavePicker {
        let (name, data) = self.taken.get().unwrap_or_default();
        save_picker(name, move |file, cx| write(&file, &data, cx))
    }
}

fn write(file: &FileHandle, data: &[u8], cx: &mut EventCx) {
    let name = file.name();
    file.write(data, cx, move |written, _| {
        if let Err(error) = written {
            eprintln!("cockpit: {name}: {error}");
        }
    });
}

/// Of the program, for tests and of what runs the program.
fn groups(schemas: &[Schema]) -> Vec<(&'static str, Vec<&Schema>)> {
    let is_test = |schema: &&Schema| TESTING.contains(&&schema.name[..]);
    let is_own = |schema: &&Schema| !schema.place.is_empty();
    let mut groups = vec![
        ("Of the program", schemas.iter().filter(|s| !is_test(s) && is_own(s)).collect::<Vec<_>>()),
        ("Testing", schemas.iter().filter(is_test).collect()),
        ("Of the host", schemas.iter().filter(|s| !is_test(s) && !is_own(s)).collect()),
    ];
    groups.retain(|(_, schemas)| !schemas.is_empty());
    groups
}

fn quoted(word: &str) -> String {
    let is_plain = |c: char| !c.is_whitespace() && !matches!(c, '"' | '>' | '#' | '\\');
    if !word.is_empty() && word.chars().all(is_plain) {
        word.into()
    } else {
        format!("\"{}\"", word.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

/// The command with these values, of which those left empty at the end are not
/// given.
fn line_of(schema: &Schema, values: &[String]) -> String {
    let given = values.iter().take(schema.arguments.len()).rposition(|value| !value.is_empty()).map_or(0, |at| at + 1);
    values[..given].iter().fold(schema.name.clone(), |line, value| line + " " + &quoted(value))
}

fn takes(argument: &Argument) -> String {
    let what = match &argument.kind {
        Kind::Integer(least, greatest) => format!("{least} to {greatest}"),
        Kind::Number(Some((least, greatest))) => format!("{least} to {greatest}"),
        Kind::Number(None) => "a number".into(),
        Kind::Bool | Kind::Choice(_) | Kind::Text => String::new(),
    };
    match (argument.is_optional, what.is_empty()) {
        (true, true) => "optional".into(),
        (true, false) => format!("{what}, optional"),
        _ => what,
    }
}

pub struct ConsoleView {
    pub console: Console,
    pub is_simulated: bool,
}

impl Component for ConsoleView {
    /// What is typed.
    type State = State<String>;

    fn init(&self, _: &mut InitCx) -> State<String> {
        state(String::new())
    }

    fn view(&self, typed: &State<String>, cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let console = &self.console;
        let scripts = console.clone();
        let is_scripted = cx.read(&console.is_scripted);
        let top = header(vec![
            title("Commands", theme.text),
            spacer(),
            button(if is_scripted { "Script runs" } else { "Run script…" })
                .icon(icons::FILE_CODE)
                .disabled(is_scripted)
                .on_press(move |cx| {
                    let scripts = scripts.clone();
                    cx.open(file_picker(move |files, _| {
                        if let Some(file) = files.first() {
                            scripts.run_script(file);
                        }
                    }));
                }),
        ]);
        let listed = cx.read(&console.schemas);
        let history = cx.read(&console.history);
        let (typing, given, submitted) = (typed.clone(), typed.clone(), console.clone());
        let shown = console.clone();
        let right = column([
            match &listed {
                Ok(schemas) => self.form(schemas, &theme, cx),
                Err(error) => text(format!("No commands: {error}"))
                    .selectable()
                    .foreground(theme.colors.ink_secondary)
                    .padding_xy(14.0, 12.0),
            },
            divider(),
            collection(history, ListLayout::fitted_rows(), move |entry, cx| entry_of(entry, &shown, cx))
                .label("Answers")
                .background(theme.colors.well)
                .context_menu(copy_menu)
                .grow(1.0),
            divider(),
            prompt(cx.read(typed), "A command, such as tap 360 400", &theme)
                .on_change(move |text, _| typing.set(text.into()))
                .on_submit(move |_| {
                    submitted.run(given.get());
                    given.set(String::new());
                }),
        ]);
        let list = self.list(listed.as_ref().map_or(&[], |schemas| &schemas[..]), &theme, cx);
        let below = row([list, divider(), right.grow(1.0).shrink(1.0).min_width(0.0)]);
        column([top, divider(), below.basis(0.0).grow(1.0)])
    }
}

impl ConsoleView {
    fn list(&self, schemas: &[Schema], theme: &Theme, cx: &mut ViewCx) -> Element {
        let chosen = cx.read(&self.console.chosen);
        let colors = &theme.colors;
        let mut shown: Vec<Element> = Vec::new();
        for (name, schemas) in groups(schemas) {
            let name = if name == "Of the host" && self.is_simulated { "Of the simulator" } else { name };
            let insets = Insets { top: 8.0, right: 12.0, bottom: 3.0, left: 12.0 };
            shown.push(text(name).foreground(colors.ink_faint).padding_insets(insets));
            for schema in schemas {
                let (console, name) = (self.console.clone(), schema.name.clone());
                let hovered = colors.strip;
                let selected = colors.accent.alpha(0.2);
                shown.push(
                    row([text(&schema.name).text_style(theme.mono)])
                        .align(Align::Center)
                        .height(24.0)
                        .padding_xy(12.0, 0.0)
                        .selected(chosen.as_ref() == Some(&schema.name))
                        .when(Condition::HOVERED, |v| v.background(hovered))
                        .when(Condition::SELECTED, |v| v.background(selected))
                        .on_press(move |_| console.choose(Some(name.clone()))),
                );
            }
        }
        scroll(Direction::Column, column([]).children(shown).padding_xy(0.0, 6.0)).width(178.0)
    }

    fn form(&self, schemas: &[Schema], theme: &Theme, cx: &mut ViewCx) -> Element {
        let chosen = cx.read(&self.console.chosen);
        let Some(schema) = schemas.iter().find(|schema| Some(&schema.name) == chosen.as_ref()) else {
            return empty();
        };
        let values = cx.read(&self.console.values);
        let mut fields: Vec<Element> = Vec::new();
        for (at, argument) in schema.arguments.iter().enumerate() {
            fields.push(self.field(at, argument, values[..].get(at).cloned().unwrap_or_default(), theme));
        }
        let (console, called) = (self.console.clone(), schema.clone());
        let run = move || console.run(line_of(&called, &console.values.get()));
        fields.push(button("Run").icon(icons::PLAYER_PLAY).primary().label("Run the command").on_press(move |_| run()));
        let mut lines = schema.about.lines();
        let about = lines.next().unwrap_or("");
        let rest = lines.collect::<Vec<_>>().join("\n");
        let mut shown: Vec<Element> = vec![row([
            text(&schema.name).text_style(bold(theme.mono)),
            text(about).foreground(theme.colors.ink_secondary).selectable().grow(1.0).shrink(1.0),
        ])
        .gap(12.0)];
        if !rest.trim().is_empty() {
            shown.push(text(rest.trim()).foreground(theme.colors.ink_secondary).selectable());
        }
        // Rows of a few, as nothing wraps a row.
        for fields in fields.chunks(4) {
            shown.push(row([]).children(fields.to_vec()).align(Align::End).gap(12.0));
        }
        column([]).children(shown).gap(9.0).padding_xy(14.0, 12.0)
    }

    fn field(&self, at: usize, argument: &Argument, value: String, theme: &Theme) -> Element {
        let console = self.console.clone();
        let set = move |value: String| {
            console.values.update(|values| {
                values.resize(values.len().max(at + 1), String::new());
                values[at] = value;
            })
        };
        let choices = match &argument.kind {
            Kind::Bool => vec!["true".to_string(), "false".into()],
            Kind::Choice(choices) => choices.clone(),
            _ => Vec::new(),
        };
        let field: Element = if choices.is_empty() {
            let (console, name) = (self.console.clone(), self.console.chosen.get());
            text_field(value)
                .label(&argument.name)
                .text_style(theme.mono)
                .on_change(move |text, _| set(text.into()))
                .on_submit(move |_| {
                    let Ok(schemas) = console.schemas.get() else { return };
                    if let Some(schema) = schemas.iter().find(|schema| Some(&schema.name) == name.as_ref()) {
                        console.run(line_of(schema, &console.values.get()));
                    }
                })
        } else {
            let none = argument.is_optional.then(|| choice(String::new(), "None"));
            select(value, none.into_iter().chain(choices.into_iter().map(|name| choice(name.clone(), name))))
                .label(&argument.name)
                .placeholder("Choose")
                .on_change(move |value, _| set(value))
        };
        let name = text(&argument.name).foreground(theme.colors.ink_secondary);
        let takes = text(takes(argument)).max_lines(1).foreground(theme.colors.ink_faint);
        let width = if argument.kind == Kind::Text { 200.0 } else { 132.0 };
        column([row([name, takes]).gap(6.0), field]).gap(3.0).width(width)
    }
}

fn entry_of(entry: &Entry, console: &Console, cx: &mut ViewCx) -> Element {
    let theme = theme(cx);
    let colors = &theme.colors;
    let mark = match &entry.result {
        None => icon(icons::DOTS).foreground(colors.ink_faint),
        Some(Ok(_)) => icon(icons::CHECK).foreground(colors.ok),
        Some(Err(_)) => icon(icons::X).foreground(colors.danger),
    };
    let mut top: Vec<Element> =
        vec![mark.size(15.0, 15.0), text(&entry.line).text_style(theme.mono).selectable().grow(1.0).shrink(1.0)];
    if let Some(Ok(Answer { kind: Some(kind), data, .. })) = &entry.result
        && !data.is_empty()
    {
        let (name, data) = (file_name(&entry.line, kind), data.clone());
        top.push(button("Save…").quiet().icon(icons::DEVICE_FLOPPY).on_press(move |cx| {
            let data = data.clone();
            cx.open(save_picker(&name, move |file, cx| write(&file, &data, cx)));
        }));
    }
    if !entry.line.starts_with('#') {
        let (console, line) = (console.clone(), entry.line.clone());
        top.push(icon_button(icons::REFRESH, "Run again").on_press(move |_| console.run(line.clone())));
    }
    let mut shown: Vec<Element> = vec![row([]).children(top).align(Align::Center).gap(6.0).min_height(24.0)];
    let below = Insets { left: 21.0, ..Insets::ZERO };
    match &entry.result {
        Some(Ok(answer)) => {
            if !answer.text.is_empty() {
                let said = text(&answer.text).selectable().text_style(theme.mono);
                shown.push(said.foreground(colors.ink_secondary).padding_insets(below));
            }
            if let Some(picture) = &answer.picture {
                let picture = image(picture.clone()).height(PICTURE).border(1.0, colors.line).label("Picture");
                shown.push(row([picture]).padding_insets(below));
            }
        }
        Some(Err(error)) => {
            let error = text(error).selectable().text_style(theme.mono).foreground(colors.danger);
            shown.push(error.padding_insets(below));
        }
        None => {}
    }
    column([column([]).children(shown).gap(4.0).padding_xy(14.0, 5.0), divider()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema(text: &str) -> Schema {
        Schema::parse(text).unwrap()
    }

    #[test]
    fn a_form_makes_a_line() {
        let schema = schema("say\nsrc/a.rs:1\nwhat text\n?times integer 0 9\n?loud bool\n\nSays.");
        let line = |values: &[&str]| line_of(&schema, &values.iter().map(ToString::to_string).collect::<Vec<_>>());
        assert_eq!(line(&[]), "say");
        assert_eq!(line(&["hi", "", ""]), "say hi");
        assert_eq!(line(&["a \"b\" > c", "3"]), r#"say "a \"b\" > c" 3"#);
        assert_eq!(line(&["", "3"]), "say \"\" 3");
        assert_eq!(schema.arguments.iter().map(takes).collect::<Vec<_>>(), ["", "0 to 9, optional", "optional"]);
    }

    #[test]
    fn commands_are_grouped_by_whose_they_are() {
        let all = ["goto\nsrc/a.rs:1\n\n", "tap\n\n\n", "wait\n\n\n"].map(schema);
        let groups = groups(&all).into_iter().map(|(name, all)| (name, all[0].name.clone())).collect::<Vec<_>>();
        let expected = [("Of the program", "goto"), ("Testing", "tap"), ("Of the host", "wait")];
        assert_eq!(groups, expected.map(|(name, first)| (name, first.to_string())));
    }

    #[test]
    fn files_are_named_after_their_kind() {
        assert_eq!(file_name("capture 1", "image/jpeg"), "capture.jpg");
        assert_eq!(file_name("log", "text/csv"), "log.csv");
        assert_eq!(file_name("dump", "application/vnd.x.y"), "dump.bin");
    }
}
