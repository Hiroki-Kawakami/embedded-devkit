/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/pmu_reg.h of ESP-IDF v6.1.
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
    pub const fn hp_modem_icg_hp_func(self) -> Reg<HpModemIcgHpFunc, W> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn hp_modem_icg_hp_apb(self) -> Reg<HpModemIcgHpApb, W> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn hp_modem_icg_modem(self) -> Reg<HpModemIcgModem, W> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn hp_modem_hp_sys_cntl(self) -> Reg<HpModemHpSysCntl, W> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn hp_modem_hp_ck_power(self) -> Reg<HpModemHpCkPower, W> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn hp_modem_bias(self) -> Reg<HpModemBias, W> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn hp_modem_backup(self) -> Reg<HpModemBackup, W> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn hp_modem_backup_clk(self) -> Reg<HpModemBackupClk, W> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn hp_modem_sysclk(self) -> Reg<HpModemSysclk, W> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn hp_modem_hp_regulator0(self) -> Reg<HpModemHpRegulator0, W> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn hp_modem_hp_regulator1(self) -> Reg<HpModemHpRegulator1, W> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn hp_modem_xtal(self) -> Reg<HpModemXtal, W> { unsafe { Reg::new(self.address + 0x64) } }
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
    pub const fn hp_sleep_lp_dig_power(self) -> Reg<HpSleepLpDigPower, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn hp_sleep_lp_ck_power(self) -> Reg<HpSleepLpCkPower, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn lp_sleep_lp_regulator0(self) -> Reg<LpSleepLpRegulator0, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn lp_sleep_lp_regulator1(self) -> Reg<LpSleepLpRegulator1, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn lp_sleep_xtal(self) -> Reg<LpSleepXtal, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn lp_sleep_lp_dig_power(self) -> Reg<LpSleepLpDigPower, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn lp_sleep_lp_ck_power(self) -> Reg<LpSleepLpCkPower, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn lp_sleep_bias(self) -> Reg<LpSleepBias, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn imm_hp_ck_power(self) -> Reg<ImmHpCkPower, RW> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn imm_sleep_sysclk(self) -> Reg<ImmSleepSysclk, W> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn imm_hp_func_icg(self) -> Reg<ImmHpFuncIcg, W> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn imm_hp_apb_icg(self) -> Reg<ImmHpApbIcg, W> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn imm_modem_icg(self) -> Reg<ImmModemIcg, W> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn imm_lp_icg(self) -> Reg<ImmLpIcg, W> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn imm_pad_hold_all(self) -> Reg<ImmPadHoldAll, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn imm_i2c_iso(self) -> Reg<ImmI2cIso, W> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn power_wait_timer0(self) -> Reg<PowerWaitTimer0, RW> { unsafe { Reg::new(self.address + 0xec) } }
    pub const fn power_wait_timer1(self) -> Reg<PowerWaitTimer1, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn power_pd_top_cntl(self) -> Reg<PowerPdTopCntl, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn power_pd_cnnt_cntl(self) -> Reg<PowerPdCnntCntl, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn power_pd_hpmem_cntl(self) -> Reg<PowerPdHpmemCntl, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn power_pd_top_mask(self) -> Reg<PowerPdTopMask, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn power_pd_cnnt_mask(self) -> Reg<PowerPdCnntMask, RW> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn power_pd_hpmem_mask(self) -> Reg<PowerPdHpmemMask, RW> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn power_dcdc_switch(self) -> Reg<PowerDcdcSwitch, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn power_pd_lpperi_cntl(self) -> Reg<PowerPdLpperiCntl, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn power_pd_lpperi_mask(self) -> Reg<PowerPdLpperiMask, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn power_hp_pad(self) -> Reg<PowerHpPad, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn power_ck_wait_cntl(self) -> Reg<PowerCkWaitCntl, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn slp_wakeup_cntl0(self) -> Reg<SlpWakeupCntl0, W> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn slp_wakeup_cntl1(self) -> Reg<SlpWakeupCntl1, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn slp_wakeup_cntl2(self) -> Reg<SlpWakeupCntl2, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn slp_wakeup_cntl3(self) -> Reg<SlpWakeupCntl3, RW> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn slp_wakeup_cntl4(self) -> Reg<SlpWakeupCntl4, W> { unsafe { Reg::new(self.address + 0x130) } }
    pub const fn slp_wakeup_cntl5(self) -> Reg<SlpWakeupCntl5, RW> { unsafe { Reg::new(self.address + 0x134) } }
    pub const fn slp_wakeup_cntl6(self) -> Reg<SlpWakeupCntl6, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn slp_wakeup_cntl7(self) -> Reg<SlpWakeupCntl7, RW> { unsafe { Reg::new(self.address + 0x13c) } }
    pub const fn slp_wakeup_cntl8(self) -> Reg<SlpWakeupCntl8, RW> { unsafe { Reg::new(self.address + 0x140) } }
    pub const fn slp_wakeup_status0(self) -> Reg<SlpWakeupStatus0, R> { unsafe { Reg::new(self.address + 0x144) } }
    pub const fn slp_wakeup_status1(self) -> Reg<SlpWakeupStatus1, R> { unsafe { Reg::new(self.address + 0x148) } }
    pub const fn slp_wakeup_status2(self) -> Reg<SlpWakeupStatus2, R> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn hp_ck_poweron(self) -> Reg<HpCkPoweron, RW> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn hp_ck_cntl(self) -> Reg<HpCkCntl, RW> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn por_status(self) -> Reg<PorStatus, R> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn rf_pwc(self) -> Reg<RfPwc, RW> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn backup_cfg(self) -> Reg<BackupCfg, RW> { unsafe { Reg::new(self.address + 0x160) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn hp_int_st(self) -> Reg<HpIntSt, R> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn hp_int_ena(self) -> Reg<HpIntEna, RW> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn hp_int_clr(self) -> Reg<HpIntClr, W> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn lp_int_raw(self) -> Reg<LpIntRaw, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn lp_int_st(self) -> Reg<LpIntSt, R> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn lp_int_ena(self) -> Reg<LpIntEna, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn lp_int_clr(self) -> Reg<LpIntClr, W> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn lp_cpu_pwr0(self) -> Reg<LpCpuPwr0, RW> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn lp_cpu_pwr1(self) -> Reg<LpCpuPwr1, W> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn lp_cpu_pwr2(self) -> Reg<LpCpuPwr2, RW> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn lp_cpu_pwr3(self) -> Reg<LpCpuPwr3, R> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn lp_cpu_pwr4(self) -> Reg<LpCpuPwr4, RW> { unsafe { Reg::new(self.address + 0x194) } }
    pub const fn lp_cpu_pwr5(self) -> Reg<LpCpuPwr5, R> { unsafe { Reg::new(self.address + 0x198) } }
    pub const fn hp_lp_cpu_comm(self) -> Reg<HpLpCpuComm, W> { unsafe { Reg::new(self.address + 0x19c) } }
    pub const fn hp_regulator_cfg(self) -> Reg<HpRegulatorCfg, RW> { unsafe { Reg::new(self.address + 0x1a0) } }
    pub const fn main_state(self) -> Reg<MainState, RW> { unsafe { Reg::new(self.address + 0x1a4) } }
    pub const fn pwr_state(self) -> Reg<PwrState, R> { unsafe { Reg::new(self.address + 0x1a8) } }
    pub const fn clk_state0(self) -> Reg<ClkState0, R> { unsafe { Reg::new(self.address + 0x1ac) } }
    pub const fn clk_state1(self) -> Reg<ClkState1, R> { unsafe { Reg::new(self.address + 0x1b0) } }
    pub const fn clk_state2(self) -> Reg<ClkState2, R> { unsafe { Reg::new(self.address + 0x1b4) } }
    pub const fn ext_ldo_p0_0pa(self, n: usize) -> Reg<ExtLdoP00pa, RW> { assert!(1 <= n && n < 4); unsafe { Reg::new(self.address + 0x1b8 + (n - 1) * 0x8) } }
    pub const fn ext_ldo_p0_0pa_ana(self, n: usize) -> Reg<ExtLdoP00paAna, RW> { assert!(1 <= n && n < 4); unsafe { Reg::new(self.address + 0x1bc + (n - 1) * 0x8) } }
    pub const fn ext_ldo_p1_0pa(self, n: usize) -> Reg<ExtLdoP10pa, RW> { assert!(1 <= n && n < 4); unsafe { Reg::new(self.address + 0x1d0 + (n - 1) * 0x8) } }
    pub const fn ext_ldo_p1_0pa_ana(self, n: usize) -> Reg<ExtLdoP10paAna, RW> { assert!(1 <= n && n < 4); unsafe { Reg::new(self.address + 0x1d4 + (n - 1) * 0x8) } }
    pub const fn ext_wakeup_lv(self) -> Reg<ExtWakeupLv, RW> { unsafe { Reg::new(self.address + 0x1e8) } }
    pub const fn ext_wakeup_sel(self) -> Reg<ExtWakeupSel, RW> { unsafe { Reg::new(self.address + 0x1ec) } }
    pub const fn ext_wakeup_st(self) -> Reg<ExtWakeupSt, R> { unsafe { Reg::new(self.address + 0x1f0) } }
    pub const fn ext_wakeup_cntl(self) -> Reg<ExtWakeupCntl, RW> { unsafe { Reg::new(self.address + 0x1f4) } }
    pub const fn sdio_wakeup_cntl(self) -> Reg<SdioWakeupCntl, RW> { unsafe { Reg::new(self.address + 0x1f8) } }
    pub const fn xtal_slp(self) -> Reg<XtalSlp, RW> { unsafe { Reg::new(self.address + 0x1fc) } }
    pub const fn cpu_sw_stall(self) -> Reg<CpuSwStall, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn dcm_ctrl(self) -> Reg<DcmCtrl, RW> { unsafe { Reg::new(self.address + 0x204) } }
    pub const fn dcm_wait_delay(self) -> Reg<DcmWaitDelay, RW> { unsafe { Reg::new(self.address + 0x208) } }
    pub const fn vddbat_cfg(self) -> Reg<VddbatCfg, RW> { unsafe { Reg::new(self.address + 0x20c) } }
    pub const fn touch_pwr_cntl(self) -> Reg<TouchPwrCntl, RW> { unsafe { Reg::new(self.address + 0x210) } }
    pub const fn rdn_eco(self) -> Reg<RdnEco, RW> { unsafe { Reg::new(self.address + 0x214) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveDigPower(pub u32);

impl HpActiveDigPower {
    pub const fn hp_active_dcdc_switch_pd_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_active_dcdc_switch_pd_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_active_hp_mem_dslp(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_active_hp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_active_pd_hp_mem_pd_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_hp_active_pd_hp_mem_pd_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn hp_active_pd_cnnt_pd_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_active_pd_cnnt_pd_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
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
    pub const fn hp_active_hp_power_det_bypass(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_hp_active_hp_power_det_bypass(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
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
    pub const fn hp_active_i2c_iso_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_active_i2c_iso_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_active_i2c_retention(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_active_i2c_retention(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_active_xpd_pll_i2c(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_active_xpd_pll_i2c(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_active_xpd_pll(self) -> u32 { get(self.0, 27, 4) }
    pub const fn set_hp_active_xpd_pll(&mut self, value: u32) { set(&mut self.0, 27, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpActiveBias(pub u32);

impl HpActiveBias {
    pub const fn hp_active_dcm_vset(self) -> u32 { get(self.0, 18, 5) }
    pub const fn set_hp_active_dcm_vset(&mut self, value: u32) { set(&mut self.0, 18, 5, value) }
    pub const fn hp_active_dcm_mode(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_hp_active_dcm_mode(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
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
    pub const fn hp_active_hp_regulator_drv_b(self) -> u32 { get(self.0, 26, 6) }
    pub const fn set_hp_active_hp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 26, 6, value) }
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
    pub const fn hp_modem_dcdc_switch_pd_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_modem_dcdc_switch_pd_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_hp_modem_hp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_hp_modem_pd_hp_mem_pd_en(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn set_hp_modem_pd_hp_wifi_pd_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_hp_modem_pd_hp_cpu_pd_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_hp_modem_pd_cnnt_pd_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_hp_modem_pd_top_pd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemIcgHpFunc(pub u32);

impl HpModemIcgHpFunc {
    pub const fn set_hp_modem_dig_icg_func_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemIcgHpApb(pub u32);

impl HpModemIcgHpApb {
    pub const fn set_hp_modem_dig_icg_apb_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemIcgModem(pub u32);

impl HpModemIcgModem {
    pub const fn set_hp_modem_dig_icg_modem_code(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemHpSysCntl(pub u32);

impl HpModemHpSysCntl {
    pub const fn set_hp_modem_hp_power_det_bypass(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_hp_modem_uart_wakeup_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_hp_modem_lp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_hp_modem_hp_pad_hold_all(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_hp_modem_dig_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_hp_modem_dig_pause_wdt(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_hp_modem_dig_cpu_stall(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemHpCkPower(pub u32);

impl HpModemHpCkPower {
    pub const fn set_hp_modem_i2c_iso_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_hp_modem_i2c_retention(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_hp_modem_xpd_pll_i2c(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn set_hp_modem_xpd_pll(&mut self, value: u32) { set(&mut self.0, 27, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemBias(pub u32);

impl HpModemBias {
    pub const fn set_hp_modem_dcm_vset(&mut self, value: u32) { set(&mut self.0, 18, 5, value) }
    pub const fn set_hp_modem_dcm_mode(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
    pub const fn set_hp_modem_xpd_bias(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_hp_modem_dbg_atten(&mut self, value: u32) { set(&mut self.0, 26, 4, value) }
    pub const fn set_hp_modem_pd_cur(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_hp_modem_bias_sleep(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemBackup(pub u32);

impl HpModemBackup {
    pub const fn set_hp_sleep2modem_backup_modem_clk_code(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn set_hp_modem_retention_mode(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_hp_sleep2modem_retention_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_hp_sleep2modem_backup_clk_sel(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn set_hp_sleep2modem_backup_mode(&mut self, value: u32) { set(&mut self.0, 20, 3, value) }
    pub const fn set_hp_sleep2modem_backup_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemBackupClk(pub u32);

impl HpModemBackupClk {
    pub const fn set_hp_modem_backup_icg_func_en(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemSysclk(pub u32);

impl HpModemSysclk {
    pub const fn set_hp_modem_dig_sys_clk_no_div(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_hp_modem_icg_sys_clock_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_hp_modem_sys_clk_slp_sel(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_hp_modem_icg_slp_sel(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_hp_modem_dig_sys_clk_sel(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemHpRegulator0(pub u32);

impl HpModemHpRegulator0 {
    pub const fn set_hp_modem_hp_regulator_slp_mem_xpd(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_hp_modem_hp_regulator_slp_logic_xpd(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_hp_modem_hp_regulator_xpd(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_hp_modem_hp_regulator_slp_mem_dbias(&mut self, value: u32) { set(&mut self.0, 19, 4, value) }
    pub const fn set_hp_modem_hp_regulator_slp_logic_dbias(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn set_hp_modem_hp_regulator_dbias(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemHpRegulator1(pub u32);

impl HpModemHpRegulator1 {
    pub const fn set_hp_modem_hp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 8, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpModemXtal(pub u32);

impl HpModemXtal {
    pub const fn set_hp_modem_xpd_xtal(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepDigPower(pub u32);

impl HpSleepDigPower {
    pub const fn hp_sleep_dcdc_switch_pd_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_sleep_dcdc_switch_pd_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_sleep_hp_mem_dslp(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_sleep_hp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_sleep_pd_hp_mem_pd_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_hp_sleep_pd_hp_mem_pd_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn hp_sleep_pd_cnnt_pd_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_sleep_pd_cnnt_pd_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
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
    pub const fn hp_sleep_hp_power_det_bypass(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_hp_sleep_hp_power_det_bypass(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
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
    pub const fn hp_sleep_i2c_iso_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_hp_sleep_i2c_iso_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn hp_sleep_i2c_retention(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_hp_sleep_i2c_retention(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn hp_sleep_xpd_pll_i2c(self) -> u32 { get(self.0, 23, 4) }
    pub const fn set_hp_sleep_xpd_pll_i2c(&mut self, value: u32) { set(&mut self.0, 23, 4, value) }
    pub const fn hp_sleep_xpd_pll(self) -> u32 { get(self.0, 27, 4) }
    pub const fn set_hp_sleep_xpd_pll(&mut self, value: u32) { set(&mut self.0, 27, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepBias(pub u32);

impl HpSleepBias {
    pub const fn hp_sleep_dcm_vset(self) -> u32 { get(self.0, 18, 5) }
    pub const fn set_hp_sleep_dcm_vset(&mut self, value: u32) { set(&mut self.0, 18, 5, value) }
    pub const fn hp_sleep_dcm_mode(self) -> u32 { get(self.0, 23, 2) }
    pub const fn set_hp_sleep_dcm_mode(&mut self, value: u32) { set(&mut self.0, 23, 2, value) }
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
    pub const fn hp_sleep_hp_regulator_drv_b(self) -> u32 { get(self.0, 26, 6) }
    pub const fn set_hp_sleep_hp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 26, 6, value) }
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
    pub const fn hp_sleep_lp_regulator_drv_b(self) -> u32 { get(self.0, 26, 6) }
    pub const fn set_hp_sleep_lp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 26, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepLpDigPower(pub u32);

impl HpSleepLpDigPower {
    pub const fn hp_sleep_lp_pad_slp_sel(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_hp_sleep_lp_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hp_sleep_bod_source_sel(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_sleep_bod_source_sel(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn hp_sleep_vddbat_mode(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_hp_sleep_vddbat_mode(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn hp_sleep_lp_mem_dslp(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_hp_sleep_lp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sleep_pd_lp_peri_pd_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sleep_pd_lp_peri_pd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpSleepLpCkPower(pub u32);

impl HpSleepLpCkPower {
    pub const fn hp_sleep_xpd_lppll(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hp_sleep_xpd_lppll(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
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
    pub const fn lp_sleep_lp_regulator_drv_b(self) -> u32 { get(self.0, 26, 6) }
    pub const fn set_lp_sleep_lp_regulator_drv_b(&mut self, value: u32) { set(&mut self.0, 26, 6, value) }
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
    pub const fn lp_sleep_lp_pad_slp_sel(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_sleep_lp_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn lp_sleep_bod_source_sel(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lp_sleep_bod_source_sel(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn lp_sleep_vddbat_mode(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_lp_sleep_vddbat_mode(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn lp_sleep_lp_mem_dslp(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_sleep_lp_mem_dslp(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_sleep_pd_lp_peri_pd_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_sleep_pd_lp_peri_pd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSleepLpCkPower(pub u32);

impl LpSleepLpCkPower {
    pub const fn lp_sleep_xpd_lppll(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lp_sleep_xpd_lppll(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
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
    pub const fn tie_low_cali_xtal_icg(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tie_low_cali_xtal_icg(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_tie_low_global_cpll_icg(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_tie_low_global_spll_icg(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_tie_low_global_apll_icg(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_tie_low_global_sdiopll_icg(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_tie_low_global_xtal_icg(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_tie_low_i2c_retention(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_tie_low_xpd_cpll_i2c(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_tie_low_xpd_spll_i2c(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_tie_low_xpd_apll_i2c(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_tie_low_xpd_sdiopll_i2c(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_tie_low_xpd_cpll(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_tie_low_xpd_spll(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_tie_low_xpd_apll(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_tie_low_xpd_sdiopll(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_tie_low_xpd_xtal(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn tie_high_cali_xtal_icg(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_tie_high_cali_xtal_icg(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_tie_high_global_cpll_icg(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_tie_high_global_spll_icg(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_tie_high_global_apll_icg(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_tie_high_global_sdiopll_icg(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_tie_high_global_xtal_icg(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_tie_high_i2c_retention(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_tie_high_xpd_cpll_i2c(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_tie_high_xpd_spll_i2c(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_tie_high_xpd_apll_i2c(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_tie_high_xpd_sdiopll_i2c(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_tie_high_xpd_cpll(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_tie_high_xpd_spll(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_tie_high_xpd_apll(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_tie_high_xpd_sdiopll(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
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
    pub const fn pad_slp_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn lp_pad_hold_all(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn hp_pad_hold_all(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tie_high_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_tie_low_pad_slp_sel(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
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
    pub const fn dg_lp_powerdown_timer(self) -> u32 { get(self.0, 5, 9) }
    pub const fn set_dg_lp_powerdown_timer(&mut self, value: u32) { set(&mut self.0, 5, 9, value) }
    pub const fn dg_lp_powerup_timer(self) -> u32 { get(self.0, 14, 9) }
    pub const fn set_dg_lp_powerup_timer(&mut self, value: u32) { set(&mut self.0, 14, 9, value) }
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
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdCnntCntl(pub u32);

impl PowerPdCnntCntl {
    pub const fn force_cnnt_reset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_cnnt_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_cnnt_iso(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_cnnt_iso(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_cnnt_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_cnnt_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_cnnt_no_reset(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_cnnt_no_reset(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_cnnt_no_iso(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_cnnt_no_iso(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_cnnt_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_cnnt_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdHpmemCntl(pub u32);

impl PowerPdHpmemCntl {
    pub const fn force_hp_mem_reset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_hp_mem_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_hp_mem_iso(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_hp_mem_iso(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_hp_mem_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_hp_mem_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_hp_mem_no_reset(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_hp_mem_no_reset(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_hp_mem_no_iso(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_hp_mem_no_iso(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_hp_mem_pd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_hp_mem_pd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdTopMask(pub u32);

impl PowerPdTopMask {
    pub const fn xpd_top_mask(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_xpd_top_mask(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn pd_top_mask(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pd_top_mask(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdCnntMask(pub u32);

impl PowerPdCnntMask {
    pub const fn xpd_cnnt_mask(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_xpd_cnnt_mask(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn pd_cnnt_mask(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pd_cnnt_mask(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerPdHpmemMask(pub u32);

impl PowerPdHpmemMask {
    pub const fn xpd_hp_mem_mask(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_xpd_hp_mem_mask(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn pd_hp_mem_mask(self) -> u32 { get(self.0, 26, 6) }
    pub const fn set_pd_hp_mem_mask(&mut self, value: u32) { set(&mut self.0, 26, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowerDcdcSwitch(pub u32);

impl PowerDcdcSwitch {
    pub const fn force_dcdc_switch_pu(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_dcdc_switch_pu(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_dcdc_switch_pd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_dcdc_switch_pd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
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
pub struct PowerPdLpperiMask(pub u32);

impl PowerPdLpperiMask {
    pub const fn xpd_lp_peri_mask(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_xpd_lp_peri_mask(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn pd_lp_peri_mask(self) -> u32 { get(self.0, 27, 5) }
    pub const fn set_pd_lp_peri_mask(&mut self, value: u32) { set(&mut self.0, 27, 5, value) }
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
pub struct PowerCkWaitCntl(pub u32);

impl PowerCkWaitCntl {
    pub const fn pmu_wait_xtl_stable(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_pmu_wait_xtl_stable(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn pmu_wait_pll_stable(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_pmu_wait_pll_stable(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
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
    pub const fn wakeup_ena(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_wakeup_ena(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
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
pub struct SlpWakeupCntl8(pub u32);

impl SlpWakeupCntl8 {
    pub const fn lp_lite_wakeup_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_lite_wakeup_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupStatus0(pub u32);

impl SlpWakeupStatus0 {
    pub const fn wakeup_cause(self) -> u32 { get(self.0, 0, 31) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupStatus1(pub u32);

impl SlpWakeupStatus1 {
    pub const fn reject_cause(self) -> u32 { get(self.0, 0, 31) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlpWakeupStatus2(pub u32);

impl SlpWakeupStatus2 {
    pub const fn lp_lite_wakeup_cause(self) -> bool { get(self.0, 31, 1) != 0 }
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
    pub const fn mspi_phy_xpd(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_mspi_phy_xpd(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn sdio_pll_xpd(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_sdio_pll_xpd(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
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
    pub const fn _0p1a_cnt_target0_reach_0_hp_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_0p1a_cnt_target0_reach_0_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn _0p1a_cnt_target1_reach_0_hp_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_0p1a_cnt_target1_reach_0_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn _0p1a_cnt_target0_reach_1_hp_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_0p1a_cnt_target0_reach_1_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn _0p1a_cnt_target1_reach_1_hp_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_0p1a_cnt_target1_reach_1_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn _0p2a_cnt_target0_reach_0_hp_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_0p2a_cnt_target0_reach_0_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn _0p2a_cnt_target1_reach_0_hp_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_0p2a_cnt_target1_reach_0_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn _0p2a_cnt_target0_reach_1_hp_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_0p2a_cnt_target0_reach_1_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn _0p2a_cnt_target1_reach_1_hp_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_0p2a_cnt_target1_reach_1_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn _0p3a_cnt_target0_reach_0_hp_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_0p3a_cnt_target0_reach_0_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn _0p3a_cnt_target1_reach_0_hp_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_0p3a_cnt_target1_reach_0_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn _0p3a_cnt_target0_reach_1_hp_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_0p3a_cnt_target0_reach_1_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn _0p3a_cnt_target1_reach_1_hp_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_0p3a_cnt_target1_reach_1_hp_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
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
    pub const fn _0p1a_cnt_target0_reach_0_hp_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn _0p1a_cnt_target1_reach_0_hp_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn _0p1a_cnt_target0_reach_1_hp_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn _0p1a_cnt_target1_reach_1_hp_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn _0p2a_cnt_target0_reach_0_hp_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn _0p2a_cnt_target1_reach_0_hp_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn _0p2a_cnt_target0_reach_1_hp_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn _0p2a_cnt_target1_reach_1_hp_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn _0p3a_cnt_target0_reach_0_hp_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn _0p3a_cnt_target1_reach_0_hp_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn _0p3a_cnt_target0_reach_1_hp_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn _0p3a_cnt_target1_reach_1_hp_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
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
    pub const fn _0p1a_cnt_target0_reach_0_hp_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_0p1a_cnt_target0_reach_0_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn _0p1a_cnt_target1_reach_0_hp_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_0p1a_cnt_target1_reach_0_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn _0p1a_cnt_target0_reach_1_hp_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_0p1a_cnt_target0_reach_1_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn _0p1a_cnt_target1_reach_1_hp_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_0p1a_cnt_target1_reach_1_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn _0p2a_cnt_target0_reach_0_hp_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_0p2a_cnt_target0_reach_0_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn _0p2a_cnt_target1_reach_0_hp_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_0p2a_cnt_target1_reach_0_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn _0p2a_cnt_target0_reach_1_hp_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_0p2a_cnt_target0_reach_1_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn _0p2a_cnt_target1_reach_1_hp_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_0p2a_cnt_target1_reach_1_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn _0p3a_cnt_target0_reach_0_hp_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_0p3a_cnt_target0_reach_0_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn _0p3a_cnt_target1_reach_0_hp_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_0p3a_cnt_target1_reach_0_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn _0p3a_cnt_target0_reach_1_hp_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_0p3a_cnt_target0_reach_1_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn _0p3a_cnt_target1_reach_1_hp_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_0p3a_cnt_target1_reach_1_hp_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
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
    pub const fn set_0p1a_cnt_target0_reach_0_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_0p1a_cnt_target1_reach_0_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_0p1a_cnt_target0_reach_1_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_0p1a_cnt_target1_reach_1_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_0p2a_cnt_target0_reach_0_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_0p2a_cnt_target1_reach_0_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_0p2a_cnt_target0_reach_1_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_0p2a_cnt_target1_reach_1_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_0p3a_cnt_target0_reach_0_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_0p3a_cnt_target1_reach_0_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_0p3a_cnt_target0_reach_1_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_0p3a_cnt_target1_reach_1_hp_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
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
    pub const fn lp_cpu_sleep_reject_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_lp_cpu_sleep_reject_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn _0p1a_cnt_target0_reach_0_lp_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_0p1a_cnt_target0_reach_0_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn _0p1a_cnt_target1_reach_0_lp_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_0p1a_cnt_target1_reach_0_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn _0p1a_cnt_target0_reach_1_lp_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_0p1a_cnt_target0_reach_1_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn _0p1a_cnt_target1_reach_1_lp_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_0p1a_cnt_target1_reach_1_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn _0p2a_cnt_target0_reach_0_lp_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_0p2a_cnt_target0_reach_0_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn _0p2a_cnt_target1_reach_0_lp_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_0p2a_cnt_target1_reach_0_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn _0p2a_cnt_target0_reach_1_lp_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_0p2a_cnt_target0_reach_1_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn _0p2a_cnt_target1_reach_1_lp_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_0p2a_cnt_target1_reach_1_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn _0p3a_cnt_target0_reach_0_lp_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_0p3a_cnt_target0_reach_0_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn _0p3a_cnt_target1_reach_0_lp_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_0p3a_cnt_target1_reach_0_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn _0p3a_cnt_target0_reach_1_lp_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_0p3a_cnt_target0_reach_1_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn _0p3a_cnt_target1_reach_1_lp_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_0p3a_cnt_target1_reach_1_lp_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lp_cpu_wakeup_int_raw(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_cpu_wakeup_int_raw(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn sleep_switch_active_end_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_sleep_switch_active_end_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn active_switch_sleep_end_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_active_switch_sleep_end_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn sleep_switch_active_start_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_sleep_switch_active_start_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn active_switch_sleep_start_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_active_switch_sleep_start_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sw_trigger_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sw_trigger_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntSt(pub u32);

impl LpIntSt {
    pub const fn lp_cpu_sleep_reject_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn _0p1a_cnt_target0_reach_0_lp_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn _0p1a_cnt_target1_reach_0_lp_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn _0p1a_cnt_target0_reach_1_lp_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn _0p1a_cnt_target1_reach_1_lp_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn _0p2a_cnt_target0_reach_0_lp_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn _0p2a_cnt_target1_reach_0_lp_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn _0p2a_cnt_target0_reach_1_lp_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn _0p2a_cnt_target1_reach_1_lp_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn _0p3a_cnt_target0_reach_0_lp_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn _0p3a_cnt_target1_reach_0_lp_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn _0p3a_cnt_target0_reach_1_lp_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn _0p3a_cnt_target1_reach_1_lp_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn lp_cpu_wakeup_int_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn sleep_switch_active_end_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn active_switch_sleep_end_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn sleep_switch_active_start_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn active_switch_sleep_start_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn hp_sw_trigger_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntEna(pub u32);

impl LpIntEna {
    pub const fn lp_cpu_sleep_reject_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_lp_cpu_sleep_reject_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn _0p1a_cnt_target0_reach_0_lp_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_0p1a_cnt_target0_reach_0_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn _0p1a_cnt_target1_reach_0_lp_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_0p1a_cnt_target1_reach_0_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn _0p1a_cnt_target0_reach_1_lp_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_0p1a_cnt_target0_reach_1_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn _0p1a_cnt_target1_reach_1_lp_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_0p1a_cnt_target1_reach_1_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn _0p2a_cnt_target0_reach_0_lp_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_0p2a_cnt_target0_reach_0_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn _0p2a_cnt_target1_reach_0_lp_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_0p2a_cnt_target1_reach_0_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn _0p2a_cnt_target0_reach_1_lp_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_0p2a_cnt_target0_reach_1_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn _0p2a_cnt_target1_reach_1_lp_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_0p2a_cnt_target1_reach_1_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn _0p3a_cnt_target0_reach_0_lp_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_0p3a_cnt_target0_reach_0_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn _0p3a_cnt_target1_reach_0_lp_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_0p3a_cnt_target1_reach_0_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn _0p3a_cnt_target0_reach_1_lp_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_0p3a_cnt_target0_reach_1_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn _0p3a_cnt_target1_reach_1_lp_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_0p3a_cnt_target1_reach_1_lp_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lp_cpu_wakeup_int_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_cpu_wakeup_int_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn sleep_switch_active_end_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_sleep_switch_active_end_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn active_switch_sleep_end_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_active_switch_sleep_end_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn sleep_switch_active_start_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_sleep_switch_active_start_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn active_switch_sleep_start_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_active_switch_sleep_start_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn hp_sw_trigger_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hp_sw_trigger_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpIntClr(pub u32);

impl LpIntClr {
    pub const fn set_lp_cpu_sleep_reject_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_0p1a_cnt_target0_reach_0_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_0p1a_cnt_target1_reach_0_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_0p1a_cnt_target0_reach_1_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_0p1a_cnt_target1_reach_1_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_0p2a_cnt_target0_reach_0_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_0p2a_cnt_target1_reach_0_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_0p2a_cnt_target0_reach_1_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_0p2a_cnt_target1_reach_1_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_0p3a_cnt_target0_reach_0_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_0p3a_cnt_target1_reach_0_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_0p3a_cnt_target0_reach_1_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_0p3a_cnt_target1_reach_1_lp_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_lp_cpu_wakeup_int_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_sleep_switch_active_end_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_active_switch_sleep_end_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_sleep_switch_active_start_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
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
    pub const fn set_lp_cpu_sleep_req(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCpuPwr2(pub u32);

impl LpCpuPwr2 {
    pub const fn lp_cpu_wakeup_en(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_lp_cpu_wakeup_en(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCpuPwr3(pub u32);

impl LpCpuPwr3 {
    pub const fn lp_cpu_wakeup_cause(self) -> u32 { get(self.0, 0, 31) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCpuPwr4(pub u32);

impl LpCpuPwr4 {
    pub const fn lp_cpu_reject_en(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_lp_cpu_reject_en(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCpuPwr5(pub u32);

impl LpCpuPwr5 {
    pub const fn lp_cpu_reject_cause(self) -> u32 { get(self.0, 0, 31) }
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
    pub const fn enable_cali_pmu_cntl(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_enable_cali_pmu_cntl(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pmu_main_last_st_state(self) -> u32 { get(self.0, 11, 7) }
    pub const fn pmu_main_tar_st_state(self) -> u32 { get(self.0, 18, 7) }
    pub const fn pmu_main_cur_st_state(self) -> u32 { get(self.0, 25, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PwrState(pub u32);

impl PwrState {
    pub const fn pmu_backup_st_state(self) -> u32 { get(self.0, 13, 5) }
    pub const fn pmu_lp_pwr_st_state(self) -> u32 { get(self.0, 18, 5) }
    pub const fn pmu_hp_pwr_st_state(self) -> u32 { get(self.0, 23, 9) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkState0(pub u32);

impl ClkState0 {
    pub const fn stable_xpd_pll_state(self) -> u32 { get(self.0, 0, 3) }
    pub const fn stable_xpd_xtal_state(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn pmu_ana_xpd_pll_i2c_state(self) -> u32 { get(self.0, 4, 3) }
    pub const fn pmu_sys_clk_slp_sel_state(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn pmu_sys_clk_sel_state(self) -> u32 { get(self.0, 11, 2) }
    pub const fn pmu_sys_clk_no_div_state(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn pmu_icg_sys_clk_en_state(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn pmu_icg_modem_switch_state(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn pmu_icg_modem_code_state(self) -> u32 { get(self.0, 16, 2) }
    pub const fn pmu_icg_slp_sel_state(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn pmu_icg_global_xtal_state(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn pmu_icg_global_pll_state(self) -> u32 { get(self.0, 20, 4) }
    pub const fn pmu_ana_i2c_iso_en_state(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn pmu_ana_i2c_retention_state(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn pmu_ana_xpd_pll_state(self) -> u32 { get(self.0, 27, 4) }
    pub const fn pmu_ana_xpd_xtal_state(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkState1(pub u32);

impl ClkState1 {
    pub const fn pmu_icg_func_en_state(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkState2(pub u32);

impl ClkState2 {
    pub const fn pmu_icg_apb_en_state(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtLdoP00pa(pub u32);

impl ExtLdoP00pa {
    pub const fn _0pa_force_tieh_sel_0(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_0pa_force_tieh_sel_0(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn _0pa_xpd_0(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_0pa_xpd_0(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn _0pa_tieh_sel_0(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_0pa_tieh_sel_0(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn _0pa_tieh_pos_en_0(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_0pa_tieh_pos_en_0(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn _0pa_tieh_neg_en_0(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_0pa_tieh_neg_en_0(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn _0pa_tieh_0(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_0pa_tieh_0(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn _0pa_target1_0(self) -> u32 { get(self.0, 15, 8) }
    pub const fn set_0pa_target1_0(&mut self, value: u32) { set(&mut self.0, 15, 8, value) }
    pub const fn _0pa_target0_0(self) -> u32 { get(self.0, 23, 8) }
    pub const fn set_0pa_target0_0(&mut self, value: u32) { set(&mut self.0, 23, 8, value) }
    pub const fn _0pa_ldo_cnt_prescaler_sel_0(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_0pa_ldo_cnt_prescaler_sel_0(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtLdoP00paAna(pub u32);

impl ExtLdoP00paAna {
    pub const fn ana_0pa_mul_0(self) -> u32 { get(self.0, 23, 3) }
    pub const fn set_ana_0pa_mul_0(&mut self, value: u32) { set(&mut self.0, 23, 3, value) }
    pub const fn ana_0pa_en_vdet_0(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ana_0pa_en_vdet_0(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ana_0pa_en_cur_lim_0(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ana_0pa_en_cur_lim_0(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ana_0pa_dref_0(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_ana_0pa_dref_0(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtLdoP10pa(pub u32);

impl ExtLdoP10pa {
    pub const fn _0pa_force_tieh_sel_1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_0pa_force_tieh_sel_1(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn _0pa_xpd_1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_0pa_xpd_1(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn _0pa_tieh_sel_1(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_0pa_tieh_sel_1(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn _0pa_tieh_pos_en_1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_0pa_tieh_pos_en_1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn _0pa_tieh_neg_en_1(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_0pa_tieh_neg_en_1(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn _0pa_tieh_1(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_0pa_tieh_1(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn _0pa_target1_1(self) -> u32 { get(self.0, 15, 8) }
    pub const fn set_0pa_target1_1(&mut self, value: u32) { set(&mut self.0, 15, 8, value) }
    pub const fn _0pa_target0_1(self) -> u32 { get(self.0, 23, 8) }
    pub const fn set_0pa_target0_1(&mut self, value: u32) { set(&mut self.0, 23, 8, value) }
    pub const fn _0pa_ldo_cnt_prescaler_sel_1(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_0pa_ldo_cnt_prescaler_sel_1(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtLdoP10paAna(pub u32);

impl ExtLdoP10paAna {
    pub const fn ana_0pa_mul_1(self) -> u32 { get(self.0, 23, 3) }
    pub const fn set_ana_0pa_mul_1(&mut self, value: u32) { set(&mut self.0, 23, 3, value) }
    pub const fn ana_0pa_en_vdet_1(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ana_0pa_en_vdet_1(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ana_0pa_en_cur_lim_1(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ana_0pa_en_cur_lim_1(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ana_0pa_dref_1(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_ana_0pa_dref_1(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtWakeupLv(pub u32);

impl ExtWakeupLv {
    pub const fn ext_wakeup_lv(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ext_wakeup_lv(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtWakeupSel(pub u32);

impl ExtWakeupSel {
    pub const fn ext_wakeup_sel(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ext_wakeup_sel(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtWakeupSt(pub u32);

impl ExtWakeupSt {
    pub const fn ext_wakeup_status(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtWakeupCntl(pub u32);

impl ExtWakeupCntl {
    pub const fn ext_wakeup_status_clr(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ext_wakeup_status_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ext_wakeup_filter(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ext_wakeup_filter(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioWakeupCntl(pub u32);

impl SdioWakeupCntl {
    pub const fn sdio_act_dnum(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_sdio_act_dnum(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtalSlp(pub u32);

impl XtalSlp {
    pub const fn xtal_slp_cnt_target(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_xtal_slp_cnt_target(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuSwStall(pub u32);

impl CpuSwStall {
    pub const fn hpcore1_sw_stall_code(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_hpcore1_sw_stall_code(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn hpcore0_sw_stall_code(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hpcore0_sw_stall_code(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DcmCtrl(pub u32);

impl DcmCtrl {
    pub const fn set_dcdc_on_req(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_dcdc_off_req(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_dcdc_lightslp_req(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_dcdc_deepslp_req(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dcdc_done_force(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dcdc_done_force(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn dcdc_on_force_pu(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_dcdc_on_force_pu(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn dcdc_on_force_pd(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_dcdc_on_force_pd(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn dcdc_fb_res_force_pu(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_dcdc_fb_res_force_pu(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn dcdc_fb_res_force_pd(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_dcdc_fb_res_force_pd(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn dcdc_ls_force_pu(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_dcdc_ls_force_pu(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dcdc_ls_force_pd(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_dcdc_ls_force_pd(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn dcdc_ds_force_pu(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_dcdc_ds_force_pu(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn dcdc_ds_force_pd(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_dcdc_ds_force_pd(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn dcm_cur_st(self) -> u32 { get(self.0, 16, 8) }
    pub const fn dcdc_en_amux_test(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_dcdc_en_amux_test(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DcmWaitDelay(pub u32);

impl DcmWaitDelay {
    pub const fn dcdc_pre_delay(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_dcdc_pre_delay(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn dcdc_res_off_delay(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_dcdc_res_off_delay(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn dcdc_stable_delay(self) -> u32 { get(self.0, 16, 10) }
    pub const fn set_dcdc_stable_delay(&mut self, value: u32) { set(&mut self.0, 16, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VddbatCfg(pub u32);

impl VddbatCfg {
    pub const fn ana_vddbat_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_vddbat_sw_update(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TouchPwrCntl(pub u32);

impl TouchPwrCntl {
    pub const fn touch_wait_cycles(self) -> u32 { get(self.0, 5, 9) }
    pub const fn set_touch_wait_cycles(&mut self, value: u32) { set(&mut self.0, 5, 9, value) }
    pub const fn touch_sleep_cycles(self) -> u32 { get(self.0, 14, 16) }
    pub const fn set_touch_sleep_cycles(&mut self, value: u32) { set(&mut self.0, 14, 16, value) }
    pub const fn touch_force_done(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_touch_force_done(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn touch_sleep_timer_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_touch_sleep_timer_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEco(pub u32);

impl RdnEco {
    pub const fn pmu_rdn_eco_result(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn pmu_rdn_eco_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_pmu_rdn_eco_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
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
