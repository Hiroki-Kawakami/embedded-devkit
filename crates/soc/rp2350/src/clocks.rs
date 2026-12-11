/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Clocks (RP2350 datasheet, chapter 8): clk_ref from the crystal, clk_sys
 * from PLL_SYS and clk_peri from clk_sys.
 */

use crate::config::{SYS_CLOCK_HZ, XOSC_HZ};
use crate::regs::{CLOCKS, PLL_SYS, XOSC};
use crate::{AtomicBits, resets, uart};

/// Once `soc::init` has returned.
pub const PERI_CLOCK_HZ: u32 = SYS_CLOCK_HZ;
/// What bootloaders set up, whatever `sys-clock-hz` is.
pub const DEFAULT_SYS_CLOCK_HZ: u32 = 150_000_000;

const XOSC_FREQ_RANGE_1_15MHZ: u32 = 0xaa0;
const XOSC_ENABLE: u32 = 0xfab;
/// About 1 ms, in units of 256 cycles.
const XOSC_STARTUP_DELAY: u32 = (XOSC_HZ / 1000).div_ceil(256);

const CLK_REF_SRC_XOSC: u32 = 2;
const CLK_SYS_SRC_CLK_REF: u32 = 0;
const CLK_SYS_SRC_AUX: u32 = 1;
const CLK_SYS_AUXSRC_PLL_SYS: u32 = 0;
const CLK_PERI_AUXSRC_CLK_SYS: u32 = 0;

struct Pll {
    feedback: u32,
    post_divider1: u32,
    post_divider2: u32,
}

const PLL: Pll = pll(XOSC_HZ, SYS_CLOCK_HZ);
const DEFAULT_PLL: Pll = pll(XOSC_HZ, DEFAULT_SYS_CLOCK_HZ);

/// The settings with the fastest VCO, which has the least jitter.
const fn pll(reference: u32, output: u32) -> Pll {
    assert!(reference >= 5_000_000, "xosc-hz is too low for the PLL");
    let mut feedback = 320;
    while feedback >= 16 {
        let vco = reference as u64 * feedback as u64;
        let mut post_divider1 = 7;
        while vco >= 750_000_000 && vco <= 1_600_000_000 && post_divider1 >= 1 {
            let mut post_divider2 = post_divider1;
            while post_divider2 >= 1 {
                if output as u64 * (post_divider1 * post_divider2) as u64 == vco {
                    return Pll { feedback, post_divider1, post_divider2 };
                }
                post_divider2 -= 1;
            }
            post_divider1 -= 1;
        }
        feedback -= 1;
    }
    panic!("the PLL cannot make sys-clock-hz from xosc-hz");
}

/// For bootloaders: clk_sys at `DEFAULT_SYS_CLOCK_HZ`.
pub(crate) fn init_defaults() {
    set_up(&DEFAULT_PLL);
}

/// Changes clk_sys to `sys-clock-hz` if it is not already. UARTs that are on
/// keep their baud rate.
pub(crate) fn init() {
    if is_set_up(&PLL) {
        return;
    }
    let before = peri_hz();
    uart::flush_enabled();
    set_up(&PLL);
    if let Some(before) = before {
        uart::rescale_enabled(before, PERI_CLOCK_HZ);
    }
}

fn is_set_up(pll: &Pll) -> bool {
    let cs = PLL_SYS.cs().read();
    let pwr = PLL_SYS.pwr().read();
    let prim = PLL_SYS.prim().read();
    XOSC.status().read().stable()
        && CLOCKS.clk_ref_selected().read().clk_ref_selected()== 1 << CLK_REF_SRC_XOSC
        && CLOCKS.clk_ref_div().read().int() == 1
        && runs_from_pll()
        && cs.refdiv() == 1
        && cs.lock()
        && !pwr.pd()
        && !pwr.vcopd()
        && !pwr.postdivpd()
        && PLL_SYS.fbdiv_int().read().fbdiv_int() == pll.feedback
        && prim.postdiv1() == pll.post_divider1
        && prim.postdiv2() == pll.post_divider2
        && CLOCKS.clk_sys_div().read().int() == 1
        && CLOCKS.clk_sys_div().read().frac() == 0
        && peri_from_sys()
}

