/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::vec::Vec;

use super::*;

struct Fake {
    written: Arc<StdMutex<Vec<u8>>>,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &Info {}
    }

    fn write(&self, bytes: &[u8]) {
        for &byte in bytes {
            self.written.lock().unwrap().push(byte);
            std::thread::yield_now();
        }
    }
}

fn serial() -> (Serial, Arc<StdMutex<Vec<u8>>>) {
    crate::device::started();
    let written = Arc::default();
    (Serial::register(Fake { written: Arc::clone(&written) }), written)
}

#[test]
fn bytes_are_sent_as_they_are() {
    let (serial, written) = serial();
    serial.write(b"a\nb\r\n");
    serial.write_text(format_args!("{}\n", 1));
    assert_eq!(*written.lock().unwrap(), b"a\nb\r\n1\n");
}

#[test]
fn texts_of_threads_are_not_mixed() {
    let (serial, written) = serial();
    let threads: Vec<_> = (0..4)
        .map(|i| {
            let serial = serial.clone();
            std::thread::spawn(move || {
                for _ in 0..20 {
                    serial.write_text(format_args!("{i}{i}{i}{i}{}", ';'));
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let written = written.lock().unwrap();
    assert_eq!(written.len(), 4 * 20 * 5);
    for text in written.chunks(5) {
        assert!(text[..4].iter().all(|&b| b == text[0]) && text[4] == b';', "{text:?}");
    }
}
