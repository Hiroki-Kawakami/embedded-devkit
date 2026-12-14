/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The power management unit's settings for each power mode, the regulators'
 * voltages and the bandgap, as pmu_init.c and pmu_param.c of ESP-IDF v6.1 set
 * them.
 */

use crate::clocks::{self, DIG_REG, ULP_CAL, WHOLE};
use crate::regs::EFUSE;

const PMU: usize = 0x600b_0000;
const HP_MODE_STRIDE: usize = 0x34;
const HP_ACTIVE: usize = 0;
const HP_MODEM: usize = 1;
const HP_SLEEP: usize = 2;
const LP_ACTIVE: usize = 0x9c;
const LP_SLEEP: usize = 0xb4;

const HP_DIG_POWER: usize = 0x00;
const HP_ICG_FUNC: usize = 0x04;
const HP_ICG_APB: usize = 0x08;
const HP_ICG_MODEM: usize = 0x0c;
const HP_SYS_CNTL: usize = 0x10;
const HP_CK_POWER: usize = 0x14;
const HP_BIAS: usize = 0x18;
const HP_BACKUP: usize = 0x1c;
const HP_BACKUP_CLK: usize = 0x20;
const HP_SYSCLK: usize = 0x24;
const HP_REGULATOR0: usize = 0x28;
const HP_REGULATOR1: usize = 0x2c;
const HP_XTAL: usize = 0x30;

const LP_REGULATOR0: usize = 0x00;
const LP_REGULATOR1: usize = 0x04;
const LP_XTAL: usize = 0x08;
const LP_DIG_POWER: usize = 0x0c;
const LP_CK_POWER: usize = 0x10;
const LP_BIAS: usize = 0x14;

const POWER_DOMAINS: [usize; 4] = [0xf4, 0xf8, 0xfc, 0x104];
const POWER_LP_PERI: usize = 0x108;
const POWER_MEM: usize = 0x10c;
const SLP_WAKEUP_CNTL3: usize = 0x12c;

const POWER_FORCE: u32 = 0x3f;
const MEM_FORCE_NO_ISO: u32 = 0xf << 24;
const SLEEP_PROTECT: u32 = 3 << 16;
const SLEEP_PROTECT_HP_LP_SLEEP: u32 = 2 << 16;

/// Of the HP regulator: the bits the modes share, below the ones set here.
const HP_REGULATOR0_SHARED: u32 = 0xffff;
const HP_REGULATOR0_DBIAS_SEL: u32 = 1 << 14;
const HP_REGULATOR0_XPD: u32 = 1 << 18;
const LP_REGULATOR0_XPD: u32 = 1 << 22;
const REGULATOR0_DBIAS: u32 = 27;
const HP_DBIAS_DEFAULT: u32 = 25;
const LP_DBIAS_DEFAULT: u32 = 26;
const HP_SLEEP_DBIAS: u32 = 1;
const LP_SLEEP_DBIAS: u32 = 12;
/// The calibrated voltages in eFuse, from this block version on, are short of
/// what switching the CPU's clock needs by this much.
const DBIAS_BLOCK_VERSION: u32 = 3;
const DBIAS_MARGIN: u32 = 2;
const DBIAS_MAX: u32 = 31;

const XPD_BB_I2C: u32 = 1 << 28;
const XPD_BBPLL_I2C: u32 = 1 << 29;
const XPD_BBPLL: u32 = 1 << 30;
const I2C_ISO_EN: u32 = 1 << 26;
const I2C_RETENTION: u32 = 1 << 27;
const XPD_XTAL: u32 = 1 << 31;
const VDD_SPI_PD_EN: u32 = 1 << 21;
const WIFI_PD_EN: u32 = 1 << 27;
const CPU_PD_EN: u32 = 1 << 29;
const XPD_BIAS: u32 = 1 << 25;
const PD_CUR: u32 = 1 << 30;
const BIAS_SLEEP: u32 = 1 << 31;
const ICG_MODEM_CODE: u32 = 30;
const ICG_SARADC_FUNC: u32 = 1 << 20;
const ICG_SARADC_APB: u32 = 1 << 9;
const UART_WAKEUP_EN: u32 = 1 << 24;
const DIG_PAD_SLP_SEL: u32 = 1 << 27;
const DIG_PAUSE_WDT: u32 = 1 << 28;
const DIG_CPU_STALL: u32 = 1 << 29;
const ICG_SYSCLK_EN: u32 = 1 << 27;
const SYSCLK_SLP_SEL: u32 = 1 << 28;
const ICG_SLP_SEL: u32 = 1 << 29;
const SYSCLK_PLL: u32 = 1 << 30;
const LP_XPD_XTAL32K: u32 = 1 << 28;
const LP_XPD_RC32K: u32 = 1 << 29;
const LP_XPD_FOSC: u32 = 1 << 30;
/// The register retention's settings, unused while the chip does not sleep.
const ACTIVE_BACKUP: u32 = 0x0101_00a0;
const MODEM_BACKUP: u32 = 0x0010_0010;
const SLEEP_BACKUP: u32 = 0x1280_0200;

