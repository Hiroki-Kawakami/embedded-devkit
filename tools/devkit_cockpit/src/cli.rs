/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The CLI that started the window, which builds, writes and resets for it. Each
 * asks and tells in lines of text: see cockpit.py of tools/devkit_cli.
 */

use std::io::{BufRead, Write};
use std::sync::Mutex;
use std::thread;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Building,
    Writing,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Said {
    Phase(Phase),
    /// A line for a terminal, with styles.
    Line(String),
    /// The step that begins, out of how many, and how many are done.
    Step { done: u32, total: u32, name: String },
    /// What was asked for is done, and how many seconds it took.
    Done(f32),
    Failed(String),
}

impl Said {
    fn parse(line: &str) -> Option<Self> {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        Some(match (word, rest) {
            ("phase", "building") => Self::Phase(Phase::Building),
            ("phase", "writing") => Self::Phase(Phase::Writing),
            ("say", _) => Self::Line(rest.into()),
            ("progress", _) => {
                let mut words = rest.splitn(3, ' ');
                let (done, total) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
                Self::Step { done, total, name: words.next()?.into() }
            }
            ("done", _) => Self::Done(rest.parse().ok()?),
            ("failed", _) => Self::Failed(rest.into()),
            _ => return None,
        })
    }
}

pub struct Cli {
    /// Until `start`.
    lines: Mutex<Option<Box<dyn BufRead + Send>>>,
    out: Mutex<Box<dyn Write + Send>>,
}

impl Cli {
    pub fn new(lines: impl BufRead + Send + 'static, out: impl Write + Send + 'static) -> Self {
        Self { lines: Mutex::new(Some(Box::new(lines))), out: Mutex::new(Box::new(out)) }
    }

    /// Has `send` get all it says, until that returns false. Only once.
    pub fn start(&self, send: impl Fn(Said) -> bool + Send + 'static) {
        let Some(lines) = self.lines.lock().unwrap().take() else { return };
        thread::spawn(move || {
            let mut said = lines.lines().map_while(Result::ok).filter_map(|line| Said::parse(&line));
            if said.all(&send) {
                send(Said::Failed("the CLI is gone, which does this".into()));
            }
        });
    }

    /// `Said::Done` or `Said::Failed` tells the end.
    pub fn ask(&self, what: &str) {
        let mut out = self.out.lock().unwrap();
        // Fails if the CLI is gone, which `start` tells.
        let _ = writeln!(out, "{what}").and_then(|()| out.flush());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_what_the_cli_says() {
        let step = Said::Step { done: 3, total: 9, name: "ui (host)".into() };
        for (line, said) in [
            ("phase building", Some(Said::Phase(Phase::Building))),
            ("say", Some(Said::Line(String::new()))),
            ("say   two  words", Some(Said::Line("  two  words".into()))),
            ("progress 3 9 ui (host)", Some(step)),
            ("progress 3", None),
            ("done 3.4", Some(Said::Done(3.4))),
            ("failed no port", Some(Said::Failed("no port".into()))),
            ("other", None),
        ] {
            assert_eq!(Said::parse(line), said, "{line}");
        }
    }
}
