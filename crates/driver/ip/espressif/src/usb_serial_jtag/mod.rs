/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The serial port of the USB Serial/JTAG controller. Output is dropped while
 * the host does not read.
 */

pub mod regs;

use alloc::sync::Arc;
use core::pin::pin;
use core::sync::atomic::{AtomicBool, Ordering};
use core::task::{Context, Poll, ready};

use devkit::device::serial;
use devkit::sync::{Signal, Spinlock};
use devkit::time::{Duration, Instant};
use devkit::{RingBuffer, code, thread};

/// The size of the FIFO, which the host reads in packets of up to this.
const PACKET: usize = 64;
/// How long a full FIFO is waited for before output is dropped.
const TIMEOUT: Duration = Duration::from_millis(50);
/// Longer than critical sections take, which are short.
const STOP_LOCK_WAIT: Duration = Duration::from_millis(10);

#[derive(Clone, Copy)]
pub struct SerialPort {
    regs: regs::UsbSerialJtag,
}

/// Set while the host does not read: output is dropped until the FIFO has
/// room again.
static DROPPING: AtomicBool = AtomicBool::new(false);

impl SerialPort {
    /// # Safety
    /// `address` must be that of the controller.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::UsbSerialJtag::new(address) } }
    }

    fn has_room(self) -> bool {
        self.regs.ep1_conf().read().serial_in_ep_data_free()
    }

    /// Sends what is in the FIFO, which is only sent when it is full otherwise.
    pub fn flush(self) {
        self.regs.ep1_conf().write(|w| w.set_wr_done(true));
    }

    fn push(self, byte: u8) {
        self.regs.ep1().write(|w| w.set_rdwr_byte(byte.into()));
    }

    /// Writes `bytes`, waiting while the FIFO is full, then sends them.
    pub fn write_polled(self, bytes: &[u8]) {
        for &byte in bytes {
            if !self.wait_room() {
                return;
            }
            self.push(byte);
        }
        self.flush();
    }

    /// Whether there is room, after waiting for it unless output is dropped.
    fn wait_room(self) -> bool {
        if self.has_room() {
            DROPPING.store(false, Ordering::Relaxed);
            return true;
        }
        self.flush();
        if DROPPING.load(Ordering::Relaxed) {
            return false;
        }
        let start = Instant::now();
        while !self.has_room() {
            if start.elapsed() > TIMEOUT {
                DROPPING.store(true, Ordering::Relaxed);
                return false;
            }
        }
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BufferConfig {
    /// The size of the transmit buffer, in bytes.
    pub tx: usize,
    /// The size of the receive buffer, in bytes.
    pub rx: usize,
}

struct Shared {
    port: SerialPort,
    tx: Spinlock<RingBuffer>,
    rx: Spinlock<RingBuffer>,
    writable: Signal<()>,
    readable: Signal<()>,
    emptied_after_stop: AtomicBool,
}

impl Shared {
    /// Moves what fits from the buffer to the FIFO, and makes the interrupt go
    /// on with the rest, and end the transfer once all is sent.
    #[code(kernel)]
    fn fill_fifo(&self) {
        let regs = self.port.regs;
        let (moved, empty) = self.tx.with(|tx| {
            let mut moved = 0;
            while moved < PACKET && self.port.has_room() {
                let Some(byte) = tx.pop() else { break };
                self.port.push(byte);
                moved += 1;
            }
            let empty = tx.is_empty();
            regs.int_ena().modify(|w| w.set_serial_in_empty_int_ena(moved > 0 || !empty));
            (moved, empty)
        });
        if moved > 0 {
            self.port.flush();
            DROPPING.store(false, Ordering::Relaxed);
            self.writable.signal(());
        } else if !self.port.has_room() {
            // Seen after power-on: the FIFO stays full while the host asks
            // for it, without the interrupt, until it is flushed again.
            self.port.flush();
        } else if empty {
            // A packet of 0 bytes ends the transfer: the host keeps one that
            // filled the endpoint from the program that reads the port.
            self.port.flush();
        }
    }

    /// Leaves in the FIFO what the buffer has no room for, which keeps the host
    /// from sending more.
    #[code(kernel)]
    fn empty_fifo(&self) {
        let regs = self.port.regs;
        let received = self.rx.with(|rx| {
            let mut received = false;
            while regs.ep1_conf().read().serial_out_ep_data_avail() && !rx.is_full() {
                rx.push(regs.ep1().read().rdwr_byte() as u8);
                received = true;
            }
            regs.int_ena().modify(|w| w.set_serial_out_recv_pkt_int_ena(!rx.is_full()));
            received
        });
        if received {
            self.readable.signal(());
        }
    }
}

#[code(kernel)]
unsafe fn handler(shared: *mut ()) {
    let shared = unsafe { &*shared.cast::<Shared>() };
    shared.port.regs.int_clr().write(|w| {
        w.set_serial_in_empty_int_clr(true);
        w.set_serial_out_recv_pkt_int_clr(true);
    });
    shared.empty_fifo();
    shared.fill_fifo();
}

/// The port with buffers that its interrupt empties and fills. Its owner keeps
/// what the SoC gives it, the interrupt among them, in `keep`, which is dropped
/// first.
pub struct BufferedPort<K> {
    keep: K,
    shared: Arc<Shared>,
}

impl<K> BufferedPort<K> {
    /// `register` makes the controller's interrupt call the handler it is given
    /// with its argument, and returns what has to be kept. `None` if there is
    /// no memory for the buffers, or `register` fails.
    pub fn new<E>(
        port: SerialPort,
        config: &BufferConfig,
        register: impl FnOnce(unsafe fn(*mut ()), *mut ()) -> Result<K, E>,
    ) -> Option<Self> {
        let shared = Shared {
            port,
            tx: Spinlock::new(RingBuffer::new(config.tx).ok()?),
            rx: Spinlock::new(RingBuffer::new(config.rx).ok()?),
            writable: Signal::new(),
            readable: Signal::new(),
            emptied_after_stop: AtomicBool::new(false),
        };
        let shared = Arc::try_new(shared).ok()?;
        port.regs.int_ena().write(|w| w.0 = 0);
        port.regs.int_clr().write(|w| w.0 = u32::MAX);
        let keep = register(handler, Arc::as_ptr(&shared).cast_mut().cast()).ok()?;
        shared.empty_fifo();
        Some(Self { keep, shared })
    }

    pub fn keep(&self) -> &K {
        &self.keep
    }

    /// Puts all of `data` into the buffer as one piece, or nothing if there is
    /// not enough space for it, and returns false. From any context.
    pub fn try_write_all(&self, data: &[u8]) -> bool {
        let written = self.shared.tx.with(|tx| tx.try_write_all(data));
        self.shared.fill_fifo();
        written
    }

    /// Returns once all of `data` is in the buffer, or false if some of it is
    /// dropped, as the host does not read. What fits in the buffer is one
    /// piece. From one thread at a time.
    pub fn write(&self, data: &[u8]) -> bool {
        let size = self.shared.tx.with(|tx| tx.capacity());
        for piece in data.chunks(size) {
            while !self.try_write_all(piece) {
                if DROPPING.load(Ordering::Relaxed) || self.shared.writable.wait_timeout(TIMEOUT).is_none() {
                    DROPPING.store(true, Ordering::Relaxed);
                    return false;
                }
            }
        }
        true
    }

    /// Reads what there is. Returns 0 if that is nothing.
    fn take(&self, buffer: &mut [u8]) -> usize {
        let len = self.shared.rx.with(|rx| rx.read(buffer));
        if len > 0 {
            // There may be more, for which there was no room.
            self.shared.empty_fifo();
        }
        len
    }

    /// For reports after `thread::is_stopped`: sends what was in the buffer,
    /// then `data`, by polling. If the buffer stays locked, as when the caller
    /// was in it, it is taken without the lock.
    pub fn write_after_stop(&self, data: &[u8]) {
        let shared = &*self.shared;
        if !shared.emptied_after_stop.swap(true, Ordering::AcqRel) {
            let send = |tx: &mut RingBuffer| {
                let mut chunk = [0; PACKET];
                loop {
                    let len = tx.read(&mut chunk);
                    if len == 0 {
                        break;
                    }
                    shared.port.write_polled(&chunk[..len]);
                }
            };
            let start = Instant::now();
            let mut sent = false;
            while !sent && start.elapsed() < STOP_LOCK_WAIT {
                sent = shared.tx.try_with(send).is_some();
            }
            if !sent && thread::others_halted() {
                unsafe {
                    shared.tx.with_unlocked(|tx| {
                        if tx.is_consistent() {
                            send(tx);
                        }
                    })
                };
            }
        }
        shared.port.write_polled(data);
    }
}

impl<K: Send + Sync + 'static> serial::Driver for BufferedPort<K> {
    fn info(&self) -> &serial::Info {
        &serial::Info {}
    }

    fn write(&self, bytes: &[u8]) -> bool {
        BufferedPort::write(self, bytes)
    }

    fn at_once(&self) -> Option<&dyn serial::WriteAtOnce> {
        Some(self)
    }

    fn after_stop(&self) -> Option<&dyn serial::WriteAfterStop> {
        Some(self)
    }

    fn reader(&self) -> Option<&dyn serial::Read> {
        Some(self)
    }
}

impl<K: Send + Sync> serial::WriteAtOnce for BufferedPort<K> {
    fn try_write(&self, bytes: &[u8]) -> bool {
        self.try_write_all(bytes)
    }
}

impl<K: Send + Sync> serial::WriteAfterStop for BufferedPort<K> {
    fn write_after_stop(&self, bytes: &[u8]) {
        BufferedPort::write_after_stop(self, bytes);
    }
}

impl<K: Send + Sync> serial::Read for BufferedPort<K> {
    fn poll_read(&self, cx: &mut Context, buffer: &mut [u8]) -> Poll<usize> {
        loop {
            match self.take(buffer) {
                0 => ready!(pin!(self.shared.readable.wait_async()).poll(cx)),
                len => return Poll::Ready(len),
            }
        }
    }
}
