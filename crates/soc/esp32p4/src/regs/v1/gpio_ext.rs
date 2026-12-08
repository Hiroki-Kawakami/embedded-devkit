/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/gpio_ext_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct GpioExt {
    address: usize,
}

impl GpioExt {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn sigmadelta(self, n: usize) -> Reg<Sigmadelta, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn sigmadelta_misc(self) -> Reg<SigmadeltaMisc, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn glitch_filter_ch(self, n: usize) -> Reg<GlitchFilterCh, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x30 + n * 0x4) } }
    pub const fn etm_event_ch_cfg(self, n: usize) -> Reg<EtmEventChCfg, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x60 + n * 0x4) } }
    pub const fn etm_task_p0_cfg(self) -> Reg<EtmTaskP0Cfg, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn etm_task_p1_cfg(self) -> Reg<EtmTaskP1Cfg, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn etm_task_p2_cfg(self) -> Reg<EtmTaskP2Cfg, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn etm_task_p3_cfg(self) -> Reg<EtmTaskP3Cfg, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn etm_task_p4_cfg(self) -> Reg<EtmTaskP4Cfg, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn etm_task_p5_cfg(self) -> Reg<EtmTaskP5Cfg, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn etm_task_p6_cfg(self) -> Reg<EtmTaskP6Cfg, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn etm_task_p7_cfg(self) -> Reg<EtmTaskP7Cfg, RW> { unsafe { Reg::new(self.address + 0xbc) } }
    pub const fn etm_task_p8_cfg(self) -> Reg<EtmTaskP8Cfg, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn etm_task_p9_cfg(self) -> Reg<EtmTaskP9Cfg, RW> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn etm_task_p10_cfg(self) -> Reg<EtmTaskP10Cfg, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn etm_task_p11_cfg(self) -> Reg<EtmTaskP11Cfg, RW> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn etm_task_p12_cfg(self) -> Reg<EtmTaskP12Cfg, RW> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn etm_task_p13_cfg(self) -> Reg<EtmTaskP13Cfg, RW> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn version(self) -> Reg<Version, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sigmadelta(pub u32);

