/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Time from the ACLINT, which counts microseconds. The timer of each hart is
 * its alarm.
 */

use devkit::code;

use crate::cores::core;
use crate::regs::{MTIME, MTIMEH, mtimecmp, mtimecmph};

#[inline(always)]
pub(crate) fn now() -> u64 {
    loop {
        let high = MTIMEH.read();
        let low = MTIME.read();
        if MTIMEH.read() == high {
            return u64::from(high) << 32 | u64::from(low);
        }
    }
}

/// For the calling core, with interrupts off. `u64::MAX` is never.
#[code(kernel)]
pub(crate) fn set_alarm(time: u64) {
    let core = core();
    // So that it is not early in between.
    mtimecmph(core).write_value(u32::MAX);
    mtimecmp(core).write_value(time as u32);
    mtimecmph(core).write_value((time >> 32) as u32);
}
