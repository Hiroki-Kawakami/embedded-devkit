/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use devkit::hal::usb::{EndpointType, Split};

use super::super::super::regs::{Hcint, Hctsiz};
use super::super::segment::{self, NAK_PAUSE, Pid, Segment};
use super::*;

const SPLIT: Option<Split> = Some(Split { hub: 1, port: 2 });

fn pipe(kind: EndpointType, speed: Speed, split: Option<Split>, interval: u8) -> PipeState {
    let config = PipeConfig { address: 4, speed, split, endpoint: 0x81, kind, max_packet: 8, interval };
    PipeState {
        config,
        max_packet: 8,
        multi: 1,
        interval: super::interval(&config),
        is_usable: true,
        is_data1: false,
        pings: false,
        next_frame: 0,
        segment: None,
    }
}

fn submit(pipe: &mut PipeState, length: usize, now: u16) {
    pipe.segment = Some(Segment::new(Pid::Next, true, 0, length));
    set_due(pipe, now);
}

/// As the controller does with what `when` tells, which has to be `frame`.
fn start(pipe: &mut PipeState, now: u16, frame: u16) {
    assert_eq!(when(pipe, now), Step::Now(frame));
    let segment = pipe.segment.as_mut().unwrap();
    segment.program(pipe.max_packet, 1);
    if !segment.is_complete_split {
        segment.split_frame = frame;
        pipe.next_frame = add(frame, pipe.interval);
    }
}

fn status(set: impl FnOnce(&mut Hcint)) -> Hcint {
    let mut status = Hcint(0);
    status.set_halted(true);
    set(&mut status);
    status
}

fn left(packets: u32, bytes: u32) -> Hctsiz {
    let mut left = Hctsiz(0);
    left.set_packets(packets);
    left.set_bytes(bytes);
    left
}

fn result(pipe: &PipeState) -> Option<devkit::hal::Result<usize>> {
    pipe.segment.as_ref().unwrap().result
}

fn is_complete_split(pipe: &PipeState) -> bool {
    pipe.segment.as_ref().unwrap().is_complete_split
}

#[test]
fn frames_wrap() {
    assert_eq!(add(FRAME_MASK, 1), 0);
    assert_eq!(frames_until(1, 0x3fff), 2);
    assert_eq!(frames_until(0x3fff, 1), -2);
    assert_eq!(frames_until(5, 5), 0);
}

#[test]
fn intervals_are_of_the_bus() {
    let of = |speed, split, interval| pipe(EndpointType::Interrupt, speed, split, interval).interval;
    assert_eq!(of(Speed::High, None, 1), 1);
    assert_eq!(of(Speed::High, None, 4), 8);
    assert_eq!(of(Speed::High, None, 16), MAX_INTERVAL);
    assert_eq!(of(Speed::Full, None, 10), 10);
    assert_eq!(of(Speed::Low, SPLIT, 10), 80);
}

#[test]
fn an_interrupt_endpoint_is_asked_once_an_interval() {
    let mut pipe = pipe(EndpointType::Interrupt, Speed::High, None, 4);
    pipe.next_frame = 0x3ffc;
    submit(&mut pipe, 8, 0x3ffc);
    start(&mut pipe, 0x3ffc, 0x3ffd);
    segment::halted(&mut pipe, status(|w| w.set_nak(true)), left(1, 8), 0x3ffd);
    assert_eq!(when(&mut pipe, 0x3ffd), Step::Later);
    assert_eq!(when(&mut pipe, 3), Step::Later);
    start(&mut pipe, 4, 5);
    segment::halted(&mut pipe, status(|w| w.set_complete(true)), left(0, 5), 5);
    assert_eq!(result(&pipe), Some(Ok(3)));

    submit(&mut pipe, 8, 6);
    assert_eq!(when(&mut pipe, 6), Step::Later);
    start(&mut pipe, 12, 13);
}

#[test]
fn a_bulk_segment_goes_on_after_an_error() {
    let mut pipe = pipe(EndpointType::Bulk, Speed::High, None, 0);
    submit(&mut pipe, 32, 0);
    let segment = pipe.segment.as_mut().unwrap();
    segment.program(8, 1023);
    assert_eq!((segment.packets, segment.programmed), (4, 32));
    let error = status(|w| w.set_transaction_error(true));
    segment::halted(&mut pipe, error, left(2, 16), 0);
    let segment = pipe.segment.as_mut().unwrap();
    assert_eq!((segment.moved, segment.errors), (16, 0));
    segment.program(8, 1023);
    for _ in 0..2 {
        segment::halted(&mut pipe, error, left(2, 16), 0);
        assert_eq!(result(&pipe), None);
    }
    segment::halted(&mut pipe, error, left(2, 16), 0);
    assert_eq!(result(&pipe), Some(Err(Error::Bus)));
}

#[test]
fn a_bulk_segment_takes_as_many_programs_as_it_needs() {
    let mut pipe = pipe(EndpointType::Bulk, Speed::High, None, 0);
    submit(&mut pipe, 40, 0);
    let complete = status(|w| w.set_complete(true));
    pipe.segment.as_mut().unwrap().program(8, 3);
    segment::halted(&mut pipe, complete, left(0, 0), 0);
    assert_eq!(result(&pipe), None);
    let segment = pipe.segment.as_mut().unwrap();
    segment.program(8, 3);
    assert_eq!((segment.moved, segment.packets, segment.programmed), (24, 2, 16));
    segment::halted(&mut pipe, complete, left(1, 11), 0);
    assert_eq!(result(&pipe), Some(Ok(29)));
}

