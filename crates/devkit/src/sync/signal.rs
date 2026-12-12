/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::{Future, poll_fn};
use core::task::Poll;

use super::Spinlock;
use super::queue::{Wake, wake};
use crate::code;
use crate::thread;
use crate::time::{Duration, deadline};

/// Holds the latest value until a thread or future takes it. Only one may
/// wait at a time.
pub struct Signal<T> {
    state: Spinlock<State<T>>,
}

struct State<T> {
    value: Option<T>,
    waiter: Option<Wake>,
}

impl<T: Send> Signal<T> {
    pub const fn new() -> Self {
        Self { state: Spinlock::new(State { value: None, waiter: None }) }
    }

    /// From any context. Drops the value that was not taken yet, if any.
    #[code(kernel)]
    pub fn signal(&self, value: T) {
        let mut value = Some(value);
        let waiter = self.state.with(|state| {
            core::mem::swap(&mut state.value, &mut value);
            state.waiter.take()
        });
        wake(waiter);
    }

    /// From any context.
    pub fn try_take(&self) -> Option<T> {
        self.state.with(|state| state.value.take())
    }

    /// Blocks the calling thread, and so every future of an executor it runs.
    pub fn wait(&self) -> T {
        match self.wait_until(u64::MAX) {
            Some(value) => value,
            None => unreachable!(),
        }
    }

    /// Returns `None` after `timeout`.
    pub fn wait_timeout(&self, timeout: Duration) -> Option<T> {
        self.wait_until(deadline(timeout))
    }

    fn wait_until(&self, deadline: u64) -> Option<T> {
        let me = thread::current_id();
        loop {
            if let Some(value) = self.take_or_wait(Wake::Thread(me)) {
                return Some(value);
            }
            if !thread::wait_for_lock(deadline) {
                let (value, waiter) = self.state.with(|state| (state.value.take(), state.waiter.take()));
                drop(waiter);
                return value;
            }
        }
    }

    /// No value is lost if the future is dropped.
    pub fn wait_async(&self) -> impl Future<Output = T> + '_ {
        poll_fn(|cx| {
            let waker = Wake::Waker(Some(cx.waker().clone()));
            self.take_or_wait(waker).map_or(Poll::Pending, Poll::Ready)
        })
    }

    fn take_or_wait(&self, waiter: Wake) -> Option<T> {
        // What is replaced or not used is dropped outside the critical section.
        let mut waiter = Some(waiter);
        self.state.with(|state| {
            let value = state.value.take();
            if value.is_none() {
                core::mem::swap(&mut state.waiter, &mut waiter);
            }
            value
        })
    }
}

impl<T: Send> Default for Signal<T> {
    fn default() -> Self {
        Self::new()
    }
}
