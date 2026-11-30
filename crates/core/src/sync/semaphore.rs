/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;
use core::pin::Pin;
use core::ptr::null_mut;
use core::task::{Context, Poll};

use super::Spinlock;
use super::queue::{Acquire, Gate, Rights, acquire, wake};
use crate::code;
use crate::time::{Duration, Instant, deadline};

/// Threads and futures take in the order of their priorities. What does not
/// wait may be called from any context.
pub struct Semaphore {
    state: Spinlock<State>,
}

struct State {
    rights: Rights,
    max: u32,
}

impl Semaphore {
    /// Panics if `max` is 0 or less than `initial`.
    pub const fn new(initial: u32, max: u32) -> Self {
        assert!(max > 0 && initial <= max);
        Self { state: Spinlock::new(State { rights: Rights::new(initial), max }) }
    }

    /// Blocks the calling thread, and so every future of an executor it runs.
    pub fn take(&self) {
        acquire(&self, null_mut(), u64::MAX);
    }

    pub fn try_take(&self) -> bool {
        self.state.with(|state| state.rights.take())
    }

    /// Returns false after `timeout`.
    pub fn take_timeout(&self, timeout: Duration) -> bool {
        self.try_take() || acquire(&self, null_mut(), deadline(timeout)).is_some()
    }

    /// Returns false at `deadline`.
    pub fn take_deadline(&self, deadline: Instant) -> bool {
        acquire(&self, null_mut(), deadline.micros()).is_some()
    }

    /// Takes nothing if the future is dropped before it returns.
    pub fn take_async(&self) -> SemaphoreTake<'_> {
        SemaphoreTake(Acquire::new(self))
    }

    /// Returns false if the count is at its maximum.
    #[code(kernel)]
    pub fn give(&self) -> bool {
        let mut given = false;
        let waiting = self.state.with(|state| {
            given = state.rights.free() < state.max;
            if given { state.rights.put() } else { None }
        });
        wake(waiting);
        given
    }

    pub fn count(&self) -> u32 {
        self.state.with(|state| state.rights.free())
    }
}

impl Gate for &Semaphore {
    fn with<R>(&self, f: impl FnOnce(&mut Rights, bool) -> R) -> R {
        self.state.with(|state| f(&mut state.rights, false))
    }

    fn give_back(&self) {
        // Lost if the count has reached its maximum meanwhile.
        self.give();
    }
}

pub struct SemaphoreTake<'a>(Acquire<&'a Semaphore>);

impl Future for SemaphoreTake<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        unsafe { self.map_unchecked_mut(|this| &mut this.0) }.poll_acquire(cx).map(|_| ())
    }
}
