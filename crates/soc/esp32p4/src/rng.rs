/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The random number generator, the source of devkit::random.
 */

use crate::regs::{LP_SYS, LPPERI};

pub(crate) fn init() {
    LPPERI.clk_en().modify(|w| w.set_ck_en_rng(true));
    devkit::random::set_source(fill);
}

fn fill(buffer: &mut [u8]) {
    for chunk in buffer.chunks_mut(4) {
        chunk.copy_from_slice(&LP_SYS.rng_data().read().0.to_le_bytes()[..chunk.len()]);
    }
}
