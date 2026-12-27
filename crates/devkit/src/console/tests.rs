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

    fn request(&self, number: u8, name: &str, arguments: &[&[u8]]) {
        let call = [&[name.len() as u8], name.as_bytes(), &arguments.concat()].concat();
        for part in call.chunks(200) {
            self.send(protocol::COMMAND, &[&[number, protocol::REQUEST_PART], part].concat());
        }
        self.send(protocol::COMMAND, &[number, protocol::REQUEST]);
    }

    fn answer(&mut self, number: u8) -> (u8, String) {
        let (kind, text, data) = self.answer_with_data(number);
        assert_eq!(data, b"");
        (kind, text)
    }

    fn answer_with_data(&mut self, number: u8) -> (u8, String, Vec<u8>) {
        let (mut text, mut data) = (Vec::new(), Vec::new());
        loop {
            let (kind, content) = self.receive();
            assert_eq!((kind, content[0]), (protocol::COMMAND, number));
            match content[1] {
                protocol::ANSWER_PART => text.extend(&content[2..]),
                protocol::ANSWER_DATA => data.extend(&content[2..]),
                kind => {
                    assert_eq!(content[2..6], ((text.len() + data.len()) as u32).to_le_bytes());
                    text.extend(&content[6..]);
                    return (kind, String::from_utf8(text).unwrap(), data);
                }
            }
        }
    }
}

fn text(text: &str) -> Vec<u8> {
    [&[protocol::ARG_STR], text.as_bytes(), &[protocol::ARG_END]].concat()
}

fn number(kind: u8, value: u64) -> Vec<u8> {
    let mut bytes = [0; protocol::MAX_VARINT];
    let len = protocol::varint(value, &mut bytes);
    [&[kind], &bytes[..len]].concat()
}

#[command]
async fn echo(text: Option<String>) -> Result<String, String> {
    Ok(text.unwrap_or_default())
}

#[command]
async fn fail() -> Result<String, &'static str> {
    Err("no")
}

#[command]
async fn hang() -> Result<String, String> {
    core::future::pending().await
}

#[command]
async fn late() -> Result<String, String> {
    Ok("here".to_string())
}

#[command(data = "image/x-test")]
async fn picture() -> Result<Answer, String> {
    let mut answer = Answer::from("small".to_string());
    answer.data.extend((0..1000).map(|i| i as u8));
    Ok(answer)
}

/// Takes one of each.
///
///  With an indent.
#[command]
async fn all(
    first: String,
    #[range(-5..=5)] level: i8,
    #[range(0..=1)] part: f32,
    on: bool,
    #[choices("up", "down")] way: &'static str,
    big: u64,
    rest: Option<f64>,
) -> Result<String, String> {
    Ok(std::format!("{first} {level} {part} {on} {way} {big} {rest:?}"))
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

    register(commands![echo, fail, hang, picture, all]);
    let damaged = || (protocol::ANSWER_ERROR, "the request is damaged".to_string());
    host.request(1, "echo", &[&text(" a  b ")]);
    assert_eq!(host.answer(1), (protocol::ANSWER_OK, " a  b ".into()));
    host.request(2, "fail", &[]);
    assert_eq!(host.answer(2), (protocol::ANSWER_ERROR, "no".into()));
    host.send(protocol::COMMAND, &[3, protocol::REQUEST]);
    assert_eq!(host.answer(3), damaged());
    host.send(protocol::COMMAND, &[3, protocol::REQUEST, 9, b'x']);
    assert_eq!(host.answer(3), damaged());
    // The last parts have as much as there is room for, or less.
    for len in [0, 1, 122, 123, 247, 400] {
        let long = "é".repeat(len);
        host.request(4, "echo", &[&text(&long)]);
        assert_eq!(host.answer(4), (protocol::ANSWER_OK, long));
    }
    host.request(4, "echo", &[&text(&"x".repeat(protocol::MAX_REQUEST))]);
    assert_eq!(host.answer(4), damaged());

    host.request(5, "help", &[]);
    let (_, names, data) = host.answer_with_data(5);
    assert_eq!(names, "help, echo, fail, hang, picture, all");
    assert!(data.starts_with(b"\x04help\0") && data[10..].starts_with(b"\x04echo\0"), "{data:?}");
    host.request(6, "hang", &[]);
    host.request(7, "fail", &[&number(protocol::ARG_UNSIGNED, 1)]);
    assert_eq!(host.answer(7), damaged());
    host.request(8, "picture", &[]);
    let picture: Vec<u8> = (0..1000).map(|i| i as u8).collect();
    assert_eq!(host.answer_with_data(8), (protocol::ANSWER_OK, "small".into(), picture));

    // It is only added while the command waits for it.
    host.request(9, "late", &[]);
    std::thread::sleep(Duration::from_millis(20));
    register(commands![late]);
    assert_eq!(host.answer(9), (protocol::ANSWER_OK, "here".into()));
    host.request(10, "jump", &[]);
    assert_eq!(host.answer(10), (protocol::ANSWER_ERROR, std::format!("`jump` is none of: {names}, late")));

    let real = |value: f64| [&[protocol::ARG_F64][..], &value.to_le_bytes()].concat();
    let signed = |value: i64| number(protocol::ARG_I64, protocol::zigzag(value));
    let unsigned = |value: u64| number(protocol::ARG_UNSIGNED, value);
    let on = |on: bool| Vec::from([if on { protocol::ARG_TRUE } else { protocol::ARG_FALSE }]);
    let first = [text("a b"), signed(-5), real(0.5), on(true), text("up"), unsigned(u64::MAX)];
    let mut all = |changes: &[(usize, Vec<u8>)], len: usize| {
        let mut arguments = [&first[..], &[real(-1.5)]].concat();
        changes.iter().for_each(|(at, value)| arguments[*at] = value.clone());
        host.request(11, "all", &arguments[..len].iter().map(Vec::as_slice).collect::<Vec<_>>());
        host.answer(11)
    };
    assert_eq!(all(&[], 7), (protocol::ANSWER_OK, "a b -5 0.5 true up 18446744073709551615 Some(-1.5)".into()));
    let changes = [(1, unsigned(5)), (3, on(false)), (4, text("down"))];
    assert_eq!(all(&changes, 6), (protocol::ANSWER_OK, "a b 5 0.5 false down 18446744073709551615 None".into()));
    assert_eq!(all(&[], 5), damaged());
    for (at, value) in [
        (0, b"\x01a".to_vec()),
        (0, b"\x01\xc3\xff".to_vec()),
        (1, unsigned(128)),
        (1, text("5")),
        (2, real(0.5)[..4].to_vec()),
        (3, unsigned(1)),
        (4, text("left")),
        (5, signed(-1)),
        (5, [&[protocol::ARG_UNSIGNED][..], &[0x80; 10]].concat()),
    ] {
        assert_eq!(all(&[(at, value)], if at == 0 { 1 } else { 7 }), damaged(), "{at}");
    }
}
