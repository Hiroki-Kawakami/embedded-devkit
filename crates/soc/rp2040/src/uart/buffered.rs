/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A UART with buffers that its interrupt fills and empties (RP2040 datasheet,
 * 4.2).
 */

use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit_core::device::serial;
use devkit_core::executor;
use devkit_core::sync::{Signal, Spinlock};
use devkit_core::thread;
use devkit_core::time::{Duration, Instant};
use devkit_core::{RingBuffer, code};

use super::{Uart, UartId};
use crate::AtomicBits;
use crate::interrupt::{Interrupt, Irq};
use crate::regs::uart::Dr;
use crate::sync::critical_within;

/// How many bytes one critical section moves between a FIFO and a buffer.
const FIFO_BATCH: usize = 8;
/// The same for a buffer and what the caller has.
const COPY_BATCH: usize = 32;
/// Interrupt when a FIFO is half full or half empty.
const HALF: u32 = 2;
const BITS: u64 = 10;
/// Longer than critical sections take, which are short.
const STOP_LOCK_WAIT: Duration = Duration::from_millis(10);
/// How long the buffer is watched for changes after a stop, at most.
const STOP_SETTLE: Duration = Duration::from_millis(100);

pub struct BufferConfig {
    /// The size of the transmit buffer, in bytes.
    pub tx: usize,
    /// The size of the receive buffer, in bytes.
    pub rx: usize,
    /// The core that handles the interrupt, or the calling one if `None`.
    pub core: Option<u32>,
    /// The priority of the interrupt: 0, the highest, to 3.
    pub priority: u32,
}

