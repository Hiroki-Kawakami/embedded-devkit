/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ptr;

use super::Spinlock;
use super::queue::{WaitQueue, Waiter, wake};
use crate::time::{Duration, Instant, deadline};

/// Threads take in the order of their priorities. What does not wait may be
/// called from any context.
pub struct Semaphore {
    state: Spinlock<State>,
}

struct State {
    count: u32,
    max: u32,
    takers: WaitQueue,
}

impl Semaphore {
    /// Panics if `max` is 0 or less than `initial`.
    pub const fn new(initial: u32, max: u32) -> Self {
        assert!(max > 0 && initial <= max);
        Self { state: Spinlock::new(State { count: initial, max, takers: WaitQueue::new() }) }
    }

    pub fn take(&self) {
        self.take_until(u64::MAX);
    }

    pub fn try_take(&self) -> bool {
        self.state.with(State::try_take)
    }

    /// Returns false after `timeout`.
    pub fn take_timeout(&self, timeout: Duration) -> bool {
        self.take_until(deadline(timeout))
    }

    /// Returns false at `deadline`.
    pub fn take_deadline(&self, deadline: Instant) -> bool {
        self.take_until(deadline.since_boot().as_micros() as u64)
    }

    fn take_until(&self, deadline: u64) -> bool {
        if self.try_take() {
            return true;
        }
        let waiter = Waiter::new(ptr::null_mut());
        let taken = self.state.with(|state| {
            let taken = state.try_take();
            if !taken {
                unsafe { state.takers.push(&waiter) };
            }
            taken
        });
        taken || waiter.wait(deadline) || !self.state.with(|state| state.takers.remove(&waiter))
    }

    /// Returns false if the count is at its maximum.
    pub fn give(&self) -> bool {
        let (given, thread) = self.state.with(|state| {
            let thread = state.takers.pop(|_| ());
            let given = thread.is_some() || state.count < state.max;
            if given && thread.is_none() {
                state.count += 1;
            }
            (given, thread)
        });
        wake(thread);
        given
    }

    pub fn count(&self) -> u32 {
        self.state.with(|state| state.count)
    }
}

impl State {
    // While threads wait, the count is 0.
    fn try_take(&mut self) -> bool {
        let taken = self.count > 0;
        self.count -= taken as u32;
        taken
    }
}
