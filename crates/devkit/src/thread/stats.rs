/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec::Vec;

use super::counters::{CoreCounters, ThreadCounters};
use super::{Name, kernel};
use crate::time::Duration;

/// What has been counted since each thread and core started. Threads that have
/// ended are left out.
#[derive(Clone, Debug)]
pub struct Stats {
    pub threads: Vec<ThreadStats>,
    pub cores: Vec<CoreStats>,
}

#[derive(Clone, Debug)]
pub struct ThreadStats {
    name: Name,
    /// Without what it inherits.
    pub priority: u32,
    /// How often a core began to run it.
    pub starts: u32,
    /// How often a thread of a higher priority took its core.
    pub preemptions: u32,
    /// How often its slice ran out for another thread of its priority.
    pub slices: u32,
    /// How many of `starts` were on another core than before.
    pub migrations: u32,
    /// Includes the interrupt handlers that interrupted it.
    pub run_time: Duration,
}

impl ThreadStats {
    pub fn name(&self) -> &str {
        self.name.as_str()
    }
}

#[derive(Clone, Debug)]
pub struct CoreStats {
    /// Between threads, or to or from being idle.
    pub switches: u32,
    /// How often it interrupted other cores for the kernel.
    pub interrupts_sent: u32,
    /// Includes the interrupt handlers that ran meanwhile.
    pub idle_time: Duration,
}

/// Each thread and core is read at a slightly different time.
pub fn stats() -> Stats {
    let cores = (0..kernel::CORES).map(|core| {
        let CoreCounters { switches, interrupts_sent, idle_time, .. } = kernel::core_counters(core);
        CoreStats { switches, interrupts_sent, idle_time: Duration::from_micros(idle_time) }
    });
    let cores = cores.collect();
    let mut threads = Vec::new();
    for slot in 0..u8::MAX {
        // Outside the critical section, as it allocates.
        threads.extend(kernel::thread_counters(slot).map(|(name, priority, counters)| {
            let ThreadCounters { starts, preemptions, slices, migrations, run_time } = counters;
            let run_time = Duration::from_micros(run_time);
            ThreadStats { name, priority: priority as u32, starts, preemptions, slices, migrations, run_time }
        }));
    }
    Stats { threads, cores }
}
