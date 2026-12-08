/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::fmt::{self, Arguments, Write};

use devkit_core::sync::{Mutex, OnceLock};
use devkit_core::thread;
use soc_esp32p4::usb_serial_jtag::BufferedTx as Tx;

const BUFFER: usize = 1024;

struct Console {
    tx: Tx,
    /// One thread at a time, as only one may wait for room.
    threads: Mutex<()>,
}

static CONSOLE: OnceLock<Console> = OnceLock::new();

/// Keeps the port for good. Panics if it is in use.
pub fn init() {
    let tx = soc_esp32p4::usb_serial_jtag::buffered(BUFFER).expect("the console's USB port is in use");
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
