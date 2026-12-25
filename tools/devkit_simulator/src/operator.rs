/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands, one after another, in the time of the program. See
 * docs/simulator.md.
 */

use std::sync::Arc;

use crate::clock::Waiter;
use crate::devices::Console;
use crate::part::{Command, Part};
use crate::session::{Session, State};

/// Times are in microseconds.
const TAP: u64 = 80_000;
const READY_TIMEOUT: u64 = 5_000_000;
const READY_INTERVAL: u64 = 10_000;
const ANSWER_TIMEOUT: u64 = 30_000_000;
const ANSWER_INTERVAL: u64 = 1_000;

const COMMANDS: [Command; 5] = [
    Command { name: "tap", usage: "X Y [ID]" },
    Command { name: "wait", usage: "MS" },
    Command { name: "reset", usage: "" },
    Command { name: "quit", usage: "" },
    Command { name: "help", usage: "" },
];

/// Someone who gives commands, from one thread. No time is skipped between
/// them, nor from the start of a machine to the next command.
pub struct Operator {
    session: Arc<Session>,
    id: u64,
}

impl Drop for Operator {
    fn drop(&mut self) {
        self.session.leave(self.id);
    }
}

impl Operator {
    pub fn new(session: &Arc<Session>) -> Self {
        Self { session: session.clone(), id: session.enter() }
    }

    /// Carries out the lines of `text` up to `quit`. An error, also that the
    /// program is over, ends it.
    pub fn run(&mut self, text: &str) -> Result<(), String> {
        for (number, line) in text.lines().enumerate() {
            self.execute_next(line).map_err(|error| format!("line {}: {error}", number + 1))?;
            if self.session.is_quitting() {
                return Ok(());
            }
        }
        self.execute_next("").map(|_| ()).map_err(|error| format!("at its end: {error}"))
    }

    /// As `execute`, for a line of a script: it is an error, too, if the program
    /// is over, but none that the session is.
    pub fn execute_next(&mut self, line: &str) -> Result<String, String> {
        let result = self.waiter().map(|_| ()).and_then(|()| self.execute(line));
        if self.session.is_quitting() { Ok(String::new()) } else { result }
    }

    /// Returns what to answer, in a line.
    pub fn execute(&mut self, line: &str) -> Result<String, String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((command, args)) = words.split_first().filter(|(first, _)| !first.starts_with('#')) else {
            return Ok(String::new());
        };
        let session = self.session.clone();
        for slot in session.devices().slots() {
            if slot.part.commands().iter().any(|c| c.name == *command) {
                self.wait_ready(&*slot.part)?;
                return slot.part.execute(command, args);
            }
        }
        match (*command, args) {
            ("tap", [_, _] | [_, _, _]) => {
                self.execute(&format!("down {}", args.join(" ")))?;
                self.wait(TAP)?;
                self.execute(&format!("up {}", args[2..].join(" ")))?;
            }
            ("wait", [time]) => {
                let time = time.parse().ok().and_then(|ms: u64| ms.checked_mul(1000));
                self.wait(time.ok_or_else(|| format!("`{line}` has no time in milliseconds"))?)?;
            }
            ("reset", []) => session.reset(),
            ("quit", []) => session.quit(),
            ("help", []) => return Ok(self.help()),
            (command, _) if COMMANDS.iter().any(|c| c.name == command) => {
                return Err(format!("`{line}` is none of: {}", self.usage()));
            }
            _ if self.takes_requests() => return self.ask(line),
            _ => return Err(format!("`{line}` is none of: {}", self.usage())),
        }
        Ok(String::new())
    }

    /// Also waits for a program that has just started.
    fn takes_requests(&mut self) -> bool {
        self.wait_until(READY_TIMEOUT, |console| console.takes_requests().then_some(())).is_some()
    }

    fn ask(&mut self, line: &str) -> Result<String, String> {
        self.session.devices().console.request(line)?;
        self.wait_until(ANSWER_TIMEOUT, Console::answer)
            .unwrap_or_else(|| Err(format!("the program did not answer `{line}` in time")))
    }

    fn help(&mut self) -> String {
        let mut usage = self.usage();
        if self.takes_requests() {
            let known = usage.split(", ").map(name).map(String::from).collect::<Vec<_>>();
            let more = self.ask("help").unwrap_or_default();
            for command in more.split(", ").filter(|command| !known.iter().any(|k| k == name(command))) {
                usage.push_str(", ");
                usage.push_str(command);
            }
        }
        usage
    }

    fn usage(&self) -> String {
        let parts = self.session.devices().slots().iter().flat_map(|slot| slot.part.commands());
        let usages = parts.chain(&COMMANDS).map(|c| format!("{} {}", c.name, c.usage).trim_end().to_string());
        usages.collect::<Vec<_>>().join(", ")
    }

    /// Without an error if it never is, as the part has one to tell.
    fn wait_ready(&mut self, part: &dyn Part) -> Result<(), String> {
        let mut left = READY_TIMEOUT;
        while !part.is_ready() && left != 0 {
            self.wait(READY_INTERVAL)?;
            left -= READY_INTERVAL;
        }
        Ok(())
    }

    /// `None` if `find` finds nothing in this time, or the program is over.
    fn wait_until<T>(&mut self, time: u64, find: impl Fn(&Console) -> Option<T>) -> Option<T> {
        let mut left = time;
        loop {
            let found = find(&self.session.devices().console);
            if found.is_some() || left == 0 || self.wait(ANSWER_INTERVAL).is_err() {
                return found;
            }
            left -= ANSWER_INTERVAL;
        }
    }

    /// Goes on after a reset.
    fn wait(&mut self, mut time: u64) -> Result<(), String> {
        while time != 0 {
            let waiter = self.waiter()?;
            let clock = waiter.clock();
            let end = clock.now().saturating_add(time);
            while !clock.is_over() && clock.now() < end {
                waiter.wait_unless(|| clock.is_over(), end);
            }
            time = end.saturating_sub(clock.now());
        }
        Ok(())
    }

    /// Of the machine that runs, or how it ended.
    fn waiter(&self) -> Result<Arc<Waiter>, String> {
        self.session.waiter(self.id).map_err(|state| match state {
            State::Ended(exit) => exit.to_string(),
            _ => "the simulator ends".into(),
        })
    }
}

/// Of a command, from its usage.
fn name(usage: &str) -> &str {
    usage.split(' ').next().unwrap_or(usage)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn commands_have_names_of_their_own() {
        let session = Session::new(Arc::new(|_| {}), None, false).unwrap();
        let parts = session.devices().slots().iter().flat_map(|slot| slot.part.commands());
        let names: Vec<_> = parts.chain(&COMMANDS).map(|c| c.name).collect();
        assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len());
        let help = session.execute("help").unwrap();
        assert!(names.iter().all(|name| help.contains(name)));
        for line in ["jump 3", "reset now", "tap 1"] {
            assert_eq!(session.execute(line), Err(format!("`{line}` is none of: {help}")));
        }
        assert!(session.execute("wait -1").is_err());
        for line in ["", "  ", "# jump", "#jump"] {
            assert_eq!(session.execute(line), Ok(String::new()));
        }
        session.quit();
    }
}
