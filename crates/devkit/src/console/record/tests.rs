/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::fmt::{Debug, Display};
use std::string::String;
use std::vec::Vec;

use super::*;
use crate::console::output::tests::{Packet, own_console, sent as run_and_take, set_full};
use crate::console::protocol::{ARG_END, ARG_STR, ARG_TEXT, ARG_UNSIGNED};
use crate::log::{Level, log_record, set_max_level};

/// The packets of `kinds` that `run` sends.
fn packets(kinds: &[u8], run: impl FnOnce()) -> Vec<Packet> {
    run_and_take(run).packets.into_iter().filter(|(kind, _)| kinds.contains(kind)).collect()
}

/// What follows the record's address, which has more than a byte, and the time.
fn arguments(content: &[u8]) -> &[u8] {
    let mut varints = content.iter().enumerate().filter(|(_, byte)| **byte < 0x80).map(|(at, _)| at + 1);
    &content[varints.nth(1).unwrap()..]
}

macro_rules! record {
    ($format:literal $(, $arg:expr)* $(,)?) => { log_record!(crate, Info, $format $(, $arg)*) };
}

macro_rules! sent {
    ($($arg:tt)+) => {{
        let packets = packets(&[protocol::LOG], || record!($($arg)+));
        assert_eq!(packets.len(), 1);
        arguments(&packets[0].1).to_vec()
    }};
}

/// The record at the address that a log has.
fn record_of(content: &[u8]) -> (u8, String, String) {
    let mut address = 0;
    for (i, byte) in content.iter().enumerate() {
        address |= usize::from(byte & 0x7f) << (7 * i);
        if byte & 0x80 == 0 {
            break;
        }
    }
    let read = |at: usize, len: usize| unsafe { core::slice::from_raw_parts((address + at) as *const u8, len) };
    let header = read(0, protocol::RECORD_HEADER);
    let len = |at: usize| usize::from(u16::from_le_bytes([header[at], header[at + 1]]));
    let text = |at: usize, len: usize| String::from_utf8(read(at, len).to_vec()).unwrap();
    let module = text(protocol::RECORD_HEADER, len(5));
    let format = text(protocol::RECORD_HEADER + len(5), len(7));
    (header[4], module, format)
}

fn text(text: &str) -> Vec<u8> {
    [&[ARG_TEXT], text.as_bytes(), &[ARG_END]].concat()
}

fn str(text: &str) -> Vec<u8> {
    [&[ARG_STR], text.as_bytes(), &[ARG_END]].concat()
}

#[test]
fn numbers_and_strings_are_sent_as_values() {
    let _own = own_console();
    let own = String::from("own");
    assert_eq!(sent!("no arguments"), []);
    assert_eq!(sent!("{} {}", 300u16, true), [ARG_UNSIGNED, 0xac, 2, protocol::ARG_TRUE]);
    assert_eq!(sent!("{}", 1), [protocol::ARG_I32, 2]);
    assert_eq!(sent!("{} {:?}", -1i8, 'a'), [protocol::ARG_I8, 1, protocol::ARG_CHAR, b'a']);
    assert_eq!(sent!("{:.1}", 1.5f32), [&[protocol::ARG_F32][..], &1.5f32.to_le_bytes()].concat());
    assert_eq!(sent!("{} {own:?} {}", "a", &&own), [str("a"), str("own"), str("own")].concat());
}

#[test]
fn the_rest_is_sent_as_text() {
    let _own = own_console();
    fn generic<T: Display + Debug>(value: T) -> [Vec<u8>; 2] {
        [sent!("{}", value), sent!("{:?}", value)]
    }
    assert_eq!(sent!("{:?} {:>5}", Some(1), format_args!("a{}", 2)), [text("Some(1)"), text("a2")].concat());
    assert_eq!(sent!("{:02x?}", [1u8, 0xab]), text("[01, ab]"));
    assert_eq!(generic("a"), [text("a"), text("\"a\"")]);
    let pointer = 0x10 as *const u8;
    assert_eq!(sent!("{pointer:p}"), text("0x10"));
    assert_eq!(sent!("{}", 1u128), text("1"));
}

