/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::{Jack, Outputs, RETRY};
use crate::executor::{sleep, sleep_aligned};
use crate::hal;
use crate::hal::gpio::{InputPin, Trigger, WaitPin};
use crate::sync::Mutex;
use crate::time::Duration;

const DEBOUNCE: Duration = Duration::from_millis(20);

/// Waits for the pin to change.
pub struct Waited;

/// Reads the pin every so often.
pub struct Polled(Duration);

/// A pin whose level tells whether an output is connected, for the `run` of an
/// `OutputRouting`.
pub struct PinDetect<P, M> {
    /// Only `run` takes it, for as long as it runs.
    pin: Mutex<P>,
    active_high: bool,
    output: Outputs,
    mode: M,
}

impl<P: WaitPin> PinDetect<P, Waited> {
    /// `pin` is at the level of `active_high` while `output` is connected.
    pub fn new(pin: P, active_high: bool, output: Outputs) -> Self {
        Self { pin: Mutex::new(pin), active_high, output, mode: Waited }
    }
}

impl<P: InputPin> PinDetect<P, Polled> {
    /// As `new`, but reads the pin every `period`.
    pub fn polled(pin: P, active_high: bool, output: Outputs, period: Duration) -> Self {
        Self { pin: Mutex::new(pin), active_high, output, mode: Polled(period) }
    }
}

impl<P: InputPin, M> PinDetect<P, M> {
    /// Reports the level of the pin, and returns it. Of errors in a row, only
    /// the first one is logged.
    async fn read(&self, pin: &mut P, jack: &Jack, failing: &mut bool) -> hal::Result<bool> {
        let level = pin.get().await;
        match level {
            Ok(high) => jack.report(self.output, high == self.active_high),
            Err(error) if !*failing => crate::error!("audio: detecting {:?}: {error:?}", self.output),
            Err(_) => {}
        }
        *failing = level.is_err();
        level
    }
}

impl<P: WaitPin> PinDetect<P, Waited> {
    /// Does not return.
    pub async fn run(&self, jack: &Jack) {
        let mut pin = self.pin.lock_async().await;
        let mut failing = false;
        loop {
            let changed = match self.read(&mut pin, jack, &mut failing).await {
                Ok(high) => pin.wait(if high { Trigger::Low } else { Trigger::High }).await,
                Err(error) => Err(error),
            };
            sleep(if changed.is_ok() { DEBOUNCE } else { RETRY }).await;
        }
    }
}

impl<P: InputPin> PinDetect<P, Polled> {
    /// Does not return.
    pub async fn run(&self, jack: &Jack) {
        let mut pin = self.pin.lock_async().await;
        let mut failing = false;
        loop {
            let _ = self.read(&mut pin, jack, &mut failing).await;
            sleep_aligned(self.mode.0).await;
        }
    }
}
