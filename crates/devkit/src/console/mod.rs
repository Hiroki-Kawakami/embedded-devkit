/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the program and the host say to each other: logs, the standard input
 * and output, and commands. See docs/console.md.
 */

#[cfg(devkit_console_format = "packet")]
#[doc(hidden)]
pub mod call;
#[cfg(devkit_console_format = "packet")]
mod command;
#[cfg(devkit_console_format = "packet")]
mod input;
pub(crate) mod output;
pub mod protocol;
#[cfg(devkit_console_format = "packet")]
mod receive;
#[cfg(devkit_console_format = "packet")]
#[doc(hidden)]
pub mod record;

use alloc::boxed::Box;
use core::ptr::null_mut;
use core::sync::atomic::{AtomicPtr, Ordering};

use crate::device::serial::Serial;

#[cfg(devkit_console_format = "packet")]
pub use crate::__commands as commands;
#[cfg(devkit_console_format = "packet")]
pub use command::{Answer, Command, register};
#[cfg(devkit_console_format = "packet")]
pub use devkit_macros::command;
#[cfg(devkit_console_format = "packet")]
pub use input::{read, read_line};
#[doc(hidden)]
pub use output::print;
pub use output::{Output, set_output, write_text};

/// Leaked, so that it can be read without a lock, also on a panic.
static SERIAL: AtomicPtr<Serial> = AtomicPtr::new(null_mut());

fn serial() -> Option<&'static Serial> {
    unsafe { SERIAL.load(Ordering::Acquire).as_ref() }
}

/// For boards, as an application starts and before there are devices.
pub fn start_early(output: Output) {
    set_output(output);
    #[cfg(devkit_console_format = "packet")]
    {
        output::allow_records();
        output(receive::status(protocol::STARTING).finish());
    }
}

/// For boards, and whatever else offers a port: uses `serial` from now on, in
/// place of the one before. A few bytes are kept for good at each call.
pub fn start(serial: Serial) {
    SERIAL.store(Box::leak(Box::new(serial.clone())), Ordering::Release);
    set_output(|bytes| self::serial().is_some_and(|serial| serial.write(bytes)));
    #[cfg(devkit_console_format = "packet")]
    {
        output::allow_records();
        receive::start(serial);
    }
}

/// Bytes for the standard output, from anywhere. False if some of them were
/// dropped.
pub fn write(bytes: &[u8]) -> bool {
    let Some(serial) = self::serial() else { return false };
    #[cfg(devkit_console_format = "packet")]
    return bytes.chunks(protocol::MAX_CONTENT).all(|chunk| {
        let mut frame = protocol::Frame::new(protocol::STDIO);
        frame.push(chunk);
        serial.write(frame.finish())
    });
    #[cfg(devkit_console_format = "text")]
    serial.write(bytes)
}

/// Text for the standard output, from anywhere. It goes where logs go, also
/// before the board is initialized.
#[macro_export]
macro_rules! print {
    ($($arg:tt)+) => { $crate::console::print(format_args!($($arg)+)) };
}

/// As `print!`, with a new line after it.
#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($arg:tt)+) => { $crate::console::print(format_args!("{}\n", format_args!($($arg)+))) };
}

/// The functions with `#[console::command]` that are named, for `register`.
#[cfg(devkit_console_format = "packet")]
#[doc(hidden)]
#[macro_export]
macro_rules! __commands {
    ($($command:ty),* $(,)?) => { const { &[$(<$command>::COMMAND),*] } };
}

#[cfg(all(test, devkit_console_format = "packet"))]
mod tests;
