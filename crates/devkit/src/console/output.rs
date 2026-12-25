/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the program sends. Of the crate, it only uses the format of packets, as
 * it is called from anywhere: interrupt handlers, panics, and code that the
 * kernel runs on.
 */

use core::fmt::{self, Arguments, Write};
use core::ptr::null_mut;
#[cfg(devkit_console_format = "packet")]
use core::sync::atomic::{AtomicBool, AtomicU32};
use core::sync::atomic::{AtomicPtr, Ordering};

#[cfg(devkit_console_format = "packet")]
use super::protocol::{self, Frame, MAX_VARINT, varint};

/// Takes all of the bytes as one piece before returning, and may send them
/// later, or takes none and returns false. It is also called on a panic.
pub type Output = fn(&[u8]) -> bool;

static OUTPUT: AtomicPtr<()> = AtomicPtr::new(null_mut());
#[cfg(devkit_console_format = "packet")]
static HAS_RECORDS: AtomicBool = AtomicBool::new(false);
#[cfg(devkit_console_format = "packet")]
static DROPPED: AtomicU32 = AtomicU32::new(0);

/// For boards, in a bootloader, whose output is only that of `write_text`: the
/// host does not have the ELF file that its logs are in. Until there is an
/// output, everything is dropped.
pub fn set_output(output: Output) {
    OUTPUT.store(output as *mut (), Ordering::Release);
}

/// The host has the ELF file of this program, with the records of its logs.
#[cfg(devkit_console_format = "packet")]
pub(super) fn allow_records() {
    HAS_RECORDS.store(true, Ordering::Relaxed);
}

#[cfg(devkit_console_format = "packet")]
pub(super) fn has_records() -> bool {
    HAS_RECORDS.load(Ordering::Relaxed)
}

fn output(bytes: &[u8]) -> bool {
    let output = OUTPUT.load(Ordering::Acquire);
    if output.is_null() {
        return true;
    }
    let output: Output = unsafe { core::mem::transmute(output) };
    output(bytes)
}

/// Counts what is dropped, for the host to be told.
#[cfg(devkit_console_format = "packet")]
pub(super) fn send(frame: &mut Frame) -> bool {
    if DROPPED.load(Ordering::Relaxed) != 0 {
        send_dropped();
    }
    let is_sent = output(frame.finish());
    if !is_sent {
        DROPPED.fetch_add(1, Ordering::Relaxed);
    }
    is_sent
}

#[cfg(devkit_console_format = "packet")]
#[cold]
#[inline(never)]
fn send_dropped() {
    let dropped = DROPPED.swap(0, Ordering::Relaxed);
    let mut notice = Frame::new(protocol::DROPPED);
    let mut count = [0; MAX_VARINT];
    let len = varint(dropped.into(), &mut count);
    notice.push(&count[..len]);
    if !output(notice.finish()) {
        DROPPED.fetch_add(dropped, Ordering::Relaxed);
    }
}

/// Text as it is, in no packet, from anywhere: for bootloaders, and to report
/// a panic or a fault.
pub fn write_text(text: Arguments) {
    let mut writer = Text { bytes: [0; PIECE], len: 0 };
    // Ends a packet that was cut off, which would take the text with it.
    #[cfg(devkit_console_format = "packet")]
    writer.push(0);
    // Fails only if formatting an argument does.
    let _ = writer.write_fmt(text);
    writer.send();
}

/// Text up to this long is not mixed with others.
const PIECE: usize = 128;

struct Text {
    bytes: [u8; PIECE],
    len: usize,
}

impl Text {
    fn push(&mut self, byte: u8) {
        self.bytes[self.len] = byte;
        self.len += 1;
        if self.len == PIECE {
            self.send();
        }
    }

    fn send(&mut self) {
        let len = core::mem::take(&mut self.len);
        if len != 0 {
            output(&self.bytes[..len]);
        }
    }
}

impl Write for Text {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        text.bytes().for_each(|byte| self.push(byte));
        Ok(())
    }
}

#[doc(hidden)]
#[cfg(devkit_console_format = "packet")]
pub fn print(text: Arguments) {
    let mut stdout = Stdout(Frame::new(protocol::STDIO));
    // Fails only if formatting an argument does.
    let _ = stdout.write_fmt(text);
    stdout.send();
}

#[doc(hidden)]
#[cfg(devkit_console_format = "text")]
pub fn print(text: Arguments) {
    write_text(text);
}

#[cfg(devkit_console_format = "packet")]
struct Stdout(Frame);

#[cfg(devkit_console_format = "packet")]
impl Stdout {
    fn send(&mut self) {
        if !self.0.is_empty() {
            send(&mut self.0);
            self.0 = Frame::new(protocol::STDIO);
        }
    }
}

#[cfg(devkit_console_format = "packet")]
impl Write for Stdout {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let mut left = text.as_bytes();
        while !left.is_empty() {
            let taken = self.0.push(left);
            left = &left[taken..];
            if self.0.room() == 0 {
                self.send();
            }
        }
        Ok(())
    }
}

#[cfg(all(test, devkit_console_format = "packet"))]
pub(crate) mod tests;
