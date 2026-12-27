/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What commands take and answer, and the answer to `help`, which lists them. See
 * docs/console.md.
 */

use std::fmt::Write;

use crate::call::Value;
use crate::decoder::Program;
use crate::packet::{SCHEMA_ADDRESS, SCHEMA_TEXT};
use crate::wire::Answer;

/// What every program and the tools have.
pub const HELP: Command = Command {
    name: "help",
    arguments: &["?name text"],
    data: Some(COMMANDS_TYPE),
    about: "Tells what the commands do, or the one that is named.",
};
pub const COMMANDS_TYPE: &str = "application/vnd.devkit.commands";

#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    /// The least and the greatest value.
    Integer(i128, i128),
    Number(Option<(f64, f64)>),
    Bool,
    Choice(Vec<String>),
    Text,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Argument {
    pub name: String,
    pub is_optional: bool,
    pub kind: Kind,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Schema {
    pub name: String,
    /// The file and the line of its function. Empty for one of the tools.
    pub place: String,
    pub arguments: Vec<Argument>,
    /// The media type of the data that it answers, if it does.
    pub data: Option<String>,
    pub about: String,
}

impl Argument {
    fn parse(line: &str) -> Option<Self> {
        let mut words = line.split(' ');
        let name = words.next()?;
        let kind = match (words.next()?, &words.collect::<Vec<_>>()[..]) {
            ("integer", [least, greatest]) => Kind::Integer(least.parse().ok()?, greatest.parse().ok()?),
            ("number", []) => Kind::Number(None),
            ("number", [least, greatest]) => Kind::Number(Some((least.parse().ok()?, greatest.parse().ok()?))),
            ("bool", []) => Kind::Bool,
            ("choice", choices) => Kind::Choice(choices.iter().map(ToString::to_string).collect()),
            ("text", []) => Kind::Text,
            _ => return None,
        };
        let plain = name.strip_prefix('?');
        Some(Self { name: plain.unwrap_or(name).into(), is_optional: plain.is_some(), kind })
    }

    fn takes(&self) -> String {
        match &self.kind {
            Kind::Integer(least, greatest) => format!("an integer from {least} to {greatest}"),
            Kind::Number(None) => "a number".into(),
            Kind::Number(Some((least, greatest))) => format!("a number from {least} to {greatest}"),
            Kind::Bool => "true or false".into(),
            Kind::Choice(choices) => choices.join(", "),
            Kind::Text => "text".into(),
        }
    }

    fn value(&self, word: &str) -> Result<Value, String> {
        let value = match &self.kind {
            Kind::Integer(least, greatest) => {
                let value = word.parse::<i128>().ok().filter(|value| (least..=greatest).contains(&value));
                let typed = |value: i128| {
                    u64::try_from(value).map(Value::Unsigned).or_else(|_| i64::try_from(value).map(Value::I64)).ok()
                };
                value.and_then(typed)
            }
            Kind::Number(range) => {
                let is_inside = |value: &f64| range.is_none_or(|(least, greatest)| (least..=greatest).contains(value));
                word.parse().ok().filter(is_inside).map(Value::F64)
            }
            Kind::Bool => word.parse().ok().map(Value::Bool),
            Kind::Choice(choices) => choices.iter().find(|choice| *choice == word).cloned().map(Value::Str),
            Kind::Text => Some(Value::Str(word.into())),
        };
        value.ok_or_else(|| {
            let one_of = if matches!(self.kind, Kind::Choice(_)) { "one of " } else { "" };
            format!("`{word}` is not {}, {one_of}{}", self.name.to_uppercase(), self.takes())
        })
    }
}

impl Schema {
    pub fn parse(text: &str) -> Option<Self> {
        let (name, rest) = text.split_once('\n')?;
        let (place, mut rest) = rest.split_once('\n')?;
        let (mut arguments, mut data) = (Vec::new(), None);
        loop {
            let (line, left) = rest.split_once('\n')?;
            rest = left;
            if line.is_empty() {
                break;
            }
            match line.strip_prefix("-> ") {
                Some(kind) => data = Some(kind.into()),
                None => arguments.push(Argument::parse(line)?),
            }
        }
        Some(Self { name: name.into(), place: place.into(), arguments, data, about: rest.into() })
    }

    /// What `words` are as its arguments.
    pub fn values(&self, words: &[String]) -> Result<Vec<Value>, String> {
        if let Some(more) = words.get(self.arguments.len()) {
            return Err(format!("`{more}` is more than `{}`", self.usage()));
        }
        if let Some(missing) = self.arguments.get(words.len()).filter(|argument| !argument.is_optional) {
            return Err(format!("{} is missing: `{}`", missing.name.to_uppercase(), self.usage()));
        }
        self.arguments.iter().zip(words).map(|(argument, word)| argument.value(word)).collect()
    }

    /// Its name and arguments, in a line.
    pub fn usage(&self) -> String {
        self.arguments.iter().fold(self.name.clone(), |usage, argument| {
            let name = argument.name.to_uppercase();
            if argument.is_optional { usage + " [" + &name + "]" } else { usage + " " + &name }
        })
    }
}

/// A command that the tools have.
pub struct Command {
    pub name: &'static str,
    /// As the lines of a schema.
    pub arguments: &'static [&'static str],
    /// The media type of the data that it answers.
    pub data: Option<&'static str>,
    pub about: &'static str,
}