fn runs_from_pll() -> bool {
    CLOCKS.clk_sys_selected().read().clk_sys_selected()== 1 << CLK_SYS_SRC_AUX
        && CLOCKS.clk_sys_ctrl().read().auxsrc() == CLK_SYS_AUXSRC_PLL_SYS
}

fn peri_from_sys() -> bool {
    let peri = CLOCKS.clk_peri_ctrl().read();
    peri.enable() && peri.auxsrc() == CLK_PERI_AUXSRC_CLK_SYS && CLOCKS.clk_peri_div().read().int() == 1
}

/// What clk_peri runs at, if it is from the PLL through clk_sys.
pub(crate) fn peri_hz() -> Option<u32> {
    let div = CLOCKS.clk_sys_div().read();
    if !peri_from_sys() || !runs_from_pll() || div.frac() != 0 {
        return None;
    }
    let (cs, prim) = (PLL_SYS.cs().read(), PLL_SYS.prim().read());
    let dividers = cs.refdiv() * prim.postdiv1() * prim.postdiv2() * div.int();
    if !cs.lock() || dividers == 0 {
        return None;
    }
    Some((XOSC_HZ as u64 * PLL_SYS.fbdiv_int().read().fbdiv_int() as u64 / dividers as u64) as u32)
}

fn set_up(pll: &Pll) {
    XOSC.startup().write(|w| w.set_delay(XOSC_STARTUP_DELAY));
    XOSC.ctrl().write(|w| {
        w.set_freq_range(XOSC_FREQ_RANGE_1_15MHZ);
        w.set_enable(XOSC_ENABLE);
    });
    while !XOSC.status().read().stable() {}

    // clk_sys may be on the PLL, which is about to be reset. The SELECTED
    // registers have the bit of the source in use set.
    CLOCKS.clk_sys_ctrl().clear_bits(|w| w.set_src(true));
    while CLOCKS.clk_sys_selected().read().clk_sys_selected()!= 1 << CLK_SYS_SRC_CLK_REF {}

    resets::cycle(|w| w.set_pll_sys(true));
    PLL_SYS.cs().write(|w| w.set_refdiv(1));
    PLL_SYS.fbdiv_int().write(|w| w.set_fbdiv_int(pll.feedback));
    PLL_SYS.pwr().clear_bits(|w| {
        w.set_pd(true);
        w.set_vcopd(true);
    });
    while !PLL_SYS.cs().read().lock() {}
    PLL_SYS.prim().write(|w| {
        w.set_postdiv1(pll.post_divider1);
        w.set_postdiv2(pll.post_divider2);
    });
    PLL_SYS.pwr().clear_bits(|w| w.set_postdivpd(true));

    CLOCKS.clk_ref_div().write(|w| w.set_int(1));
    CLOCKS.clk_ref_ctrl().modify(|w| w.set_src(CLK_REF_SRC_XOSC));
    while CLOCKS.clk_ref_selected().read().clk_ref_selected()!= 1 << CLK_REF_SRC_XOSC {}

    CLOCKS.clk_sys_div().write(|w| w.set_int(1));
    CLOCKS.clk_sys_ctrl().modify(|w| w.set_auxsrc(CLK_SYS_AUXSRC_PLL_SYS));
    CLOCKS.clk_sys_ctrl().set_bits(|w| w.set_src(true));
    while CLOCKS.clk_sys_selected().read().clk_sys_selected()!= 1 << CLK_SYS_SRC_AUX {}

    CLOCKS.clk_peri_ctrl().write(|w| w.set_auxsrc(CLK_PERI_AUXSRC_CLK_SYS));
    CLOCKS.clk_peri_div().write(|w| w.set_int(1));
    CLOCKS.clk_peri_ctrl().set_bits(|w| w.set_enable(true));
}
