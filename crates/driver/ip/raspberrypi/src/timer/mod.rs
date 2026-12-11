/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The 64-bit microsecond timer and its four alarms. The SoC makes its tick.
 */

pub mod regs;

use devkit_core::code;

use crate::AliasBits;

/// An alarm only compares the lower 32 bits of the time.
const MAX_DISTANCE: u64 = 1 << 31;

#[derive(Clone, Copy)]
pub struct Timer {
    regs: regs::Timer,
}

impl Timer {
    /// # Safety
    /// `address` must be that of a timer.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Timer::new(address) } }
    }

    /// Microseconds, or ticks, since it was reset.
    #[inline(always)]
    pub fn now(self) -> u64 {
        // Not TIMEHR and TIMELR, which latch for all cores at once.
        let mut high = self.regs.timerawh().read();
        loop {
            let low = self.regs.timerawl().read();
            let again = self.regs.timerawh().read();
            if high == again {
                return (high as u64) << 32 | low as u64;
            }
            high = again;
        }
    }

    /// Makes alarm `n`, of 0 to 3, raise its interrupt when it fires.
    pub fn enable_alarm(self, n: usize) {
        self.regs.inte().set_bits(|w| w.0 = 1 << n);
    }

    /// Clears the interrupt of alarm `n`.
    #[code(kernel)]
    pub fn clear_alarm(self, n: usize) {
        self.regs.intr().write(|w| w.0 = 1 << n);
    }

    /// Makes alarm `n` fire at `time`, or at most 2^31 µs from now, instead
    /// of when it was set for. `None` disarms it. Returns `false` if it may
    /// have passed before the alarm was armed, which then does not fire.
    #[code(kernel)]
    pub fn set_alarm(self, n: usize, time: Option<u64>) -> bool {
        self.regs.armed().write(|w| w.0 = 1 << n);
        let Some(time) = time else { return true };
        let start = self.now();
        let distance = time.saturating_sub(start).min(MAX_DISTANCE);
        self.regs.alarm(n).write_value((start + distance) as u32);
        self.now() < start + distance
    }
}
