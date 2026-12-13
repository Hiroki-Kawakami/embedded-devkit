/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Clocks (RP2350 datasheet, chapter 8): clk_ref from the crystal, clk_sys
 * from PLL_SYS, clk_peri from clk_sys, and clk_usb from PLL_USB.
 */

use devkit_config::soc_rp2350::{SYS_CLOCK_HZ, XOSC_HZ};
use driver_raspberrypi::pll::{Pll, Settings};
use driver_raspberrypi::xosc::Xosc;

use crate::regs::CLOCKS;
use crate::{AliasBits, resets, uart};

/// Once `soc::init` has returned.
pub const PERI_CLOCK_HZ: u32 = SYS_CLOCK_HZ;
/// What bootloaders set up, whatever `sys-clock-hz` is.
pub const DEFAULT_SYS_CLOCK_HZ: u32 = 150_000_000;

pub const USB_CLOCK_HZ: u32 = 48_000_000;

const XOSC: Xosc = unsafe { Xosc::new(0x4004_8000) };
const PLL_SYS: Pll = unsafe { Pll::new(0x4005_0000) };
const PLL_USB: Pll = unsafe { Pll::new(0x4005_8000) };

const CLK_REF_SRC_XOSC: u32 = 2;
const CLK_SYS_SRC_CLK_REF: u32 = 0;
const CLK_SYS_SRC_AUX: u32 = 1;
const CLK_SYS_AUXSRC_PLL_SYS: u32 = 0;
const CLK_PERI_AUXSRC_CLK_SYS: u32 = 0;
const CLK_USB_AUXSRC_PLL_USB: u32 = 0;

const PLL: Settings = Settings::new(XOSC_HZ, SYS_CLOCK_HZ);
const DEFAULT_PLL: Settings = Settings::new(XOSC_HZ, DEFAULT_SYS_CLOCK_HZ);
const USB_PLL: Settings = Settings::new(XOSC_HZ, USB_CLOCK_HZ);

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

fn is_set_up(pll: &Settings) -> bool {
    XOSC.is_stable()
        && CLOCKS.clk_ref_selected().read().clk_ref_selected() == 1 << CLK_REF_SRC_XOSC
        && CLOCKS.clk_ref_div().read().int() == 1
        && runs_from_pll()
        && PLL_SYS.runs_with(pll)
        && CLOCKS.clk_sys_div().read().int() == 1
        && CLOCKS.clk_sys_div().read().frac() == 0
        && peri_from_sys()
}

fn runs_from_pll() -> bool {
    CLOCKS.clk_sys_selected().read().clk_sys_selected() == 1 << CLK_SYS_SRC_AUX
        && CLOCKS.clk_sys_ctrl().read().auxsrc() == CLK_SYS_AUXSRC_PLL_SYS
}

fn peri_from_sys() -> bool {
    let peri = CLOCKS.clk_peri_ctrl().read();
    peri.enable() && peri.auxsrc() == CLK_PERI_AUXSRC_CLK_SYS && CLOCKS.clk_peri_div().read().int() == 1
}

/// What clk_peri runs at, if it is from the PLL through clk_sys.
pub(crate) fn peri_hz() -> Option<u32> {
    let div = CLOCKS.clk_sys_div().read();
    if !peri_from_sys() || !runs_from_pll() || div.frac() != 0 || div.int() == 0 {
        return None;
    }
    Some(PLL_SYS.output_hz(XOSC_HZ)? / div.int())
}

/// clk_usb at `USB_CLOCK_HZ` from PLL_USB, unless it already is.
pub(crate) fn start_usb() {
    let ctrl = CLOCKS.clk_usb_ctrl().read();
    if PLL_USB.runs_with(&USB_PLL)
        && ctrl.enable()
        && ctrl.auxsrc() == CLK_USB_AUXSRC_PLL_USB
        && CLOCKS.clk_usb_div().read().int() == 1
    {
        return;
    }
    CLOCKS.clk_usb_ctrl().clear_bits(|w| w.set_enable(true));
    while CLOCKS.clk_usb_ctrl().read().enabled() {}
    resets::cycle(|w| w.set_pll_usb(true));
    PLL_USB.start(&USB_PLL);
    CLOCKS.clk_usb_div().write(|w| w.set_int(1));
    CLOCKS.clk_usb_ctrl().write(|w| w.set_auxsrc(CLK_USB_AUXSRC_PLL_USB));
    CLOCKS.clk_usb_ctrl().set_bits(|w| w.set_enable(true));
}

fn set_up(pll: &Settings) {
    XOSC.start(XOSC_HZ);

    // clk_sys may be on the PLL, which is about to be reset. The SELECTED
    // registers have the bit of the source in use set.
    CLOCKS.clk_sys_ctrl().clear_bits(|w| w.set_src(true));
    while CLOCKS.clk_sys_selected().read().clk_sys_selected() != 1 << CLK_SYS_SRC_CLK_REF {}

    resets::cycle(|w| w.set_pll_sys(true));
    PLL_SYS.start(pll);

    CLOCKS.clk_ref_div().write(|w| w.set_int(1));
    CLOCKS.clk_ref_ctrl().modify(|w| w.set_src(CLK_REF_SRC_XOSC));
    while CLOCKS.clk_ref_selected().read().clk_ref_selected() != 1 << CLK_REF_SRC_XOSC {}

    CLOCKS.clk_sys_div().write(|w| w.set_int(1));
    CLOCKS.clk_sys_ctrl().modify(|w| w.set_auxsrc(CLK_SYS_AUXSRC_PLL_SYS));
    CLOCKS.clk_sys_ctrl().set_bits(|w| w.set_src(true));
    while CLOCKS.clk_sys_selected().read().clk_sys_selected() != 1 << CLK_SYS_SRC_AUX {}

    CLOCKS.clk_peri_ctrl().write(|w| w.set_auxsrc(CLK_PERI_AUXSRC_CLK_SYS));
    CLOCKS.clk_peri_div().write(|w| w.set_int(1));
    CLOCKS.clk_peri_ctrl().set_bits(|w| w.set_enable(true));
}
