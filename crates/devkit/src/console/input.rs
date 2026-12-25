/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The standard input.
 */

use alloc::string::String;
use alloc::vec::Vec;

use crate::RingBuffer;
use crate::sync::{Signal, Spinlock};

const SIZE: usize = 256;

static BUFFER: Spinlock<Option<RingBuffer>> = Spinlock::new(None);
static READABLE: Signal<()> = Signal::new();

pub(super) fn received(bytes: &[u8]) {
    if BUFFER.with(|buffer| buffer.is_none()) {
        // Only one future receives, so nothing else sets it.
        let Ok(new) = RingBuffer::new(SIZE) else { return crate::error!("no memory for the standard input") };
        BUFFER.with(|buffer| *buffer = Some(new));
    }
    let taken = BUFFER.with(|buffer| buffer.as_mut().map_or(0, |buffer| buffer.write(bytes)));
    if taken < bytes.len() {
        crate::warn!("the standard input is full: {} bytes dropped", bytes.len() - taken);
    }
    READABLE.signal(());
}

#[cfg(test)]
pub(super) fn forget() {
    drop(BUFFER.with(Option::take));
}

fn try_read(buffer: &mut [u8]) -> usize {
    BUFFER.with(|input| input.as_mut().map_or(0, |input| input.read(buffer)))
}

/// Waits for the standard input, and returns how much of `buffer` it filled.
/// Only one may read at a time.
pub async fn read(buffer: &mut [u8]) -> usize {
    loop {
        let len = try_read(buffer);
        if len != 0 || buffer.is_empty() {
            return len;
        }
        READABLE.wait_async().await;
    }
}

/// Waits for a line, and returns it without its end. What is not UTF-8 is
/// replaced.
pub async fn read_line() -> String {
    let mut line = Vec::new();
    loop {
        let mut byte = [0];
        read(&mut byte).await;
        if byte == *b"\n" {
            line.pop_if(|last| *last == b'\r');
            return String::from_utf8_lossy(&line).into_owned();
        }
        line.push(byte[0]);
    }
}
