/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::VecDeque;
use std::sync::Mutex as StdMutex;
use std::vec::Vec;

use super::*;
use crate::executor::block_on;

#[derive(Default)]
struct Fake {
    written: Arc<StdMutex<Vec<u8>>>,
    received: Option<StdMutex<VecDeque<u8>>>,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &Info {}
    }

    fn write(&self, bytes: &[u8]) -> bool {
        for &byte in bytes {
            self.written.lock().unwrap().push(byte);
            std::thread::yield_now();
        }
        true
    }

    fn reader(&self) -> Option<&dyn Read> {
        self.received.is_some().then_some(self as _)
    }
}

impl Read for Fake {
    fn poll_read(&self, _: &mut Context, buffer: &mut [u8]) -> Poll<usize> {
        let mut received = self.received.as_ref().unwrap().lock().unwrap();
        let len = buffer.len().min(received.len());
        buffer[..len].iter_mut().for_each(|byte| *byte = received.pop_front().unwrap());
        if len == 0 { Poll::Pending } else { Poll::Ready(len) }
    }
}

fn serial() -> (Serial, Arc<StdMutex<Vec<u8>>>) {
    crate::device::started();
    let written = Arc::default();
    (Serial::register(Fake { written: Arc::clone(&written), received: None }), written)
}

#[test]
fn bytes_are_sent_as_they_are() {
    let (serial, written) = serial();
    assert!(serial.write(b"a\nb\r\n"));
    assert_eq!(serial.try_write(b"c"), None);
    assert_eq!(*written.lock().unwrap(), b"a\nb\r\n");
}

#[test]
fn what_threads_write_is_not_mixed() {
    let (serial, written) = serial();
    let threads: Vec<_> = (0..4)
        .map(|i| {
            let serial = serial.clone();
            std::thread::spawn(move || {
                for _ in 0..20 {
                    serial.write(&[i, i, i, i, b';']);
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let written = written.lock().unwrap();
    assert_eq!(written.len(), 4 * 20 * 5);
    for piece in written.chunks(5) {
        assert!(piece[..4].iter().all(|&b| b == piece[0]) && piece[4] == b';', "{piece:?}");
    }
}

#[test]
fn a_driver_may_receive() {
    let (serial, _) = serial();
    let mut buffer = [0; 3];
    assert!(!serial.can_read());
    assert_eq!(block_on(serial.read(&mut buffer)), 0);

    let received = Some(StdMutex::new(b"abcd".iter().copied().collect()));
    let serial = Serial::register(Fake { received, ..Fake::default() });
    assert!(serial.can_read());
    assert_eq!(block_on(serial.read(&mut [])), 0);
    assert_eq!((block_on(serial.read(&mut buffer)), buffer), (3, *b"abc"));
    assert_eq!((block_on(serial.read(&mut buffer)), buffer[0]), (1, b'd'));
}
