/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/pmu_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Pmu {
    address: usize,
}

impl Pmu {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn hp_active_dig_power(self) -> Reg<HpActiveDigPower, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn hp_active_icg_hp_func(self) -> Reg<HpActiveIcgHpFunc, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn hp_active_icg_hp_apb(self) -> Reg<HpActiveIcgHpApb, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn hp_active_icg_modem(self) -> Reg<HpActiveIcgModem, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn hp_active_hp_sys_cntl(self) -> Reg<HpActiveHpSysCntl, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn hp_active_hp_ck_power(self) -> Reg<HpActiveHpCkPower, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn hp_active_bias(self) -> Reg<HpActiveBias, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn hp_active_backup(self) -> Reg<HpActiveBackup, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn hp_active_backup_clk(self) -> Reg<HpActiveBackupClk, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn hp_active_sysclk(self) -> Reg<HpActiveSysclk, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn hp_active_hp_regulator0(self) -> Reg<HpActiveHpRegulator0, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn hp_active_hp_regulator1(self) -> Reg<HpActiveHpRegulator1, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn hp_active_xtal(self) -> Reg<HpActiveXtal, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn hp_modem_dig_power(self) -> Reg<HpModemDigPower, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn hp_modem_icg_hp_func(self) -> Reg<HpModemIcgHpFunc, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn hp_modem_icg_hp_apb(self) -> Reg<HpModemIcgHpApb, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn hp_modem_icg_modem(self) -> Reg<HpModemIcgModem, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn hp_modem_hp_sys_cntl(self) -> Reg<HpModemHpSysCntl, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn hp_modem_hp_ck_power(self) -> Reg<HpModemHpCkPower, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn hp_modem_bias(self) -> Reg<HpModemBias, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn hp_modem_backup(self) -> Reg<HpModemBackup, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn hp_modem_backup_clk(self) -> Reg<HpModemBackupClk, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn hp_modem_sysclk(self) -> Reg<HpModemSysclk, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn hp_modem_hp_regulator0(self) -> Reg<HpModemHpRegulator0, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn hp_modem_hp_regulator1(self) -> Reg<HpModemHpRegulator1, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn hp_modem_xtal(self) -> Reg<HpModemXtal, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn hp_sleep_dig_power(self) -> Reg<HpSleepDigPower, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn hp_sleep_icg_hp_func(self) -> Reg<HpSleepIcgHpFunc, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn hp_sleep_icg_hp_apb(self) -> Reg<HpSleepIcgHpApb, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn hp_sleep_icg_modem(self) -> Reg<HpSleepIcgModem, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn hp_sleep_hp_sys_cntl(self) -> Reg<HpSleepHpSysCntl, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn hp_sleep_hp_ck_power(self) -> Reg<HpSleepHpCkPower, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn hp_sleep_bias(self) -> Reg<HpSleepBias, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn hp_sleep_backup(self) -> Reg<HpSleepBackup, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn hp_sleep_backup_clk(self) -> Reg<HpSleepBackupClk, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn hp_sleep_sysclk(self) -> Reg<HpSleepSysclk, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn hp_sleep_hp_regulator0(self) -> Reg<HpSleepHpRegulator0, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn hp_sleep_hp_regulator1(self) -> Reg<HpSleepHpRegulator1, RW> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn hp_sleep_xtal(self) -> Reg<HpSleepXtal, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn hp_sleep_lp_regulator0(self) -> Reg<HpSleepLpRegulator0, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn hp_sleep_lp_regulator1(self) -> Reg<HpSleepLpRegulator1, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn hp_sleep_lp_dcdc_reserve(self) -> Reg<HpSleepLpDcdcReserve, W> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn hp_sleep_lp_dig_power(self) -> Reg<HpSleepLpDigPower, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn hp_sleep_lp_ck_power(self) -> Reg<HpSleepLpCkPower, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn lp_sleep_lp_bias_reserve(self) -> Reg<LpSleepLpBiasReserve, W> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn lp_sleep_lp_regulator0(self) -> Reg<LpSleepLpRegulator0, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn lp_sleep_lp_regulator1(self) -> Reg<LpSleepLpRegulator1, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn lp_sleep_xtal(self) -> Reg<LpSleepXtal, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn lp_sleep_lp_dig_power(self) -> Reg<LpSleepLpDigPower, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn lp_sleep_lp_ck_power(self) -> Reg<LpSleepLpCkPower, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn lp_sleep_bias(self) -> Reg<LpSleepBias, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn imm_hp_ck_power(self) -> Reg<ImmHpCkPower, W> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn imm_sleep_sysclk(self) -> Reg<ImmSleepSysclk, W> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn imm_hp_func_icg(self) -> Reg<ImmHpFuncIcg, W> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn imm_hp_apb_icg(self) -> Reg<ImmHpApbIcg, W> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn imm_modem_icg(self) -> Reg<ImmModemIcg, W> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn imm_lp_icg(self) -> Reg<ImmLpIcg, W> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn imm_pad_hold_all(self) -> Reg<ImmPadHoldAll, W> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn imm_i2c_iso(self) -> Reg<ImmI2cIso, W> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn power_wait_timer0(self) -> Reg<PowerWaitTimer0, RW> { unsafe { Reg::new(self.address + 0xec) } }
    pub const fn power_wait_timer1(self) -> Reg<PowerWaitTimer1, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn power_pd_top_cntl(self) -> Reg<PowerPdTopCntl, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn power_pd_hpaon_cntl(self) -> Reg<PowerPdHpaonCntl, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn power_pd_hpcpu_cntl(self) -> Reg<PowerPdHpcpuCntl, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn power_pd_hpperi_reserve(self) -> Reg<PowerPdHpperiReserve, W> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn power_pd_hpwifi_cntl(self) -> Reg<PowerPdHpwifiCntl, RW> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn power_pd_lpperi_cntl(self) -> Reg<PowerPdLpperiCntl, RW> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn power_pd_mem_cntl(self) -> Reg<PowerPdMemCntl, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn power_pd_mem_mask(self) -> Reg<PowerPdMemMask, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn power_hp_pad(self) -> Reg<PowerHpPad, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn power_vdd_spi_cntl(self) -> Reg<PowerVddSpiCntl, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn power_ck_wait_cntl(self) -> Reg<PowerCkWaitCntl, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn slp_wakeup_cntl0(self) -> Reg<SlpWakeupCntl0, W> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn slp_wakeup_cntl1(self) -> Reg<SlpWakeupCntl1, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn slp_wakeup_cntl2(self) -> Reg<SlpWakeupCntl2, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn slp_wakeup_cntl3(self) -> Reg<SlpWakeupCntl3, RW> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn slp_wakeup_cntl4(self) -> Reg<SlpWakeupCntl4, W> { unsafe { Reg::new(self.address + 0x130) } }
    pub const fn slp_wakeup_cntl5(self) -> Reg<SlpWakeupCntl5, RW> { unsafe { Reg::new(self.address + 0x134) } }
    pub const fn slp_wakeup_cntl6(self) -> Reg<SlpWakeupCntl6, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn slp_wakeup_cntl7(self) -> Reg<SlpWakeupCntl7, RW> { unsafe { Reg::new(self.address + 0x13c) } }
    pub const fn slp_wakeup_status0(self) -> Reg<SlpWakeupStatus0, R> { unsafe { Reg::new(self.address + 0x140) } }
    pub const fn slp_wakeup_status1(self) -> Reg<SlpWakeupStatus1, R> { unsafe { Reg::new(self.address + 0x144) } }
    pub const fn hp_ck_poweron(self) -> Reg<HpCkPoweron, RW> { unsafe { Reg::new(self.address + 0x148) } }
    pub const fn hp_ck_cntl(self) -> Reg<HpCkCntl, RW> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn por_status(self) -> Reg<PorStatus, R> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn rf_pwc(self) -> Reg<RfPwc, RW> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn backup_cfg(self) -> Reg<BackupCfg, RW> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn hp_int_st(self) -> Reg<HpIntSt, R> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn hp_int_ena(self) -> Reg<HpIntEna, RW> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn hp_int_clr(self) -> Reg<HpIntClr, W> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn lp_int_raw(self) -> Reg<LpIntRaw, RW> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn lp_int_st(self) -> Reg<LpIntSt, R> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn lp_int_ena(self) -> Reg<LpIntEna, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn lp_int_clr(self) -> Reg<LpIntClr, W> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn lp_cpu_pwr0(self) -> Reg<LpCpuPwr0, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn lp_cpu_pwr1(self) -> Reg<LpCpuPwr1, RW> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn hp_lp_cpu_comm(self) -> Reg<HpLpCpuComm, W> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn hp_regulator_cfg(self) -> Reg<HpRegulatorCfg, RW> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn main_state(self) -> Reg<MainState, R> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn pwr_state(self) -> Reg<PwrState, R> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn clk_state0(self) -> Reg<ClkState0, R> { unsafe { Reg::new(self.address + 0x194) } }
    pub const fn clk_state1(self) -> Reg<ClkState1, R> { unsafe { Reg::new(self.address + 0x198) } }
    pub const fn clk_state2(self) -> Reg<ClkState2, R> { unsafe { Reg::new(self.address + 0x19c) } }
    pub const fn vdd_spi_status(self) -> Reg<VddSpiStatus, R> { unsafe { Reg::new(self.address + 0x1a0) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveDigPower(pub u32);

impl HpActiveDigPower {
    pub const fn hp_active_vdd_spi_pd_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_active_vdd_spi_pd_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_active_hp_mem_dslp(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_active_hp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_active_pd_hp_mem_pd_en(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_active_pd_hp_mem_pd_en(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_active_pd_hp_wifi_pd_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_active_pd_hp_wifi_pd_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_active_pd_hp_cpu_pd_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_active_pd_hp_cpu_pd_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_active_pd_hp_aon_pd_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_active_pd_hp_aon_pd_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_active_pd_top_pd_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_active_pd_top_pd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveIcgHpFunc(pub u32);

impl HpActiveIcgHpFunc {
    pub const fn hp_active_dig_icg_func_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_active_dig_icg_func_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveIcgHpApb(pub u32);

impl HpActiveIcgHpApb {
    pub const fn hp_active_dig_icg_apb_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_active_dig_icg_apb_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveIcgModem(pub u32);

impl HpActiveIcgModem {
    pub const fn hp_active_dig_icg_modem_code(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_hp_active_dig_icg_modem_code(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveHpSysCntl(pub u32);

impl HpActiveHpSysCntl {
    pub const fn hp_active_uart_wakeup_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_hp_active_uart_wakeup_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn hp_active_lp_pad_hold_all(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_hp_active_lp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn hp_active_hp_pad_hold_all(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_active_hp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_active_dig_pad_slp_sel(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_active_dig_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_active_dig_pause_wdt(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_active_dig_pause_wdt(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_active_dig_cpu_stall(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_active_dig_cpu_stall(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveHpCkPower(pub u32);

impl HpActiveHpCkPower {
    pub const fn hp_active_i2c_iso_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_active_i2c_iso_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_active_i2c_retention(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_active_i2c_retention(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_active_xpd_bb_i2c(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_active_xpd_bb_i2c(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_active_xpd_bbpll_i2c(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_active_xpd_bbpll_i2c(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_active_xpd_bbpll(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_active_xpd_bbpll(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveBias(pub u32);

impl HpActiveBias {
    pub const fn hp_active_xpd_bias(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_hp_active_xpd_bias(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn hp_active_dbg_atten(self) -> u32 { get(self.0, 26, 4) }
    pub const fn set_hp_active_dbg_atten(&mut self, value: u32) { set(&mut self.0, 26, 4, value) }
    pub const fn hp_active_pd_cur(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_active_pd_cur(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_active_bias_sleep(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_active_bias_sleep(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveBackup(pub u32);

impl HpActiveBackup {
    pub const fn hp_sleep2active_backup_modem_clk_code(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_hp_sleep2active_backup_modem_clk_code(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn hp_modem2active_backup_modem_clk_code(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_hp_modem2active_backup_modem_clk_code(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn hp_active_retention_mode(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_hp_active_retention_mode(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn hp_sleep2active_retention_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_hp_sleep2active_retention_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn hp_modem2active_retention_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_hp_modem2active_retention_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn hp_sleep2active_backup_clk_sel(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_hp_sleep2active_backup_clk_sel(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn hp_modem2active_backup_clk_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_hp_modem2active_backup_clk_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn hp_sleep2active_backup_mode(self) -> u32 { get(self.0, 20, 3) }
    pub const fn set_hp_sleep2active_backup_mode(&mut self, value: u32) { set(&mut self.0, 20, 3, value) }
    pub const fn hp_modem2active_backup_mode(self) -> u32 { get(self.0, 23, 3) }
    pub const fn set_hp_modem2active_backup_mode(&mut self, value: u32) { set(&mut self.0, 23, 3, value) }
    pub const fn hp_sleep2active_backup_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_sleep2active_backup_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_modem2active_backup_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_modem2active_backup_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveBackupClk(pub u32);

impl HpActiveBackupClk {
    pub const fn hp_active_backup_icg_func_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_active_backup_icg_func_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveSysclk(pub u32);

impl HpActiveSysclk {
    pub const fn hp_active_dig_sys_clk_no_div(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_active_dig_sys_clk_no_div(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_active_icg_sys_clock_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_active_icg_sys_clock_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_active_sys_clk_slp_sel(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_active_sys_clk_slp_sel(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_active_icg_slp_sel(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_active_icg_slp_sel(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_active_dig_sys_clk_sel(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_hp_active_dig_sys_clk_sel(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveHpRegulator0(pub u32);

impl HpActiveHpRegulator0 {
    pub const fn lp_dbias_vol(self) -> u32 { get(self.0, 4, 5) }
    pub const fn hp_dbias_vol(self) -> u32 { get(self.0, 9, 5) }
    pub const fn dig_regulator0_dbias_sel(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_dig_regulator0_dbias_sel(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_dig_dbias_init(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn hp_active_hp_regulator_slp_mem_xpd(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_hp_active_hp_regulator_slp_mem_xpd(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn hp_active_hp_regulator_slp_logic_xpd(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_hp_active_hp_regulator_slp_logic_xpd(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn hp_active_hp_regulator_xpd(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_hp_active_hp_regulator_xpd(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn hp_active_hp_regulator_slp_mem_dbias(self) -> u32 { get(self.0, 19, 4) }
    pub const fn set_hp_active_hp_regulator_slp_mem_dbias(&mut self, value: u32) { set(&mut self.0, 19, 4, value) }
    pub const fn hp_active_hp_regulator_slp_logic_dbias(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_active_hp_regulator_slp_logic_dbias(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_active_hp_regulator_dbias(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_hp_active_hp_regulator_dbias(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveHpRegulator1(pub u32);

impl HpActiveHpRegulator1 {
    pub const fn hp_active_hp_regulator_drv_b(self) -> u32 { get(self.0, 8, 24) }
    pub const fn set_hp_active_hp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 8, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveXtal(pub u32);

impl HpActiveXtal {
    pub const fn hp_active_xpd_xtal(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_active_xpd_xtal(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemDigPower(pub u32);

impl HpModemDigPower {
    pub const fn hp_modem_vdd_spi_pd_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_modem_vdd_spi_pd_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_modem_hp_mem_dslp(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_modem_hp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_modem_pd_hp_mem_pd_en(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_modem_pd_hp_mem_pd_en(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_modem_pd_hp_wifi_pd_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_modem_pd_hp_wifi_pd_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_modem_pd_hp_cpu_pd_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_modem_pd_hp_cpu_pd_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_modem_pd_hp_aon_pd_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_modem_pd_hp_aon_pd_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_modem_pd_top_pd_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_modem_pd_top_pd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemIcgHpFunc(pub u32);

impl HpModemIcgHpFunc {
    pub const fn hp_modem_dig_icg_func_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_modem_dig_icg_func_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemIcgHpApb(pub u32);

impl HpModemIcgHpApb {
    pub const fn hp_modem_dig_icg_apb_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_modem_dig_icg_apb_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemIcgModem(pub u32);

impl HpModemIcgModem {
    pub const fn hp_modem_dig_icg_modem_code(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_hp_modem_dig_icg_modem_code(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemHpSysCntl(pub u32);

impl HpModemHpSysCntl {
    pub const fn hp_modem_uart_wakeup_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_hp_modem_uart_wakeup_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn hp_modem_lp_pad_hold_all(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_hp_modem_lp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn hp_modem_hp_pad_hold_all(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_modem_hp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_modem_dig_pad_slp_sel(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_modem_dig_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_modem_dig_pause_wdt(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_modem_dig_pause_wdt(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_modem_dig_cpu_stall(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_modem_dig_cpu_stall(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemHpCkPower(pub u32);

impl HpModemHpCkPower {
    pub const fn hp_modem_i2c_iso_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_modem_i2c_iso_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_modem_i2c_retention(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_modem_i2c_retention(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_modem_xpd_bb_i2c(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_modem_xpd_bb_i2c(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_modem_xpd_bbpll_i2c(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_modem_xpd_bbpll_i2c(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_modem_xpd_bbpll(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_modem_xpd_bbpll(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemBias(pub u32);

impl HpModemBias {
    pub const fn hp_modem_xpd_bias(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_hp_modem_xpd_bias(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn hp_modem_dbg_atten(self) -> u32 { get(self.0, 26, 4) }
    pub const fn set_hp_modem_dbg_atten(&mut self, value: u32) { set(&mut self.0, 26, 4, value) }
    pub const fn hp_modem_pd_cur(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_modem_pd_cur(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_modem_bias_sleep(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_modem_bias_sleep(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemBackup(pub u32);

impl HpModemBackup {
    pub const fn hp_sleep2modem_backup_modem_clk_code(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_hp_sleep2modem_backup_modem_clk_code(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn hp_modem_retention_mode(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_hp_modem_retention_mode(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn hp_sleep2modem_retention_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_hp_sleep2modem_retention_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn hp_sleep2modem_backup_clk_sel(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_hp_sleep2modem_backup_clk_sel(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn hp_sleep2modem_backup_mode(self) -> u32 { get(self.0, 20, 3) }
    pub const fn set_hp_sleep2modem_backup_mode(&mut self, value: u32) { set(&mut self.0, 20, 3, value) }
    pub const fn hp_sleep2modem_backup_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_sleep2modem_backup_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemBackupClk(pub u32);

impl HpModemBackupClk {
    pub const fn hp_modem_backup_icg_func_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_modem_backup_icg_func_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemSysclk(pub u32);

impl HpModemSysclk {
    pub const fn hp_modem_dig_sys_clk_no_div(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_modem_dig_sys_clk_no_div(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_modem_icg_sys_clock_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_modem_icg_sys_clock_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_modem_sys_clk_slp_sel(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_modem_sys_clk_slp_sel(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_modem_icg_slp_sel(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_modem_icg_slp_sel(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_modem_dig_sys_clk_sel(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_hp_modem_dig_sys_clk_sel(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemHpRegulator0(pub u32);

impl HpModemHpRegulator0 {
    pub const fn hp_modem_hp_regulator_slp_mem_xpd(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_hp_modem_hp_regulator_slp_mem_xpd(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn hp_modem_hp_regulator_slp_logic_xpd(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_hp_modem_hp_regulator_slp_logic_xpd(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn hp_modem_hp_regulator_xpd(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_hp_modem_hp_regulator_xpd(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn hp_modem_hp_regulator_slp_mem_dbias(self) -> u32 { get(self.0, 19, 4) }
    pub const fn set_hp_modem_hp_regulator_slp_mem_dbias(&mut self, value: u32) { set(&mut self.0, 19, 4, value) }
    pub const fn hp_modem_hp_regulator_slp_logic_dbias(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_modem_hp_regulator_slp_logic_dbias(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_modem_hp_regulator_dbias(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_hp_modem_hp_regulator_dbias(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemHpRegulator1(pub u32);

impl HpModemHpRegulator1 {
    pub const fn hp_modem_hp_regulator_drv_b(self) -> u32 { get(self.0, 8, 24) }
    pub const fn set_hp_modem_hp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 8, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemXtal(pub u32);

impl HpModemXtal {
    pub const fn hp_modem_xpd_xtal(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_modem_xpd_xtal(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepDigPower(pub u32);

impl HpSleepDigPower {
    pub const fn hp_sleep_vdd_spi_pd_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_sleep_vdd_spi_pd_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_sleep_hp_mem_dslp(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_sleep_hp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_sleep_pd_hp_mem_pd_en(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_sleep_pd_hp_mem_pd_en(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_sleep_pd_hp_wifi_pd_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_sleep_pd_hp_wifi_pd_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_sleep_pd_hp_cpu_pd_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_sleep_pd_hp_cpu_pd_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_sleep_pd_hp_aon_pd_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_sleep_pd_hp_aon_pd_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sleep_pd_top_pd_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sleep_pd_top_pd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepIcgHpFunc(pub u32);

impl HpSleepIcgHpFunc {
    pub const fn hp_sleep_dig_icg_func_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_sleep_dig_icg_func_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepIcgHpApb(pub u32);

impl HpSleepIcgHpApb {
    pub const fn hp_sleep_dig_icg_apb_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_sleep_dig_icg_apb_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepIcgModem(pub u32);

impl HpSleepIcgModem {
    pub const fn hp_sleep_dig_icg_modem_code(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_hp_sleep_dig_icg_modem_code(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepHpSysCntl(pub u32);

impl HpSleepHpSysCntl {
    pub const fn hp_sleep_uart_wakeup_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_hp_sleep_uart_wakeup_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn hp_sleep_lp_pad_hold_all(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_hp_sleep_lp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn hp_sleep_hp_pad_hold_all(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_sleep_hp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_sleep_dig_pad_slp_sel(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_sleep_dig_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_sleep_dig_pause_wdt(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_sleep_dig_pause_wdt(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_sleep_dig_cpu_stall(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_sleep_dig_cpu_stall(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepHpCkPower(pub u32);

impl HpSleepHpCkPower {
    pub const fn hp_sleep_i2c_iso_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_sleep_i2c_iso_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_sleep_i2c_retention(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_sleep_i2c_retention(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_sleep_xpd_bb_i2c(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_sleep_xpd_bb_i2c(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_sleep_xpd_bbpll_i2c(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_sleep_xpd_bbpll_i2c(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_sleep_xpd_bbpll(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_sleep_xpd_bbpll(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepBias(pub u32);

impl HpSleepBias {
    pub const fn hp_sleep_xpd_bias(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_hp_sleep_xpd_bias(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn hp_sleep_dbg_atten(self) -> u32 { get(self.0, 26, 4) }
    pub const fn set_hp_sleep_dbg_atten(&mut self, value: u32) { set(&mut self.0, 26, 4, value) }
    pub const fn hp_sleep_pd_cur(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_sleep_pd_cur(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sleep_bias_sleep(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sleep_bias_sleep(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepBackup(pub u32);

impl HpSleepBackup {
    pub const fn hp_modem2sleep_backup_modem_clk_code(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_hp_modem2sleep_backup_modem_clk_code(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn hp_active2sleep_backup_modem_clk_code(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_hp_active2sleep_backup_modem_clk_code(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn hp_sleep_retention_mode(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_hp_sleep_retention_mode(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn hp_modem2sleep_retention_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_hp_modem2sleep_retention_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn hp_active2sleep_retention_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_hp_active2sleep_retention_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn hp_modem2sleep_backup_clk_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_hp_modem2sleep_backup_clk_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn hp_active2sleep_backup_clk_sel(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_hp_active2sleep_backup_clk_sel(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn hp_modem2sleep_backup_mode(self) -> u32 { get(self.0, 23, 3) }
    pub const fn set_hp_modem2sleep_backup_mode(&mut self, value: u32) { set(&mut self.0, 23, 3, value) }
    pub const fn hp_active2sleep_backup_mode(self) -> u32 { get(self.0, 26, 3) }
    pub const fn set_hp_active2sleep_backup_mode(&mut self, value: u32) { set(&mut self.0, 26, 3, value) }
    pub const fn hp_modem2sleep_backup_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_modem2sleep_backup_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_active2sleep_backup_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_active2sleep_backup_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepBackupClk(pub u32);

impl HpSleepBackupClk {
    pub const fn hp_sleep_backup_icg_func_en(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_sleep_backup_icg_func_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepSysclk(pub u32);

impl HpSleepSysclk {
    pub const fn hp_sleep_dig_sys_clk_no_div(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_sleep_dig_sys_clk_no_div(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_sleep_icg_sys_clock_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_sleep_icg_sys_clock_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_sleep_sys_clk_slp_sel(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_sleep_sys_clk_slp_sel(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_sleep_icg_slp_sel(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_sleep_icg_slp_sel(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_sleep_dig_sys_clk_sel(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_hp_sleep_dig_sys_clk_sel(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepHpRegulator0(pub u32);

impl HpSleepHpRegulator0 {
    pub const fn hp_sleep_hp_regulator_slp_mem_xpd(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_hp_sleep_hp_regulator_slp_mem_xpd(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn hp_sleep_hp_regulator_slp_logic_xpd(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_hp_sleep_hp_regulator_slp_logic_xpd(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn hp_sleep_hp_regulator_xpd(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_hp_sleep_hp_regulator_xpd(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn hp_sleep_hp_regulator_slp_mem_dbias(self) -> u32 { get(self.0, 19, 4) }
    pub const fn set_hp_sleep_hp_regulator_slp_mem_dbias(&mut self, value: u32) { set(&mut self.0, 19, 4, value) }
    pub const fn hp_sleep_hp_regulator_slp_logic_dbias(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_sleep_hp_regulator_slp_logic_dbias(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_sleep_hp_regulator_dbias(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_hp_sleep_hp_regulator_dbias(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepHpRegulator1(pub u32);

impl HpSleepHpRegulator1 {
    pub const fn hp_sleep_hp_regulator_drv_b(self) -> u32 { get(self.0, 8, 24) }
    pub const fn set_hp_sleep_hp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 8, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepXtal(pub u32);

impl HpSleepXtal {
    pub const fn hp_sleep_xpd_xtal(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sleep_xpd_xtal(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepLpRegulator0(pub u32);

impl HpSleepLpRegulator0 {
    pub const fn hp_sleep_lp_regulator_slp_xpd(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_sleep_lp_regulator_slp_xpd(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_sleep_lp_regulator_xpd(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_sleep_lp_regulator_xpd(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_sleep_lp_regulator_slp_dbias(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_sleep_lp_regulator_slp_dbias(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_sleep_lp_regulator_dbias(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_hp_sleep_lp_regulator_dbias(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepLpRegulator1(pub u32);

impl HpSleepLpRegulator1 {
    pub const fn hp_sleep_lp_regulator_drv_b(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_hp_sleep_lp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepLpDcdcReserve(pub u32);

impl HpSleepLpDcdcReserve {
    pub const fn set_hp_sleep_lp_dcdc_reserve(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepLpDigPower(pub u32);

impl HpSleepLpDigPower {
    pub const fn hp_sleep_lp_mem_dslp(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_sleep_lp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sleep_pd_lp_peri_pd_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sleep_pd_lp_peri_pd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepLpCkPower(pub u32);

impl HpSleepLpCkPower {
    pub const fn hp_sleep_xpd_xtal32k(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_hp_sleep_xpd_xtal32k(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn hp_sleep_xpd_rc32k(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_hp_sleep_xpd_rc32k(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn hp_sleep_xpd_fosc_clk(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_sleep_xpd_fosc_clk(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sleep_pd_osc_clk(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sleep_pd_osc_clk(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSleepLpBiasReserve(pub u32);

impl LpSleepLpBiasReserve {
    pub const fn set_lp_sleep_lp_bias_reserve(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSleepLpRegulator0(pub u32);

impl LpSleepLpRegulator0 {
    pub const fn lp_sleep_lp_regulator_slp_xpd(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_lp_sleep_lp_regulator_slp_xpd(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn lp_sleep_lp_regulator_xpd(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_lp_sleep_lp_regulator_xpd(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn lp_sleep_lp_regulator_slp_dbias(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_lp_sleep_lp_regulator_slp_dbias(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn lp_sleep_lp_regulator_dbias(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_lp_sleep_lp_regulator_dbias(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSleepLpRegulator1(pub u32);

impl LpSleepLpRegulator1 {
    pub const fn lp_sleep_lp_regulator_drv_b(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_lp_sleep_lp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSleepXtal(pub u32);

impl LpSleepXtal {
    pub const fn lp_sleep_xpd_xtal(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_sleep_xpd_xtal(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSleepLpDigPower(pub u32);

impl LpSleepLpDigPower {
    pub const fn lp_sleep_lp_mem_dslp(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_sleep_lp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_sleep_pd_lp_peri_pd_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_sleep_pd_lp_peri_pd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSleepLpCkPower(pub u32);

impl LpSleepLpCkPower {
    pub const fn lp_sleep_xpd_xtal32k(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_lp_sleep_xpd_xtal32k(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn lp_sleep_xpd_rc32k(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_lp_sleep_xpd_rc32k(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn lp_sleep_xpd_fosc_clk(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_sleep_xpd_fosc_clk(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_sleep_pd_osc_clk(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_sleep_pd_osc_clk(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSleepBias(pub u32);

impl LpSleepBias {
    pub const fn lp_sleep_xpd_bias(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_lp_sleep_xpd_bias(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lp_sleep_dbg_atten(self) -> u32 { get(self.0, 26, 4) }
    pub const fn set_lp_sleep_dbg_atten(&mut self, value: u32) { set(&mut self.0, 26, 4, value) }
    pub const fn lp_sleep_pd_cur(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_sleep_pd_cur(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_sleep_bias_sleep(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_sleep_bias_sleep(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ImmHpCkPower(pub u32);

impl ImmHpCkPower {
    pub const fn set_tie_low_global_bbpll_icg(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_tie_low_global_xtal_icg(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_tie_low_i2c_retention(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_tie_low_xpd_bb_i2c(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_tie_low_xpd_bbpll_i2c(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_tie_low_xpd_bbpll(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_tie_low_xpd_xtal(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_tie_high_global_bbpll_icg(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_tie_high_global_xtal_icg(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_tie_high_i2c_retention(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_tie_high_xpd_bb_i2c(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_tie_high_xpd_bbpll_i2c(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_tie_high_xpd_bbpll(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_tie_high_xpd_xtal(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ImmSleepSysclk(pub u32);

impl ImmSleepSysclk {
    pub const fn set_update_dig_icg_switch(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_tie_low_icg_slp_sel(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_tie_high_icg_slp_sel(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_update_dig_sys_clk_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ImmHpFuncIcg(pub u32);

impl ImmHpFuncIcg {
    pub const fn set_update_dig_icg_func_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ImmHpApbIcg(pub u32);

impl ImmHpApbIcg {
    pub const fn set_update_dig_icg_apb_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ImmModemIcg(pub u32);

impl ImmModemIcg {
    pub const fn set_update_dig_icg_modem_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ImmLpIcg(pub u32);

impl ImmLpIcg {
    pub const fn set_tie_low_lp_rootclk_sel(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_tie_high_lp_rootclk_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ImmPadHoldAll(pub u32);

impl ImmPadHoldAll {
    pub const fn set_tie_high_lp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_tie_low_lp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_tie_high_hp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_tie_low_hp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ImmI2cIso(pub u32);

impl ImmI2cIso {
    pub const fn set_tie_high_i2c_iso_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_tie_low_i2c_iso_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerWaitTimer0(pub u32);

impl PowerWaitTimer0 {
    pub const fn dg_hp_powerdown_timer(self) -> u32 { get(self.0, 5, 9) }
    pub const fn set_dg_hp_powerdown_timer(&mut self, value: u32) { set(&mut self.0, 5, 9, value) }
    pub const fn dg_hp_powerup_timer(self) -> u32 { get(self.0, 14, 9) }
    pub const fn set_dg_hp_powerup_timer(&mut self, value: u32) { set(&mut self.0, 14, 9, value) }
    pub const fn dg_hp_wait_timer(self) -> u32 { get(self.0, 23, 9) }
    pub const fn set_dg_hp_wait_timer(&mut self, value: u32) { set(&mut self.0, 23, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerWaitTimer1(pub u32);

impl PowerWaitTimer1 {
    pub const fn dg_lp_powerdown_timer(self) -> u32 { get(self.0, 9, 7) }
    pub const fn set_dg_lp_powerdown_timer(&mut self, value: u32) { set(&mut self.0, 9, 7, value) }
    pub const fn dg_lp_powerup_timer(self) -> u32 { get(self.0, 16, 7) }
    pub const fn set_dg_lp_powerup_timer(&mut self, value: u32) { set(&mut self.0, 16, 7, value) }
    pub const fn dg_lp_wait_timer(self) -> u32 { get(self.0, 23, 9) }
    pub const fn set_dg_lp_wait_timer(&mut self, value: u32) { set(&mut self.0, 23, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdTopCntl(pub u32);

impl PowerPdTopCntl {
    pub const fn force_top_reset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_top_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_top_iso(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_top_iso(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_top_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_top_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_top_no_reset(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_top_no_reset(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_top_no_iso(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_top_no_iso(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_top_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_top_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pd_top_mask(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_pd_top_mask(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
    pub const fn pd_top_pd_mask(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pd_top_pd_mask(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdHpaonCntl(pub u32);

impl PowerPdHpaonCntl {
    pub const fn force_hp_aon_reset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_hp_aon_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_hp_aon_iso(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_hp_aon_iso(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_hp_aon_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_hp_aon_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_hp_aon_no_reset(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_hp_aon_no_reset(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_hp_aon_no_iso(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_hp_aon_no_iso(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_hp_aon_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_hp_aon_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pd_hp_aon_mask(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_pd_hp_aon_mask(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
    pub const fn pd_hp_aon_pd_mask(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pd_hp_aon_pd_mask(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdHpcpuCntl(pub u32);

impl PowerPdHpcpuCntl {
    pub const fn force_hp_cpu_reset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_hp_cpu_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_hp_cpu_iso(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_hp_cpu_iso(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_hp_cpu_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_hp_cpu_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_hp_cpu_no_reset(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_hp_cpu_no_reset(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_hp_cpu_no_iso(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_hp_cpu_no_iso(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_hp_cpu_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_hp_cpu_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pd_hp_cpu_mask(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_pd_hp_cpu_mask(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
    pub const fn pd_hp_cpu_pd_mask(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pd_hp_cpu_pd_mask(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdHpperiReserve(pub u32);

impl PowerPdHpperiReserve {
    pub const fn set_hp_peri_reserve(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdHpwifiCntl(pub u32);

impl PowerPdHpwifiCntl {
    pub const fn force_hp_wifi_reset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_hp_wifi_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_hp_wifi_iso(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_hp_wifi_iso(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_hp_wifi_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_hp_wifi_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_hp_wifi_no_reset(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_hp_wifi_no_reset(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_hp_wifi_no_iso(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_hp_wifi_no_iso(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_hp_wifi_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_hp_wifi_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pd_hp_wifi_mask(self) -> u32 { get(self.0, 6, 5) }
    pub const fn set_pd_hp_wifi_mask(&mut self, value: u32) { set(&mut self.0, 6, 5, value) }
    pub const fn pd_hp_wifi_pd_mask(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pd_hp_wifi_pd_mask(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdLpperiCntl(pub u32);

impl PowerPdLpperiCntl {
    pub const fn force_lp_peri_reset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_lp_peri_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_lp_peri_iso(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_lp_peri_iso(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_lp_peri_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_lp_peri_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_lp_peri_no_reset(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_lp_peri_no_reset(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_lp_peri_no_iso(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_lp_peri_no_iso(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_lp_peri_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_lp_peri_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdMemCntl(pub u32);

impl PowerPdMemCntl {
    pub const fn force_hp_mem_iso(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_force_hp_mem_iso(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn force_hp_mem_pd(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_force_hp_mem_pd(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn force_hp_mem_no_iso(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_force_hp_mem_no_iso(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn force_hp_mem_pu(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_force_hp_mem_pu(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdMemMask(pub u32);

impl PowerPdMemMask {
    pub const fn pd_hp_mem2_pd_mask(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_pd_hp_mem2_pd_mask(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn pd_hp_mem1_pd_mask(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_pd_hp_mem1_pd_mask(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn pd_hp_mem0_pd_mask(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_pd_hp_mem0_pd_mask(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
    pub const fn pd_hp_mem2_mask(self) -> u32 { get(self.0, 17, 5) }
    pub const fn set_pd_hp_mem2_mask(&mut self, value: u32) { set(&mut self.0, 17, 5, value) }
    pub const fn pd_hp_mem1_mask(self) -> u32 { get(self.0, 22, 5) }
    pub const fn set_pd_hp_mem1_mask(&mut self, value: u32) { set(&mut self.0, 22, 5, value) }
    pub const fn pd_hp_mem0_mask(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pd_hp_mem0_mask(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerHpPad(pub u32);

impl PowerHpPad {
    pub const fn force_hp_pad_no_iso_all(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_hp_pad_no_iso_all(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_hp_pad_iso_all(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_hp_pad_iso_all(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerVddSpiCntl(pub u32);

impl PowerVddSpiCntl {
    pub const fn vdd_spi_pwr_wait(self) -> u32 { get(self.0, 18, 11) }
    pub const fn set_vdd_spi_pwr_wait(&mut self, value: u32) { set(&mut self.0, 18, 11, value) }
    pub const fn vdd_spi_pwr_sw(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_vdd_spi_pwr_sw(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
    pub const fn vdd_spi_pwr_sel_sw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_vdd_spi_pwr_sel_sw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerCkWaitCntl(pub u32);

impl PowerCkWaitCntl {
    pub const fn wait_xtl_stable(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_wait_xtl_stable(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn wait_pll_stable(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_wait_pll_stable(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupCntl0(pub u32);

impl SlpWakeupCntl0 {
    pub const fn set_sleep_req(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupCntl1(pub u32);

impl SlpWakeupCntl1 {
    pub const fn sleep_reject_ena(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_sleep_reject_ena(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn slp_reject_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_slp_reject_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupCntl2(pub u32);

impl SlpWakeupCntl2 {
    pub const fn wakeup_ena(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_wakeup_ena(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupCntl3(pub u32);

impl SlpWakeupCntl3 {
    pub const fn lp_min_slp_val(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_lp_min_slp_val(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn hp_min_slp_val(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hp_min_slp_val(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn sleep_prt_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_sleep_prt_sel(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupCntl4(pub u32);

impl SlpWakeupCntl4 {
    pub const fn set_slp_reject_cause_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupCntl5(pub u32);

impl SlpWakeupCntl5 {
    pub const fn modem_wait_target(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_modem_wait_target(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
    pub const fn lp_ana_wait_target(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_lp_ana_wait_target(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupCntl6(pub u32);

impl SlpWakeupCntl6 {
    pub const fn soc_wakeup_wait(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_soc_wakeup_wait(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
    pub const fn soc_wakeup_wait_cfg(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_soc_wakeup_wait_cfg(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupCntl7(pub u32);

impl SlpWakeupCntl7 {
    pub const fn ana_wait_target(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_ana_wait_target(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupStatus0(pub u32);

impl SlpWakeupStatus0 {
    pub const fn wakeup_cause(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupStatus1(pub u32);

impl SlpWakeupStatus1 {
    pub const fn reject_cause(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpCkPoweron(pub u32);

impl HpCkPoweron {
    pub const fn i2c_por_wait_target(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_i2c_por_wait_target(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpCkCntl(pub u32);

impl HpCkCntl {
    pub const fn modify_icg_cntl_wait(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_modify_icg_cntl_wait(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn switch_icg_cntl_wait(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_switch_icg_cntl_wait(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PorStatus(pub u32);

impl PorStatus {
    pub const fn por_done(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RfPwc(pub u32);

impl RfPwc {
    pub const fn perif_i2c_rstb(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_perif_i2c_rstb(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn xpd_perif_i2c(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_xpd_perif_i2c(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn xpd_txrf_i2c(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_xpd_txrf_i2c(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn xpd_rfrx_pbus(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_xpd_rfrx_pbus(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn xpd_ckgen_i2c(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_xpd_ckgen_i2c(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn xpd_pll_i2c(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_xpd_pll_i2c(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BackupCfg(pub u32);

impl BackupCfg {
    pub const fn backup_sys_clk_no_div(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_backup_sys_clk_no_div(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn lp_cpu_exc_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lp_cpu_exc_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn sdio_idle_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_sdio_idle_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn sw_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_sw_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn soc_sleep_reject_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_soc_sleep_reject_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn soc_wakeup_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_soc_wakeup_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpIntSt(pub u32);

impl HpIntSt {
    pub const fn lp_cpu_exc_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn sdio_idle_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn sw_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn soc_sleep_reject_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn soc_wakeup_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpIntEna(pub u32);

impl HpIntEna {
    pub const fn lp_cpu_exc_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lp_cpu_exc_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn sdio_idle_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_sdio_idle_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn sw_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_sw_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn soc_sleep_reject_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_soc_sleep_reject_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn soc_wakeup_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_soc_wakeup_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpIntClr(pub u32);

impl HpIntClr {
    pub const fn set_lp_cpu_exc_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_sdio_idle_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_sw_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_soc_sleep_reject_int_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_soc_wakeup_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntRaw(pub u32);

impl LpIntRaw {
    pub const fn lp_cpu_wakeup_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_lp_cpu_wakeup_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn modem_switch_active_end_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_modem_switch_active_end_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn sleep_switch_active_end_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_sleep_switch_active_end_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn sleep_switch_modem_end_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_sleep_switch_modem_end_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn modem_switch_sleep_end_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_modem_switch_sleep_end_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn active_switch_sleep_end_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_active_switch_sleep_end_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn modem_switch_active_start_int_raw(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_modem_switch_active_start_int_raw(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn sleep_switch_active_start_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_sleep_switch_active_start_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn sleep_switch_modem_start_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_sleep_switch_modem_start_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn modem_switch_sleep_start_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_modem_switch_sleep_start_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn active_switch_sleep_start_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_active_switch_sleep_start_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sw_trigger_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sw_trigger_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntSt(pub u32);

impl LpIntSt {
    pub const fn lp_cpu_wakeup_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn modem_switch_active_end_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn sleep_switch_active_end_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn sleep_switch_modem_end_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn modem_switch_sleep_end_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn active_switch_sleep_end_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn modem_switch_active_start_int_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn sleep_switch_active_start_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn sleep_switch_modem_start_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn modem_switch_sleep_start_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn active_switch_sleep_start_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn hp_sw_trigger_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntEna(pub u32);

impl LpIntEna {
    pub const fn lp_cpu_wakeup_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_lp_cpu_wakeup_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn modem_switch_active_end_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_modem_switch_active_end_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn sleep_switch_active_end_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_sleep_switch_active_end_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn sleep_switch_modem_end_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_sleep_switch_modem_end_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn modem_switch_sleep_end_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_modem_switch_sleep_end_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn active_switch_sleep_end_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_active_switch_sleep_end_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn modem_switch_active_start_int_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_modem_switch_active_start_int_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn sleep_switch_active_start_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_sleep_switch_active_start_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn sleep_switch_modem_start_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_sleep_switch_modem_start_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn modem_switch_sleep_start_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_modem_switch_sleep_start_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn active_switch_sleep_start_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_active_switch_sleep_start_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sw_trigger_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sw_trigger_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntClr(pub u32);

impl LpIntClr {
    pub const fn set_lp_cpu_wakeup_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_modem_switch_active_end_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_sleep_switch_active_end_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_sleep_switch_modem_end_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_modem_switch_sleep_end_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_active_switch_sleep_end_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_modem_switch_active_start_int_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_sleep_switch_active_start_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_sleep_switch_modem_start_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_modem_switch_sleep_start_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_active_switch_sleep_start_int_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_hp_sw_trigger_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCpuPwr0(pub u32);

impl LpCpuPwr0 {
    pub const fn lp_cpu_waiti_rdy(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn lp_cpu_stall_rdy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn lp_cpu_force_stall(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_lp_cpu_force_stall(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn lp_cpu_slp_waiti_flag_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_lp_cpu_slp_waiti_flag_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn lp_cpu_slp_stall_flag_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_lp_cpu_slp_stall_flag_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn lp_cpu_slp_stall_wait(self) -> u32 { get(self.0, 21, 8) }
    pub const fn set_lp_cpu_slp_stall_wait(&mut self, value: u32) { set(&mut self.0, 21, 8, value) }
    pub const fn lp_cpu_slp_stall_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_lp_cpu_slp_stall_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn lp_cpu_slp_reset_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_cpu_slp_reset_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_cpu_slp_bypass_intr_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_cpu_slp_bypass_intr_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCpuPwr1(pub u32);

impl LpCpuPwr1 {
    pub const fn lp_cpu_wakeup_en(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_lp_cpu_wakeup_en(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_lp_cpu_sleep_req(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpLpCpuComm(pub u32);

impl HpLpCpuComm {
    pub const fn set_lp_trigger_hp(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_hp_trigger_lp(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpRegulatorCfg(pub u32);

impl HpRegulatorCfg {
    pub const fn dig_regulator_en_cal(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_dig_regulator_en_cal(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MainState(pub u32);

impl MainState {
    pub const fn main_last_st_state(self) -> u32 { get(self.0, 11, 7) }
    pub const fn main_tar_st_state(self) -> u32 { get(self.0, 18, 7) }
    pub const fn main_cur_st_state(self) -> u32 { get(self.0, 25, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PwrState(pub u32);

impl PwrState {
    pub const fn backup_st_state(self) -> u32 { get(self.0, 13, 5) }
    pub const fn lp_pwr_st_state(self) -> u32 { get(self.0, 18, 5) }
    pub const fn hp_pwr_st_state(self) -> u32 { get(self.0, 23, 9) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkState0(pub u32);

impl ClkState0 {
    pub const fn stable_xpd_bbpll_state(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn stable_xpd_xtal_state(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn sys_clk_slp_sel_state(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn sys_clk_sel_state(self) -> u32 { get(self.0, 16, 2) }
    pub const fn sys_clk_no_div_state(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn icg_sys_clk_en_state(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn icg_modem_switch_state(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn icg_modem_code_state(self) -> u32 { get(self.0, 21, 2) }
    pub const fn icg_slp_sel_state(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn icg_global_xtal_state(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn icg_global_pll_state(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn ana_i2c_iso_en_state(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn ana_i2c_retention_state(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn ana_xpd_bb_i2c_state(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn ana_xpd_bbpll_i2c_state(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn ana_xpd_bbpll_state(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn ana_xpd_xtal_state(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkState1(pub u32);

impl ClkState1 {
    pub const fn icg_func_en_state(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkState2(pub u32);

impl ClkState2 {
    pub const fn icg_apb_en_state(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VddSpiStatus(pub u32);

impl VddSpiStatus {
    pub const fn stable_vdd_spi_pwr_drv(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn pmu_date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_pmu_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}
