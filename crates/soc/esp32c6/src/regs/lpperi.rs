/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lpperi_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Lpperi {
    address: usize,
}

impl Lpperi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn reset_en(self) -> Reg<ResetEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn rng_data(self) -> Reg<RngData, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn cpu(self) -> Reg<Cpu, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn bus_timeout(self) -> Reg<BusTimeout, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn bus_timeout_addr(self) -> Reg<BusTimeoutAddr, R> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn bus_timeout_uid(self) -> Reg<BusTimeoutUid, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn mem_ctrl(self) -> Reg<MemCtrl, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn interrupt_source(self) -> Reg<InterruptSource, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn(pub u32);

impl ClkEn {
    pub const fn rng_ck_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_rng_ck_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn otp_dbg_ck_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_otp_dbg_ck_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lp_uart_ck_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_uart_ck_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn lp_io_ck_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lp_io_ck_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn lp_ext_i2c_ck_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_lp_ext_i2c_ck_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn lp_ana_i2c_ck_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_lp_ana_i2c_ck_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn efuse_ck_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_efuse_ck_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_cpu_ck_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_cpu_ck_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResetEn(pub u32);

impl ResetEn {
    pub const fn set_bus_reset_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn otp_dbg_reset_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_otp_dbg_reset_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn lp_uart_reset_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_lp_uart_reset_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn lp_io_reset_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_lp_io_reset_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn lp_ext_i2c_reset_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_lp_ext_i2c_reset_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn lp_ana_i2c_reset_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_lp_ana_i2c_reset_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn efuse_reset_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_efuse_reset_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_lp_cpu_reset_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RngData(pub u32);

impl RngData {
    pub const fn rng_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cpu(pub u32);

impl Cpu {
    pub const fn lpcore_dbgm_unavaliable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lpcore_dbgm_unavaliable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusTimeout(pub u32);

impl BusTimeout {
    pub const fn lp_peri_timeout_thres(self) -> u32 { get(self.0, 14, 16) }
    pub const fn set_lp_peri_timeout_thres(&mut self, value: u32) { set(&mut self.0, 14, 16, value) }
    pub const fn set_lp_peri_timeout_int_clear(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn lp_peri_timeout_protect_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lp_peri_timeout_protect_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusTimeoutAddr(pub u32);

impl BusTimeoutAddr {
    pub const fn lp_peri_timeout_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BusTimeoutUid(pub u32);

impl BusTimeoutUid {
    pub const fn lp_peri_timeout_uid(self) -> u32 { get(self.0, 0, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MemCtrl(pub u32);

impl MemCtrl {
    pub const fn set_uart_wakeup_flag_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn uart_wakeup_flag(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_uart_wakeup_flag(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn uart_wakeup_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_uart_wakeup_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn uart_mem_force_pd(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_uart_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn uart_mem_force_pu(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_uart_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InterruptSource(pub u32);

impl InterruptSource {
    pub const fn lp_interrupt_source(self) -> u32 { get(self.0, 0, 6) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn lpperi_date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_lpperi_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}
