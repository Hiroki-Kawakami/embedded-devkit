/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Random numbers from the TRNG, the source of devkit::random, as pico-sdk's
 * pico_rand takes them.
 */

use devkit::sync::critical;

use crate::regs::TRNG;
use crate::resets;

pub(crate) fn init() {
    resets::release(|r| r.set_trng(true));
    devkit::random::set_source(fill);
}

/// 192 raw samples of the ring oscillator, past the TRNG's decorrelators and
/// checks, which need a calibrated sample count to finish in a bounded time.
fn sample() -> [u32; 6] {
    TRNG.sample_cnt1().write_value(0);
    TRNG.trng_debug_control().write_value(u32::MAX);
    TRNG.rnd_source_enable().write_value(u32::MAX);
    TRNG.rng_icr().write_value(u32::MAX);
    while TRNG.trng_busy().read() != 0 {}
    core::array::from_fn(|n| TRNG.ehr_data(n).read())
}

fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn fill(buffer: &mut [u8]) {
    for chunk in buffer.chunks_mut(8) {
        let s = critical(sample);
        let word = |a: u32, b: u32| u64::from(a) | u64::from(b) << 32;
        let mixed = splitmix64(word(s[0], s[1]) ^ splitmix64(word(s[2], s[3]) ^ splitmix64(word(s[4], s[5]))));
        chunk.copy_from_slice(&mixed.to_le_bytes()[..chunk.len()]);
    }
}
