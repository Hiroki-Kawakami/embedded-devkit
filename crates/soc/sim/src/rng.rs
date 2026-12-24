/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Random numbers of the host, the source of devkit::random.
 */

use crate::regs::RANDOM_DATA;

pub(crate) fn init() {
    devkit::random::set_source(fill);
}

fn fill(buffer: &mut [u8]) {
    for chunk in buffer.chunks_mut(4) {
        chunk.copy_from_slice(&RANDOM_DATA.read().to_le_bytes()[..chunk.len()]);
    }
}