impl Sigmadelta {
    pub const fn sd_in(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sd_in(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sd_prescale(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_sd_prescale(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SigmadeltaMisc(pub u32);

impl SigmadeltaMisc {
    pub const fn sd_function_clk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_sd_function_clk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn sd_spi_swap(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sd_spi_swap(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GlitchFilterCh(pub u32);

impl GlitchFilterCh {
    pub const fn filter_ch_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_filter_ch_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn filter_ch_input_io_num(self) -> u32 { get(self.0, 1, 6) }
    pub const fn set_filter_ch_input_io_num(&mut self, value: u32) { set(&mut self.0, 1, 6, value) }
    pub const fn filter_ch_window_thres(self) -> u32 { get(self.0, 7, 6) }
    pub const fn set_filter_ch_window_thres(&mut self, value: u32) { set(&mut self.0, 7, 6, value) }
    pub const fn filter_ch_window_width(self) -> u32 { get(self.0, 13, 6) }
    pub const fn set_filter_ch_window_width(&mut self, value: u32) { set(&mut self.0, 13, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmEventChCfg(pub u32);

impl EtmEventChCfg {
    pub const fn etm_ch_event_sel(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_etm_ch_event_sel(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn etm_ch_event_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_etm_ch_event_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP0Cfg(pub u32);

impl EtmTaskP0Cfg {
    pub const fn etm_task_gpio0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio0_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio0_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio1_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio1_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio1_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio1_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio2_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio2_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio2_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio2_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio3_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio3_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio3_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio3_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP1Cfg(pub u32);

impl EtmTaskP1Cfg {
    pub const fn etm_task_gpio4_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio4_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio4_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio4_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio5_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio5_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio5_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio5_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio6_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio6_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio6_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio6_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio7_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio7_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio7_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio7_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP2Cfg(pub u32);

impl EtmTaskP2Cfg {
    pub const fn etm_task_gpio8_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio8_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio8_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio8_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio9_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio9_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio9_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio9_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio10_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio10_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio10_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio10_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio11_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio11_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio11_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio11_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP3Cfg(pub u32);

impl EtmTaskP3Cfg {
    pub const fn etm_task_gpio12_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio12_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio12_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio12_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio13_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio13_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio13_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio13_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio14_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio14_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio14_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio14_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio15_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio15_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio15_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio15_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP4Cfg(pub u32);

impl EtmTaskP4Cfg {
    pub const fn etm_task_gpio16_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio16_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio16_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio16_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio17_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio17_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio17_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio17_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio18_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio18_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio18_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio18_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio19_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio19_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio19_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio19_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP5Cfg(pub u32);

impl EtmTaskP5Cfg {
    pub const fn etm_task_gpio20_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio20_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio20_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio20_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio21_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio21_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio21_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio21_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio22_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio22_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio22_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio22_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio23_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio23_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio23_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio23_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP6Cfg(pub u32);

impl EtmTaskP6Cfg {
    pub const fn etm_task_gpio24_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio24_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio24_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio24_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio25_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio25_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio25_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio25_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio26_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio26_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio26_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio26_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio27_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio27_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio27_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio27_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP7Cfg(pub u32);

impl EtmTaskP7Cfg {
    pub const fn etm_task_gpio28_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio28_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio28_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio28_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio29_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio29_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio29_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio29_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio30_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio30_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio30_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio30_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio31_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio31_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio31_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio31_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP8Cfg(pub u32);

impl EtmTaskP8Cfg {
    pub const fn etm_task_gpio32_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio32_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio32_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio32_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio33_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio33_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio33_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio33_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio34_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio34_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio34_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio34_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio35_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio35_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio35_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio35_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP9Cfg(pub u32);

impl EtmTaskP9Cfg {
    pub const fn etm_task_gpio36_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio36_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio36_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio36_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio37_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio37_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio37_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio37_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio38_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio38_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio38_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio38_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio39_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio39_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio39_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio39_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP10Cfg(pub u32);

impl EtmTaskP10Cfg {
    pub const fn etm_task_gpio40_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio40_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio40_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio40_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio41_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio41_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio41_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio41_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio42_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio42_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio42_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio42_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio43_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio43_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio43_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio43_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP11Cfg(pub u32);

impl EtmTaskP11Cfg {
    pub const fn etm_task_gpio44_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio44_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio44_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio44_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio45_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio45_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio45_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio45_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio46_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio46_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio46_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio46_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio47_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio47_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio47_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio47_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP12Cfg(pub u32);

impl EtmTaskP12Cfg {
    pub const fn etm_task_gpio48_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio48_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio48_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio48_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio49_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio49_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio49_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio49_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio50_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio50_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio50_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio50_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
    pub const fn etm_task_gpio51_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_etm_task_gpio51_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn etm_task_gpio51_sel(self) -> u32 { get(self.0, 25, 3) }
    pub const fn set_etm_task_gpio51_sel(&mut self, value: u32) { set(&mut self.0, 25, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EtmTaskP13Cfg(pub u32);

impl EtmTaskP13Cfg {
    pub const fn etm_task_gpio52_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_etm_task_gpio52_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn etm_task_gpio52_sel(self) -> u32 { get(self.0, 1, 3) }
    pub const fn set_etm_task_gpio52_sel(&mut self, value: u32) { set(&mut self.0, 1, 3, value) }
    pub const fn etm_task_gpio53_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_etm_task_gpio53_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn etm_task_gpio53_sel(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_etm_task_gpio53_sel(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn etm_task_gpio54_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_etm_task_gpio54_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn etm_task_gpio54_sel(self) -> u32 { get(self.0, 17, 3) }
    pub const fn set_etm_task_gpio54_sel(&mut self, value: u32) { set(&mut self.0, 17, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn gpio_sd_date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_gpio_sd_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}
