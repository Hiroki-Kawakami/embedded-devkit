/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/lpperi_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Lpperi {
    address: usize,
}

impl Lpperi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn core_clk_sel(self) -> Reg<CoreClkSel, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn reset_en(self) -> Reg<ResetEn, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn cpu(self) -> Reg<Cpu, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn mem_ctrl(self) -> Reg<MemCtrl, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn adc_ctrl(self) -> Reg<AdcCtrl, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn lp_i2s_rxclk_div_num(self) -> Reg<LpI2sRxclkDivNum, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn lp_i2s_rxclk_div_xyz(self) -> Reg<LpI2sRxclkDivXyz, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn lp_i2s_txclk_div_num(self) -> Reg<LpI2sTxclkDivNum, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn lp_i2s_txclk_div_xyz(self) -> Reg<LpI2sTxclkDivXyz, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn(pub u32);

impl ClkEn {
    pub const fn ck_en_rng(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_ck_en_rng(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn ck_en_lp_tsens(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_ck_en_lp_tsens(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn ck_en_lp_pms(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_ck_en_lp_pms(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn ck_en_lp_efuse(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_ck_en_lp_efuse(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn ck_en_lp_iomux(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_ck_en_lp_iomux(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ck_en_lp_touch(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ck_en_lp_touch(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ck_en_lp_spi(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_ck_en_lp_spi(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ck_en_lp_adc(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ck_en_lp_adc(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ck_en_lp_i2s_tx(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ck_en_lp_i2s_tx(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ck_en_lp_i2s_rx(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ck_en_lp_i2s_rx(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn ck_en_lp_i2s(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_ck_en_lp_i2s(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ck_en_lp_i2cmst(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_ck_en_lp_i2cmst(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn ck_en_lp_i2c(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_ck_en_lp_i2c(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn ck_en_lp_uart(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_ck_en_lp_uart(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn ck_en_lp_intr(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_ck_en_lp_intr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn ck_en_lp_core(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ck_en_lp_core(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CoreClkSel(pub u32);

impl CoreClkSel {
    pub const fn lp_i2s_tx_clk_sel(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_lp_i2s_tx_clk_sel(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
    pub const fn lp_i2s_rx_clk_sel(self) -> u32 { get(self.0, 26, 2) }
    pub const fn set_lp_i2s_rx_clk_sel(&mut self, value: u32) { set(&mut self.0, 26, 2, value) }
    pub const fn lp_i2c_clk_sel(self) -> u32 { get(self.0, 28, 2) }
    pub const fn set_lp_i2c_clk_sel(&mut self, value: u32) { set(&mut self.0, 28, 2, value) }
    pub const fn lp_uart_clk_sel(self) -> u32 { get(self.0, 30, 2) }
    pub const fn set_lp_uart_clk_sel(&mut self, value: u32) { set(&mut self.0, 30, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResetEn(pub u32);

impl ResetEn {
    pub const fn rst_en_lp_tsens(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_rst_en_lp_tsens(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn rst_en_lp_pms(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_rst_en_lp_pms(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn rst_en_lp_efuse(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_rst_en_lp_efuse(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn rst_en_lp_iomux(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_rst_en_lp_iomux(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn rst_en_lp_touch(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_rst_en_lp_touch(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn rst_en_lp_spi(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_rst_en_lp_spi(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn rst_en_lp_adc(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_rst_en_lp_adc(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn rst_en_lp_i2s(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_rst_en_lp_i2s(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn rst_en_lp_i2cmst(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_rst_en_lp_i2cmst(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn rst_en_lp_i2c(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_rst_en_lp_i2c(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn rst_en_lp_uart(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_rst_en_lp_uart(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn rst_en_lp_intr(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_rst_en_lp_intr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn rst_en_lp_rom(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_rst_en_lp_rom(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_rst_en_lp_core(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cpu(pub u32);

impl Cpu {
    pub const fn lpcore_dbgm_unavailable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lpcore_dbgm_unavailable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemCtrl(pub u32);

impl MemCtrl {
    pub const fn set_lp_uart_wakeup_flag_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lp_uart_wakeup_flag(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lp_uart_wakeup_flag(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lp_uart_wakeup_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_lp_uart_wakeup_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn lp_uart_mem_force_pd(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_lp_uart_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_uart_mem_force_pu(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_uart_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AdcCtrl(pub u32);

impl AdcCtrl {
    pub const fn sar2_clk_force_on(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_sar2_clk_force_on(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn sar1_clk_force_on(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_sar1_clk_force_on(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn lpadc_func_div_num(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_lpadc_func_div_num(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn lpadc_sar2_div_num(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_lpadc_sar2_div_num(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn lpadc_sar1_div_num(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_lpadc_sar1_div_num(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpI2sRxclkDivNum(pub u32);

impl LpI2sRxclkDivNum {
    pub const fn lp_i2s_rx_clkm_div_num(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_lp_i2s_rx_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpI2sRxclkDivXyz(pub u32);

impl LpI2sRxclkDivXyz {
    pub const fn lp_i2s_rx_clkm_div_yn1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_i2s_rx_clkm_div_yn1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn lp_i2s_rx_clkm_div_z(self) -> u32 { get(self.0, 5, 9) }
    pub const fn set_lp_i2s_rx_clkm_div_z(&mut self, value: u32) { set(&mut self.0, 5, 9, value) }
    pub const fn lp_i2s_rx_clkm_div_y(self) -> u32 { get(self.0, 14, 9) }
    pub const fn set_lp_i2s_rx_clkm_div_y(&mut self, value: u32) { set(&mut self.0, 14, 9, value) }
    pub const fn lp_i2s_rx_clkm_div_x(self) -> u32 { get(self.0, 23, 9) }
    pub const fn set_lp_i2s_rx_clkm_div_x(&mut self, value: u32) { set(&mut self.0, 23, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpI2sTxclkDivNum(pub u32);

impl LpI2sTxclkDivNum {
    pub const fn lp_i2s_tx_clkm_div_num(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_lp_i2s_tx_clkm_div_num(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LpI2sTxclkDivXyz(pub u32);

impl LpI2sTxclkDivXyz {
    pub const fn lp_i2s_tx_clkm_div_yn1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_lp_i2s_tx_clkm_div_yn1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn lp_i2s_tx_clkm_div_z(self) -> u32 { get(self.0, 5, 9) }
    pub const fn set_lp_i2s_tx_clkm_div_z(&mut self, value: u32) { set(&mut self.0, 5, 9, value) }
    pub const fn lp_i2s_tx_clkm_div_y(self) -> u32 { get(self.0, 14, 9) }
    pub const fn set_lp_i2s_tx_clkm_div_y(&mut self, value: u32) { set(&mut self.0, 14, 9, value) }
    pub const fn lp_i2s_tx_clkm_div_x(self) -> u32 { get(self.0, 23, 9) }
    pub const fn set_lp_i2s_tx_clkm_div_x(&mut self, value: u32) { set(&mut self.0, 23, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}
