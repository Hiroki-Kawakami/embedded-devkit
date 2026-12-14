/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The CPU clock, from the 480 MHz PLL.
 */

use devkit::code;
use devkit_config::soc::CPU_CLOCK_HZ;

use crate::regs::{LP_AON, PCR, PMU};
use crate::rom;

/// What bootloaders set up, whatever `cpu-clock-hz` is.
pub const DEFAULT_CPU_CLOCK_HZ: u32 = 160_000_000;
pub const XTAL_HZ: u32 = 40_000_000;

const PLL_HZ: u32 = 480_000_000;
const XTAL_STORE: usize = 4;
const ROM_LOG_DISABLED: u32 = 1 << 0 | 1 << 16;
const SOC_CLK_PLL: u32 = 1;

/// For bootloaders: the CPU at `DEFAULT_CPU_CLOCK_HZ`.
pub(crate) fn init_defaults() {
    set_cpu(DEFAULT_CPU_CLOCK_HZ);
}

/// Runs the CPU from the PLL at `cpu-clock-hz`.
pub(crate) fn init() {
    unsafe { calibrate_pll() };
    set_cpu(CPU_CLOCK_HZ);
    unsafe { rom::ets_update_cpu_frequency(CPU_CLOCK_HZ / 1_000_000) };
    store_xtal_frequency();
}

const PCR_SYSCLK_CONF: usize = 0x6009_6110;
const PCR_CPU_FREQ_CONF: usize = 0x6009_6118;
const PCR_AHB_FREQ_CONF: usize = 0x6009_611c;
const PMU_IMM_HP_CK_POWER: usize = 0x600b_00cc;
const MODEM_LPCON_I2C_MST_CLK_CONF: usize = 0x600a_f010;
const MODEM_LPCON_CLK_CONF: usize = 0x600a_f018;
const I2C_ANA_MST_I2C0_CTRL: usize = 0x600a_f800;
const I2C_ANA_MST_ANA_CONF0: usize = 0x600a_f818;
const I2C_ANA_MST_ANA_CONF1: usize = 0x600a_f81c;
const I2C_ANA_MST_ANA_CONF2: usize = 0x600a_f820;

const SOC_CLK_SEL: u32 = 3 << 16;
const LS_DIV_NUM: u32 = 0xff;
const TIE_LOW_GLOBAL_BBPLL_ICG: u32 = 1 << 0;
const TIE_LOW_XPD_BBPLL_I2C: u32 = 1 << 4;
const TIE_LOW_XPD_BBPLL: u32 = 1 << 5;
const TIE_HIGH_GLOBAL_BBPLL_ICG: u32 = 1 << 25;
const TIE_HIGH_XPD_BB_I2C: u32 = 1 << 28;
const TIE_HIGH_XPD_BBPLL_I2C: u32 = 1 << 29;
const TIE_HIGH_XPD_BBPLL: u32 = 1 << 30;
const CLK_I2C_MST_SEL_160M: u32 = 1 << 0;
const CLK_I2C_MST_EN: u32 = 1 << 2;
const BBPLL_STOP_FORCE_HIGH: u32 = 1 << 2;
const BBPLL_STOP_FORCE_LOW: u32 = 1 << 3;
const BBPLL_CAL_DONE: u32 = 1 << 24;
const I2C_BUSY: u32 = 1 << 25;
const I2C_WRITE: u32 = 1 << 24;
const RD_MASK_ALL: u32 = 0xff_ffff;

/// A block on the analog I2C bus: its address, its bit in the master
/// selection, and its bit in the read mask.
pub(crate) struct AnalogBlock(u32, u32, u32);