impl Command {
    fn text(&self) -> String {
        let arguments: String = self.arguments.iter().map(|argument| format!("{argument}\n")).collect();
        let data = self.data.map_or(String::new(), |kind| format!("-> {kind}\n"));
        let place = "";
        format!("{}\n{place}\n{arguments}{data}\n{}", self.name, self.about)
    }

    pub fn schema(&self) -> Schema {
        Schema::parse(&self.text()).expect("the arguments are lines of a schema")
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Source {
    Address(u32),
    Text(String),
}

fn entries(mut data: &[u8]) -> Option<Vec<(String, Source)>> {
    let mut entries = Vec::new();
    while let Some(&len) = data.split_off_first() {
        let name = String::from_utf8(data.split_off(..usize::from(len))?.to_vec()).ok()?;
        let source = match *data.split_off_first()? {
            SCHEMA_ADDRESS => Source::Address(u32::from_le_bytes(data.split_off(..4)?.try_into().unwrap())),
            SCHEMA_TEXT => {
                let len = u16::from_le_bytes(data.split_off(..2)?.try_into().unwrap());
                Source::Text(String::from_utf8(data.split_off(..usize::from(len))?.to_vec()).ok()?)
            }
            _ => return None,
        };
        entries.push((name, source));
    }
    Some(entries)
}

/// The answer to `help`: the commands `own`, and those of the program that are
/// none of them, from what it answered.
pub fn help<'a>(own: impl IntoIterator<Item = &'a Command>, program: &Answer) -> Answer {
    let mut all: Vec<_> = own.into_iter().map(|c| (c.name.to_string(), Source::Text(c.text()))).collect();
    let count = all.len();
    for entry in entries(&program.data).unwrap_or_default() {
        if !all[..count].iter().any(|(name, _)| *name == entry.0) {
            all.push(entry);
        }
    }
    let mut data = Vec::new();
    for (name, source) in &all {
        data.push(name.len() as u8);
        data.extend(name.as_bytes());
        match source {
            Source::Address(address) => {
                data.push(SCHEMA_ADDRESS);
                data.extend(address.to_le_bytes());
            }
            Source::Text(text) => {
                data.push(SCHEMA_TEXT);
                data.extend((text.len() as u16).to_le_bytes());
                data.extend(text.as_bytes());
            }
        }
    }
    let names: Vec<_> = all.into_iter().map(|(name, _)| name).collect();
    Answer { text: names.join(", "), data }
}

/// The answer to `help` with a name, for the host. It is empty if none of `own`
/// has the name.
pub fn help_with<'a>(own: impl IntoIterator<Item = &'a Command>, name: &str) -> Answer {
    help(own.into_iter().filter(|command| command.name == name), &Answer::default())
}

/// The commands that the data of `help` lists. `None` if `program` does not have
/// the schema of one.
pub fn commands(data: &[u8], program: Option<&Program>) -> Option<Vec<Schema>> {
    let schema = |source| match source {
        Source::Address(address) => program?.schema(address),
        Source::Text(text) => Schema::parse(&text),
    };
    entries(data)?.into_iter().map(|(_, source)| schema(source)).collect()
}

