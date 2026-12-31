/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::pin::pin;
use std::vec::Vec;

use super::*;

const FORMAT: Format = Format { rate: 48_000, bits: 16, channels: 1 };

fn ring(blocks: usize) -> Ring {
    Ring::new(&FORMAT, 4, blocks).unwrap()
}

fn memory(ring: &Ring) -> Vec<u8> {
    unsafe { slice::from_raw_parts(ring.address() as *const u8, ring.blocks() * ring.block_bytes()) }.to_vec()
}

fn write(ring: &Ring, data: &[u8]) -> Poll<usize> {
    ring.poll_write(&mut Context::from_waker(Waker::noop()), data)
}

fn is_drained(ring: &Ring) -> bool {
    pin!(ring.drain()).poll(&mut Context::from_waker(Waker::noop())).is_ready()
}

#[test]
fn the_first_write_goes_to_the_last_block() {
    let ring = ring(4);
    assert_eq!(write(&ring, &[1; 6]), Poll::Ready(6));
    assert_eq!(write(&ring, &[2; 6]), Poll::Ready(2));
    assert_eq!(write(&ring, &[2; 4]), Poll::Pending);
    assert_eq!(memory(&ring)[..24], [0; 24]);
    assert_eq!(memory(&ring)[24..], [1, 1, 1, 1, 1, 1, 2, 2]);
}

#[test]
fn blocks_that_were_played_are_silent_and_free() {
    let ring = ring(4);
    assert_eq!(write(&ring, &[1; 8]), Poll::Ready(8));
    ring.played(0);
    ring.played(1);
    assert_eq!(write(&ring, &[2; 40]), Poll::Ready(16));
    assert_eq!(write(&ring, &[2; 2]), Poll::Pending);
    ring.played(2);
    ring.played(3);
    assert_eq!(memory(&ring)[..16], [2; 16]);
    assert_eq!(memory(&ring)[16..], [0; 16]);
}

#[test]
fn a_write_after_it_ran_out_starts_anew() {
    let ring = ring(4);
    assert_eq!(write(&ring, &[1; 8]), Poll::Ready(8));
    for block in [0, 1, 2, 3, 0, 1] {
        ring.played(block);
    }
    // Block 2 is played now, so block 1 is the last one.
    assert_eq!(write(&ring, &[2; 40]), Poll::Ready(8));
    assert_eq!(memory(&ring)[8..16], [2; 8]);
    assert_eq!(memory(&ring).iter().filter(|&&byte| byte != 0).count(), 8);
}

#[test]
fn blocks_that_were_not_told_of_count() {
    let ring = ring(4);
    assert_eq!(write(&ring, &[1; 8]), Poll::Ready(8));
    ring.played(2);
    ring.played(2);
    assert!(!is_drained(&ring));
    assert_eq!(write(&ring, &[2; 40]), Poll::Ready(24));
    ring.played(3);
    assert_eq!(memory(&ring)[24..], [0; 8]);
}

#[test]
fn only_whole_frames_are_taken() {
    let ring = Ring::new(&Format { rate: 48_000, bits: 24, channels: 2 }, 5, 3).unwrap();
    assert_eq!(ring.block_bytes(), 48);
    assert_eq!(write(&ring, &[1; 20]), Poll::Ready(18));
    assert_eq!(write(&ring, &[1; 100]), Poll::Ready(30));
}

#[test]
fn it_is_drained_once_the_last_block_was_played() {
    let ring = ring(3);
    assert!(is_drained(&ring));
    assert_eq!(write(&ring, &[1; 2]), Poll::Ready(2));
    for block in 0..3 {
        assert!(!is_drained(&ring));
        ring.played(block);
    }
    assert!(is_drained(&ring));
}

#[test]
fn queued_counts_the_silence_before_the_first_frame() {
    let ring = Ring::new(&Format { rate: 8000, bits: 16, channels: 1 }, 8000, 3).unwrap();
    assert_eq!(ring.queued(), 0);
    assert_eq!(write(&ring, &[1; 16_000]), Poll::Ready(16_000));
    assert!((16_001..=24_000).contains(&ring.queued()));
    ring.played(1);
    assert!((1..=8000).contains(&ring.queued()));
    ring.played(2);
    assert_eq!(ring.queued(), 0);
}
