/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * CDC ACM: a serial port of the host, with buffers both ways.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use core::pin::pin;
use core::sync::atomic::{AtomicBool, Ordering};
use core::task::{Context, Poll, ready};

use devkit::device::serial;
use devkit::executor::join;
use devkit::sync::{Signal, Spinlock};
use devkit::time::Duration;
use devkit::{RingBuffer, console, hal};

use crate::{ConfigBuilder, Device, Endpoint, EndpointType, Function, Setup, Speed, Task};

/// How long a full buffer is waited for before output is dropped.
const TIMEOUT: Duration = Duration::from_millis(50);
/// More than a packet at full speed, as each transfer costs an allocation.
const TX_TRANSFER: usize = 512;

const CLASS_COMM: u8 = 0x02;
const SUBCLASS_ACM: u8 = 0x02;
const CLASS_DATA: u8 = 0x0a;
const CS_INTERFACE: u8 = 0x24;
const FUNCTIONAL_HEADER: u8 = 0x00;
const FUNCTIONAL_CALL_MANAGEMENT: u8 = 0x01;
const FUNCTIONAL_ACM: u8 = 0x02;
const FUNCTIONAL_UNION: u8 = 0x06;
/// SET_LINE_CODING, GET_LINE_CODING, SET_CONTROL_LINE_STATE and SERIAL_STATE.
const ACM_LINE_REQUESTS: u8 = 0x02;
const NOTIFY_MAX_PACKET: u16 = 8;

const REQ_TYPE_MASK: u8 = 0x60;
const REQ_TYPE_CLASS: u8 = 0x20;
const SET_LINE_CODING: u8 = 0x20;
const GET_LINE_CODING: u8 = 0x21;
const SET_CONTROL_LINE_STATE: u8 = 0x22;
const SEND_BREAK: u8 = 0x23;

/// What the host set for the port, which only matters to a bridge to a UART.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LineCoding {
    pub baud_rate: u32,
    /// 0 for 1 stop bit, 1 for 1.5, 2 for 2.
    pub stop_bits: u8,
    /// 0 none, 1 odd, 2 even, 3 mark, 4 space.
    pub parity: u8,
    pub data_bits: u8,
}

impl LineCoding {
    fn to_bytes(self) -> [u8; 7] {
        let [a, b, c, d] = self.baud_rate.to_le_bytes();
        [a, b, c, d, self.stop_bits, self.parity, self.data_bits]
    }
}

/// The sizes of the buffers: `tx` to the host, which is not 0, and `rx` from
/// it. Without `rx`, what the host sends is never taken.
#[derive(Clone, Copy, Debug)]
pub struct Buffers {
    pub tx: usize,
    pub rx: usize,
}

pub struct Cdc {
    out: Option<Endpoint>,
    input: Option<Endpoint>,
    packet: usize,
    configured: AtomicBool,
    dropping: AtomicBool,
    dtr: AtomicBool,
    rts: AtomicBool,
    line: Spinlock<LineCoding>,
    tx: Spinlock<RingBuffer>,
    rx: Option<Spinlock<RingBuffer>>,
    /// For the tasks: data to send, room for what comes, or the configuration.
    to_send: Signal<()>,
    to_receive: Signal<()>,
    /// For the users: room in `tx`, data in `rx`.
    writable: Signal<()>,
    readable: Signal<()>,
}

impl Cdc {
    /// `None` if there is no memory for the buffers.
    pub fn new(buffers: Buffers) -> Option<Self> {
        let rx = match buffers.rx {
            0 => None,
            size => Some(Spinlock::new(RingBuffer::new(size).ok()?)),
        };
        Some(Self {
            out: None,
            input: None,
            packet: 0,
            configured: AtomicBool::new(false),
            dropping: AtomicBool::new(false),
            dtr: AtomicBool::new(false),
            rts: AtomicBool::new(false),
            line: Spinlock::new(LineCoding { baud_rate: 115_200, stop_bits: 0, parity: 0, data_bits: 8 }),
            tx: Spinlock::new(RingBuffer::new(buffers.tx).ok()?),
            rx,
            to_send: Signal::new(),
            to_receive: Signal::new(),
            writable: Signal::new(),
            readable: Signal::new(),
        })
    }

    /// A serial device driver for it, for `devkit::device::serial`.
    pub fn serial_port(self: &Arc<Self>) -> SerialPort {
        SerialPort(self.clone())
    }

