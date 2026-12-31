/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Buttons on input pins, as one input device.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::future::{Future, poll_fn};
use core::pin::Pin;
use core::task::Poll;
use core::time::Duration;

use devkit::executor::{sleep, sleep_aligned, sleep_until};
use devkit::hal::gpio::{InputPin, Trigger, WaitPin};
use devkit::sync::Mutex;
use devkit::time::Instant;
use devkit::device::input::{Driver, Element, Elements, Info, Key, Kind, Recognition, Reports, Source, Timing};
use devkit::warn;

pub const DEBOUNCE: Duration = Duration::from_millis(20);
const RETRY: Duration = Duration::from_millis(100);

pub struct Button<P> {
    pub pin: P,
    pub key: Key,
    pub active_low: bool,
}

/// Waits for the pins to change.
pub struct Waited;

/// Reads the pins every so often while they rest.
pub struct Polled(Duration);

pub struct GpioButtons<P, M> {
    keys: Vec<Key>,
    /// Only `run` takes them, for as long as it runs.
    buttons: Mutex<Vec<Button<P>>>,
    timing: Timing,
    debounce: Duration,
    mode: M,
}

impl<P: WaitPin> GpioButtons<P, Waited> {
    pub fn new(buttons: Vec<Button<P>>) -> Self {
        Self::with(buttons, Waited)
    }
}

impl<P: InputPin> GpioButtons<P, Polled> {
    pub fn polled(buttons: Vec<Button<P>>, period: Duration) -> Self {
        Self::with(buttons, Polled(period))
    }
}

impl<P, M> GpioButtons<P, M> {
    fn with(buttons: Vec<Button<P>>, mode: M) -> Self {
        let keys = buttons.iter().map(|b| b.key).collect();
        Self { keys, buttons: Mutex::new(buttons), timing: Timing::DEFAULT, debounce: DEBOUNCE, mode }
    }

    pub fn debounce(mut self, debounce: Duration) -> Self {
        self.debounce = debounce;
        self
    }

    /// For recognizers that leave it to the device.
    pub fn double_click(mut self, interval: Duration) -> Self {
        self.timing.double_click = interval;
        self
    }

    /// For recognizers that leave it to the device.
    pub fn long_press(mut self, duration: Duration) -> Self {
        self.timing.long_press = duration;
        self
    }
}

impl<P, M> Elements for GpioButtons<P, M> {
    fn each(&self, visit: &mut dyn FnMut(Element)) {
        self.keys.iter().for_each(|&key| visit(Element::Key { key, source: Source::Raw }));
    }
}

impl<P: WaitPin> Driver for GpioButtons<P, Waited> {
    fn info(&self) -> Info<'_> {
        Info { kind: Kind::Buttons, surface: None, grid: None, elements: self }
    }

    async fn run(&self, reports: &Reports) {
        let mut buttons = self.buttons.lock_async().await;
        let mut scanner = Scanner::new(buttons.len(), self.debounce);
        loop {
            let next = scanner.scan(&mut buttons, reports).await;
            scanner.wait(&mut buttons, next).await;
        }
    }

    fn recognition(&self) -> Recognition<'_> {
        Recognition::Standard(self.timing)
    }
}

impl<P: InputPin> Driver for GpioButtons<P, Polled> {
    fn info(&self) -> Info<'_> {
        Info { kind: Kind::Buttons, surface: None, grid: None, elements: self }
    }

    async fn run(&self, reports: &Reports) {
        let mut buttons = self.buttons.lock_async().await;
        let mut scanner = Scanner::new(buttons.len(), self.debounce);
        let period = self.mode.0;
        loop {
            match scanner.scan(&mut buttons, reports).await {
                Some(next) => sleep_until(next.min(Instant::now() + period)).await,
                None => sleep_aligned(period).await,
            }
        }
    }

    fn recognition(&self) -> Recognition<'_> {
        Recognition::Standard(self.timing)
    }
}

struct Scanner {
    debounce: Duration,
    /// Debounced, pressed or not.
    stable: Vec<bool>,
    /// When the level first differed from `stable`.
    since: Vec<Option<Instant>>,
    /// The pin levels last read.
    high: Vec<bool>,
    failing: bool,
}

impl Scanner {
    fn new(count: usize, debounce: Duration) -> Self {
        Self { debounce, stable: vec![false; count], since: vec![None; count], high: vec![false; count], failing: false }
    }

    /// Reports what has settled. Returns when to look again, unless only a
    /// change of a pin can tell.
    async fn scan<P: InputPin>(&mut self, buttons: &mut [Button<P>], reports: &Reports) -> Option<Instant> {
        let mut next = None;
        for (i, button) in buttons.iter_mut().enumerate() {
            let high = match button.pin.get().await {
                Ok(high) => high,
                Err(error) => {
                    if !self.failing {
                        warn!("reading button {i}: {error:?}");
                    }
                    self.failing = true;
                    next = earliest(next, Instant::now() + RETRY);
                    continue;
                }
            };
            self.high[i] = high;
            let now = Instant::now();
            let pressed = high != button.active_low;
            if pressed == self.stable[i] {
                self.since[i] = None;
                continue;
            }
            let first = *self.since[i].get_or_insert(now);
            if now >= first + self.debounce {
                self.stable[i] = pressed;
                self.since[i] = None;
                reports.key(button.key, pressed, first);
            } else {
                next = earliest(next, first + self.debounce);
            }
        }
        if next.is_none() {
            self.failing = false;
        }
        next
    }

    /// Until a pin changes from what was read, or `until`.
    async fn wait<P: WaitPin>(&mut self, buttons: &mut [Button<P>], until: Option<Instant>) {
        let mut timer = until.map(|time| Box::pin(sleep_until(time)));
        let mut waits: Vec<_> = buttons
            .iter_mut()
            .zip(&self.high)
            .map(|(button, &high)| Box::pin(button.pin.wait(if high { Trigger::Low } else { Trigger::High })))
            .collect();
        let failed = poll_fn(|cx| {
            if let Some(timer) = &mut timer
                && timer.as_mut().poll(cx).is_ready()
            {
                return Poll::Ready(false);
            }
            for wait in &mut waits {
                if let Poll::Ready(result) = Pin::as_mut(wait).poll(cx) {
                    return Poll::Ready(result.is_err());
                }
            }
            Poll::Pending
        })
        .await;
        drop(waits);
        if failed {
            if !self.failing {
                warn!("waiting for a button failed");
            }
            self.failing = true;
            sleep(RETRY).await;
        }
    }
}

fn earliest(a: Option<Instant>, b: Instant) -> Option<Instant> {
    Some(a.map_or(b, |a| a.min(b)))
}

#[cfg(test)]
mod tests;
