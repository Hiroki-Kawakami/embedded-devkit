/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::alloc::AllocError;
use core::ptr::NonNull;
use core::slice;
use core::task::{Context, Poll, Waker};

use super::{Bus, Error, Format, Formats, Result, SharedBus};
use crate::heap::Caps;
use crate::sync::Spinlock;
use crate::time::Instant;
use crate::{IoBuffer, cache};

/// A bus that also receives on data lines by its clocks. A frame there may be
/// divided into other slots than one that is sent.
pub trait ReceiveBus: Bus {
    /// What receives on a line, which is free again once this is dropped.
    type Input: Send + 'static;

    /// Those that a line can receive, with a channel for each slot.
    fn receive_formats(&self) -> Formats;

    /// `InUse` if nothing is left that could receive on the line.
    fn attach_input(&mut self, line: Self::Line) -> Result<Self::Input>;

    /// Fills the blocks of `ring` over and over, from the first one on, and
    /// tells it of each that is full. The clocks run at its rate, and go on
    /// evenly while lines that send start and stop.
    fn start_input(&mut self, input: &mut Self::Input, ring: Arc<ReceiveRing>) -> Result<()>;

    /// The memory of the ring is no longer written after this.
    fn stop_input(&mut self, input: &mut Self::Input);
}

/// A data line of a shared bus that receives. It shares the clocks with the
/// others as a [`Transmitter`](super::Transmitter) does.
pub struct Receiver<B: ReceiveBus> {
    bus: Arc<SharedBus<B>>,
    formats: Formats,
    input: B::Input,
    running: bool,
}

impl<B: ReceiveBus> Receiver<B> {
    pub fn new(bus: &Arc<SharedBus<B>>, line: B::Line) -> Result<Self> {
        let mut shared = bus.shared.lock();
        let input = shared.bus.attach_input(line)?;
        let formats = shared.bus.receive_formats();
        drop(shared);
        Ok(Self { bus: bus.clone(), formats, input, running: false })
    }

    pub fn formats(&self) -> &Formats {
        &self.formats
    }

    pub fn bus(&self) -> &Arc<SharedBus<B>> {
        &self.bus
    }

    /// Fills `ring`, which has not been filled before, in place of the one so
    /// far. `InUse` while another line runs at another rate.
    pub fn start(&mut self, ring: &Arc<ReceiveRing>) -> Result<()> {
        self.stop();
        if !self.formats.contains(ring.format()) {
            return Err(Error::Unsupported);
        }
        let mut shared = self.bus.shared.lock();
        shared.join(ring.format().rate)?;
        let result = shared.bus.start_input(&mut self.input, ring.clone());
        if result.is_err() {
            shared.leave();
        }
        self.running = result.is_ok();
        result
    }

    pub fn stop(&mut self) {
        if self.running {
            let mut shared = self.bus.shared.lock();
            shared.bus.stop_input(&mut self.input);
            shared.leave();
            self.running = false;
        }
    }
}

