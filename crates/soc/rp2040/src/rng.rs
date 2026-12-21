/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Random numbers from the ring oscillator, the source of devkit::random, as
 * pico-sdk's pico_rand takes them.
 */

use devkit::time::{Duration, Instant, spin};

use crate::regs::ROSC;

/// Samples closer together are correlated (pico-sdk's PICO_RAND_MIN_ROSC_BIT_SAMPLE_TIME_US).
const SAMPLE_INTERVAL: Duration = Duration::from_micros(10);

pub(crate) fn init() {
    devkit::random::set_source(fill);
}

fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn fill(buffer: &mut [u8]) {
    for chunk in buffer.chunks_mut(8) {
        let mut bits = 0u64;
        for _ in 0..64 {
            bits = bits << 1 | u64::from(ROSC.randombit().read().randombit());
            spin(SAMPLE_INTERVAL);
        }
        let mixed = splitmix64(bits ^ splitmix64(Instant::now().since_boot().as_micros() as u64));
        chunk.copy_from_slice(&mixed.to_le_bytes()[..chunk.len()]);
    }
}
