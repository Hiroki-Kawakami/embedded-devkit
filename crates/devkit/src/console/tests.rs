/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::VecDeque;
use std::string::{String, ToString};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;
use std::vec::Vec;

use super::protocol::{self, Frame, Segment};
use super::*;
use crate::device;
use crate::device::serial::{Driver, Info, Read, WriteAtOnce};
use crate::executor::block_on;
use crate::heap::tests::use_global_heap;

#[derive(Default)]
struct Wire {
    to_program: Mutex<(VecDeque<u8>, Option<Waker>)>,
    to_host: Mutex<Vec<u8>>,
    written: Condvar,
}

struct Port(Arc<Wire>);

impl Driver for Port {
    fn info(&self) -> &Info {
        &Info {}
    }

    fn write(&self, bytes: &[u8]) -> bool {
        self.try_write(bytes)
    }

    fn at_once(&self) -> Option<&dyn WriteAtOnce> {
        Some(self)
    }

    fn reader(&self) -> Option<&dyn Read> {
        Some(self)
    }
}

impl WriteAtOnce for Port {
    fn try_write(&self, bytes: &[u8]) -> bool {
        self.0.to_host.lock().unwrap().extend(bytes);
        self.0.written.notify_all();
        true
    }
}

impl Read for Port {
    fn poll_read(&self, cx: &mut Context, buffer: &mut [u8]) -> Poll<usize> {
        let mut wire = self.0.to_program.lock().unwrap();
        let len = buffer.len().min(wire.0.len());
        buffer[..len].iter_mut().for_each(|byte| *byte = wire.0.pop_front().unwrap());
        if len != 0 {
            return Poll::Ready(len);
        }
        wire.1 = Some(cx.waker().clone());
        Poll::Pending
    }
}

/// The host's end.
struct Host {
    wire: Arc<Wire>,
    segment: Segment,
}

impl Host {
    fn send(&self, kind: u8, content: &[u8]) {
        let mut frame = Frame::new(kind);
        assert_eq!(frame.push(content), content.len());
        let mut wire = self.wire.to_program.lock().unwrap();
        wire.0.extend(frame.finish());
        if let Some(waker) = wire.1.take() {
            waker.wake();
        }
    }

    fn receive(&mut self) -> (u8, Vec<u8>) {
        let mut bytes = self.wire.to_host.lock().unwrap();
        loop {
            while !bytes.is_empty() {
                let byte = bytes.remove(0);
                if let Some((kind, content)) = self.segment.push(byte) {
                    return (kind, content.to_vec());
                }
            }
            let (more, timeout) = self.wire.written.wait_timeout(bytes, Duration::from_secs(20)).unwrap();
            assert!(!timeout.timed_out(), "nothing is received");
            bytes = more;
        }
    }

    fn request(&self, number: u8, line: &str) {
        for part in line.as_bytes().chunks(200) {
            self.send(protocol::COMMAND, &[&[number, protocol::REQUEST_PART], part].concat());
        }
        self.send(protocol::COMMAND, &[number, protocol::REQUEST]);
    }

    fn answer(&mut self, number: u8) -> (u8, String) {
        let mut text = Vec::new();
        loop {
            let (kind, content) = self.receive();
            assert_eq!((kind, content[0]), (protocol::COMMAND, number));
            text.extend(&content[2..]);
            if content[1] != protocol::ANSWER_PART {
                return (content[1], String::from_utf8(text).unwrap());
            }
        }
    }
}

// One test, as there is only one console.
#[test]
fn the_host_and_the_program_talk() {
    let _heap = use_global_heap();
    device::started();
    let wire = Arc::new(Wire::default());
    let serial = Serial::register(Port(wire.clone()));
    let mut host = Host { wire, segment: Segment::new() };
    receive::start(serial);
    let status = |state| move |(kind, content): (u8, Vec<u8>)| {
        assert_eq!((kind, content[0], content.ends_with(b"host")), (protocol::STATUS, state, true));
    };
    status(protocol::READY)(host.receive());
    host.send(protocol::STATUS, b"");
    status(protocol::RUNNING)(host.receive());

    host.send(protocol::STDIO, b"first\r\nse");
    assert_eq!(block_on(read_line()), "first");
    host.send(protocol::STDIO, b"cond\n\0rest");
    assert_eq!(block_on(read_line()), "second");
    let mut buffer = [0; 3];
    assert_eq!((block_on(read(&mut buffer)), buffer), (3, *b"\0re"));
    // Other tests count what is left of the heap.
    input::forget();

    command("echo", "TEXT", |line| async move { Ok(line) });
    command("fail", "", |_| async { Err("no".to_string()) });
    command("hang", "", |_| core::future::pending());
    host.request(1, "echo  a b ");
    assert_eq!(host.answer(1), (protocol::ANSWER_OK, "echo  a b ".into()));
    host.request(2, "fail");
    assert_eq!(host.answer(2), (protocol::ANSWER_ERROR, "no".into()));
    host.request(3, "");
    assert_eq!(host.answer(3), (protocol::ANSWER_OK, "".into()));
    let long = "echo ".to_string() + &"é".repeat(400);
    host.request(4, &long);
    assert_eq!(host.answer(4), (protocol::ANSWER_OK, long));

    host.request(5, "help");
    let (_, usage) = host.answer(5);
    assert!(usage.ends_with("help, echo TEXT, fail, hang"), "{usage}");
    host.request(6, "hang");
    host.request(7, "tap 1");
    assert_eq!(host.answer(7), (protocol::ANSWER_ERROR, "tap does not take 1 numbers".into()));

    // It is only added while the command waits for it.
    host.request(8, "late");
    std::thread::sleep(Duration::from_millis(20));
    command("late", "", |_| async { Ok("here".to_string()) });
    assert_eq!(host.answer(8), (protocol::ANSWER_OK, "here".into()));
    host.request(9, "jump 3");
    assert_eq!(host.answer(9), (protocol::ANSWER_ERROR, std::format!("`jump 3` is none of: {usage}, late")));
}