impl<B: ReceiveBus> Drop for Receiver<B> {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Positions count from the start, in bytes.
struct State {
    /// How many blocks were filled, and when the last one was.
    filled: u64,
    filled_at: Instant,
    /// The block that is filled next, or now.
    next: usize,
    /// Where the next read starts.
    read: u64,
    /// In frames.
    lost: u64,
    waker: Option<Waker>,
}

/// Blocks of memory that a bus fills over and over. What is not read in time is
/// overwritten, the oldest first.
pub struct ReceiveRing {
    format: Format,
    blocks: usize,
    block_bytes: usize,
    memory: NonNull<u8>,
    _buffer: IoBuffer,
    state: Spinlock<State>,
}

unsafe impl Send for ReceiveRing {}
unsafe impl Sync for ReceiveRing {}

impl ReceiveRing {
    /// In internal memory. `blocks` is taken as at least 2, and the frames of
    /// one are rounded up to a multiple of 4.
    pub fn new(format: &Format, frames: usize, blocks: usize) -> core::result::Result<Self, AllocError> {
        let blocks = blocks.max(2);
        let block_bytes = frames.max(1).next_multiple_of(4) * format.frame_bytes();
        let mut buffer = IoBuffer::new_in(blocks * block_bytes, Caps::INTERNAL)?;
        // Lines that are written back later would overwrite what was received.
        cache::writeback(buffer.as_ptr(), buffer.len());
        let state = State { filled: 0, filled_at: Instant::now(), next: 0, read: 0, lost: 0, waker: None };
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
    /// `block` are full. Those that no call told of count as well.
    pub fn filled(&self, block: usize) {
        self.filled_at(block, Instant::now());
    }

    fn filled_at(&self, block: usize, now: Instant) {
        let waker = self.state.with(|state| {
            let count = (block + 1 + self.blocks - state.next) % self.blocks;
            let since = now.checked_duration_since(state.filled_at).unwrap_or_default();
            // The blocks alone do not tell of whole rounds that were missed.
            let rounds = if state.filled == 0 {
                0
            } else {
                let frames = since.as_micros() as u64 * u64::from(self.format.rate) / 1_000_000;
                let blocks = frames / (self.block_bytes / self.format.frame_bytes()) as u64;
                (blocks.saturating_sub(count as u64) + self.blocks as u64 / 2) / self.blocks as u64
            };
            let count = count as u64 + rounds * self.blocks as u64;
            if count == 0 {
                return None;
            }
            state.filled += count;
            state.filled_at = now;
            state.next = (block + 1) % self.blocks;
            state.waker.take()
        });
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Where the oldest frame is that is not being overwritten.
    fn oldest(&self, state: &State) -> u64 {
        state.filled.saturating_sub(self.blocks as u64 - 1) * self.block_bytes as u64
    }

    /// Gives `read` whole frames, at least one, and takes as many bytes as it
    /// returns. It may be called again, for later frames, in place of ones that
    /// were overwritten meanwhile. Only one future may read at a time.
    pub fn poll_read(&self, cx: &mut Context<'_>, mut read: impl FnMut(&[u8]) -> usize) -> Poll<usize> {
        let frame = self.format.frame_bytes() as u64;
        let size = (self.blocks * self.block_bytes) as u64;
        loop {
            let mut waker = Some(cx.waker().clone());
            let (start, end) = self.state.with(|state| {
                let oldest = self.oldest(state);
                if state.read < oldest {
                    state.lost += (oldest - state.read) / frame;
                    state.read = oldest;
                }
                let end = state.filled * self.block_bytes as u64;
                if state.read == end {
                    core::mem::swap(&mut state.waker, &mut waker);
                }
                (state.read, end)
            });
            if start == end {
                return Poll::Pending;
            }
            let offset = start % size;
            let len = (end - start).min(size - offset) as usize;
            let data = unsafe { self.memory.add(offset as usize) }.as_ptr();
            // Nothing writes the ring through the caches.
            unsafe { cache::invalidate(data, len) };
            let taken = read(unsafe { slice::from_raw_parts(data, len) });
            let intact = self.state.with(|state| {
                let intact = self.oldest(state) <= start;
                if intact {
                    state.read = start + taken as u64;
                }
                intact
            });
            if intact {
                return Poll::Ready(taken);
            }
        }
    }

    /// Drops what is there to read, without counting it as lost.
    pub fn skip(&self) {
        self.state.with(|state| state.read = state.filled * self.block_bytes as u64);
    }

    /// How many frames were overwritten before they were read.
    pub fn lost(&self) -> u64 {
        self.state.with(|state| {
            let behind = self.oldest(state).saturating_sub(state.read);
            state.lost + behind / self.format.frame_bytes() as u64
        })
    }
}

#[cfg(test)]
mod tests;
