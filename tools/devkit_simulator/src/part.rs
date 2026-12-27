/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What a machine is made of, and what of it outlives the machine.
 */

use std::sync::Arc;

pub use devkit_console_protocol::call::{Call, Value};
pub use devkit_console_protocol::schema::Command;
pub use devkit_console_protocol::wire::Answer;

use crate::bus::{Device, Line};
use crate::clock::Clock;
use crate::memory::Memory;

/// What a device is connected to.
pub struct Board {
    pub memory: Arc<Memory>,
    pub clock: Arc<Clock>,
    pub line: Box<dyn Line>,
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

    /// Carries out one of `commands`. The text of the answer, or of the error,
    /// is a line.
    fn execute(&self, call: &Call) -> Result<Answer, String> {
        Err(format!("there is no command `{call}`"))
    }
}

/// Where a part's device is in the machine.
pub struct Slot {
    pub address: usize,
    pub interrupt: Option<usize>,
    pub part: Arc<dyn Part>,
}
