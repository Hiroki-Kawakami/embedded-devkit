/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::ops::RangeInclusive;

use super::{Error, Result};
use crate::sync::Mutex;

mod receive;
mod transmit;

pub use receive::{ReceiveBus, ReceiveRing, Receiver};
pub use transmit::{Ring, Transmitter};

/// Of PCM in memory: interleaved, little-endian, without gaps between samples.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Format {
    pub rate: u32,
    /// Of a sample: 16, 24 or 32.
    pub bits: u8,
    pub channels: u8,
}

impl Format {
    pub const fn frame_bytes(&self) -> usize {
        self.bits as usize / 8 * self.channels as usize
    }
}

/// Any combination of these.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Formats {
    pub rates: RangeInclusive<u32>,
    pub bits: &'static [u8],
    pub channels: &'static [u8],
}

impl Formats {
    pub fn contains(&self, format: &Format) -> bool {
        self.rates.contains(&format.rate) && self.bits.contains(&format.bits) && self.channels.contains(&format.channels)
    }
}

/// A set of clocks, and what sends on data lines by them. How frames are on the
/// lines is up to how it is set up. What a line needs is in [`Transmitter`],
/// which shares the clocks with others.
pub trait Bus: Send + 'static {
    /// Where the data goes, such as a pin.
    type Line;
    /// What sends on a line, which is free again once this is dropped.
    type Output: Send + 'static;

    /// Those that a line can send.
    fn formats(&self) -> Formats;

    /// `InUse` if nothing is left that could send on the line.
    fn attach(&mut self, line: Self::Line) -> Result<Self::Output>;

    /// Starts the clocks for frames at `rate`. Those of the bits and the frames
    /// may wait for the first line to start.
    fn start_clock(&mut self, rate: u32) -> Result<()>;

    fn stop_clock(&mut self);

    /// Sends the blocks of `ring` over and over, from the first one on, and
    /// tells it of each that was played. The clocks run at its rate.
    fn start(&mut self, output: &mut Self::Output, ring: Arc<Ring>) -> Result<()>;

    /// The memory of the ring is no longer read after this.
    fn stop(&mut self, output: &mut Self::Output);
}

struct Shared<B> {
    bus: B,
    /// The lines that send or receive, all at `rate`.
    running: usize,
    rate: u32,
}

impl<B: Bus> Shared<B> {
    fn join(&mut self, rate: u32) -> Result<()> {
        if self.running == 0 {
            self.bus.start_clock(rate)?;
            self.rate = rate;
        } else if self.rate != rate {
            return Err(Error::InUse);
        }
        self.running += 1;
        Ok(())
    }

    fn leave(&mut self) {
        self.running -= 1;
        if self.running == 0 {
            self.bus.stop_clock();
        }
    }
}

pub struct SharedBus<B> {
    shared: Mutex<Shared<B>>,
}

impl<B: Bus> SharedBus<B> {
    pub fn new(bus: B) -> Arc<Self> {
        Arc::new(Self { shared: Mutex::new(Shared { bus, running: 0, rate: 0 }) })
    }

    /// What the clocks run at, which lines that start have to keep to.
    pub fn rate(&self) -> Option<u32> {
        let shared = self.shared.lock();
        (shared.running > 0).then_some(shared.rate)
    }
}

#[cfg(test)]
mod tests;