impl Default for BufferConfig {
    fn default() -> Self {
        Self { tx: 256, rx: 256, core: None, priority: 1 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BufferError {
    NoMemory,
    /// The interrupt is already in use.
    InUse,
}

devkit_core::bitflags! {
    /// What went wrong at a certain place in what was received. Several errors
    /// that occur before the first one is read are reported in its place.
    pub struct Errors: u8 {
        /// The stop bit was missing. The byte is left out.
        const FRAMING = 1 << 0;
        /// The byte is left out.
        const PARITY = 1 << 1;
        /// The line was held low, for longer than a byte takes.
        const BREAK = 1 << 2;
        /// Bytes were lost, as they were not read in time.
        const OVERRUN = 1 << 3;
    }
}

struct State {
    tx: RingBuffer,
    /// Whether the interrupt goes on with `tx`.
    transmitting: bool,
    rx: RingBuffer,
    /// Whether `rx` was full, for which the interrupt is off.
    full: bool,
    errors: Errors,
    /// How much of `rx` is from before `errors`.
    before_errors: usize,
    /// Whether the overrun that the next byte may tell of is in `errors`, or
    /// was.
    overrun_known: bool,
}

struct Shared {
    id: UartId,
    state: Spinlock<State>,
    readable: Signal<()>,
    writable: Signal<()>,
    /// What was in the buffer at a stop is out.
    emptied_after_stop: AtomicBool,
}

impl Shared {
    /// Returns true if there may be more to do.
    #[code(uart_isr)]
    fn fill_fifo(&self) -> bool {
        let regs = self.id.regs();
        let (more, writable) = self.state.with(|state| {
            for _ in 0..FIFO_BATCH {
                if regs.fr().read().txff() {
                    // Only now will there be an interrupt: there is none for
                    // being half empty, but for becoming so.
                    if !state.tx.is_empty() && !state.transmitting {
                        state.transmitting = true;
                        regs.imsc().set_bits(|w| w.set_txim(true));
                    }
                    return (false, true);
                }
                let Some(byte) = state.tx.pop() else {
                    if state.transmitting {
                        state.transmitting = false;
                        regs.imsc().clear_bits(|w| w.set_txim(true));
                    }
                    return (false, true);
                };
                regs.dr().write(|w| w.set_data(byte.into()));
            }
            (true, false)
        });
        // Not for every few bytes.
        if writable && self.state.with(|state| state.tx.len() <= state.tx.capacity() / 2) {
            self.writable.signal(());
        }
        more
    }

    /// Returns true if there may be more to do.
    #[code(uart_isr)]
    fn empty_fifo(&self) -> bool {
        let regs = self.id.regs();
        self.state.with(|state| {
            for _ in 0..FIFO_BATCH {
                if regs.fr().read().rxfe() {
                    // The next byte tells of an overrun, too, but there may be
                    // none.
                    if regs.ris().read().oeris() {
                        regs.icr().write(|w| w.set_oeic(true));
                        state.add_errors(Errors::OVERRUN);
                        state.overrun_known = true;
                    }
                    return false;
                }
                if state.rx.is_full() {
                    // Leaves the rest in the FIFO, whose interrupts would not
                    // end.
                    state.full = true;
                    regs.imsc().clear_bits(|w| {
                        w.set_rxim(true);
                        w.set_rtim(true);
                    });
                    return false;
                }
                let data = regs.dr().read();
                if data.oe() {
                    regs.icr().write(|w| w.set_oeic(true));
                }
                state.receive(data);
            }
            true
        })
    }
}

impl State {
    #[code(uart_isr)]
    fn receive(&mut self, data: Dr) {
        let mut errors = Errors::empty();
        let overrun_known = core::mem::replace(&mut self.overrun_known, false);
        errors.set(Errors::OVERRUN, data.oe() && !overrun_known);
        errors.set(Errors::BREAK, data.be());
        errors.set(Errors::PARITY, data.pe());
        // A break is one, too.
        errors.set(Errors::FRAMING, data.fe() && !data.be());
        if !errors.is_empty() {
            self.add_errors(errors);
        }
        // After an overrun, the byte itself is fine.
        if (errors - Errors::OVERRUN).is_empty() {
            self.rx.push(data.data() as u8);
        }
    }

    /// After what is in `rx` now, unless there already are some.
    fn add_errors(&mut self, errors: Errors) {
        if self.errors.is_empty() {
            self.before_errors = self.rx.len();
        }
        self.errors |= errors;
    }

    /// Reads up to the first error, or takes it.
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Errors> {
        let mut len = buffer.len();
        if !self.errors.is_empty() {
            if self.before_errors == 0 {
                return Err(core::mem::replace(&mut self.errors, Errors::empty()));
            }
            len = len.min(self.before_errors);
        }
        let read = self.rx.read(&mut buffer[..len]);
        if !self.errors.is_empty() {
            self.before_errors -= read;
        }
        Ok(read)
    }
}

#[code(uart_isr)]
unsafe fn handler(shared: *mut ()) {
    let shared = unsafe { &*shared.cast::<Shared>() };
    let regs = shared.id.regs();
    let mut filling = regs.mis().read().txmis();
    loop {
        // Also between the batches for the other FIFO: all of them may take
        // longer than this one has space for.
        let pending = regs.mis().read();
        if pending.rxmis() || pending.rtmis() {
            while shared.empty_fifo() {}
            shared.readable.signal(());
        }
        if !filling {
            break;
        }
        filling = shared.fill_fifo();
    }
}

/// Dropped in this order, in a thread.
struct Port {
    _interrupt: Interrupt,
    /// Not in a `Box`, as the interrupt handler accesses it, too.
    shared: Arc<Shared>,
    uart: Uart,
}

impl Port {
    /// For the next poll of whether everything is transmitted. There is no
    /// interrupt for that.
    fn flush_interval(&self) -> Duration {
        Duration::from_micros((BITS * 8 * 1_000_000).div_ceil(self.uart.baud_rate.into()))
    }
}

impl Uart {
    /// Splits it into halves with buffers, which may be used by different
    /// threads or futures. Once both are dropped, it stops, as a `Uart` does.
    /// What is in the transmit buffer by then is lost, so flush it before.
    /// The last one must be dropped in a thread, with interrupts on.
    pub fn buffered(self, config: &BufferConfig) -> Result<(UartTx, UartRx), BufferError> {
        let state = State {
            tx: RingBuffer::new(config.tx).map_err(|_| BufferError::NoMemory)?,
            transmitting: false,
            rx: RingBuffer::new(config.rx).map_err(|_| BufferError::NoMemory)?,
            full: false,
            errors: Errors::empty(),
            before_errors: 0,
            overrun_known: false,
        };
        let id = self.id;
        let shared = Shared {
            id,
            state: Spinlock::new(state),
            readable: Signal::new(),
            writable: Signal::new(),
            emptied_after_stop: AtomicBool::new(false),
        };
        let shared = Arc::try_new(shared).map_err(|_| BufferError::NoMemory)?;

        // Not while it transmits.
        id.flush();
        let regs = id.regs();
        regs.cr().modify(|w| w.set_uarten(false));
        regs.ifls().write(|w| {
            w.set_txiflsel(HALF);
            w.set_rxiflsel(HALF);
        });
        regs.imsc().write(|w| {
            w.set_rxim(true);
            w.set_rtim(true);
        });
        regs.cr().modify(|w| {
            w.set_rxe(true);
            w.set_uarten(true);
        });

        let irq = match id {
            UartId::Uart0 => Irq::Uart0,
            UartId::Uart1 => Irq::Uart1,
        };
        let arg = Arc::as_ptr(&shared).cast_mut().cast();
        let interrupt = unsafe { Interrupt::new(irq, config.core, handler, arg) }.map_err(|_| BufferError::InUse)?;
        interrupt.set_priority(config.priority);
        interrupt.enable();
        let port = Port { _interrupt: interrupt, shared, uart: self };
        let port = Arc::try_new(port).map_err(|_| BufferError::NoMemory)?;
        Ok((UartTx { port: port.clone() }, UartRx { port }))
    }
}

/// Goes on transmitting its buffer after it is dropped, until the `UartRx` is.
/// It can be shared, but only one may wait at a time, in `write`,
/// `write_async`, `flush` or `flush_async`. What several write at once can be
/// mixed.
pub struct UartTx {
    port: Arc<Port>,
}

impl UartTx {
    /// Returns how much of `data` there was space for in the buffer.
    pub fn try_write(&self, data: &[u8]) -> usize {
        let shared = &*self.port.shared;
        let mut written = 0;
        for chunk in data.chunks(COPY_BATCH) {
            let (len, transmitting) = shared.state.with(|state| (state.tx.write(chunk), state.transmitting));
            if !transmitting {
                while shared.fill_fifo() {}
            }
            written += len;
            if len < chunk.len() {
                break;
            }
        }
        written
    }

    /// Returns once all of `data` is in the buffer. Blocks the calling thread,
    /// and so every future of an executor it runs.
    pub fn write(&self, data: &[u8]) {
        let mut written = self.try_write(data);
        while written < data.len() {
            self.port.shared.writable.wait();
            written += self.try_write(&data[written..]);
        }
    }

    /// As `write`, from any context: while the buffer is full, it moves bytes
    /// to the FIFO itself rather than waiting for the interrupt to.
    pub fn write_polled(&self, data: &[u8]) {
        let mut written = self.try_write(data);
        while written < data.len() {
            self.port.shared.fill_fifo();
            written += self.try_write(&data[written..]);
        }
    }

    /// For reports after `thread::is_stopped`: transmits what was in the
    /// buffer, then `data`, by polling. If another core keeps the lock of the
    /// buffer, or the caller was in it, the buffer is taken without the lock
    /// once nothing seems to change it any more.
    pub fn write_after_stop(&self, data: &[u8]) {
        let shared = &*self.port.shared;
        if !shared.emptied_after_stop.swap(true, Ordering::AcqRel) {
            self.empty_after_stop();
        }
        shared.id.write(data);
        shared.id.flush();
    }

    fn empty_after_stop(&self) {
        let shared = &*self.port.shared;
        let send = |state: &mut State| {
            while let Some(byte) = state.tx.pop() {
                shared.id.write(&[byte]);
            }
        };
        if critical_within(STOP_LOCK_WAIT, || shared.state.try_with(send)).flatten().is_some() {
            return;
        }
        if !thread::others_halted() {
            // A core in a critical section is stuck in it once the buffer
            // stops changing.
            let position = || unsafe { shared.state.with_unlocked(|state| state.tx.position()) };
            let start = Instant::now();
            let mut last = position();
            while start.elapsed() < STOP_SETTLE {
                let since = Instant::now();
                while since.elapsed() < self.port.flush_interval() {}
                let now = position();
                if now == last {
                    break;
                }
                last = now;
            }
        }
        unsafe {
            shared.state.with_unlocked(|state| {
                if state.tx.is_consistent() {
                    send(state);
                }
            })
        };
    }

    /// As `write`. If the future is dropped, a part of `data` may have been
    /// written.
    pub async fn write_async(&self, data: &[u8]) {
        let mut written = self.try_write(data);
        while written < data.len() {
            self.port.shared.writable.wait_async().await;
            written += self.try_write(&data[written..]);
        }
    }

    fn is_buffer_empty(&self) -> bool {
        self.port.shared.state.with(|state| state.tx.is_empty())
    }

    fn is_flushed(&self) -> bool {
        self.is_buffer_empty() && !self.port.shared.id.regs().fr().read().busy()
    }

    /// Returns once everything is transmitted. Blocks the calling thread, and
    /// so every future of an executor it runs.
    pub fn flush(&self) {
        while !self.is_buffer_empty() {
            self.port.shared.writable.wait();
        }
        while !self.is_flushed() {
            thread::sleep(self.port.flush_interval());
        }
    }

    /// As `flush`. Must be polled on an executor, or it panics.
    pub async fn flush_async(&self) {
        while !self.is_buffer_empty() {
            self.port.shared.writable.wait_async().await;
        }
        while !self.is_flushed() {
            executor::sleep(self.port.flush_interval()).await;
        }
    }
}

impl serial::Driver for UartTx {
    fn info(&self) -> &serial::Info {
        &serial::Info {}
    }

    fn write(&self, bytes: &[u8]) {
        UartTx::write(self, bytes);
    }

    fn polled(&self) -> Option<&dyn serial::WritePolled> {
        Some(self)
    }

    fn after_stop(&self) -> Option<&dyn serial::WriteAfterStop> {
        Some(self)
    }
}

impl serial::WritePolled for UartTx {
    fn write_polled(&self, bytes: &[u8]) {
        UartTx::write_polled(self, bytes);
    }
}

impl serial::WriteAfterStop for UartTx {
    fn write_after_stop(&self, bytes: &[u8]) {
        UartTx::write_after_stop(self, bytes);
    }
}

/// Stops at errors: what was received before one is read first, then the
/// error, and then what came after it.
pub struct UartRx {
    port: Arc<Port>,
}

impl UartRx {
    /// Reads what there is. Returns 0 if that is nothing.
    pub fn try_read(&mut self, buffer: &mut [u8]) -> Result<usize, Errors> {
        let shared = &*self.port.shared;
        let mut read = 0;
        for chunk in buffer.chunks_mut(COPY_BATCH) {
            let (result, full) = shared.state.with(|state| {
                // An error after something was read is for the next time.
                let at_error = read > 0 && !state.errors.is_empty() && state.before_errors == 0;
                (if at_error { Ok(0) } else { state.read(chunk) }, state.full)
            });
            if full {
                self.resume();
            }
            let len = result?;
            read += len;
            if len < chunk.len() {
                break;
            }
        }
        Ok(read)
    }

    /// Goes on with receiving after the buffer was full.
    fn resume(&self) {
        let shared = &*self.port.shared;
        let regs = shared.id.regs();
        while shared.empty_fifo() {}
        shared.state.with(|state| {
            if state.full && !state.rx.is_full() {
                state.full = false;
                regs.imsc().set_bits(|w| {
                    w.set_rxim(true);
                    w.set_rtim(true);
                });
            }
        });
    }

    /// Waits until there is at least one byte or an error, unless `buffer` is
    /// empty. Blocks the calling thread, and so every future of an executor it
    /// runs.
    pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Errors> {
        loop {
            let read = self.try_read(buffer)?;
            if read > 0 || buffer.is_empty() {
                return Ok(read);
            }
            self.port.shared.readable.wait();
        }
    }

    /// As `read`. Returns 0 after `timeout`.
    pub fn read_timeout(&mut self, buffer: &mut [u8], timeout: Duration) -> Result<usize, Errors> {
        let start = Instant::now();
        loop {
            let read = self.try_read(buffer)?;
            let left = timeout.saturating_sub(start.elapsed());
            if read > 0 || buffer.is_empty() || left.is_zero() {
                return Ok(read);
            }
            self.port.shared.readable.wait_timeout(left);
        }
    }

    /// As `read`. Nothing is lost if the future is dropped.
    pub async fn read_async(&mut self, buffer: &mut [u8]) -> Result<usize, Errors> {
        loop {
            let read = self.try_read(buffer)?;
            if read > 0 || buffer.is_empty() {
                return Ok(read);
            }
            self.port.shared.readable.wait_async().await;
        }
    }
}
