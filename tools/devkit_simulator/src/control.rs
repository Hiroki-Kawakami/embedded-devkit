/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Starting harts, and ending the program.
 */

use std::fmt::{self, Display, Formatter};
use std::sync::{Arc, Condvar, Mutex};

use crate::bus::Device;
use crate::clock::FOREVER;
use crate::protocol::{SYSTEM_EXIT, SYSTEM_RESET, SYSTEM_START};
use crate::riscv::Signals;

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
    /// Something else is to run instead.
    Interrupted,
}

impl Display for Exit {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Status(status) => write!(f, "the program ended with status {status}"),
            Self::Reset => write!(f, "the program was reset"),
            Self::Fault(what) => write!(f, "{what}"),
            Self::Interrupted => write!(f, "the program was stopped"),
        }
    }
}

struct State {
    exit: Option<Exit>,
    /// Where each hart starts.
    entries: Vec<Option<u32>>,
}

/// What a machine waits for.
pub struct Control {
    harts: Vec<Arc<Signals>>,
    state: Mutex<State>,
    ended: Condvar,
}

impl Control {
    pub fn new(harts: Vec<Arc<Signals>>) -> Self {
        let state = Mutex::new(State { exit: None, entries: vec![None; harts.len()] });
        Self { harts, state, ended: Condvar::new() }
    }

    /// Only the first one counts.
    pub fn end(&self, exit: Exit) {
        self.state.lock().unwrap().exit.get_or_insert(exit);
        self.ended.notify_all();
        self.harts.iter().for_each(|hart| hart.waiter().wake());
    }

    /// `None` if there is no such hart. Has no effect on one that was started.
    pub fn start(&self, hart: usize, entry: u32) -> Option<()> {
        self.state.lock().unwrap().entries.get_mut(hart)?.get_or_insert(entry);
        self.harts[hart].waiter().wake();
        Some(())
    }

    pub fn wait_end(&self) -> Exit {
        let mut state = self.state.lock().unwrap();
        loop {
            if let Some(exit) = &state.exit {
                return exit.clone();
            }
            state = self.ended.wait(state).unwrap();
        }
    }

    /// Where `hart` starts, or `None` if the machine ends first. For the
    /// thread that runs the hart.
    pub fn wait_start(&self, hart: usize) -> Option<u32> {
        loop {
            let state = self.state.lock().unwrap();
            if state.exit.is_some() {
                return None;
            }
            if state.entries[hart].is_some() {
                return state.entries[hart];
            }
            self.harts[hart].waiter().wait(state, FOREVER);
        }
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
