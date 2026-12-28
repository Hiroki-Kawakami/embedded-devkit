/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands as they are written: `NAME ARGUMENT.. > FILE`. See docs/console.md.
 */

use std::fs;

use crate::call::{Call, Value};
use crate::decoder::Program;
use crate::packet::MAX_REQUEST;
use crate::schema::{self, COMMANDS_TYPE, HELP, Schema};
use crate::wire::Answer;

#[derive(Debug)]
pub struct Line {
    words: Vec<String>,
    /// Where the data of the answer goes. A relative path is from where this
    /// process is.
    file: Option<String>,
    /// It is `help NAME`, which needs only the schema.
    is_about: bool,
    /// Neither the tools nor the ELF file alone tell which command it is.
    needs_list: bool,
    /// Once it is known what the command takes.
    schema: Option<Schema>,
    call: Call,
}

impl Line {
    /// An empty one, or a comment, is a call of nothing.
    pub fn parse(text: &str) -> Result<Self, String> {
        let (words, file) = if text.trim_start().starts_with('#') { (Vec::new(), None) } else { split(text)? };
        if words.is_empty() && file.is_some() {
            return Err("there is no command before the `>`".into());
        }
        let is_help = words.first().is_some_and(|name| *name == HELP.name);
        let is_about = is_help && words.len() == 2;
        if is_about && file.is_some() {
            return Err("`help NAME` answers no data for a file".into());
        }
        let mut line = Self { words, file, is_about, needs_list: false, schema: None, call: Call::default() };
        // What tells of the others cannot tell of itself.
        if is_help && !is_about {
            line.set_schema(HELP.schema())?;
        }
        Ok(line)
    }

    /// What has to be asked before `call`, until there is nothing more. Each
    /// answer is for `learn`. The program is only asked if it has several
    /// commands of the name, or none.
    pub fn question(&self) -> Option<Call> {
        let name = self.name().filter(|_| self.schema.is_none())?;
        let arguments = if self.needs_list { Vec::new() } else { vec![Value::Str(name.into())] };
        Some(Call::new(HELP.name, arguments))
    }

    /// Of the command that has to be known.
    fn name(&self) -> Option<&str> {
        self.words.get(usize::from(self.is_about)).map(String::as_str)
    }

    /// `program` is that of the ELF file, if it is the one that runs. An error is
    /// that the line is not what the command takes.
    pub fn learn(&mut self, answer: &Answer, program: Option<&Program>) -> Result<(), String> {
        let name = self.name().unwrap_or_default();
        let is_own = !self.needs_list && !answer.data.is_empty();
        if !is_own && program.is_none() {
            return Err(format!("the ELF file is not that of the program that runs, which has what `{name}` takes"));
        }
        if is_own || self.needs_list {
            let all = schema::commands(&answer.data, program).unwrap_or_default();
            let schema = all.into_iter().find(|schema| schema.name == name);
            return self.set_schema(schema.ok_or_else(|| format!("`{name}` is none of: {}", answer.text))?);
        }
        let mut named = program.map_or(Vec::new(), |program| program.schemas_of(name));
        let is_same = |a: &Schema, b: &Schema| {
            (&a.arguments, &a.data) == (&b.arguments, &b.data) && (!self.is_about || a.about == b.about)
        };
        match named.pop() {
            Some(schema) if named.iter().all(|other| is_same(other, &schema)) => self.set_schema(schema),
            _ => {
                self.needs_list = true;
                Ok(())
            }
        }
    }

    fn set_schema(&mut self, schema: Schema) -> Result<(), String> {
        if self.is_about {
            self.schema = Some(schema);
            return Ok(());
        }
        if self.file.is_some() && schema.data.is_none() {
            return Err(format!("`{}` answers no data for a file", schema.name));
        }
        let call = Call::new(&schema.name, schema.values(&self.words[1..])?);
        if call.encode().len() > MAX_REQUEST {
            return Err(format!("the arguments of `{}` are too long", schema.name));
        }
        (self.schema, self.call) = (Some(schema), call);
        Ok(())
    }

    pub fn call(&self) -> &Call {
        &self.call
    }

    /// The media type of the data that the command answers, if it does. Known
    /// once there is no `question`.
    pub fn data(&self) -> Option<&str> {
        self.schema.as_ref().filter(|_| !self.is_about)?.data.as_deref()
    }

    /// Writes the file, if there is one in the line.
    pub fn save(&self, answer: &Answer) -> Result<(), String> {
        let Some(path) = &self.file else { return Ok(()) };
        if answer.data.is_empty() {
            return Err(format!("`{}` answered no data for {path}", self.call));
        }
        fs::write(path, &answer.data).map_err(|e| format!("{path}: {e}"))
    }

