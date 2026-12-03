/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/sdio_hinf_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct SdioHinf {
    address: usize,
}

impl SdioHinf {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cfg_data0(self) -> Reg<CfgData0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn cfg_data1(self) -> Reg<CfgData1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn cfg_timing(self) -> Reg<CfgTiming, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn cfg_update(self) -> Reg<CfgUpdate, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn cfg_data7(self) -> Reg<CfgData7, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn cis_conf_w(self, n: usize) -> Reg<CisConfW, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x20 + n * 0x4) } }
    pub const fn cfg_data16(self) -> Reg<CfgData16, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn cfg_uhs1_int_mode(self) -> Reg<CfgUhs1IntMode, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn conf_status(self) -> Reg<ConfStatus, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn sdio_slave_eco_low(self) -> Reg<SdioSlaveEcoLow, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn sdio_slave_eco_high(self) -> Reg<SdioSlaveEcoHigh, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn sdio_slave_eco_conf(self) -> Reg<SdioSlaveEcoConf, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn sdio_slave_ldo_conf(self) -> Reg<SdioSlaveLdoConf, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn sdio_date(self) -> Reg<SdioDate, RW> { unsafe { Reg::new(self.address + 0xfc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CfgData0(pub u32);

impl CfgData0 {
    pub const fn device_id_fn1(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_device_id_fn1(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn user_id_fn1(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_user_id_fn1(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CfgData1(pub u32);

impl CfgData1 {
    pub const fn sdio_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_sdio_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn sdio_ioready1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sdio_ioready1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn highspeed_enable(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_highspeed_enable(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn highspeed_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn sdio_cd_enable(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_sdio_cd_enable(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn sdio_ioready2(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_sdio_ioready2(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn sdio_int_mask(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_sdio_int_mask(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ioenable2(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn cd_disable(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn func1_eps(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn emp(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ioenable1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn sdio_ver(self) -> u32 { get(self.0, 12, 12) }
    pub const fn set_sdio_ver(&mut self, value: u32) { set(&mut self.0, 12, 12, value) }
    pub const fn func2_eps(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn sdio20_conf(self) -> u32 { get(self.0, 25, 7) }
    pub const fn set_sdio20_conf(&mut self, value: u32) { set(&mut self.0, 25, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CfgTiming(pub u32);

impl CfgTiming {
    pub const fn ncrc(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_ncrc(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn pst_end_cmd_low_value(self) -> u32 { get(self.0, 3, 7) }
    pub const fn set_pst_end_cmd_low_value(&mut self, value: u32) { set(&mut self.0, 3, 7, value) }
    pub const fn pst_end_data_low_value(self) -> u32 { get(self.0, 10, 6) }
    pub const fn set_pst_end_data_low_value(&mut self, value: u32) { set(&mut self.0, 10, 6, value) }
    pub const fn sdclk_stop_thres(self) -> u32 { get(self.0, 16, 11) }
    pub const fn set_sdclk_stop_thres(&mut self, value: u32) { set(&mut self.0, 16, 11, value) }
    pub const fn sample_clk_divider(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_sample_clk_divider(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CfgUpdate(pub u32);

impl CfgUpdate {
    pub const fn set_conf_update(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CfgData7(pub u32);

impl CfgData7 {
    pub const fn pin_state(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_pin_state(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn chip_state(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_chip_state(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn sdio_rst(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_sdio_rst(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn sdio_ioready0(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_sdio_ioready0(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn sdio_mem_pd(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_sdio_mem_pd(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn esdio_data1_int_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_esdio_data1_int_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn sdio_switch_volt_sw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_sdio_switch_volt_sw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn ddr50_blk_len_fix_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ddr50_blk_len_fix_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn sddr50(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_sddr50(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ssdr104(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ssdr104(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ssdr50(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ssdr50(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn sdtd(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_sdtd(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn sdta(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_sdta(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn sdtc(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_sdtc(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn sai(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_sai(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_sdio_wakeup_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CisConfW(pub u32);

impl CisConfW {
    pub const fn cis_conf_w(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cis_conf_w(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CfgData16(pub u32);

impl CfgData16 {
    pub const fn device_id_fn2(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_device_id_fn2(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn user_id_fn2(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_user_id_fn2(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CfgUhs1IntMode(pub u32);

impl CfgUhs1IntMode {
    pub const fn intoe_end_ahead_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_intoe_end_ahead_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn int_end_ahead_mode(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_int_end_ahead_mode(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn intoe_st_ahead_mode(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_intoe_st_ahead_mode(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn int_st_ahead_mode(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_int_st_ahead_mode(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfStatus(pub u32);

impl ConfStatus {
    pub const fn func0_config0(self) -> u32 { get(self.0, 0, 8) }
    pub const fn sdr25_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn sdr50_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn sdr104_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn ddr50_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn tune_st(self) -> u32 { get(self.0, 12, 3) }
    pub const fn sdio_switch_volt_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn sdio_switch_end(self) -> bool { get(self.0, 16, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioSlaveEcoLow(pub u32);

impl SdioSlaveEcoLow {
    pub const fn rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioSlaveEcoHigh(pub u32);

impl SdioSlaveEcoHigh {
    pub const fn rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioSlaveEcoConf(pub u32);

impl SdioSlaveEcoConf {
    pub const fn sdio_slave_rdn_result(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn sdio_slave_rdn_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_sdio_slave_rdn_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn sdio_slave_sdio_clk_rdn_result(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn sdio_slave_sdio_clk_rdn_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_sdio_slave_sdio_clk_rdn_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn sdio_slave_sdclk_pad_rdn_result(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn sdio_slave_sdclk_pad_rdn_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_sdio_slave_sdclk_pad_rdn_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioSlaveLdoConf(pub u32);

impl SdioSlaveLdoConf {
    pub const fn ldo_ready_ctl_in_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ldo_ready_ctl_in_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn ldo_ready_thres(self) -> u32 { get(self.0, 1, 5) }
    pub const fn set_ldo_ready_thres(&mut self, value: u32) { set(&mut self.0, 1, 5, value) }
    pub const fn ldo_ready_ignore_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_ldo_ready_ignore_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdioDate(pub u32);

impl SdioDate {
    pub const fn sdio_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdio_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}
