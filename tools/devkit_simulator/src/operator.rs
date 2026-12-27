/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands, one after another, in the time of the program. See
 * docs/simulator.md.
 */

use std::sync::Arc;

use devkit_console_protocol::schema;
use devkit_console_protocol::wire::Answer;

use crate::clock::Waiter;
use crate::devices::Console;
use crate::part::{Command, Part};
use crate::session::{Session, State};

/// Times are in microseconds.
const TAP: u64 = 80_000;
const READY_TIMEOUT: u64 = 5_000_000;
const READY_INTERVAL: u64 = 10_000;
/// Without any more of the answer.
const ANSWER_TIMEOUT: u64 = 30_000_000;
const ANSWER_INTERVAL: u64 = 1_000;

const COMMANDS: [Command; 5] = [
    Command {
        name: "tap",
        arguments: &["x integer 0 65535", "y integer 0 65535", "?id integer 0 255"],
        about: "Touches the panel for a moment.",
    },
    Command {
        name: "wait",
        arguments: &["ms integer 0 4294967295"],
        about: "Waits for this many milliseconds, in the time of the program.",
    },
    Command { name: "reset", arguments: &[], about: "Starts the program again." },
    Command { name: "quit", arguments: &[], about: "Ends the simulator." },
    Command { name: "help", arguments: &[], about: "Lists the commands." },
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
    pub fn execute_next(&mut self, line: &str) -> Result<Answer, String> {
        let result = self.waiter().map(|_| ()).and_then(|()| self.execute(line));
        if self.session.is_quitting() { Ok(Answer::default()) } else { result }
    }

    pub fn execute(&mut self, line: &str) -> Result<Answer, String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((command, args)) = words.split_first().filter(|(first, _)| !first.starts_with('#')) else {
            return Ok(Answer::default());
        };
        let session = self.session.clone();
        for slot in session.devices().slots() {
            if slot.part.commands().iter().any(|c| c.name == *command) {
                self.wait_ready(&*slot.part)?;
                return slot.part.execute(command, args).map(Answer::from);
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
            _ => {
                if let Some(command) = COMMANDS.iter().find(|c| c.name == *command) {
                    return Err(format!("`{line}` is not as `{}`", command.usage()));
                }
                if self.takes_requests() {
                    return self.ask(line);
                }
                let own = schema::help(self.commands(), &Answer::default());
                return Err(format!("`{line}` is none of: {}", own.text));
            }
        }
        Ok(Answer::default())
    }

    /// Also waits for a program that has just started.
    fn takes_requests(&mut self) -> bool {
        self.wait_until(READY_TIMEOUT, |console| console.takes_requests().then_some(())).is_some()
    }

    fn ask(&mut self, line: &str) -> Result<Answer, String> {
        self.session.devices().console.request(line)?;
        let mut len = 0;
        loop {
            let more = self.wait_until(ANSWER_TIMEOUT, |console| {
                let answer = console.answer();
                let last_len = std::mem::replace(&mut len, console.answer_len());
                (answer.is_some() || len != last_len).then_some(answer)
            });
            match more {
                Some(Some(answer)) => return answer,
                Some(None) => {}
                None => return Err(format!("the program did not answer `{line}` in time")),
            }
        }
    }

    /// Also without an answer of the program.
    fn help(&mut self) -> Answer {
        let program = if self.takes_requests() { self.ask("help").unwrap_or_default() } else { Answer::default() };
        schema::help(self.commands(), &program)
    }

    /// Those that do not go to the program.
    fn commands(&self) -> impl Iterator<Item = &'static Command> {
        self.session.devices().slots().iter().flat_map(|slot| slot.part.commands()).chain(&COMMANDS)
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
    fn wait_until<T>(&mut self, time: u64, mut find: impl FnMut(&Console) -> Option<T>) -> Option<T> {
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn commands_have_names_of_their_own() {
        let session = Session::new(Arc::new(|_| {}), None, false).unwrap();
        let names: Vec<_> = Operator::new(&session).commands().map(|c| c.name).collect();
        assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len());
        let help = session.execute("help").unwrap();
        assert_eq!(help.text, names.join(", "));
        // None is of a program.
        let schemas = schema::commands(&help.data, |_| None).unwrap();
        assert!(schemas.iter().map(|schema| &schema.name).eq(&names));
        assert_eq!(session.execute("jump 3"), Err(format!("`jump 3` is none of: {}", help.text)));
        assert_eq!(session.execute("reset now"), Err("`reset now` is not as `reset`".into()));
        assert_eq!(session.execute("tap 1"), Err("`tap 1` is not as `tap X Y [ID]`".into()));
        assert!(session.execute("wait -1").is_err());
        for line in ["", "  ", "# jump", "#jump"] {
            assert_eq!(session.execute(line), Ok(Answer::default()));
        }
        session.quit();
    }
}
