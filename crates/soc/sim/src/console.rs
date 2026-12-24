/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The output of the simulator, which takes everything at once.
 */

use core::fmt::{self, Arguments, Write};

use devkit::device::serial::{Driver, Info, WriteAfterStop, WritePolled};

use crate::regs::CONSOLE_TX;

pub struct Console;

impl Driver for Console {
    fn info(&self) -> &Info {
        &Info {}
    }

    fn write(&self, bytes: &[u8]) {
        send(bytes);
    }

    fn polled(&self) -> Option<&dyn WritePolled> {
        Some(self)
    }

    fn after_stop(&self) -> Option<&dyn WriteAfterStop> {
        Some(self)
    }
}

impl WritePolled for Console {
    fn write_polled(&self, bytes: &[u8]) {
        send(bytes);
    }
}

impl WriteAfterStop for Console {
    fn write_after_stop(&self, bytes: &[u8]) {
        send(bytes);
    }
}

fn send(bytes: &[u8]) {
    for &byte in bytes {
        CONSOLE_TX.write_value(byte.into());
    }
}

/// For `devkit::log::set_output`, before there are devices.
pub fn write(text: Arguments) {
    struct Sender;

    impl Write for Sender {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            send(text.as_bytes());
            Ok(())
        }
    }

    // Fails only if formatting an argument does.
    let _ = Sender.write_fmt(text);
}
