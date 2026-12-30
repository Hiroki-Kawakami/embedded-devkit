/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the host sends.
 */

use alloc::vec::Vec;
use core::future::{Future, poll_fn};
use core::pin::pin;
use core::sync::atomic::{AtomicBool, Ordering};
use core::task::Poll;

use super::protocol::{self, Frame, MAX_REQUEST, MAX_VARINT, Segment, varint};
use super::{command, input};
use crate::device;
use crate::device::serial::Serial;
use crate::platform;
use crate::sync::Signal;

static STARTED: AtomicBool = AtomicBool::new(false);
/// The port to receive from in place of the one before.
static NEXT: Signal<Serial> = Signal::new();

pub(super) fn start(serial: Serial) {
    let state = if serial.can_read() { protocol::READY } else { protocol::STARTING };
    if STARTED.swap(true, Ordering::Relaxed) {
        NEXT.signal(serial.clone());
    } else {
        device::spawn(receive(serial.clone()));
        device::spawn(command::run());
    }
    serial.write(status(state).finish());
}

pub(super) fn status(state: u8) -> Frame {
    let mut frame = Frame::new(protocol::STATUS);
    frame.push(&[state]);
    let mut time = [0; MAX_VARINT];
    let len = varint(platform::now(), &mut time);
    frame.push(&time[..len]);
    frame.push(build_id());
    frame
}

/// As the linker noted it, with the header of the note.
fn build_id() -> &'static [u8] {
    #[cfg(target_os = "none")]
    unsafe {
        unsafe extern "C" {
            static __build_id: u8;
            static __ebuild_id: u8;
        }
        let start = &raw const __build_id;
        core::slice::from_raw_parts(start, (&raw const __ebuild_id).addr() - start.addr())
    }
    #[cfg(not(target_os = "none"))]
    b"host"
}

/// `None` once another port is the console's, which `serial` then is.
async fn read(serial: &mut Serial, buffer: &mut [u8]) -> Option<usize> {
    let next = {
        let mut next = pin!(NEXT.wait_async());
        // A port that cannot receive would return at once.
        let can_read = serial.can_read();
        let mut read = pin!(serial.read(buffer));
        let read_or_next = poll_fn(|cx| {
            if let Poll::Ready(next) = next.as_mut().poll(cx) {
                return Poll::Ready(Err(next));
            }
            if can_read { read.as_mut().poll(cx).map(Ok) } else { Poll::Pending }
        });
        read_or_next.await
    };
    match next {
        Ok(len) => Some(len),
        Err(next) => {
            *serial = next;
            None
        }
    }
}

async fn receive(mut serial: Serial) {
    let mut buffer = [0; 64];
    let mut segment = Segment::new();
    let mut request = Request::default();
    loop {
        let Some(len) = read(&mut serial, &mut buffer).await else {
            segment = Segment::new();
            request = Request::default();
            continue;
        };
        for &byte in &buffer[..len] {
            match segment.push(byte) {
                Some((protocol::STDIO, bytes)) => input::received(bytes),
                Some((protocol::COMMAND, content)) => request.received(content, &serial),
                Some((protocol::STATUS, _)) => {
                    serial.write(status(protocol::RUNNING).finish());
                }
                _ => {}
            }
        }
    }
}

#[derive(Default)]
struct Request {
    number: u8,
    call: Vec<u8>,
}

impl Request {
    fn received(&mut self, content: &[u8], serial: &Serial) {
        let &[number, kind, ref part @ ..] = content else { return };
        if number != self.number {
            self.number = number;
            self.call.clear();
        }
        if self.call.len() + part.len() <= MAX_REQUEST {
            self.call.extend_from_slice(part);
        }
        if kind == protocol::REQUEST {
            command::request(number, core::mem::take(&mut self.call), serial.clone());
        }
    }
}
