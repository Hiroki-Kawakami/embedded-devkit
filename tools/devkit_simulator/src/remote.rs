/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The session for other processes, through a hub. See docs/simulator.md.
 */

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use devkit_console_protocol::call::Call;
use devkit_console_protocol::hub::Machine;
use devkit_console_protocol::wire::Answer;

use crate::operator::Operator;
use crate::session::Session;

pub struct Remote {
    session: Arc<Session>,
    /// That of the script that runs.
    script: Mutex<Option<Operator>>,
    /// Told without waiting for a command that runs.
    scripted: AtomicBool,
    start: Mutex<Start>,
    changed: Condvar,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Start {
    Waiting,
    Wanted,
    Done,
}

impl Remote {
    pub fn new(session: Arc<Session>) -> Self {
        Self {
            session,
            script: Mutex::default(),
            scripted: AtomicBool::new(false),
            start: Mutex::new(Start::Waiting),
            changed: Condvar::new(),
        }
    }

    /// Waits until a client wants the program to start, or the session is over.
    /// False after `timeout`.
    pub fn wait_start(&self, timeout: Duration) -> bool {
        let start = self.start.lock().unwrap();
        *self.changed.wait_timeout_while(start, timeout, |start| *start == Start::Waiting).unwrap().0 != Start::Waiting
    }

    /// The session has the program. Until then, the client that wants it to
    /// start waits, and its commands with it.
    pub fn set_started(&self) {
        *self.start.lock().unwrap() = Start::Done;
        self.changed.notify_all();
    }

    /// Whether a client runs a script.
    pub fn is_scripted(&self) -> bool {
        self.scripted.load(Ordering::Relaxed)
    }

    fn want_start(&self) -> MutexGuard<'_, Start> {
        let mut start = self.start.lock().unwrap();
        if *start == Start::Waiting {
            *start = Start::Wanted;
        }
        self.changed.notify_all();
        start
    }
}

impl Machine for Remote {
    fn input(&self, bytes: &[u8]) -> Result<(), String> {
        self.session.devices().console.input(bytes)
    }

    fn execute(&self, call: &Call) -> Result<Answer, String> {
        match &mut *self.script.lock().unwrap() {
            Some(operator) => operator.in_script(|operator| operator.call(call)),
            None => Operator::new(&self.session).call(call),
        }
    }

    /// A program that hangs would not end the command before it.
    fn execute_meanwhile(&self, call: &Call) -> Option<Result<Answer, String>> {
        (call.name == "reset").then(|| self.session.execute_reset().map(|()| Answer::default()))
    }

    fn begin_script(&self) {
        self.scripted.store(true, Ordering::Relaxed);
        *self.script.lock().unwrap() = Some(Operator::new(&self.session));
    }

    fn end_script(&self) {
        *self.script.lock().unwrap() = None;
        self.scripted.store(false, Ordering::Relaxed);
    }

    fn begin_flash(&self, _: bool) -> Result<(), String> {
        Err("the simulator writes its flash as it starts".into())
    }

    fn end_flash(&self) {}

    fn start(&self) {
        drop(self.changed.wait_while(self.want_start(), |start| *start != Start::Done).unwrap());
    }

    fn quit(&self) {
        self.session.quit();
        drop(self.want_start());
    }
}
