/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lp_system_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpSystem {
    address: usize,
}

impl LpSystem {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn lp_sys_ver_date(self) -> Reg<LpSysVerDate, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn clk_sel_ctrl(self) -> Reg<ClkSelCtrl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn sys_ctrl(self) -> Reg<SysCtrl, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn lp_clk_ctrl(self) -> Reg<LpClkCtrl, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn lp_rst_ctrl(self) -> Reg<LpRstCtrl, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn lp_core_boot_addr(self) -> Reg<LpCoreBootAddr, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn ext_wakeup1(self) -> Reg<ExtWakeup1, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn ext_wakeup1_status(self) -> Reg<ExtWakeup1Status, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn lp_tcm_pwr_ctrl(self) -> Reg<LpTcmPwrCtrl, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn boot_addr_hp_lp_reg(self) -> Reg<BootAddrHpLpReg, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn lp_store(self, n: usize) -> Reg<LpStore, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x2c + n * 0x4) } }
    pub const fn lp_probea_ctrl(self) -> Reg<LpProbeaCtrl, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn lp_probeb_ctrl(self) -> Reg<LpProbebCtrl, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn lp_probe_out(self) -> Reg<LpProbeOut, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn f2s_apb_brg_cntl(self) -> Reg<F2sApbBrgCntl, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn usb_ctrl(self) -> Reg<UsbCtrl, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn ana_xpd_pad_group(self) -> Reg<AnaXpdPadGroup, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn lp_tcm_ram_rdn_eco_cs(self) -> Reg<LpTcmRamRdnEcoCs, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn lp_tcm_ram_rdn_eco_low(self) -> Reg<LpTcmRamRdnEcoLow, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn lp_tcm_ram_rdn_eco_high(self) -> Reg<LpTcmRamRdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn lp_tcm_rom_rdn_eco_cs(self) -> Reg<LpTcmRomRdnEcoCs, RW> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn lp_tcm_rom_rdn_eco_low(self) -> Reg<LpTcmRomRdnEcoLow, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn lp_tcm_rom_rdn_eco_high(self) -> Reg<LpTcmRomRdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn hp_root_clk_ctrl(self) -> Reg<HpRootClkCtrl, RW> { unsafe { Reg::new(self.address + 0x130) } }
    pub const fn lp_pmu_rdn_eco_low(self) -> Reg<LpPmuRdnEcoLow, RW> { unsafe { Reg::new(self.address + 0x138) } }
    pub const fn lp_pmu_rdn_eco_high(self) -> Reg<LpPmuRdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0x13c) } }
    pub const fn pad_comp(self, n: usize) -> Reg<PadComp, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x148 + n * 0x4) } }
    pub const fn backup_dma_cfg0(self) -> Reg<BackupDmaCfg0, RW> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn backup_dma_cfg1(self) -> Reg<BackupDmaCfg1, RW> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn backup_dma_cfg2(self) -> Reg<BackupDmaCfg2, RW> { unsafe { Reg::new(self.address + 0x15c) } }
    pub const fn boot_addr_hp_core1(self) -> Reg<BootAddrHpCore1, RW> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn lp_addrhole_addr(self) -> Reg<LpAddrholeAddr, R> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn lp_addrhole_info(self) -> Reg<LpAddrholeInfo, R> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn hp_mem_aux_ctrl(self) -> Reg<HpMemAuxCtrl, RW> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn lp_mem_aux_ctrl(self) -> Reg<LpMemAuxCtrl, RW> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn hp_rom_aux_ctrl(self) -> Reg<HpRomAuxCtrl, RW> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn lp_rom_aux_ctrl(self) -> Reg<LpRomAuxCtrl, RW> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn lp_cpu_dbg_pc(self) -> Reg<LpCpuDbgPc, R> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn lp_cpu_exc_pc(self) -> Reg<LpCpuExcPc, R> { unsafe { Reg::new(self.address + 0x194) } }
    pub const fn idbus_addrhole_addr(self) -> Reg<IdbusAddrholeAddr, R> { unsafe { Reg::new(self.address + 0x198) } }
    pub const fn idbus_addrhole_info(self) -> Reg<IdbusAddrholeInfo, R> { unsafe { Reg::new(self.address + 0x19c) } }
    pub const fn hp_por_rst_bypass_ctrl(self) -> Reg<HpPorRstBypassCtrl, RW> { unsafe { Reg::new(self.address + 0x1a0) } }
    pub const fn rng_data(self) -> Reg<RngData, R> { unsafe { Reg::new(self.address + 0x1a4) } }
    pub const fn lp_core_ahb_timeout(self) -> Reg<LpCoreAhbTimeout, RW> { unsafe { Reg::new(self.address + 0x1b0) } }
    pub const fn lp_core_ibus_timeout(self) -> Reg<LpCoreIbusTimeout, RW> { unsafe { Reg::new(self.address + 0x1b4) } }
    pub const fn lp_core_dbus_timeout(self) -> Reg<LpCoreDbusTimeout, RW> { unsafe { Reg::new(self.address + 0x1b8) } }
    pub const fn lp_core_err_resp_dis(self) -> Reg<LpCoreErrRespDis, RW> { unsafe { Reg::new(self.address + 0x1bc) } }
    pub const fn rng_cfg(self) -> Reg<RngCfg, RW> { unsafe { Reg::new(self.address + 0x1c0) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpSysVerDate(pub u32);

impl LpSysVerDate {
    pub const fn ver_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ver_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkSelCtrl(pub u32);

impl ClkSelCtrl {
    pub const fn ena_sw_sel_sys_clk(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ena_sw_sel_sys_clk(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn sw_sys_clk_src_sel(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sw_sys_clk_src_sel(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysCtrl(pub u32);

impl SysCtrl {
    pub const fn lp_core_disable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_core_disable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_sys_sw_rst(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_download_boot(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_download_boot(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dig_fib(self) -> u32 { get(self.0, 3, 8) }
    pub const fn set_dig_fib(&mut self, value: u32) { set(&mut self.0, 3, 8, value) }
    pub const fn io_mux_reset_disable(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_io_mux_reset_disable(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn ana_fib(self) -> u32 { get(self.0, 14, 7) }
    pub const fn lp_fib_sel(self) -> u32 { get(self.0, 21, 8) }
    pub const fn set_lp_fib_sel(&mut self, value: u32) { set(&mut self.0, 21, 8, value) }
    pub const fn lp_fib_bod_reset(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_lp_fib_bod_reset(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn lp_fib_super_wdt_rst(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_lp_fib_super_wdt_rst(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn lp_fib_dcdc_switch(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_lp_fib_dcdc_switch(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lp_fib_vset_enable(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_fib_vset_enable(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_lp_core_etm_wakeup_flag_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn lp_core_etm_wakeup_flag(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_core_etm_wakeup_flag(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn systimer_stall_sel(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_systimer_stall_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpClkCtrl(pub u32);

impl LpClkCtrl {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_fosc_hp_cken(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_lp_fosc_hp_cken(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpRstCtrl(pub u32);

impl LpRstCtrl {
    pub const fn ana_rst_bypass(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ana_rst_bypass(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sys_rst_bypass(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sys_rst_bypass(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn efuse_force_norst(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_efuse_force_norst(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCoreBootAddr(pub u32);

impl LpCoreBootAddr {
    pub const fn lp_cpu_boot_addr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_cpu_boot_addr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtWakeup1(pub u32);

impl ExtWakeup1 {
    pub const fn ext_wakeup1_sel(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ext_wakeup1_sel(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn set_ext_wakeup1_status_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtWakeup1Status(pub u32);

impl ExtWakeup1Status {
    pub const fn ext_wakeup1_status(self) -> u32 { get(self.0, 0, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTcmPwrCtrl(pub u32);

impl LpTcmPwrCtrl {
    pub const fn lp_tcm_rom_clk_force_on(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_lp_tcm_rom_clk_force_on(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn lp_tcm_ram_clk_force_on(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_lp_tcm_ram_clk_force_on(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootAddrHpLpReg(pub u32);

impl BootAddrHpLpReg {
    pub const fn boot_addr_hp_lp(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_boot_addr_hp_lp(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpStore(pub u32);

impl LpStore {
    pub const fn lp_scratch(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_scratch(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpProbeaCtrl(pub u32);

impl LpProbeaCtrl {
    pub const fn probe_a_mod_sel(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_probe_a_mod_sel(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn probe_a_top_sel(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_probe_a_top_sel(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn probe_l_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_probe_l_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn probe_h_sel(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_probe_h_sel(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn probe_global_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_probe_global_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpProbebCtrl(pub u32);

impl LpProbebCtrl {
    pub const fn probe_b_mod_sel(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_probe_b_mod_sel(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn probe_b_top_sel(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_probe_b_top_sel(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn probe_b_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_probe_b_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpProbeOut(pub u32);

impl LpProbeOut {
    pub const fn probe_top_out(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct F2sApbBrgCntl(pub u32);

impl F2sApbBrgCntl {
    pub const fn f2s_apb_postw_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_f2s_apb_postw_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbCtrl(pub u32);

impl UsbCtrl {
    pub const fn sw_hw_usb_phy_sel(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sw_hw_usb_phy_sel(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sw_usb_phy_sel(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sw_usb_phy_sel(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_usbotg20_wakeup_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn usbotg20_in_suspend(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_usbotg20_in_suspend(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AnaXpdPadGroup(pub u32);

impl AnaXpdPadGroup {
    pub const fn ana_reg_xpd_pad_group(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ana_reg_xpd_pad_group(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTcmRamRdnEcoCs(pub u32);

impl LpTcmRamRdnEcoCs {
    pub const fn lp_tcm_ram_rdn_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_tcm_ram_rdn_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_tcm_ram_rdn_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTcmRamRdnEcoLow(pub u32);

impl LpTcmRamRdnEcoLow {
    pub const fn lp_tcm_ram_rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_tcm_ram_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTcmRamRdnEcoHigh(pub u32);

impl LpTcmRamRdnEcoHigh {
    pub const fn lp_tcm_ram_rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_tcm_ram_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTcmRomRdnEcoCs(pub u32);

impl LpTcmRomRdnEcoCs {
    pub const fn lp_tcm_rom_rdn_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_tcm_rom_rdn_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_tcm_rom_rdn_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTcmRomRdnEcoLow(pub u32);

impl LpTcmRomRdnEcoLow {
    pub const fn lp_tcm_rom_rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_tcm_rom_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpTcmRomRdnEcoHigh(pub u32);

impl LpTcmRomRdnEcoHigh {
    pub const fn lp_tcm_rom_rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_tcm_rom_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpRootClkCtrl(pub u32);

impl HpRootClkCtrl {
    pub const fn cpu_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cpu_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sys_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sys_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpPmuRdnEcoLow(pub u32);

impl LpPmuRdnEcoLow {
    pub const fn pmu_rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_pmu_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpPmuRdnEcoHigh(pub u32);

impl LpPmuRdnEcoHigh {
    pub const fn pmu_rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_pmu_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PadComp(pub u32);

impl PadComp {
    pub const fn dref_comp(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_dref_comp(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn mode_comp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mode_comp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn xpd_comp(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_xpd_comp(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BackupDmaCfg0(pub u32);

impl BackupDmaCfg0 {
    pub const fn burst_limit_aon(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_burst_limit_aon(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn read_interval_aon(self) -> u32 { get(self.0, 5, 7) }
    pub const fn set_read_interval_aon(&mut self, value: u32) { set(&mut self.0, 5, 7, value) }
    pub const fn link_backup_tout_thres_aon(self) -> u32 { get(self.0, 12, 10) }
    pub const fn set_link_backup_tout_thres_aon(&mut self, value: u32) { set(&mut self.0, 12, 10, value) }
    pub const fn link_tout_thres_aon(self) -> u32 { get(self.0, 22, 10) }
    pub const fn set_link_tout_thres_aon(&mut self, value: u32) { set(&mut self.0, 22, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BackupDmaCfg1(pub u32);

impl BackupDmaCfg1 {
    pub const fn aon_bypass(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_aon_bypass(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BackupDmaCfg2(pub u32);

impl BackupDmaCfg2 {
    pub const fn link_addr_aon(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_link_addr_aon(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BootAddrHpCore1(pub u32);

impl BootAddrHpCore1 {
    pub const fn boot_addr_hp_core1(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_boot_addr_hp_core1(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpAddrholeAddr(pub u32);

impl LpAddrholeAddr {
    pub const fn lp_addrhole_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpAddrholeInfo(pub u32);

impl LpAddrholeInfo {
    pub const fn lp_addrhole_id(self) -> u32 { get(self.0, 0, 5) }
    pub const fn lp_addrhole_wr(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn lp_addrhole_secure(self) -> bool { get(self.0, 6, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn lp_addrhole_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_addrhole_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn idbus_addrhole_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_idbus_addrhole_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_core_ahb_timeout_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_core_ahb_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_core_ibus_timeout_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_lp_core_ibus_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_core_dbus_timeout_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_core_dbus_timeout_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn etm_task_ulp_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_etm_task_ulp_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slow_clk_tick_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slow_clk_tick_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn lp_addrhole_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn idbus_addrhole_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn lp_core_ahb_timeout_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn lp_core_ibus_timeout_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn lp_core_dbus_timeout_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn etm_task_ulp_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slow_clk_tick_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn lp_addrhole_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_addrhole_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn idbus_addrhole_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_idbus_addrhole_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_core_ahb_timeout_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_lp_core_ahb_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn lp_core_ibus_timeout_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_lp_core_ibus_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn lp_core_dbus_timeout_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_core_dbus_timeout_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn etm_task_ulp_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_etm_task_ulp_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slow_clk_tick_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slow_clk_tick_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_lp_addrhole_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_idbus_addrhole_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_lp_core_ahb_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_lp_core_ibus_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_lp_core_dbus_timeout_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_etm_task_ulp_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_slow_clk_tick_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpMemAuxCtrl(pub u32);

impl HpMemAuxCtrl {
    pub const fn hp_mem_aux_ctrl(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpMemAuxCtrl(pub u32);

impl LpMemAuxCtrl {
    pub const fn lp_mem_aux_ctrl(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_mem_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpRomAuxCtrl(pub u32);

impl HpRomAuxCtrl {
    pub const fn hp_rom_aux_ctrl(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_hp_rom_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpRomAuxCtrl(pub u32);

impl LpRomAuxCtrl {
    pub const fn lp_rom_aux_ctrl(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_lp_rom_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCpuDbgPc(pub u32);

impl LpCpuDbgPc {
    pub const fn lp_cpu_dbg_pc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCpuExcPc(pub u32);

impl LpCpuExcPc {
    pub const fn lp_cpu_exc_pc(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IdbusAddrholeAddr(pub u32);

impl IdbusAddrholeAddr {
    pub const fn idbus_addrhole_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IdbusAddrholeInfo(pub u32);

impl IdbusAddrholeInfo {
    pub const fn idbus_addrhole_id(self) -> u32 { get(self.0, 0, 5) }
    pub const fn idbus_addrhole_wr(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn idbus_addrhole_secure(self) -> bool { get(self.0, 6, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HpPorRstBypassCtrl(pub u32);

impl HpPorRstBypassCtrl {
    pub const fn hp_po_cnnt_rstn_bypass_ctrl(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_hp_po_cnnt_rstn_bypass_ctrl(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn hp_po_rstn_bypass_ctrl(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_hp_po_rstn_bypass_ctrl(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RngData(pub u32);

impl RngData {
    pub const fn rnd_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCoreAhbTimeout(pub u32);

impl LpCoreAhbTimeout {
    pub const fn lp_core_ahb_timeout_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_core_ahb_timeout_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_core_ahb_timeout_thres(self) -> u32 { get(self.0, 1, 16) }
    pub const fn set_lp_core_ahb_timeout_thres(&mut self, value: u32) { set(&mut self.0, 1, 16, value) }
    pub const fn lp2hp_ahb_timeout_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_lp2hp_ahb_timeout_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn lp2hp_ahb_timeout_thres(self) -> u32 { get(self.0, 18, 5) }
    pub const fn set_lp2hp_ahb_timeout_thres(&mut self, value: u32) { set(&mut self.0, 18, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCoreIbusTimeout(pub u32);

impl LpCoreIbusTimeout {
    pub const fn lp_core_ibus_timeout_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_core_ibus_timeout_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_core_ibus_timeout_thres(self) -> u32 { get(self.0, 1, 16) }
    pub const fn set_lp_core_ibus_timeout_thres(&mut self, value: u32) { set(&mut self.0, 1, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCoreDbusTimeout(pub u32);

impl LpCoreDbusTimeout {
    pub const fn lp_core_dbus_timeout_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_lp_core_dbus_timeout_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_core_dbus_timeout_thres(self) -> u32 { get(self.0, 1, 16) }
    pub const fn set_lp_core_dbus_timeout_thres(&mut self, value: u32) { set(&mut self.0, 1, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpCoreErrRespDis(pub u32);

impl LpCoreErrRespDis {
    pub const fn lp_core_err_resp_dis(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_lp_core_err_resp_dis(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RngCfg(pub u32);

impl RngCfg {
    pub const fn rng_timer_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rng_timer_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rng_timer_pscale(self) -> u32 { get(self.0, 1, 8) }
    pub const fn set_rng_timer_pscale(&mut self, value: u32) { set(&mut self.0, 1, 8, value) }
    pub const fn rng_sar_enable(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_rng_sar_enable(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn rng_sar_data(self) -> u32 { get(self.0, 16, 13) }
}
