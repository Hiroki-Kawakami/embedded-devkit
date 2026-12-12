/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What `Sched` counts for the statistics.
 */

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ThreadCounters {
    pub starts: u32,
    pub preemptions: u32,
    pub slices: u32,
    pub migrations: u32,
    /// Up to the last switch of its core, in microseconds.
    pub run_time: u64,
}

impl ThreadCounters {
    pub const fn new() -> Self {
        Self { starts: 0, preemptions: 0, slices: 0, migrations: 0, run_time: 0 }
    }

    pub fn start(&mut self, moved: bool) {
        // It has not run anywhere before the first.
        self.migrations += (moved && self.starts > 0) as u32;
        self.starts += 1;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct CoreCounters {
    pub switches: u32,
    pub interrupts_sent: u32,
    /// As for threads.
    pub idle_time: u64,
    /// When it last switched.
    pub since: u64,
}

impl CoreCounters {
    pub const fn new() -> Self {
        Self { switches: 0, interrupts_sent: 0, idle_time: 0, since: 0 }
    }
}