    pub fn is_configured(&self) -> bool {
        self.configured.load(Ordering::Relaxed)
    }

    /// Whether the host says that a terminal has the port open, which not all
    /// of them do.
    pub fn dtr(&self) -> bool {
        self.dtr.load(Ordering::Relaxed)
    }

    pub fn rts(&self) -> bool {
        self.rts.load(Ordering::Relaxed)
    }

    pub fn line_coding(&self) -> LineCoding {
        self.line.with(|line| *line)
    }

    /// Returns how much of `data` there was room for.
    pub fn try_write(&self, data: &[u8]) -> usize {
        let written = self.tx.with(|tx| tx.write(data));
        if written > 0 {
            self.to_send.signal(());
        }
        written
    }

    /// Puts all of `data` into the buffer as one piece, or nothing if there is
    /// not enough space for it, and returns false.
    pub fn try_write_all(&self, data: &[u8]) -> bool {
        let written = self.tx.with(|tx| tx.try_write_all(data));
        if written {
            self.to_send.signal(());
        }
        written
    }

    /// From one thread at a time. Returns once all of `data` is in the buffer,
    /// or false if some of it is dropped: at once while the host has not
    /// configured the device, and after waiting 50 ms for room while it does
    /// not read, until it reads again. What fits in the buffer is one piece.
    pub fn write(&self, data: &[u8]) -> bool {
        if !self.is_configured() {
            return false;
        }
        let size = self.tx.with(|tx| tx.capacity());
        for piece in data.chunks(size) {
            while !self.try_write_all(piece) {
                if self.dropping.load(Ordering::Relaxed) || self.writable.wait_timeout(TIMEOUT).is_none() {
                    self.dropping.store(true, Ordering::Relaxed);
                    return false;
                }
            }
        }
        true
    }

    /// Returns what there was of what the host sent, up to `buffer`'s length.
    pub fn try_read(&self, buffer: &mut [u8]) -> usize {
        let Some(rx) = &self.rx else { return 0 };
        let read = rx.with(|rx| rx.read(buffer));
        if read > 0 {
            self.to_receive.signal(());
        }
        read
    }

    /// From one thread or future at a time. Waits until the host sent
    /// something, unless `buffer` is empty or there is no `rx` buffer.
    pub fn read(&self, buffer: &mut [u8]) -> usize {
        loop {
            let read = self.try_read(buffer);
            if read > 0 || buffer.is_empty() || self.rx.is_none() {
                return read;
            }
            self.readable.wait();
        }
    }

    pub async fn read_async(&self, buffer: &mut [u8]) -> usize {
        loop {
            let read = self.try_read(buffer);
            if read > 0 || buffer.is_empty() || self.rx.is_none() {
                return read;
            }
            self.readable.wait_async().await;
        }
    }

    async fn transmit(&self) {
        let Some(input) = &self.input else { return };
        let mut data = vec![0; TX_TRANSFER];
        loop {
            let len = if self.is_configured() { self.tx.with(|tx| tx.read(&mut data)) } else { 0 };
            if len == 0 {
                self.to_send.wait_async().await;
                continue;
            }
            self.dropping.store(false, Ordering::Relaxed);
            self.writable.signal(());
            // A full packet does not end what the host reads, so the last one
            // is followed by an empty one.
            let last = self.tx.with(|tx| tx.is_empty());
            // Fails only as the configuration goes, which takes the data with it.
            let _ = input.write(&data[..len], last).await;
        }
    }

    async fn receive(&self) {
        let (Some(out), Some(rx)) = (&self.out, &self.rx) else { return };
        let mut packet = vec![0; self.packet];
        loop {
            let room = rx.with(|rx| rx.capacity() - rx.len());
            if !self.is_configured() || room < packet.len() {
                self.to_receive.wait_async().await;
                continue;
            }
            match out.read(&mut packet).await {
                Ok(len) => {
                    rx.with(|rx| rx.write(&packet[..len]));
                    self.readable.signal(());
                }
                // The endpoint closes before `unconfigured`, which would never
                // run if this tried again at once.
                Err(_) => self.to_receive.wait_async().await,
            }
        }
    }
}

