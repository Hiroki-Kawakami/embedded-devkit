/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The console of the simulator, which takes everything at once.
 */

use core::pin::pin;
use core::ptr::null_mut;
use core::task::{Context, Poll, ready};

use devkit::claim::InUse;
use devkit::device::serial::{Driver, Info, Read, WriteAfterStop, WriteAtOnce};
use devkit::sync::Signal;

use crate::cores::barrier;
use crate::interrupt::Interrupt;
use crate::protocol::{CONSOLE_INTERRUPT, CONSOLE_NONE};
use crate::regs::{CONSOLE_INTERRUPT_ENABLE, CONSOLE_RX, CONSOLE_SEND};

static READABLE: Signal<()> = Signal::new();

pub struct Console {
    _interrupt: Interrupt,
}

impl Console {
    pub fn new() -> Result<Self, InUse> {
        let interrupt = unsafe { Interrupt::new(CONSOLE_INTERRUPT, None, received, null_mut()) }?;
        interrupt.enable();
        Ok(Self { _interrupt: interrupt })
    }
}

unsafe fn received(_: *mut ()) {
    CONSOLE_INTERRUPT_ENABLE.write_value(0);
    READABLE.signal(());
}

impl Driver for Console {
    fn info(&self) -> &Info {
        &Info {}
    }

    fn write(&self, bytes: &[u8]) -> bool {
        write(bytes)
    }

    fn at_once(&self) -> Option<&dyn WriteAtOnce> {
        Some(self)
    }

    fn after_stop(&self) -> Option<&dyn WriteAfterStop> {
        Some(self)
    }

    fn reader(&self) -> Option<&dyn Read> {
        Some(self)
    }
}

impl WriteAtOnce for Console {
    fn try_write(&self, bytes: &[u8]) -> bool {
        write(bytes)
    }
}

impl WriteAfterStop for Console {
    fn write_after_stop(&self, bytes: &[u8]) {
        write(bytes);
    }
}

impl Read for Console {
    fn poll_read(&self, cx: &mut Context, buffer: &mut [u8]) -> Poll<usize> {
        loop {
            let mut len = 0;
            while len < buffer.len() {
                match CONSOLE_RX.read() {
                    CONSOLE_NONE => break,
                    byte => buffer[len] = byte as u8,
                }
                len += 1;
            }
            if len > 0 {
                return Poll::Ready(len);
            }
            CONSOLE_INTERRUPT_ENABLE.write_value(1);
            ready!(pin!(READABLE.wait_async()).poll(cx));
        }
    }
}

/// From anywhere, also before there are devices. True, as nothing is dropped.
pub fn write(bytes: &[u8]) -> bool {
    let words = [bytes.as_ptr().expose_provenance() as u32, bytes.len() as u32];
    // Before the barrier, or the compiler sees no reason to store them.
    let address = (&raw const words).expose_provenance() as u32;
    barrier();
    CONSOLE_SEND.write_value(address);
    true
}