/// For a person to read.
pub fn describe(commands: &[Schema]) -> String {
    let mut text = String::new();
    for command in commands {
        // A string takes everything.
        let _ = writeln!(text, "{}", command.usage());
        for line in command.about.lines() {
            let _ = writeln!(text, "{}", format!("    {line}").trim_end());
        }
        for argument in &command.arguments {
            let _ = writeln!(text, "    {}: {}", argument.name.to_uppercase(), argument.takes());
        }
        if let Some(kind) = &command.data {
            let _ = writeln!(text, "    Data: {kind}");
        }
    }
    text.truncate(text.trim_end().len());
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAIT: Command = Command { name: "wait", arguments: &["ms integer 0 9"], data: None, about: "Waits." };
    const QUIT: Command = Command { name: "quit", arguments: &[], data: None, about: "" };
    const COUNT: &str = "count\nsrc/main.rs:7\n?n number 0 1.5\n?way choice a b\n-> text/csv\n\nCounts.\n\nOr not.";

    #[test]
    fn schemas_are_read() {
        let schema = Schema::parse(COUNT).unwrap();
        assert_eq!((schema.usage(), &schema.place[..]), ("count [N] [WAY]".into(), "src/main.rs:7"));
        assert_eq!(schema.arguments[0].kind, Kind::Number(Some((0.0, 1.5))));
        assert_eq!((&schema.about[..], schema.data.as_deref()), ("Counts.\n\nOr not.", Some("text/csv")));
        let kinds = ["a integer -5 18446744073709551615", "b number", "c bool", "d text"];
        assert!(kinds.iter().all(|line| Argument::parse(line).is_some_and(|argument| !argument.is_optional)));
        for damaged in ["", "a", "a integer", "a integer 1 x", "a number 1", "a other"] {
            assert_eq!(Argument::parse(damaged), None);
        }
        assert_eq!((WAIT.schema().usage(), QUIT.schema().usage()), ("wait MS".into(), "quit".into()));
        assert_eq!((WAIT.schema().data, HELP.schema().data.as_deref()), (None, Some(COMMANDS_TYPE)));
    }

    #[test]
    fn words_are_values_of_what_the_command_takes() {
        let lines = "first text\nlevel integer -5 5\nbig integer 0 18446744073709551615\npart number 0 1\non bool\n\
                     way choice up down\n?rest text\n";
        let schema = Schema::parse(&format!("all\n\n{lines}\n")).unwrap();
        let values = |line: &str| schema.values(&line.split(' ').map(String::from).collect::<Vec<_>>());
        let text = |text: &str| Value::Str(text.into());
        let first = [text("a"), Value::I64(-5), Value::Unsigned(u64::MAX), Value::F64(0.5), Value::Bool(true)];
        assert_eq!(values("a -5 18446744073709551615 0.5 true up"), Ok([&first[..], &[text("up")]].concat()));
        assert_eq!(values("a 5 0 1 false down b").unwrap()[6], text("b"));
        let error = |line| values(line).unwrap_err();
        assert_eq!(error("a 6 0 1 true up"), "`6` is not LEVEL, an integer from -5 to 5");
        assert_eq!(error("a x 0 1 true up"), "`x` is not LEVEL, an integer from -5 to 5");
        assert_eq!(error("a 5 0 1.5 true up"), "`1.5` is not PART, a number from 0 to 1");
        assert_eq!(error("a 5 0 NaN true up"), "`NaN` is not PART, a number from 0 to 1");
        assert_eq!(error("a 5 0 1 yes up"), "`yes` is not ON, true or false");
        assert_eq!(error("a 5 0 1 true left"), "`left` is not WAY, one of up, down");
        assert_eq!(error("a 5 0 1 true"), "WAY is missing: `all FIRST LEVEL BIG PART ON WAY [REST]`");
        assert_eq!(error("a 5 0 1 true up b c"), "`c` is more than `all FIRST LEVEL BIG PART ON WAY [REST]`");
    }

    #[test]
    fn help_has_the_commands_of_both() {
        let data = b"\x05count\0\x05\0\0\0\x04wait\0\x09\0\0\0";
        let program = Answer { text: "count, wait".into(), data: data.to_vec() };
        let answer = help([&WAIT, &QUIT], &program);
        assert_eq!(answer.text, "wait, quit, count");
        let (program, addresses) = Program::with_schemas(&["a\n\n", COUNT]);
        assert_eq!(addresses[1], 5);
        let text = "wait MS\n    Waits.\n    MS: an integer from 0 to 9\nquit\n\
                    count [N] [WAY]\n    Counts.\n\n    Or not.\n    N: a number from 0 to 1.5\n    WAY: a, b\n    \
                    Data: text/csv";
        assert_eq!(describe(&commands(&answer.data, Some(&program)).unwrap()), text);
        assert_eq!(commands(&answer.data, None), None);
        assert_eq!(help_with([&WAIT, &QUIT], "quit"), help([&QUIT], &Answer::default()));
        assert_eq!(help_with([&WAIT, &QUIT], "count"), Answer::default());
        assert!((1..data.len()).filter(|len| *len != 11).all(|len| entries(&data[..len]).is_none()));
    }
}
