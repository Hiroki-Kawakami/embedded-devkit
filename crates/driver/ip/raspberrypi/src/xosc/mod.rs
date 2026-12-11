/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The crystal oscillator.
 */

pub mod regs;

const FREQ_RANGE_1_15MHZ: u32 = 0xaa0;
const ENABLE: u32 = 0xfab;

#[derive(Clone, Copy)]
pub struct Xosc {
    regs: regs::Xosc,
}

impl Xosc {
    /// # Safety
    /// `address` must be that of an XOSC.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Xosc::new(address) } }
    }

    /// Starts it for a crystal of `hz`, 1 to 15 MHz, and waits until it is
    /// stable, which takes about 1 ms.
    pub fn start(self, hz: u32) {
        // In units of 256 cycles.
        let delay = (hz / 1000).div_ceil(256);
        self.regs.startup().write(|w| w.set_delay(delay));
        self.regs.ctrl().write(|w| {
            w.set_freq_range(FREQ_RANGE_1_15MHZ);
            w.set_enable(ENABLE);
        });
        while !self.is_stable() {}
    }

    pub fn is_stable(self) -> bool {
        self.regs.status().read().stable()
    }
}