impl Function for Cdc {
    fn describe(&mut self, config: &mut ConfigBuilder<'_>) {
        let high_speed = config.speed() == Speed::High;
        self.packet = if high_speed { 512 } else { 64 };
        // 16 ms, in frames at full speed and in 2^(n - 1) microframes at high.
        let notify_interval = if high_speed { 8 } else { 16 };

        let comm = config.interface(CLASS_COMM, SUBCLASS_ACM, 0, "");
        let data = comm + 1;
        config.append(&[5, CS_INTERFACE, FUNCTIONAL_HEADER, 0x10, 0x01]);
        config.append(&[5, CS_INTERFACE, FUNCTIONAL_CALL_MANAGEMENT, 0, data]);
        config.append(&[4, CS_INTERFACE, FUNCTIONAL_ACM, ACM_LINE_REQUESTS]);
        config.append(&[5, CS_INTERFACE, FUNCTIONAL_UNION, comm, data]);
        config.endpoint(EndpointType::Interrupt, true, NOTIFY_MAX_PACKET, notify_interval);
        config.interface(CLASS_DATA, 0, 0, "");
        self.out = Some(config.endpoint(EndpointType::Bulk, false, self.packet as u16, 0));
        self.input = Some(config.endpoint(EndpointType::Bulk, true, self.packet as u16, 0));
    }

    fn run(self: Arc<Self>) -> Option<Task> {
        Some(Box::pin(async move {
            join!(self.transmit(), self.receive());
        }))
    }

    fn configured(&self) {
        self.configured.store(true, Ordering::Relaxed);
        self.to_send.signal(());
        self.to_receive.signal(());
    }

    fn unconfigured(&self) {
        self.configured.store(false, Ordering::Relaxed);
        self.dtr.store(false, Ordering::Relaxed);
        self.rts.store(false, Ordering::Relaxed);
    }

    fn set_alternate(&self, _interface: u8, alternate: u8) -> bool {
        self.to_receive.signal(());
        alternate == 0
    }

    fn control(&self, request: &Setup, data: &mut [u8]) -> Option<usize> {
        if request.request_type & REQ_TYPE_MASK != REQ_TYPE_CLASS {
            return None;
        }
        match request.request {
            SET_LINE_CODING => {
                let bytes: [u8; 7] = data.get(..7)?.try_into().ok()?;
                let baud_rate = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                let coding = LineCoding { baud_rate, stop_bits: bytes[4], parity: bytes[5], data_bits: bytes[6] };
                self.line.with(|line| *line = coding);
                Some(0)
            }
            GET_LINE_CODING => {
                let bytes = self.line_coding().to_bytes();
                let len = bytes.len().min(data.len());
                data[..len].copy_from_slice(&bytes[..len]);
                Some(len)
            }
            SET_CONTROL_LINE_STATE => {
                self.dtr.store(request.value & 1 != 0, Ordering::Relaxed);
                self.rts.store(request.value & 2 != 0, Ordering::Relaxed);
                Some(0)
            }
            SEND_BREAK => Some(0),
            _ => None,
        }
    }
}

/// Adds a CDC ACM to `device`, and makes it the console from now on, in place
/// of the one there is: what is logged before the host configures the device is
/// dropped. Panics if there is no memory for its buffers. The console reads
/// what the host sends, so do not read the returned one.
pub fn add_console(device: &mut Device, buffers: Buffers) -> hal::Result<Arc<Cdc>> {
    let cdc = device.add(Cdc::new(buffers).expect("no memory for the console's buffers"))?;
    console::start(serial::Serial::register(cdc.serial_port()));
    Ok(cdc)
}

/// A `Cdc` as a serial device driver: `write` is `Cdc::write`.
pub struct SerialPort(Arc<Cdc>);

impl serial::Driver for SerialPort {
    fn info(&self) -> &serial::Info {
        &serial::Info {}
    }

    fn write(&self, bytes: &[u8]) -> bool {
        self.0.write(bytes)
    }

    fn at_once(&self) -> Option<&dyn serial::WriteAtOnce> {
        Some(self)
    }

    fn reader(&self) -> Option<&dyn serial::Read> {
        self.0.rx.as_ref().map(|_| self as &dyn serial::Read)
    }
}

impl serial::WriteAtOnce for SerialPort {
    fn try_write(&self, bytes: &[u8]) -> bool {
        self.0.is_configured() && self.0.try_write_all(bytes)
    }
}

impl serial::Read for SerialPort {
    fn poll_read(&self, cx: &mut Context, buffer: &mut [u8]) -> Poll<usize> {
        loop {
            match self.0.try_read(buffer) {
                0 => ready!(pin!(self.0.readable.wait_async()).poll(cx)),
                len => return Poll::Ready(len),
            }
        }
    }
}