#[test]
fn records_have_the_format_that_the_host_reads() {
    let _own = own_console();
    macro_rules! record_of {
        ($($arg:tt)+) => { record_of(&packets(&[protocol::LOG], || record!($($arg)+))[0].1) };
    }
    let (width, value) = (4usize, 7u8);
    assert_eq!(record_of!("a {value} {{}}"), (Level::Info as u8, module_path!().into(), "a {} {{}}".into()));
    let same = |record: (u8, String, String), format| assert_eq!(record.2, format);
    same(record_of!("{0:#04x} {0:>+8.3} {x:?}", value, x = 1), "{:#04x} {:>+8.3} {:?}");
    same(record_of!("{:}<width$} {:0>1$}", value, width), "{:}<$} {:0>$}");
    same(record_of!("{:*^1$.2$}", 1.5, 8usize, 2usize), "{:*^$.$}");
    same(record_of!("{:.*} {:}>3}", 1usize, 2.5, 3), "{:.$} {:}>3}");
}

#[test]
fn sizes_that_are_arguments_come_first() {
    let _own = own_console();
    let (width, precision) = (9usize, 2usize);
    let value = [&[protocol::ARG_F64][..], &1.5f64.to_le_bytes()].concat();
    let sizes = [ARG_UNSIGNED, 9, ARG_UNSIGNED, 2];
    assert_eq!(sent!("{:width$.precision$}", 1.5), [&sizes[..], &value].concat());
    assert_eq!(sent!("{:.*}", precision, 1.5), [&sizes[2..], &value].concat());
    assert_eq!(sent!("{:>width$}", 1u128), text("        1"));
}

#[test]
fn arguments_are_evaluated_once_and_only_if_they_are_sent() {
    let _own = own_console();
    let mut count = 0u32;
    let mut next = || {
        count += 1;
        count
    };
    assert_eq!(sent!("{0} {0}", next()), [ARG_UNSIGNED, 1, ARG_UNSIGNED, 1]);
    set_max_level(Level::Error);
    assert_eq!(packets(&[protocol::LOG], || record!("{}", next())), []);
    set_max_level(Level::Info);
    assert_eq!(count, 1);
}

#[test]
fn long_logs_go_on_in_other_packets() {
    let _own = own_console();
    let long: String = ('a'..='z').cycle().take(600).collect();
    let kinds = [protocol::LOG, protocol::LOG_BEGIN, protocol::LOG_PART, protocol::LOG_END];
    let packets = packets(&kinds, || record!("{} {}", long, 5u8));
    assert_eq!(packets.iter().map(|p| p.0).collect::<Vec<_>>(), kinds[1..]);
    let (number, begin) = packets[0].1.split_last().unwrap();
    let mut whole = arguments(begin).to_vec();
    for (i, (_, content)) in packets[1..].iter().enumerate() {
        assert_eq!(content[..2], [*number, i as u8 + 1]);
        whole.extend(&content[2..]);
    }
    assert_eq!(whole, [str(&long), vec![ARG_UNSIGNED, 5]].concat());
}

#[test]
fn what_is_dropped_is_counted() {
    let _own = own_console();
    let long = "a".repeat(600);
    let kinds = [protocol::LOG, protocol::LOG_END, protocol::DROPPED];
    let packets = packets(&kinds, || {
        set_full(true);
        record!("a");
        record!("{long}");
        set_full(false);
        record!("b");
        record!("c");
    });
    assert_eq!(packets.iter().map(|p| p.0).collect::<Vec<_>>(), [protocol::DROPPED, protocol::LOG, protocol::LOG]);
    assert_eq!(packets[0].1, [2]);
}
