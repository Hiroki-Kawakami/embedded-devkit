/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::string::String;
use std::sync::{Mutex, MutexGuard};
use std::vec::Vec;

use super::*;
use crate::console::protocol::Segment;

pub type Packet = (u8, Vec<u8>);

#[derive(Default)]
pub struct Sent {
    pub packets: Vec<Packet>,
    pub text: String,
}

static SENT: Mutex<Sent> = Mutex::new(Sent { packets: Vec::new(), text: String::new() });
static IS_FULL: AtomicBool = AtomicBool::new(false);
static OWN: Mutex<()> = Mutex::new(());

pub fn own_console() -> MutexGuard<'static, ()> {
    OWN.lock().unwrap()
}

pub fn set_full(is_full: bool) {
    IS_FULL.store(is_full, Ordering::Relaxed);
}

/// Only a packet ends in a zero.
fn take(bytes: &[u8]) -> bool {
    if IS_FULL.load(Ordering::Relaxed) {
        return false;
    }
    let mut sent = SENT.lock().unwrap();
    if bytes.last() == Some(&0) {
        let mut segment = Segment::new();
        let packets =
            bytes.iter().filter_map(|&byte| segment.push(byte).map(|(kind, content)| (kind, content.to_vec())));
        sent.packets.extend(packets);
    } else {
        sent.text.push_str(&String::from_utf8_lossy(bytes.strip_prefix(&[0]).unwrap_or(bytes)));
    }
    true
}

/// What `run` sends, among what other tests log at the same time.
pub fn sent(run: impl FnOnce()) -> Sent {
    set_output(take);
    allow_records();
    core::mem::take(&mut *SENT.lock().unwrap());
    run();
    core::mem::take(&mut *SENT.lock().unwrap())
}

#[test]
fn text_is_in_no_packet() {
    let _own = own_console();
    static PIECES: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());
    fn note(bytes: &[u8]) -> bool {
        if bytes.contains(&b'#') {
            PIECES.lock().unwrap().push(bytes.to_vec());
        }
        true
    }
    set_output(note);
    write_text(format_args!("{}", "#".repeat(PIECE)));
    let pieces = core::mem::take(&mut *PIECES.lock().unwrap());
    assert_eq!(pieces, [[&[0], "#".repeat(PIECE - 1).as_bytes()].concat(), b"#".to_vec()]);
}

#[test]
fn the_standard_output_is_cut_into_packets() {
    let _own = own_console();
    let long = "#".repeat(protocol::MAX_CONTENT + 1);
    let sent = sent(|| print(format_args!("{long}")));
    let own = sent.packets.iter().filter(|(kind, content)| *kind == protocol::STDIO && content[0] == b'#');
    assert_eq!(own.map(|packet| packet.1.len()).collect::<Vec<_>>(), [protocol::MAX_CONTENT, 1]);
}