    /// For a person to read: the text of the answer, and of its data what can be
    /// text. `program` is as for `learn`.
    pub fn show(&self, answer: &Answer, program: Option<&Program>) -> String {
        if self.is_about {
            return schema::describe(self.schema.as_slice());
        }
        let kind = self.schema.as_ref().and_then(|schema| schema.data.as_deref());
        let Some(kind) = kind.filter(|_| self.file.is_none() && !answer.data.is_empty()) else {
            return answer.text.clone();
        };
        let data = if kind == COMMANDS_TYPE {
            return schema::commands(&answer.data, program).map_or(answer.text.clone(), |all| schema::describe(&all));
        } else if kind.starts_with("text/") {
            String::from_utf8_lossy(&answer.data).into_owned()
        } else {
            format!("{} bytes of {kind}, for a file with `{} > FILE`", answer.data.len(), self.call)
        };
        if answer.text.is_empty() { data } else { format!("{}\n{data}", answer.text) }
    }
}

/// The words before a `>`, and what is after it.
fn split(text: &str) -> Result<(Vec<String>, Option<String>), String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut is_quoted = false;
    let mut chars = text.char_indices().peekable();
    while let Some((at, char)) = chars.next() {
        match char {
            '"' => {
                is_quoted = !is_quoted;
                word.get_or_insert_default();
            }
            '\\' if is_quoted => {
                let escaped = chars.next_if(|(_, next)| matches!(next, '"' | '\\'));
                word.get_or_insert_default().push(escaped.map_or(char, |(_, next)| next));
            }
            '>' if !is_quoted => {
                let path = text[at + 1..].trim();
                if path.is_empty() {
                    return Err("there is no file after the `>`".into());
                }
                words.extend(word);
                return Ok((words, Some(path.into())));
            }
            _ if char.is_whitespace() && !is_quoted => words.extend(word.take()),
            _ => word.get_or_insert_default().push(char),
        }
    }
    if is_quoted {
        return Err("a `\"` is missing at the end of what is quoted".into());
    }
    words.extend(word);
    Ok((words, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{Command, help, help_with};

    const SAY: Command =
        Command { name: "say", arguments: &["text text", "?times integer 0 9"], data: None, about: "" };
    const TAKE: Command = Command { name: "take", arguments: &[], data: Some("image/png"), about: "" };
    const LIST: Command = Command { name: "list", arguments: &[], data: Some("text/plain"), about: "" };

    fn line(text: &str) -> Result<Line, String> {
        learned(text, None, &Answer::default()).map(|(line, _)| line)
    }

    /// Also how many questions went to the program, which answers `help` with
    /// `list`.
    fn learned(text: &str, program: Option<&Program>, list: &Answer) -> Result<(Line, usize), String> {
        let own = [&SAY, &TAKE, &LIST];
        let (mut line, mut count) = (Line::parse(text)?, 0);
        while let Some(question) = line.question() {
            let answer = match &question.arguments[..] {
                [Value::Str(name)] => help_with(own, name),
                _ => {
                    count += 1;
                    help(own, list)
                }
            };
            line.learn(&answer, program)?;
        }
        Ok((line, count))
    }

    fn error(text: &str) -> String {
        line(text).unwrap_err()
    }

    fn answer(text: &str, data: &[u8]) -> Answer {
        Answer { text: text.into(), data: data.into() }
    }

    #[test]
    fn words_are_quoted_and_a_file_is_all_that_is_left() {
        let split = |text: &str| {
            let (words, file) = split(text).unwrap();
            (words.join("|"), file.unwrap_or_default())
        };
        let same = |text: &str, words: &str, file: &str| assert_eq!(split(text), (words.into(), file.into()));
        same("  say  a\tb ", "say|a|b", "");
        same(r#"say "a  b" "" c" d"e"#, "say|a  b||c de", "");
        same(r#"say "\"a\" \\ \n" a\\b"#, r#"say|"a" \ \n|a\\b"#, "");
        same("take > my \"new\" pic.png ", "take", "my \"new\" pic.png");
        same(r#"take">">a>b"#, "take>", "a>b");
        assert!(error("take >  ").contains("no file") && error("> a").contains("no command"));
        assert!(error("say \"a").contains("quoted"));
    }

    #[test]
    fn lines_are_calls_with_values() {
        for nothing in ["", "  ", " # say \"a", "#> a"] {
            assert_eq!(line(nothing).unwrap().call(), &Call::default());
        }
        let text = |text: &str| Value::Str(text.into());
        assert_eq!(line("say \"a b\" 3").unwrap().call(), &Call::new("say", vec![text("a b"), Value::Unsigned(3)]));
        assert_eq!(line("help").unwrap().call(), &Call::new("help", vec![]));
        assert_eq!(line("help say").unwrap().call(), &Call::default());
        assert_eq!(error("help say a"), "`a` is more than `help [NAME]`");
        assert_eq!(error("say"), "TEXT is missing: `say TEXT [TIMES]`");
        assert_eq!(error("say a 1 b c"), "`b` is more than `say TEXT [TIMES]`");
        assert_eq!(error("say a 10"), "`10` is not TIMES, an integer from 0 to 9");
        assert!(error(&format!("say {}", "a".repeat(MAX_REQUEST))).contains("too long"));
        assert!(error("tap").contains("ELF") && error("help tap").contains("ELF"));
    }

    #[test]
    fn the_program_is_only_asked_which_of_several_it_is() {
        let (program, addresses) = Program::with_schemas(&[
            "tap\n\nx integer 0 9\n\nTaps.",
            "say\n\n\n",
            "go\nx:1\n\nGoes.",
            "go\nx:2\n\nRuns.",
            "set\n\n\n",
            "set\n\nto bool\n\n",
        ]);
        let entry = |name: &str, at: usize| {
            [&[name.len() as u8], name.as_bytes(), b"\0", &addresses[at].to_le_bytes()].concat()
        };
        let list = answer("tap, go, set", &[entry("tap", 0), entry("go", 2), entry("set", 5)].concat());
        let about = |text| {
            learned(text, Some(&program), &list).map(|(line, count)| (line.show(&Answer::default(), None), count))
        };
        let learned = |text| learned(text, Some(&program), &list).map(|(line, count)| (line.call.to_string(), count));
        assert_eq!(learned("tap 3"), Ok(("tap 3".into(), 0)));
        assert_eq!(learned("tap 10"), Err("`10` is not X, an integer from 0 to 9".into()));
        assert_eq!(learned("say a"), Ok(("say a".into(), 0)));
        assert_eq!(learned("go"), Ok(("go".into(), 0)));
        assert_eq!(learned("set true"), Ok(("set true".into(), 1)));
        assert_eq!(learned("jump"), Err("`jump` is none of: say, take, list, tap, go, set".into()));

        assert_eq!(about("help tap"), Ok(("tap X\n    Taps.\n    X: an integer from 0 to 9".into(), 0)));
        assert_eq!(about("help go"), Ok(("go\n    Goes.".into(), 1)));
        assert_eq!(about("help jump"), learned("jump"));
    }

    #[test]
    fn data_goes_to_the_file() {
        let path = std::env::temp_dir().join(format!("devkit line {}", std::process::id()));
        let name = path.to_str().unwrap();
        assert_eq!(error(&format!("say a > {name}")), "`say` answers no data for a file");
        assert_eq!(error(&format!("help say > {name}")), "`help NAME` answers no data for a file");
        let take = line(&format!("take > {name}")).unwrap();
        assert!(take.save(&answer("1x1", b"")).unwrap_err().contains("no data"));
        line("take").unwrap().save(&answer("1x1", b"\0\x01")).unwrap();
        assert!(!path.exists());
        take.save(&answer("1x1", b"\0\x01")).unwrap();
        assert_eq!(fs::read(&path).unwrap(), [0, 1]);
        fs::remove_file(&path).unwrap();
        assert!(line(&format!("take > {name}/x")).unwrap().save(&answer("", b"\0")).unwrap_err().starts_with(name));
    }

    #[test]
    fn what_is_shown_depends_on_the_data() {
        let show = |text: &str, answer: &Answer| line(text).unwrap().show(answer, None);
        assert_eq!(show("say a", &answer("ok", b"")), "ok");
        assert_eq!(show("take > a", &answer("1x1", b"\0")), "1x1");
        assert_eq!(show("take", &answer("1x1", b"\0")), "1x1\n1 bytes of image/png, for a file with `take > FILE`");
        assert_eq!(show("list", &answer("", b"a\nb")), "a\nb");
        assert_eq!(show("list", &answer("2", b"a\nb")), "2\na\nb");
        assert_eq!(show("help", &help([&TAKE], &Answer::default())), "take\n    Data: image/png");
        assert_eq!(show("help", &answer("tap", b"\x03tap\0\0\0\0\0")), "tap");
    }
}
