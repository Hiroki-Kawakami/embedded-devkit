/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/lp_aon_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct LpAon {
    address: usize,
}

impl LpAon {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn store(self, n: usize) -> Reg<Store, RW> { assert!(n < 10); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn gpio_mux(self) -> Reg<GpioMux, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn gpio_hold(self, n: usize) -> Reg<GpioHold, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x2c + n * 0x4) } }
    pub const fn sys_cfg(self) -> Reg<SysCfg, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn cpucore0_cfg(self) -> Reg<Cpucore0Cfg, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn io_mux(self) -> Reg<IoMux, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn ext_wakeup_cntl(self) -> Reg<ExtWakeupCntl, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn usb(self) -> Reg<Usb, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn lpbus(self) -> Reg<Lpbus, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn sdio_active(self) -> Reg<SdioActive, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn lpcore(self) -> Reg<Lpcore, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn sar_cct(self) -> Reg<SarCct, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Store(pub u32);

impl Store {
    pub const fn store(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_store(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioMux(pub u32);

impl GpioMux {
    pub const fn gpio_mux_sel(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_gpio_mux_sel(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioHold(pub u32);

impl GpioHold {
    pub const fn gpio_hold(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_gpio_hold(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysCfg(pub u32);

impl SysCfg {
    pub const fn force_download_boot(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_force_download_boot(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_hpsys_sw_reset(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cpucore0Cfg(pub u32);

impl Cpucore0Cfg {
    pub const fn cpu_core0_sw_stall(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_cpu_core0_sw_stall(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn set_cpu_core0_sw_reset(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn cpu_core0_ocd_halt_on_reset(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_cpu_core0_ocd_halt_on_reset(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn cpu_core0_stat_vector_sel(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_cpu_core0_stat_vector_sel(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn cpu_core0_dreset_mask(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_cpu_core0_dreset_mask(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IoMux(pub u32);

impl IoMux {
    pub const fn io_mux_reset_disable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_io_mux_reset_disable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtWakeupCntl(pub u32);

impl ExtWakeupCntl {
    pub const fn ext_wakeup_status(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_ext_wakeup_status_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn ext_wakeup_sel(self) -> u32 { get(self.0, 15, 8) }
    pub const fn set_ext_wakeup_sel(&mut self, value: u32) { set(&mut self.0, 15, 8, value) }
    pub const fn ext_wakeup_lv(self) -> u32 { get(self.0, 23, 8) }
    pub const fn set_ext_wakeup_lv(&mut self, value: u32) { set(&mut self.0, 23, 8, value) }
    pub const fn ext_wakeup_filter(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_ext_wakeup_filter(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Usb(pub u32);

impl Usb {
    pub const fn usb_reset_disable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_usb_reset_disable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lpbus(pub u32);

impl Lpbus {
    pub const fn fast_mem_wpulse(self) -> u32 { get(self.0, 16, 3) }
    pub const fn set_fast_mem_wpulse(&mut self, value: u32) { set(&mut self.0, 16, 3, value) }
    pub const fn fast_mem_wa(self) -> u32 { get(self.0, 19, 3) }
    pub const fn set_fast_mem_wa(&mut self, value: u32) { set(&mut self.0, 19, 3, value) }
    pub const fn fast_mem_ra(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_fast_mem_ra(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
    pub const fn fast_mem_mux_fsm_idle(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn fast_mem_mux_sel_status(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_fast_mem_mux_sel_update(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn fast_mem_mux_sel(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_fast_mem_mux_sel(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioActive(pub u32);

impl SdioActive {
    pub const fn sdio_act_dnum(self) -> u32 { get(self.0, 22, 10) }
    pub const fn set_sdio_act_dnum(&mut self, value: u32) { set(&mut self.0, 22, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lpcore(pub u32);

impl Lpcore {
    pub const fn set_lpcore_etm_wakeup_flag_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn lpcore_etm_wakeup_flag(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_lpcore_etm_wakeup_flag(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn lpcore_disable(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_lpcore_disable(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SarCct(pub u32);

impl SarCct {
    pub const fn sar2_pwdet_cct(self) -> u32 { get(self.0, 29, 3) }
    pub const fn set_sar2_pwdet_cct(&mut self, value: u32) { set(&mut self.0, 29, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 31) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 31, value) }
    pub const fn clk_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}
