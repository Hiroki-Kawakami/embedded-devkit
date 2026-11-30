/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Threads. Those of higher priorities, from 0 to 31, run first. Of the same
 * priority, they take turns.
 */

#[cfg(feature = "sched-stats")]
mod counters;
#[cfg(test)]
mod host;
mod id;
mod inherit;
#[cfg(not(test))]
pub(crate) mod kernel;
#[cfg_attr(test, allow(dead_code))]
mod sched;
#[cfg(not(test))]
mod spawn;
#[cfg(all(feature = "sched-stats", not(test)))]
mod stats;

use core::fmt;

#[cfg(test)]
pub(crate) use host::*;
pub(crate) use id::ThreadId;
pub(crate) use inherit::{Donor, Inheritance};
#[cfg(not(test))]
pub(crate) use kernel::{
    current_id, current_priority, is_idle, runs_elsewhere, update_priority, wait_for_lock, wake_locker,
    with_inheritance,
};
#[cfg(not(test))]
pub use spawn::*;
#[cfg(all(feature = "sched-stats", not(test)))]
pub use stats::{CoreStats, Stats, ThreadStats, stats};

#[cfg(not(test))]
const DEFAULT_PRIORITY: u8 = 5;
const NAME_LEN: usize = 16;

#[derive(Clone, Copy)]
struct Name {
    bytes: [u8; NAME_LEN],
    len: u8,
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

impl Name {
    /// Cut off at 16 bytes.
    fn new(name: &str) -> Self {
        let name = &name[..name.floor_char_boundary(NAME_LEN)];
        let mut bytes = [0; NAME_LEN];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        Self { bytes, len: name.len() as u8 }
    }

    fn as_str(&self) -> &str {
        unsafe { str::from_utf8_unchecked(&self.bytes[..self.len as usize]) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnError {
    NoMemory,
    /// There can be 255, `main` included.
    TooManyThreads,
}

#[cfg(test)]
mod tests {
    use super::Name;

    #[test]
    fn names_are_cut_off_at_a_char_boundary() {
        assert_eq!(Name::new("main").as_str(), "main");
        assert_eq!(Name::new("exactly 16 bytes").as_str(), "exactly 16 bytes");
        assert_eq!(Name::new("ああああああ").as_str(), "あああああ");
    }
}