const ENIF_RTC_DREG: (u32, u32, u32) = (5, 1 << 7, 1 << 7);
const ENIF_DIG_DREG: (u32, u32, u32) = (7, 1 << 7, 1 << 7);
const XPD_RTC_DIG_REG: (u32, u32, u32) = (13, 1 << 2 | 1 << 3, 0);
const ULP_IR_FORCE_CODE: (u32, u32, u32) = (5, 1 << 6, 1 << 6);
const ULP_EXT_CODE: u32 = 6;

#[inline(always)]
fn read(offset: usize) -> u32 {
    unsafe { core::ptr::read_volatile((PMU + offset) as *const u32) }
}

#[inline(always)]
fn write(offset: usize, value: u32) {
    unsafe { core::ptr::write_volatile((PMU + offset) as *mut u32, value) }
}

fn hp(mode: usize, register: usize) -> usize {
    mode * HP_MODE_STRIDE + register
}

/// From eFuse, raised by the margin, or the default where it is not burnt.
fn dbias(calibrated: u32, default: u32) -> u32 {
    let version = EFUSE.rd_mac_spi_sys_3().read();
    if version.blk_version_major() * 100 + version.blk_version_minor() < DBIAS_BLOCK_VERSION || calibrated == 0 {
        return default;
    }
    (calibrated + DBIAS_MARGIN).min(DBIAS_MAX)
}

pub(crate) fn init() {
    let calibrated = EFUSE.rd_mac_spi_sys_2().read();
    let hp_dbias = dbias(calibrated.active_hp_dbias(), HP_DBIAS_DEFAULT);
    let lp_dbias = dbias(calibrated.active_lp_dbias(), LP_DBIAS_DEFAULT);

    clocks::analog_i2c(&[
        (&DIG_REG, ENIF_RTC_DREG.0, ENIF_RTC_DREG.1, ENIF_RTC_DREG.2),
        (&DIG_REG, ENIF_DIG_DREG.0, ENIF_DIG_DREG.1, ENIF_DIG_DREG.2),
        (&DIG_REG, XPD_RTC_DIG_REG.0, XPD_RTC_DIG_REG.1, XPD_RTC_DIG_REG.2),
    ]);

    init_hp(HP_ACTIVE, HpMode {
        dig_power: 0,
        ck_power: XPD_BB_I2C | XPD_BBPLL_I2C | XPD_BBPLL,
        xtal: XPD_XTAL,
        icg_func: u32::MAX,
        icg_apb: u32::MAX,
        icg_modem_code: 2,
        sysclk: ICG_SYSCLK_EN,
        sys_cntl: 0,
        bias: XPD_BIAS,
        dbias: hp_dbias,
        backup: ACTIVE_BACKUP,
    });
    init_hp(HP_MODEM, HpMode {
        dig_power: CPU_PD_EN,
        ck_power: XPD_BB_I2C | XPD_BBPLL_I2C | XPD_BBPLL,
        xtal: XPD_XTAL,
        icg_func: ICG_SARADC_FUNC,
        icg_apb: ICG_SARADC_APB,
        icg_modem_code: 1,
        sysclk: ICG_SYSCLK_EN | SYSCLK_SLP_SEL | ICG_SLP_SEL | SYSCLK_PLL,
        sys_cntl: UART_WAKEUP_EN | DIG_PAUSE_WDT | DIG_CPU_STALL,
        bias: 0,
        dbias: hp_dbias,
        backup: MODEM_BACKUP,
    });
    init_hp(HP_SLEEP, HpMode {
        dig_power: VDD_SPI_PD_EN | WIFI_PD_EN,
        ck_power: I2C_ISO_EN | I2C_RETENTION | XPD_BB_I2C,
        xtal: 0,
        icg_func: 0,
        icg_apb: 0,
        icg_modem_code: 0,
        sysclk: SYSCLK_SLP_SEL | ICG_SLP_SEL,
        sys_cntl: UART_WAKEUP_EN | DIG_PAD_SLP_SEL | DIG_PAUSE_WDT | DIG_CPU_STALL,
        bias: 0,
        dbias: HP_SLEEP_DBIAS,
        backup: SLEEP_BACKUP,
    });
    write(hp(HP_ACTIVE, HP_REGULATOR0), read(hp(HP_ACTIVE, HP_REGULATOR0)) | HP_REGULATOR0_DBIAS_SEL);
    crate::regs::PMU.imm_modem_icg().write(|w| w.set_update_dig_icg_modem_en(true));
    crate::regs::PMU.imm_sleep_sysclk().write(|w| w.set_update_dig_icg_switch(true));
    write(SLP_WAKEUP_CNTL3, read(SLP_WAKEUP_CNTL3) & !SLEEP_PROTECT | SLEEP_PROTECT_HP_LP_SLEEP);

    for (mode, ck_power, dbias) in
        [(LP_ACTIVE, LP_XPD_XTAL32K | LP_XPD_RC32K | LP_XPD_FOSC, lp_dbias), (LP_SLEEP, 0, LP_SLEEP_DBIAS)]
    {
        write(mode + LP_DIG_POWER, 0);
        write(mode + LP_CK_POWER, ck_power);
        write(mode + LP_REGULATOR0, LP_REGULATOR0_XPD | dbias << REGULATOR0_DBIAS);
        write(mode + LP_REGULATOR1, 0);
    }
    write(LP_SLEEP + LP_XTAL, 0);
    write(LP_SLEEP + LP_BIAS, PD_CUR | BIAS_SLEEP);

    for domain in POWER_DOMAINS {
        write(domain, read(domain) & !POWER_FORCE);
    }
    write(POWER_MEM, read(POWER_MEM) & !MEM_FORCE_NO_ISO);
    write(POWER_LP_PERI, read(POWER_LP_PERI) & !POWER_FORCE);

    set_bandgap_ocode();
}

