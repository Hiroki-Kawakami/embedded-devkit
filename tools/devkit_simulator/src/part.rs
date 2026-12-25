/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What a machine is made of, and what of it outlives the machine.
 */

use std::sync::Arc;

use crate::bus::{Device, Line};
use crate::clock::Clock;
use crate::memory::Memory;

/// What a device is connected to.
pub struct Board {
    pub memory: Arc<Memory>,
    pub clock: Arc<Clock>,
    pub line: Box<dyn Line>,
}

pub struct Command {
    pub name: &'static str,
    /// Its arguments, for a person to read.
    pub usage: &'static str,
}

/// The host's side of a device: what it uses of the host, what stays as it is
/// across resets, and commands for its user.
pub trait Part: Send + Sync {
    /// Makes the device of a machine that is about to start.
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String>;

    fn commands(&self) -> &'static [Command] {
        &[]
    }

    /// Whether the program has set the device up, so that `execute` can have an
    /// effect. Commands wait for it for a while.
    fn is_ready(&self) -> bool {
        true
    }

    /// Carries out one of `commands`, and returns what to answer, in a line.
    fn execute(&self, command: &str, _args: &[&str]) -> Result<String, String> {
        Err(format!("there is no command {command}"))
    }
}

/// Where a part's device is in the machine.
pub struct Slot {
    pub address: usize,
    pub interrupt: Option<usize>,
    pub part: Arc<dyn Part>,
}
