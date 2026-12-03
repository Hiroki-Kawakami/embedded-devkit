/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt::{self, Arguments, Write};

use devkit_core::sync::{Mutex, OnceLock};
use devkit_core::thread;
use soc_rp2040::uart::{BufferConfig, Config, Uart, UartId, UartTx};

const UART: UartId = UartId::Uart0;
const CONFIG: Config = Config { tx: 0, rx: 1, baud_rate: 115_200, loopback: false };
/// Nothing is received yet, so the receive buffer is as small as it can be.
const BUFFERS: BufferConfig = BufferConfig { tx: 1024, rx: 1, core: None, priority: 1 };

struct Console {
    tx: UartTx,
    /// One thread at a time, as only one may wait for room.
    threads: Mutex<()>,
}

static CONSOLE: OnceLock<Console> = OnceLock::new();

/// Keeps the UART for good, with its interrupt on the calling core. Panics if
/// it is in use.
pub fn init() {
    let (tx, rx) = Uart::new(UART, &CONFIG).unwrap().buffered(&BUFFERS).unwrap();
    core::mem::forget(rx);
    if CONSOLE.set(Console { tx, threads: Mutex::new(()) }).is_err() {
        panic!("the console was set up twice");
    }
}

/// Threads return once the text is in the buffer. Interrupt handlers, code with
/// interrupts off and reports of a panic do not wait for the interrupt.
pub fn write(text: Arguments) {
    let Some(console) = CONSOLE.get() else { return };
    // Fails only if formatting an argument does.
    let _ = if thread::is_stopped() {
        Lines(|bytes| console.tx.write_after_stop(bytes)).write_fmt(text)
    } else if thread::can_wait() {
        let _thread = console.threads.lock();
        Lines(|bytes| console.tx.write(bytes)).write_fmt(text)
    } else {
        Lines(|bytes| console.tx.write_polled(bytes)).write_fmt(text)
    };
}

/// Sends `\n` as `\r\n`.
struct Lines<F: FnMut(&[u8])>(F);

impl<F: FnMut(&[u8])> Write for Lines<F> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for (i, line) in s.split('\n').enumerate() {
            if i > 0 {
                (self.0)(b"\r\n");
            }
            (self.0)(line.as_bytes());
        }
        Ok(())
    }
}
