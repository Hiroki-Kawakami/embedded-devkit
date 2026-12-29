/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::alloc::AllocError;
use core::future::poll_fn;
use core::ops::RangeInclusive;
use core::ptr::NonNull;
use core::slice;
use core::task::{Context, Poll, Waker};

use super::{Error, Result};
use crate::heap::Caps;
use crate::sync::{Mutex, Spinlock};
use crate::time::Instant;
use crate::{IoBuffer, cache};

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
    /// The lines that send, all at `rate`.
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
}

/// A data line of a shared bus. The first one to start sets the rate of the
/// clocks, which stop with the last one.
pub struct Transmitter<B: Bus> {
    bus: Arc<SharedBus<B>>,
    formats: Formats,
    output: B::Output,
    running: bool,
}

impl<B: Bus> Transmitter<B> {
    pub fn new(bus: &Arc<SharedBus<B>>, line: B::Line) -> Result<Self> {
        let mut shared = bus.shared.lock();
        let output = shared.bus.attach(line)?;
        let formats = shared.bus.formats();
        drop(shared);
        Ok(Self { bus: bus.clone(), formats, output, running: false })
    }

    pub fn formats(&self) -> &Formats {
        &self.formats
    }

    /// Plays `ring`, which has not been played before, in place of the one so
    /// far. `InUse` while another line sends at another rate.
    pub fn start(&mut self, ring: &Arc<Ring>) -> Result<()> {
        self.stop();
        if !self.formats.contains(ring.format()) {
            return Err(Error::Unsupported);
        }
        let mut shared = self.bus.shared.lock();
        shared.join(ring.format().rate)?;
        let result = shared.bus.start(&mut self.output, ring.clone());
        if result.is_err() {
            shared.leave();
        }
        self.running = result.is_ok();
        result
    }

    pub fn stop(&mut self) {
        if self.running {
            let mut shared = self.bus.shared.lock();
            shared.bus.stop(&mut self.output);
            shared.leave();
            self.running = false;
        }
    }
}

impl<B: Bus> Drop for Transmitter<B> {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Positions count from the start, in bytes.
struct State {
    /// How many blocks were played, and when the last one was.
    played: u64,
    played_at: Instant,
    /// The block that is played next, or now.
    next: usize,
    /// Where the next write goes.
    end: u64,
    waker: Option<Waker>,
}

/// Blocks of memory that a bus plays over and over. A block is silent again
/// once it was played, so that silence follows what was written.
pub struct Ring {
    format: Format,
    blocks: usize,
    block_bytes: usize,
    memory: NonNull<u8>,
    _buffer: IoBuffer,
    state: Spinlock<State>,
}

unsafe impl Send for Ring {}
unsafe impl Sync for Ring {}

impl Ring {
    /// In internal memory. `blocks` is taken as at least 2, and the frames of
    /// one are rounded up to a multiple of 4.
    pub fn new(format: &Format, frames: usize, blocks: usize) -> core::result::Result<Self, AllocError> {
        let blocks = blocks.max(2);
        let block_bytes = frames.max(1).next_multiple_of(4) * format.frame_bytes();
        let mut buffer = IoBuffer::new_in(blocks * block_bytes, Caps::INTERNAL)?;
        cache::writeback(buffer.as_ptr(), buffer.len());
        let state = State { played: 0, played_at: Instant::now(), next: 0, end: 0, waker: None };
        Ok(Self {
            format: *format,
            blocks,
            block_bytes,
            memory: NonNull::from(&mut buffer[..]).cast(),
            _buffer: buffer,
            state: Spinlock::new(state),
        })
    }

    pub fn format(&self) -> &Format {
        &self.format
    }

    pub fn blocks(&self) -> usize {
        self.blocks
    }

    /// A multiple of 4.
    pub fn block_bytes(&self) -> usize {
        self.block_bytes
    }

    /// Of the first block. The others follow without gaps.
    pub fn address(&self) -> usize {
        self.memory.addr().get()
    }

    /// For the bus, one call at a time, from any context: the blocks up to
    /// `block` were played. Those that no call told of count as well, as long
    /// as they are fewer than there are.
    pub fn played(&self, block: usize) {
        let next = self.state.with(|state| state.next);
        let count = (block + 1 + self.blocks - next) % self.blocks;
        if count == 0 {
            return;
        }
        for n in next..next + count {
            self.silence(n % self.blocks * self.block_bytes, self.block_bytes);
        }
        let waker = self.state.with(|state| {
            state.played += count as u64;
            state.played_at = Instant::now();
            state.next = (next + count) % self.blocks;
            state.waker.take()
        });
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn silence(&self, offset: usize, len: usize) {
        unsafe { self.memory.add(offset).write_bytes(0, len) };
        cache::writeback(unsafe { self.memory.add(offset) }.as_ptr(), len);
    }

    /// Takes whole frames of `data`, at least one, and returns how many bytes.
    /// At first, and when what was written before has run out, they are played
    /// nearly a whole ring later. Only one future may write or drain at a time.
    pub fn poll_write(&self, cx: &mut Context<'_>, data: &[u8]) -> Poll<usize> {
        let block = self.block_bytes as u64;
        let mut waker = Some(cx.waker().clone());
        let (start, space) = self.state.with(|state| {
            if state.end < (state.played + 1) * block {
                state.end = (state.played + self.blocks as u64 - 1) * block;
            }
            let space = (state.played + self.blocks as u64) * block - state.end;
            if space == 0 {
                core::mem::swap(&mut state.waker, &mut waker);
            }
            (state.end, space as usize)
        });
        if space == 0 {
            return Poll::Pending;
        }
        let size = self.blocks * self.block_bytes;
        let offset = (start % size as u64) as usize;
        let len = (data.len() - data.len() % self.format.frame_bytes()).min(space).min(size - offset);
        let target = unsafe { slice::from_raw_parts_mut(self.memory.add(offset).as_ptr(), len) };
        target.copy_from_slice(&data[..len]);
        cache::writeback(target.as_ptr(), len);
        let late = self.state.with(|state| {
            state.end = start + len as u64;
            state.played * block > start
        });
        if late {
            // Else it would be played a whole ring later.
            self.silence(offset, len);
        }
        Poll::Ready(len)
    }

    /// Returns once all that was written has been played.
    pub async fn drain(&self) {
        poll_fn(|cx| {
            let mut waker = Some(cx.waker().clone());
            let done = self.state.with(|state| {
                core::mem::swap(&mut state.waker, &mut waker);
                state.played * self.block_bytes as u64 >= state.end
            });
            if done { Poll::Ready(()) } else { Poll::Pending }
        })
        .await;
    }

    /// How many frames were written and not played yet.
    pub fn queued(&self) -> usize {
        let (played, played_at, end) = self.state.with(|state| (state.played, state.played_at, state.end));
        let frame = self.format.frame_bytes() as u64;
        let since = played_at.elapsed().as_micros() as u64 * u64::from(self.format.rate) / 1_000_000;
        let block = self.block_bytes as u64;
        end.saturating_sub(played * block + (since * frame).min(block)).div_ceil(frame) as usize
    }
}

#[cfg(test)]
mod tests;
