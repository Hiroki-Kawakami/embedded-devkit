/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands, one after another, in the time of the program. See
 * docs/simulator.md.
 */

use std::sync::Arc;

use crate::clock::Waiter;
use crate::part::{Command, Part};
use crate::session::{Session, State};

/// Times are in microseconds.
const TAP: u64 = 80_000;
const READY_TIMEOUT: u64 = 5_000_000;
const READY_INTERVAL: u64 = 10_000;

const COMMANDS: [Command; 5] = [
    Command { name: "tap", usage: "X Y [ID]" },
    Command { name: "wait", usage: "MS" },
    Command { name: "reset", usage: "" },
    Command { name: "quit", usage: "" },
    Command { name: "help", usage: "" },
];

/// Someone who gives commands, from one thread. No time is skipped between
/// them, nor from the start of a machine to the next command.
pub struct Operator<'a> {
    session: &'a Session,
    id: u64,
}

impl Drop for Operator<'_> {
    fn drop(&mut self) {
        self.session.leave(self.id);
    }
}

impl<'a> Operator<'a> {
    pub fn new(session: &'a Session) -> Self {
        Self { session, id: session.enter() }
    }

    /// Carries out the lines of `text` up to `quit`. An error, also that the
    /// program is over, ends it.
    pub fn run(&mut self, text: &str) -> Result<(), String> {
        for (number, line) in text.lines().enumerate() {
            let result = self.waiter().map(|_| ()).and_then(|()| self.execute(line));
            if self.session.is_quitting() {
                return Ok(());
            }
            result.map_err(|error| format!("line {}: {error}", number + 1))?;
        }
        let end = self.waiter().map(|_| ());
        if self.session.is_quitting() { Ok(()) } else { end.map_err(|error| format!("at its end: {error}")) }
    }

    /// Returns what to answer, in a line.
    pub fn execute(&mut self, line: &str) -> Result<String, String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((command, args)) = words.split_first().filter(|(first, _)| !first.starts_with('#')) else {
            return Ok(String::new());
        };
        let session = self.session;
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
            ("help", []) => return Ok(self.usage()),
            _ => return Err(format!("`{line}` is none of: {}", self.usage())),
        }
        Ok(String::new())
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn commands_have_names_of_their_own() {
        let session = Session::new(Arc::new(Mutex::new(Vec::new())), None, false).unwrap();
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
