/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The CPU clock, from the 480 MHz PLL.
 */

use devkit_config::soc_esp32c6::CPU_CLOCK_HZ;

use crate::regs::PCR;

/// What bootloaders set up, whatever `cpu-clock-hz` is.
pub const DEFAULT_CPU_CLOCK_HZ: u32 = 160_000_000;

const PLL_HZ: u32 = 480_000_000;
const SOC_CLK_PLL: u32 = 1;

/// For bootloaders: the CPU at `DEFAULT_CPU_CLOCK_HZ`.
pub(crate) fn init_defaults() {
    set_cpu(DEFAULT_CPU_CLOCK_HZ);
}

/// Changes the CPU to `cpu-clock-hz` if it is not already.
pub(crate) fn init() {
    set_cpu(CPU_CLOCK_HZ);
}

/// Divides the PLL down to `hz`. The boot ROM has already started the PLL and
/// runs the CPU from it, both when booting from flash and in its download
/// mode; anything else is left as it is.
fn set_cpu(hz: u32) {
    if PCR.sysclk_conf().read().soc_clk_sel() != SOC_CLK_PLL {
        return;
    }
    let divider = PLL_HZ / hz;
    let (div_num, force_120m) = (divider / 3 - 1, divider == 4);
    let conf = PCR.cpu_freq_conf().read();
    if conf.cpu_hs_div_num() == div_num && conf.cpu_hs_120m_force() == force_120m {
        return;
    }
    PCR.cpu_freq_conf().modify(|w| {
        w.set_cpu_hs_div_num(div_num);
        w.set_cpu_hs_120m_force(force_120m);
    });
}
