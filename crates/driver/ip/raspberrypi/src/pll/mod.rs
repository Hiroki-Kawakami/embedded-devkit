/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A PLL: its settings for a frequency, and starting it with them.
 */

pub mod regs;

use crate::AliasBits;

const VCO_MIN: u64 = 750_000_000;
const VCO_MAX: u64 = 1_600_000_000;
const MIN_REFERENCE: u32 = 5_000_000;

/// The dividers for an output frequency, with a reference divider of 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub feedback: u32,
    pub post_divider1: u32,
    pub post_divider2: u32,
}

impl Settings {
    /// Those for `output` from `reference`, with the fastest VCO, which has
    /// the least jitter. Panics, at build time in a const, if there are none.
    pub const fn new(reference: u32, output: u32) -> Self {
        assert!(reference >= MIN_REFERENCE, "the reference is too slow for the PLL");
        let mut feedback = 320;
        while feedback >= 16 {
            let vco = reference as u64 * feedback as u64;
            let mut post_divider1 = 7;
            while vco >= VCO_MIN && vco <= VCO_MAX && post_divider1 >= 1 {
                let mut post_divider2 = post_divider1;
                while post_divider2 >= 1 {
                    if output as u64 * (post_divider1 * post_divider2) as u64 == vco {
                        return Self { feedback, post_divider1, post_divider2 };
                    }
                    post_divider2 -= 1;
                }
                post_divider1 -= 1;
            }
            feedback -= 1;
        }
        panic!("the PLL cannot make the frequency from the reference");
    }
}

#[derive(Clone, Copy)]
pub struct Pll {
    regs: regs::Pll,
}

impl Pll {
    /// # Safety
    /// `address` must be that of a PLL.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Pll::new(address) } }
    }

    /// Starts it with `settings`, and waits until it is locked. The SoC must
    /// have reset it, and nothing may use its output meanwhile.
    pub fn start(self, settings: &Settings) {
        self.regs.cs().write(|w| w.set_refdiv(1));
        self.regs.fbdiv_int().write(|w| w.set_fbdiv_int(settings.feedback));
        self.regs.pwr().clear_bits(|w| {
            w.set_pd(true);
            w.set_vcopd(true);
        });
        while !self.regs.cs().read().lock() {}
        self.regs.prim().write(|w| {
            w.set_postdiv1(settings.post_divider1);
            w.set_postdiv2(settings.post_divider2);
        });
        self.regs.pwr().clear_bits(|w| w.set_postdivpd(true));
    }

    /// Whether it runs, locked, with `settings`.
    pub fn runs_with(self, settings: &Settings) -> bool {
        let (cs, pwr, prim) = (self.regs.cs().read(), self.regs.pwr().read(), self.regs.prim().read());
        cs.refdiv() == 1
            && cs.lock()
            && !pwr.pd()
            && !pwr.vcopd()
            && !pwr.postdivpd()
            && self.regs.fbdiv_int().read().fbdiv_int() == settings.feedback
            && prim.postdiv1() == settings.post_divider1
            && prim.postdiv2() == settings.post_divider2
    }

    /// What it puts out from `reference`, if it is locked.
    pub fn output_hz(self, reference: u32) -> Option<u32> {
        let (cs, prim) = (self.regs.cs().read(), self.regs.prim().read());
        let dividers = cs.refdiv() * prim.postdiv1() * prim.postdiv2();
        if !cs.lock() || dividers == 0 {
            return None;
        }
        Some((reference as u64 * self.regs.fbdiv_int().read().fbdiv_int() as u64 / dividers as u64) as u32)
    }
}