const BBPLL: AnalogBlock = AnalogBlock(0x66, 9, 7);
pub(crate) const ULP_CAL: AnalogBlock = AnalogBlock(0x61, 10, 8);
pub(crate) const DIG_REG: AnalogBlock = AnalogBlock(0x6d, 12, 10);
/// Of the PLL's registers on the analog I2C bus: the reference divider with
/// the charge pump current, the divider, the resistors (masked), the currents,
/// and the VCO's bias (masked), for a crystal of 40 MHz.
const BBPLL_REF_DIV: (u32, u32) = (2, 5 << 4);
const BBPLL_DIV: (u32, u32) = (3, 8);
const BBPLL_DR: (u32, u32, u32) = (5, 0x77, 0);
const BBPLL_DCUR: (u32, u32) = (6, 1 << 6 | 3 << 4 | 3);
const BBPLL_VCO_DBIAS: (u32, u32, u32) = (9, 0x03, 2);
pub(crate) const WHOLE: u32 = 0xff;

const MODEM_SYSCON_CLK_CONF_POWER_ST: usize = 0x600a_980c;
const MODEM_LPCON_CLK_CONF_POWER_ST: usize = 0x600a_f020;
/// In the maps of the power modes that a clock domain of the modem runs in.
const ICG_ACTIVE: u32 = 1 << 2;
const ICG_MODEM_CODE_ACTIVE: u32 = 2;
const MODEM_APB_ST_MAP: u32 = 28;
const I2C_MST_ST_MAP: u32 = 24;
const LP_APB_ST_MAP: u32 = 28;

/// Keeps the clock domains of the modem that the analog I2C bus needs
/// running while the chip is active: the PMU gates them otherwise, and writes
/// to the bus's master have no effect.
pub(crate) fn ungate_analog_i2c() {
    PMU.hp_active_icg_modem().modify(|w| w.set_hp_active_dig_icg_modem_code(ICG_MODEM_CODE_ACTIVE));
    write(MODEM_SYSCON_CLK_CONF_POWER_ST, read(MODEM_SYSCON_CLK_CONF_POWER_ST) | ICG_ACTIVE << MODEM_APB_ST_MAP);
    write(
        MODEM_LPCON_CLK_CONF_POWER_ST,
        read(MODEM_LPCON_CLK_CONF_POWER_ST) | ICG_ACTIVE << I2C_MST_ST_MAP | ICG_ACTIVE << LP_APB_ST_MAP,
    );
    PMU.imm_modem_icg().write(|w| w.set_update_dig_icg_modem_en(true));
    PMU.imm_sleep_sysclk().write(|w| w.set_update_dig_icg_switch(true));
}

#[inline(always)]
fn read(address: usize) -> u32 {
    unsafe { core::ptr::read_volatile(address as *const u32) }
}

#[inline(always)]
fn write(address: usize, value: u32) {
    unsafe { core::ptr::write_volatile(address as *mut u32, value) }
}

/// Writes the bits of `mask` of a register of `block`, through the master of
/// the analog I2C bus that does not drive it already. `value` is already in
/// place.
#[inline(always)]
fn i2c_write(block: &AnalogBlock, register: u32, mask: u32, value: u32) {
    let ctrl = I2C_ANA_MST_I2C0_CTRL + if read(I2C_ANA_MST_ANA_CONF2) & 1 << block.1 != 0 { 0 } else { 4 };
    write(I2C_ANA_MST_ANA_CONF1, RD_MASK_ALL & !(1 << block.2));
    while read(ctrl) & I2C_BUSY != 0 {}
    let mut data = value;
    if mask != WHOLE {
        write(ctrl, block.0 | register << 8);
        while read(ctrl) & I2C_BUSY != 0 {}
        data = (read(ctrl) >> 16 & WHOLE & !mask) | (value & mask);
    }
    write(ctrl, block.0 | register << 8 | I2C_WRITE | (data & WHOLE) << 16);
    while read(ctrl) & I2C_BUSY != 0 {}
}

/// Writes the bits of `mask` of registers on the analog I2C bus, with its
/// master's clock on meanwhile.
pub(crate) fn analog_i2c(writes: &[(&AnalogBlock, u32, u32, u32)]) {
    let clock = read(MODEM_LPCON_CLK_CONF);
    write(MODEM_LPCON_I2C_MST_CLK_CONF, CLK_I2C_MST_SEL_160M);
    write(MODEM_LPCON_CLK_CONF, clock | CLK_I2C_MST_EN);
    for &(block, register, mask, value) in writes {
        i2c_write(block, register, mask, value);
    }
    write(MODEM_LPCON_CLK_CONF, clock);
}

