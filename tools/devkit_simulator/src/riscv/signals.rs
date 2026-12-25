/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the rest of the machine tells a hart, from any thread.
 */

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::clock::{Clock, Waiter};

pub const SOFTWARE: u32 = 1 << 3;
pub const TIMER: u32 = 1 << 7;
pub const EXTERNAL: u32 = 1 << 11;

#[derive(Default)]
pub struct Signals {
    /// `mip`.
    pending: AtomicU32,
    /// Makes the hart look at the rest before its next jump.
    attention: AtomicBool,
    started: AtomicBool,
    stop: AtomicBool,
    halting: AtomicBool,
    /// Of the thread that runs the hart.
    waiter: Waiter,
}

impl Signals {
    pub fn new(clock: Arc<Clock>) -> Self {
        Self { waiter: Waiter::new(clock), ..Self::default() }
    }

    pub fn set(&self, interrupt: u32, on: bool) {
        if !on {
            self.pending.fetch_and(!interrupt, Ordering::Release);
        } else if self.pending.fetch_or(interrupt, Ordering::Release) & interrupt == 0 {
            self.alert();
        }
    }

    pub fn pending(&self) -> u32 {
        self.pending.load(Ordering::Acquire)
    }

    pub fn is_set(&self, interrupt: u32) -> bool {
        self.pending() & interrupt != 0
    }

    /// The hart runs from now on, even if its thread is yet to find out.
    pub fn set_started(&self) {
        self.started.store(true, Ordering::Release);
        self.waiter.wake();
    }

    pub fn is_started(&self) -> bool {
        self.started.load(Ordering::Acquire)
    }

    /// Makes `Hart::run` return.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Release);
        self.alert();
    }

    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    /// Makes `Hart::run` return, too, but to go on later.
    pub fn set_halting(&self, on: bool) {
        self.halting.store(on, Ordering::Release);
        if on {
            self.alert();
        }
    }

    pub fn is_halting(&self) -> bool {
        self.halting.load(Ordering::Acquire)
    }

    pub(crate) fn alert(&self) {
        self.attention.store(true, Ordering::Release);
        self.waiter.wake();
    }

    pub(crate) fn attention(&self) -> &AtomicBool {
        &self.attention
    }

    pub(crate) fn waiter(&self) -> &Waiter {
        &self.waiter
    }
}
