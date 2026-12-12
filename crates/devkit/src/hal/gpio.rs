/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;

use super::Result;

pub trait OutputPin: Send + 'static {
    /// Returns once the pin is driven so.
    fn set(&mut self, high: bool) -> impl Future<Output = Result<()>> + Send;
}

/// An output that is driven at once, from any thread and without a lock, as
/// with registers that set and clear the pins one by one.
pub trait SyncOutputPin: Send + Sync + 'static {
    fn set(&self, high: bool);
}

pub trait InputPin: Send + 'static {
    fn get(&mut self) -> impl Future<Output = Result<bool>> + Send;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trigger {
    High,
    Low,
    Rising,
    Falling,
    AnyEdge,
}

/// An input that can wait for changes, as one with an interrupt can.
pub trait WaitPin: InputPin {
    /// A level returns at once if the pin is at it already. An edge counts
    /// only after the call. Either way, it returns even if the pin is back by
    /// the time the future runs again.
    fn wait(&mut self, trigger: Trigger) -> impl Future<Output = Result<()>> + Send;
}
