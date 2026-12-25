/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the host sends.
 */

use alloc::string::String;
use alloc::vec::Vec;

use super::protocol::{self, Frame, MAX_VARINT, Segment, varint};
use super::{command, input};
use crate::device;
use crate::device::serial::Serial;
use crate::platform;

const MAX_LINE: usize = 1024;

pub(super) fn start(serial: Serial) {
    let state = if serial.can_read() {
        device::spawn(receive(serial.clone()));
        device::spawn(command::run(serial.clone()));
        protocol::READY
    } else {
        protocol::STARTING
    };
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

pub(super) async fn receive(serial: Serial) {
    let mut buffer = [0; 64];
    let mut segment = Segment::new();
    let mut request = Request::default();
    loop {
        let len = serial.read(&mut buffer).await;
        for &byte in &buffer[..len] {
            match segment.push(byte) {
                Some((protocol::STDIO, bytes)) => input::received(bytes),
                Some((protocol::COMMAND, content)) => request.received(content),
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
    text: Vec<u8>,
}

impl Request {
    fn received(&mut self, content: &[u8]) {
        let &[number, kind, ref text @ ..] = content else { return };
        if number != self.number {
            self.number = number;
            self.text.clear();
        }
        if self.text.len() + text.len() <= MAX_LINE {
            self.text.extend_from_slice(text);
        }
        if kind == protocol::REQUEST {
            let text = core::mem::take(&mut self.text);
            command::request(number, String::from_utf8_lossy(&text).into_owned());
        }
    }
}