#[test]
fn a_cancelled_segment_ends_with_its_channel() {
    let mut pipe = pipe(EndpointType::Bulk, Speed::High, None, 0);
    submit(&mut pipe, 8, 0);
    start(&mut pipe, 0, 0);
    pipe.segment.as_mut().unwrap().is_cancelled = true;
    segment::halted(&mut pipe, status(|_| ()), left(1, 8), 0);
    assert_eq!(result(&pipe), Some(Err(Error::Closed)));
}

#[test]
fn a_bulk_split_asks_the_hub_until_it_has_the_result() {
    let mut pipe = pipe(EndpointType::Bulk, Speed::Full, SPLIT, 0);
    submit(&mut pipe, 16, 100);
    start(&mut pipe, 100, 100);
    segment::split_halted(&mut pipe, status(|w| w.set_ack(true)), left(1, 8), 100);
    assert!(is_complete_split(&pipe));
    assert_eq!(when(&mut pipe, 100), Step::Later);
    start(&mut pipe, 101, 101);
    segment::split_halted(&mut pipe, status(|w| w.set_nyet(true)), left(1, 8), 101);
    assert!(is_complete_split(&pipe));
    start(&mut pipe, 102, 102);
    segment::split_halted(&mut pipe, status(|w| w.set_complete(true)), left(0, 0), 102);
    assert!(!is_complete_split(&pipe) && pipe.is_data1);
    assert_eq!(result(&pipe), None);

    start(&mut pipe, 102, 102);
    segment::split_halted(&mut pipe, status(|w| w.set_ack(true)), left(1, 8), 102);
    start(&mut pipe, 103, 103);
    segment::split_halted(&mut pipe, status(|w| w.set_complete(true)), left(0, 6), 103);
    assert!(!pipe.is_data1);
    assert_eq!(result(&pipe), Some(Ok(10)));
}

#[test]
fn a_bulk_split_that_is_refused_pauses() {
    let mut pipe = pipe(EndpointType::Bulk, Speed::Full, SPLIT, 0);
    submit(&mut pipe, 8, 0);
    let mut now = 0;
    for pause in [1, 1, NAK_PAUSE] {
        start(&mut pipe, now, now);
        segment::split_halted(&mut pipe, status(|w| w.set_ack(true)), left(1, 8), now);
        start(&mut pipe, now + 1, now + 1);
        segment::split_halted(&mut pipe, status(|w| w.set_nak(true)), left(1, 8), now + 1);
        assert!(!is_complete_split(&pipe));
        assert_eq!(when(&mut pipe, now + pause), Step::Later);
        now += 1 + pause;
    }
    start(&mut pipe, now, now);
}

#[test]
fn an_interrupt_split_stays_in_its_frame() {
    let mut pipe = pipe(EndpointType::Interrupt, Speed::Low, SPLIT, 1);
    submit(&mut pipe, 8, 3);
    let first = pipe.next_frame;
    assert!((8..12).contains(&first));
    assert_eq!(when(&mut pipe, first - 2), Step::Later);
    start(&mut pipe, first - 1, first);
    segment::split_halted(&mut pipe, status(|w| w.set_ack(true)), left(1, 8), first);
    assert_eq!(when(&mut pipe, first), Step::Later);
    for frame in first + 2..=first + 4 {
        start(&mut pipe, frame - 1, frame);
        segment::split_halted(&mut pipe, status(|w| w.set_nyet(true)), left(1, 8), frame);
    }
    assert!(!is_complete_split(&pipe));
    assert_eq!(when(&mut pipe, first + 4), Step::Later);
    start(&mut pipe, first + 7, first + 8);
}

#[test]
fn a_late_interrupt_split_waits_for_its_next_frame() {
    let mut pipe = pipe(EndpointType::Interrupt, Speed::Full, SPLIT, 1);
    submit(&mut pipe, 8, 0);
    let first = pipe.next_frame;
    assert_eq!(when(&mut pipe, first + 1), Step::Later);
    start(&mut pipe, first + 7, first + 8);
    segment::split_halted(&mut pipe, status(|w| w.set_ack(true)), left(1, 8), first + 8);
    assert_eq!(when(&mut pipe, first + 12), Step::Later);
    assert!(!is_complete_split(&pipe));
}

#[test]
fn a_cancelled_split_waits_for_the_hub() {
    let mut pipe = pipe(EndpointType::Bulk, Speed::Full, SPLIT, 0);
    submit(&mut pipe, 8, 0);
    start(&mut pipe, 0, 0);
    pipe.segment.as_mut().unwrap().is_cancelled = true;
    segment::split_halted(&mut pipe, status(|w| w.set_ack(true)), left(1, 8), 0);
    assert_eq!(result(&pipe), None);
    start(&mut pipe, 1, 1);
    segment::split_halted(&mut pipe, status(|w| w.set_nak(true)), left(1, 8), 1);
    assert_eq!(result(&pipe), Some(Err(Error::Closed)));
}
