/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The CPU clock, from the 480 MHz PLL.
 */

use crate::config::CPU_CLOCK_HZ;
use crate::regs::PCR;

const PLL_HZ: u32 = 480_000_000;
const SOC_CLK_PLL: u32 = 1;

/// Divides the PLL down to `cpu-clock-hz`. The boot ROM has already started
/// the PLL and runs the CPU from it, both when booting from flash and in its
/// download mode; anything else is left as it is.
pub(crate) fn init() {
    if PCR.sysclk_conf().read().soc_clk_sel() != SOC_CLK_PLL {
        return;
    }
    let divider = PLL_HZ / CPU_CLOCK_HZ;
    PCR.cpu_freq_conf().modify(|w| {
        w.set_cpu_hs_div_num(divider / 3 - 1);
        w.set_cpu_hs_120m_force(divider == 4);
    });
}
