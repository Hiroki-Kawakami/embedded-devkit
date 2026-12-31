/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::vec::Vec;

use super::*;

/// Of blocks of 4 frames, of 8 bytes each.
fn receiving(blocks: usize) -> ReceiveRing {
    ReceiveRing::new(&Format { rate: 8000, bits: 16, channels: 4 }, 4, blocks).unwrap()
}

fn receive(ring: &ReceiveRing, block: usize, value: u8) {
    let target = ring.address() + block * ring.block_bytes();
    unsafe { (target as *mut u8).write_bytes(value, ring.block_bytes()) };
    ring.filled(block);
}

fn read(ring: &ReceiveRing, most: usize) -> Poll<Vec<u8>> {
    let mut out = Vec::new();
    let mut cx = Context::from_waker(Waker::noop());
    let taken = ring.poll_read(&mut cx, |data| {
        out = data[..most.min(data.len())].to_vec();
        out.len()
    });
    taken.map(|taken| {
        assert_eq!(taken, out.len());
        out
    })
}

#[test]
fn what_was_received_is_read_once() {
    let ring = receiving(4);
    assert_eq!(read(&ring, 100), Poll::Pending);
    receive(&ring, 0, 1);
    receive(&ring, 1, 2);
    assert_eq!(read(&ring, 40), Poll::Ready([[1; 32].as_slice(), &[2; 8]].concat()));
    assert_eq!(read(&ring, 100), Poll::Ready([2; 24].to_vec()));
    assert_eq!(read(&ring, 100), Poll::Pending);
    receive(&ring, 2, 3);
    receive(&ring, 3, 4);
    receive(&ring, 0, 5);
    assert_eq!(read(&ring, 100), Poll::Ready([[3; 32], [4; 32]].concat()));
    assert_eq!(read(&ring, 100), Poll::Ready([5; 32].to_vec()));
    assert_eq!(ring.lost(), 0);
}

#[test]
fn the_oldest_frames_are_lost_first() {
    let ring = receiving(4);
    for (block, value) in [(0, 1), (1, 2), (2, 3), (3, 4), (0, 5)] {
        receive(&ring, block, value);
    }
    // Block 1 is being filled.
    assert_eq!(ring.lost(), 8);
    assert_eq!(read(&ring, 100), Poll::Ready([[3; 32], [4; 32]].concat()));
    assert_eq!(ring.lost(), 8);
}

#[test]
fn frames_that_are_overwritten_during_a_read_are_not_taken() {
    let ring = receiving(3);
    receive(&ring, 0, 1);
    let mut calls = 0;
    let taken = ring.poll_read(&mut Context::from_waker(Waker::noop()), |data| {
        calls += 1;
        if calls == 1 {
            for (block, value) in [(1, 2), (2, 3), (0, 4)] {
                receive(&ring, block, value);
            }
        } else {
            assert_eq!(data[0], 3);
        }
        8
    });
    assert_eq!((taken, calls, ring.lost()), (Poll::Ready(8), 2, 8));
}

#[test]
fn rounds_that_were_missed_count_as_lost() {
    let ring = receiving(4);
    let start = Instant::now();
    let after = |micros| start + core::time::Duration::from_micros(micros);
    // A block lasts 500 us.
    ring.filled_at(0, after(500));
    ring.filled_at(1, after(1000));
    ring.filled_at(2, after(5500));
    // 11 were filled, of which the last 3 are there.
    assert_eq!(ring.lost(), 32);
    ring.filled_at(3, after(6900));
    assert_eq!(ring.lost(), 36);
}

#[test]
fn what_is_skipped_is_not_lost() {
    let ring = receiving(4);
    receive(&ring, 0, 1);
    ring.skip();
    assert_eq!(read(&ring, 100), Poll::Pending);
    receive(&ring, 1, 2);
    assert_eq!(read(&ring, 100), Poll::Ready([2; 32].to_vec()));
    assert_eq!(ring.lost(), 0);
}