/// Starts the PLL from the crystal, calibrates it and runs the CPU from it, as
/// ESP-IDF does. After a power-on reset the boot ROM leaves the CPU on the
/// crystal; when it does run it from the PLL, its calibration is off enough for
/// the radio's front end, which the PLL clocks, to receive nothing. In RAM, as
/// the flash's clock stops meanwhile; the USB Serial/JTAG drops off the bus for
/// a moment.
///
/// # Safety
/// With interrupts off.
#[code(ram)]
unsafe fn calibrate_pll() {
    write(PCR_AHB_FREQ_CONF, read(PCR_AHB_FREQ_CONF) & !LS_DIV_NUM);
    write(PCR_CPU_FREQ_CONF, read(PCR_CPU_FREQ_CONF) & !LS_DIV_NUM);
    write(PCR_SYSCLK_CONF, read(PCR_SYSCLK_CONF) & !SOC_CLK_SEL);

    write(PMU_IMM_HP_CK_POWER, TIE_LOW_GLOBAL_BBPLL_ICG);
    write(PMU_IMM_HP_CK_POWER, TIE_LOW_XPD_BBPLL | TIE_LOW_XPD_BBPLL_I2C);
    write(PMU_IMM_HP_CK_POWER, TIE_HIGH_XPD_BB_I2C | TIE_HIGH_XPD_BBPLL | TIE_HIGH_XPD_BBPLL_I2C);
    write(PMU_IMM_HP_CK_POWER, TIE_HIGH_GLOBAL_BBPLL_ICG);

    let clock = read(MODEM_LPCON_CLK_CONF);
    write(MODEM_LPCON_I2C_MST_CLK_CONF, CLK_I2C_MST_SEL_160M);
    write(MODEM_LPCON_CLK_CONF, clock | CLK_I2C_MST_EN);
    write(I2C_ANA_MST_ANA_CONF0, read(I2C_ANA_MST_ANA_CONF0) & !BBPLL_STOP_FORCE_HIGH | BBPLL_STOP_FORCE_LOW);
    i2c_write(&BBPLL, BBPLL_REF_DIV.0, WHOLE, BBPLL_REF_DIV.1);
    i2c_write(&BBPLL, BBPLL_DIV.0, WHOLE, BBPLL_DIV.1);
    i2c_write(&BBPLL, BBPLL_DR.0, BBPLL_DR.1, BBPLL_DR.2);
    i2c_write(&BBPLL, BBPLL_DCUR.0, WHOLE, BBPLL_DCUR.1);
    i2c_write(&BBPLL, BBPLL_VCO_DBIAS.0, BBPLL_VCO_DBIAS.1, BBPLL_VCO_DBIAS.2);
    while read(I2C_ANA_MST_ANA_CONF0) & BBPLL_CAL_DONE == 0 {}
    for _ in 0..XTAL_HZ / 1_000_000 * 10 {
        core::hint::spin_loop();
    }
    write(I2C_ANA_MST_ANA_CONF0, read(I2C_ANA_MST_ANA_CONF0) & !BBPLL_STOP_FORCE_LOW | BBPLL_STOP_FORCE_HIGH);
    write(MODEM_LPCON_CLK_CONF, clock);

    write(PCR_SYSCLK_CONF, read(PCR_SYSCLK_CONF) & !SOC_CLK_SEL | SOC_CLK_PLL << 16);
}

/// Where the boot ROM's functions, among them the radio's, look up the
/// crystal's frequency, in MHz in both halves; bit 0 of each half, if set,
/// keeps the ROM from logging.
fn store_xtal_frequency() {
    let quiet = LP_AON.store(XTAL_STORE).read().store() & ROM_LOG_DISABLED == ROM_LOG_DISABLED;
    let mhz = (XTAL_HZ / 1_000_000) | quiet as u32;
    LP_AON.store(XTAL_STORE).write(|w| w.set_store(mhz | mhz << 16));
}

/// Divides the PLL down to `hz`, if the CPU runs from it.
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