struct HpMode {
    dig_power: u32,
    ck_power: u32,
    xtal: u32,
    icg_func: u32,
    icg_apb: u32,
    icg_modem_code: u32,
    sysclk: u32,
    sys_cntl: u32,
    bias: u32,
    dbias: u32,
    backup: u32,
}

fn init_hp(mode: usize, settings: HpMode) {
    write(hp(mode, HP_DIG_POWER), settings.dig_power);
    write(hp(mode, HP_CK_POWER), settings.ck_power);
    write(hp(mode, HP_XTAL), settings.xtal);
    write(hp(mode, HP_ICG_FUNC), settings.icg_func);
    write(hp(mode, HP_ICG_APB), settings.icg_apb);
    write(hp(mode, HP_ICG_MODEM), settings.icg_modem_code << ICG_MODEM_CODE);
    write(hp(mode, HP_SYSCLK), settings.sysclk);
    write(hp(mode, HP_SYS_CNTL), settings.sys_cntl);
    write(hp(mode, HP_BIAS), settings.bias);
    let shared = read(hp(mode, HP_REGULATOR0)) & HP_REGULATOR0_SHARED;
    write(hp(mode, HP_REGULATOR0), shared | HP_REGULATOR0_XPD | settings.dbias << REGULATOR0_DBIAS);
    write(hp(mode, HP_REGULATOR1), 0);
    write(hp(mode, HP_BACKUP), settings.backup);
    write(hp(mode, HP_BACKUP_CLK), u32::MAX);
}

/// The bandgap's offset code, from eFuse. A power-on reset clears it; chips
/// without it in eFuse are left to the hardware's own calibration.
fn set_bandgap_ocode() {
    let version = EFUSE.rd_mac_spi_sys_3().read();
    if version.blk_version_major() == 0 && version.blk_version_minor() == 0 {
        return;
    }
    let ocode = EFUSE.rd_sys_part1_data4().read().ocode();
    clocks::analog_i2c(&[
        (&ULP_CAL, ULP_EXT_CODE, WHOLE, ocode),
        (&ULP_CAL, ULP_IR_FORCE_CODE.0, ULP_IR_FORCE_CODE.1, ULP_IR_FORCE_CODE.2),
    ]);
}
