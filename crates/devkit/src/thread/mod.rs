/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Threads. Those of higher priorities, from 0 to 31, run first. Of the same
 * priority, they take turns.
 */

#[cfg(devkit_sched_stats)]
mod counters;
#[cfg(not(target_os = "none"))]
mod host;
mod id;
mod inherit;
#[cfg(target_os = "none")]
pub(crate) mod kernel;
#[cfg_attr(not(target_os = "none"), allow(dead_code))]
mod sched;
#[cfg(target_os = "none")]
mod spawn;
#[cfg(all(devkit_sched_stats, target_os = "none"))]
mod stats;

use core::fmt;

#[cfg(not(target_os = "none"))]
pub(crate) use host::*;
#[cfg(not(target_os = "none"))]
pub use host::{
    Builder, JoinHandle, Scope, ScopedJoinHandle, can_wait, is_stopped, scope, sleep, spawn, yield_now,
};
pub(crate) use id::ThreadId;
pub(crate) use inherit::{Donor, Inheritance};
#[cfg(target_os = "none")]
pub use kernel::{can_wait, is_stopped, others_halted};
#[cfg(target_os = "none")]
pub(crate) use kernel::{
    current_id, current_priority, executor, is_idle, notify, runs_elsewhere, set_executor, take_notified,
    update_priority, wait, with_inheritance,
};
#[cfg(target_os = "none")]
pub use spawn::*;
#[cfg(all(devkit_sched_stats, target_os = "none"))]
pub use stats::{CoreStats, Stats, ThreadStats, stats};

const DEFAULT_PRIORITY: u8 = 5;
#[cfg_attr(all(not(target_os = "none"), not(test)), allow(dead_code))]
const NAME_LEN: usize = 16;

// The bits of `notify`. Each is for one kind of waiting, which clears it.
const LOCK: u8 = 1 << 0;
#[cfg(target_os = "none")]
const PARK: u8 = 1 << 1;
#[cfg(target_os = "none")]
const JOIN: u8 = 1 << 2;
/// An executor has something to do.
pub(crate) const EXECUTOR: u8 = 1 << 3;
/// The future of `block_on` was woken.
pub(crate) const BLOCK_ON: u8 = 1 << 4;

/// Returns false at `deadline`, and true after `wake_locker`, perhaps of an
/// earlier wait.
pub(crate) fn wait_for_lock(deadline: u64) -> bool {
    wait(LOCK, deadline) != 0
}

pub(crate) fn wake_locker(id: ThreadId) {
    notify(id, LOCK);
}

impl Builder {
    /// The stack size, priority and core of a setting.
    pub fn config(self, thread: devkit_config::Thread) -> Self {
        self.stack_size(thread.stack_size).priority(thread.priority).core(thread.core)
    }
}

#[derive(Clone, Copy)]
#[cfg_attr(all(not(target_os = "none"), not(test)), allow(dead_code))]
struct Name {
    bytes: [u8; NAME_LEN],
    len: u8,
}

impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

#[cfg_attr(all(not(target_os = "none"), not(test)), allow(dead_code))]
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
