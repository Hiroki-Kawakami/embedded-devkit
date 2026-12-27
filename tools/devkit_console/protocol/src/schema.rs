/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What commands take, and the answer to `help`, which lists them. See
 * docs/console.md.
 */

use std::fmt::Write;

use crate::packet::{SCHEMA_ADDRESS, SCHEMA_TEXT};
use crate::wire::Answer;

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
}

impl Schema {
    pub fn parse(text: &str) -> Option<Self> {
        let (name, rest) = text.split_once('\n')?;
        let (place, mut rest) = rest.split_once('\n')?;
        let mut arguments = Vec::new();
        loop {
            let (line, left) = rest.split_once('\n')?;
            rest = left;
            if line.is_empty() {
                break;
            }
            arguments.push(Argument::parse(line)?);
        }
        Some(Self { name: name.into(), place: place.into(), arguments, about: rest.into() })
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
    pub about: &'static str,
}

impl Command {
    fn text(&self) -> String {
        let arguments: String = self.arguments.iter().map(|argument| format!("{argument}\n")).collect();
        let place = "";
        format!("{}\n{place}\n{arguments}\n{}", self.name, self.about)
    }

    pub fn usage(&self) -> String {
        Schema::parse(&self.text()).map_or(self.name.into(), |schema| schema.usage())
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

/// The commands that the data of `help` lists. `find` is for the schemas in the
/// ELF file. `None` if it does not have one of them.
pub fn commands(data: &[u8], find: impl Fn(u32) -> Option<Schema>) -> Option<Vec<Schema>> {
    let schema = |source| match source {
        Source::Address(address) => find(address),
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
    }
    text.truncate(text.trim_end().len());
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAIT: Command = Command { name: "wait", arguments: &["ms integer 0 9"], about: "Waits." };
    const QUIT: Command = Command { name: "quit", arguments: &[], about: "" };
    const COUNT: &str = "count\nsrc/main.rs:7\n?n number 0 1.5\n?way choice a b\n\nCounts.\n\nOr not.";

    #[test]
    fn schemas_are_read() {
        let schema = Schema::parse(COUNT).unwrap();
        assert_eq!((schema.usage(), &schema.place[..]), ("count [N] [WAY]".into(), "src/main.rs:7"));
        assert_eq!(schema.arguments[0].kind, Kind::Number(Some((0.0, 1.5))));
        assert_eq!(schema.about, "Counts.\n\nOr not.");
        let kinds = ["a integer -5 18446744073709551615", "b number", "c bool", "d text"];
        assert!(kinds.iter().all(|line| Argument::parse(line).is_some_and(|argument| !argument.is_optional)));
        for damaged in ["", "a", "a integer", "a integer 1 x", "a number 1", "a other"] {
            assert_eq!(Argument::parse(damaged), None);
        }
        assert_eq!((WAIT.usage(), QUIT.usage()), ("wait MS".into(), "quit".into()));
    }

    #[test]
    fn help_has_the_commands_of_both() {
        let data = b"\x05count\0\x07\0\0\0\x04wait\0\x09\0\0\0";
        let program = Answer { text: "count, wait".into(), data: data.to_vec() };
        let answer = help([&WAIT, &QUIT], &program);
        assert_eq!(answer.text, "wait, quit, count");
        let find = |address| (address == 7).then(|| Schema::parse(COUNT).unwrap());
        let text = "wait MS\n    Waits.\n    MS: an integer from 0 to 9\nquit\n\
                    count [N] [WAY]\n    Counts.\n\n    Or not.\n    N: a number from 0 to 1.5\n    WAY: a, b";
        assert_eq!(describe(&commands(&answer.data, find).unwrap()), text);
        assert_eq!(commands(&answer.data, |_| None), None);
        assert_eq!(help([&QUIT], &Answer::default()).text, "quit");
        assert!((1..data.len()).filter(|len| *len != 11).all(|len| entries(&data[..len]).is_none()));
    }
}
