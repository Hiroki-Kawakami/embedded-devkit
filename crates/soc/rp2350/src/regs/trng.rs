/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them: those that the
 * random number source uses.
 */

use devkit::reg::{R, RW, Reg, W};

#[derive(Clone, Copy)]
pub struct Trng {
    address: usize,
}

impl Trng {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn rng_icr(self) -> Reg<u32, W> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn ehr_data(self, n: usize) -> Reg<u32, R> { assert!(n < 6); unsafe { Reg::new(self.address + 0x114 + n * 0x4) } }
    pub const fn rnd_source_enable(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn sample_cnt1(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x130) } }
    pub const fn trng_debug_control(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn trng_busy(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x1b8) } }
}
