/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Starting harts, and ending the program.
 */

use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::bus::Device;
use crate::protocol::{SYSTEM_EXIT, SYSTEM_RESET, SYSTEM_START};

const EXIT: u32 = SYSTEM_EXIT as u32;
const RESET: u32 = SYSTEM_RESET as u32;
const START: u32 = SYSTEM_START as u32;

/// Why a machine stopped.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Exit {
    /// The program ended with this status.
    Status(u32),
    /// The program asked to be started again.
    Reset,
    /// A hart could not go on.
    Fault(String),
    Timeout,
}

struct State {
    exit: Option<Exit>,
    /// Where each hart starts.
    entries: Vec<Option<u32>>,
}

/// What a machine waits for.
pub struct Control {
    state: Mutex<State>,
    changed: Condvar,
}

impl Control {
    pub fn new(harts: usize) -> Self {
        Self { state: Mutex::new(State { exit: None, entries: vec![None; harts] }), changed: Condvar::new() }
    }

    /// Only the first one counts.
    pub fn end(&self, exit: Exit) {
        self.state.lock().unwrap().exit.get_or_insert(exit);
        self.changed.notify_all();
    }

    /// `None` if there is no such hart. Has no effect on one that was started.
    pub fn start(&self, hart: usize, entry: u32) -> Option<()> {
        self.state.lock().unwrap().entries.get_mut(hart)?.get_or_insert(entry);
        self.changed.notify_all();
        Some(())
    }

    /// Returns `Exit::Timeout` once `timeout` has passed.
    pub fn wait_end(&self, timeout: Option<Duration>) -> Exit {
        let end = timeout.map(|t| Instant::now() + t);
        let mut state = self.state.lock().unwrap();
        loop {
            if let Some(exit) = &state.exit {
                return exit.clone();
            }
            state = match end.map(|end| end.saturating_duration_since(Instant::now())) {
                None => self.changed.wait(state).unwrap(),
                Some(Duration::ZERO) => return Exit::Timeout,
                Some(left) => self.changed.wait_timeout(state, left).unwrap().0,
            };
        }
    }

    /// Where `hart` starts, or `None` if the machine ends first.
    pub fn wait_start(&self, hart: usize) -> Option<u32> {
        let mut state = self.state.lock().unwrap();
        while state.exit.is_none() {
            if state.entries[hart].is_some() {
                return state.entries[hart];
            }
            state = self.changed.wait(state).unwrap();
        }
        None
    }
}

pub struct System {
    control: Arc<Control>,
}

impl System {
    pub fn new(control: Arc<Control>) -> Self {
        Self { control }
    }
}

impl Device for System {
    fn read(&self, _: u32) -> Option<u32> {
        None
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        match offset {
            EXIT => self.control.end(Exit::Status(value)),
            RESET => self.control.end(Exit::Reset),
            START.. => self.control.start((offset - START) as usize / 4, value)?,
            _ => return None,
        }
        Some(())
    }
}
