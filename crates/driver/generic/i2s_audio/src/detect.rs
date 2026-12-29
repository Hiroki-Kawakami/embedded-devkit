/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;
use core::time::Duration;

use devkit::device::audio::{Jack, Outputs};
use devkit::executor::{sleep, sleep_aligned};
use devkit::hal;
use devkit::hal::gpio::{InputPin, Trigger, WaitPin};
use devkit::sync::Mutex;

const DEBOUNCE: Duration = Duration::from_millis(20);
const RETRY: Duration = Duration::from_millis(500);

/// Tells which outputs are connected.
pub trait Detect: Send + Sync + 'static {
    /// Those that it tells of.
    fn outputs(&self) -> Outputs;

    /// Runs while the device is registered, and reports to `jack`, first as it
    /// starts.
    fn run(&self, jack: &Jack) -> impl Future<Output = ()> + Send;
}

pub struct NoDetect;

impl Detect for NoDetect {
    fn outputs(&self) -> Outputs {
        Outputs::empty()
    }

    async fn run(&self, _jack: &Jack) {}
}

/// Waits for the pin to change.
pub struct Waited;

/// Reads the pin every so often.
pub struct Polled(Duration);

/// A pin whose level tells whether an output is connected.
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
            Err(error) if !*failing => devkit::error!("audio: detecting {:?}: {error:?}", self.output),
            Err(_) => {}
        }
        *failing = level.is_err();
        level
    }
}

impl<P: WaitPin> Detect for PinDetect<P, Waited> {
    fn outputs(&self) -> Outputs {
        self.output
    }

    async fn run(&self, jack: &Jack) {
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

impl<P: InputPin> Detect for PinDetect<P, Polled> {
    fn outputs(&self) -> Outputs {
        self.output
    }

    async fn run(&self, jack: &Jack) {
        let mut pin = self.pin.lock_async().await;
        let mut failing = false;
        loop {
            let _ = self.read(&mut pin, jack, &mut failing).await;
            sleep_aligned(self.mode.0).await;
        }
    }
}
