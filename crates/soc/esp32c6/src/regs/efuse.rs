/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/efuse_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Efuse {
    address: usize,
}

impl Efuse {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn pgm_data(self, n: usize) -> Reg<PgmData, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0x0 + n * 0x4) } }
    pub const fn pgm_check_value(self, n: usize) -> Reg<PgmCheckValue, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x20 + n * 0x4) } }
    pub const fn rd_wr_dis(self) -> Reg<RdWrDis, R> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn rd_repeat_data0(self) -> Reg<RdRepeatData0, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn rd_repeat_data1(self) -> Reg<RdRepeatData1, R> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn rd_repeat_data2(self) -> Reg<RdRepeatData2, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn rd_repeat_data3(self) -> Reg<RdRepeatData3, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn rd_repeat_data4(self) -> Reg<RdRepeatData4, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn rd_mac_spi_sys_0(self) -> Reg<RdMacSpiSys0, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn rd_mac_spi_sys_1(self) -> Reg<RdMacSpiSys1, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn rd_mac_spi_sys_2(self) -> Reg<RdMacSpiSys2, R> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn rd_mac_spi_sys_3(self) -> Reg<RdMacSpiSys3, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn rd_mac_spi_sys_4(self) -> Reg<RdMacSpiSys4, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn rd_mac_spi_sys_5(self) -> Reg<RdMacSpiSys5, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn rd_sys_part1_data0(self) -> Reg<RdSysPart1Data0, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn rd_sys_part1_data1(self) -> Reg<RdSysPart1Data1, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn rd_sys_part1_data2(self) -> Reg<RdSysPart1Data2, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn rd_sys_part1_data3(self) -> Reg<RdSysPart1Data3, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn rd_sys_part1_data4(self) -> Reg<RdSysPart1Data4, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn rd_sys_part1_data5(self) -> Reg<RdSysPart1Data5, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn rd_sys_part1_data6(self) -> Reg<RdSysPart1Data6, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn rd_sys_part1_data7(self) -> Reg<RdSysPart1Data7, R> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn rd_usr_data0(self) -> Reg<RdUsrData0, R> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn rd_usr_data1(self) -> Reg<RdUsrData1, R> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn rd_usr_data2(self) -> Reg<RdUsrData2, R> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn rd_usr_data3(self) -> Reg<RdUsrData3, R> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn rd_usr_data4(self) -> Reg<RdUsrData4, R> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn rd_usr_data5(self) -> Reg<RdUsrData5, R> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn rd_usr_data6(self) -> Reg<RdUsrData6, R> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn rd_usr_data7(self) -> Reg<RdUsrData7, R> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn rd_key0_data(self, n: usize) -> Reg<RdKey0Data, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x9c + n * 0x4) } }
    pub const fn rd_key1_data(self, n: usize) -> Reg<RdKey1Data, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0xbc + n * 0x4) } }
    pub const fn rd_key2_data(self, n: usize) -> Reg<RdKey2Data, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0xdc + n * 0x4) } }
    pub const fn rd_key3_data(self, n: usize) -> Reg<RdKey3Data, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0xfc + n * 0x4) } }
    pub const fn rd_key4_data(self, n: usize) -> Reg<RdKey4Data, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x11c + n * 0x4) } }
    pub const fn rd_key5_data(self, n: usize) -> Reg<RdKey5Data, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x13c + n * 0x4) } }
    pub const fn rd_sys_part2_data(self, n: usize) -> Reg<RdSysPart2Data, R> { assert!(n < 8); unsafe { Reg::new(self.address + 0x15c + n * 0x4) } }
    pub const fn rd_repeat_err0(self) -> Reg<RdRepeatErr0, R> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn rd_repeat_err1(self) -> Reg<RdRepeatErr1, R> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn rd_repeat_err2(self) -> Reg<RdRepeatErr2, R> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn rd_repeat_err3(self) -> Reg<RdRepeatErr3, R> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn rd_repeat_err4(self) -> Reg<RdRepeatErr4, R> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn rd_rs_err0(self) -> Reg<RdRsErr0, R> { unsafe { Reg::new(self.address + 0x1c0) } }
    pub const fn rd_rs_err1(self) -> Reg<RdRsErr1, R> { unsafe { Reg::new(self.address + 0x1c4) } }
    pub const fn clk(self) -> Reg<Clk, RW> { unsafe { Reg::new(self.address + 0x1c8) } }
    pub const fn conf(self) -> Reg<Conf, RW> { unsafe { Reg::new(self.address + 0x1cc) } }
    pub const fn status(self) -> Reg<Status, R> { unsafe { Reg::new(self.address + 0x1d0) } }
    pub const fn cmd(self) -> Reg<Cmd, RW> { unsafe { Reg::new(self.address + 0x1d4) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x1d8) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x1dc) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x1e0) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x1e4) } }
    pub const fn dac_conf(self) -> Reg<DacConf, RW> { unsafe { Reg::new(self.address + 0x1e8) } }
    pub const fn rd_tim_conf(self) -> Reg<RdTimConf, RW> { unsafe { Reg::new(self.address + 0x1ec) } }
    pub const fn wr_tim_conf1(self) -> Reg<WrTimConf1, RW> { unsafe { Reg::new(self.address + 0x1f0) } }
    pub const fn wr_tim_conf2(self) -> Reg<WrTimConf2, RW> { unsafe { Reg::new(self.address + 0x1f4) } }
    pub const fn wr_tim_conf0_rs_bypass(self) -> Reg<WrTimConf0RsBypass, RW> { unsafe { Reg::new(self.address + 0x1f8) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x1fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PgmData(pub u32);

impl PgmData {
    pub const fn pgm_data(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_pgm_data(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PgmCheckValue(pub u32);

impl PgmCheckValue {
    pub const fn pgm_rs_data(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_pgm_rs_data(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdWrDis(pub u32);

impl RdWrDis {
    pub const fn wr_dis(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatData0(pub u32);

impl RdRepeatData0 {
    pub const fn rd_dis(self) -> u32 { get(self.0, 0, 7) }
    pub const fn swap_uart_sdio_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn dis_icache(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn dis_usb_jtag(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn dis_download_icache(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn dis_usb_serial_jtag(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn dis_force_download(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn spi_download_mspi_dis(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn dis_twai(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn jtag_sel_enable(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn soft_dis_jtag(self) -> u32 { get(self.0, 16, 3) }
    pub const fn dis_pad_jtag(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn dis_download_manual_encrypt(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn usb_drefh(self) -> u32 { get(self.0, 21, 2) }
    pub const fn usb_drefl(self) -> u32 { get(self.0, 23, 2) }
    pub const fn usb_exchg_pins(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn vdd_spi_as_gpio(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatData1(pub u32);

impl RdRepeatData1 {
    pub const fn wdt_delay_sel(self) -> u32 { get(self.0, 16, 2) }
    pub const fn spi_boot_crypt_cnt(self) -> u32 { get(self.0, 18, 3) }
    pub const fn secure_boot_key_revoke0(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn secure_boot_key_revoke1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn secure_boot_key_revoke2(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn key_purpose_0(self) -> u32 { get(self.0, 24, 4) }
    pub const fn key_purpose_1(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatData2(pub u32);

impl RdRepeatData2 {
    pub const fn key_purpose_2(self) -> u32 { get(self.0, 0, 4) }
    pub const fn key_purpose_3(self) -> u32 { get(self.0, 4, 4) }
    pub const fn key_purpose_4(self) -> u32 { get(self.0, 8, 4) }
    pub const fn key_purpose_5(self) -> u32 { get(self.0, 12, 4) }
    pub const fn sec_dpa_level(self) -> u32 { get(self.0, 16, 2) }
    pub const fn crypt_dpa_enable(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn secure_boot_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn secure_boot_aggressive_revoke(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn flash_tpuw(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatData3(pub u32);

impl RdRepeatData3 {
    pub const fn dis_download_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dis_direct_boot(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn dis_usb_serial_jtag_rom_print(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn dis_usb_serial_jtag_download_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn enable_security_download(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn uart_print_control(self) -> u32 { get(self.0, 6, 2) }
    pub const fn force_send_resume(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn secure_version(self) -> u32 { get(self.0, 14, 16) }
    pub const fn secure_boot_disable_fast_wake(self) -> bool { get(self.0, 30, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatData4(pub u32);

impl RdRepeatData4 {
    pub const fn disable_wafer_version_major(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn disable_blk_version_major(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdMacSpiSys0(pub u32);

impl RdMacSpiSys0 {
    pub const fn mac_0(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdMacSpiSys1(pub u32);

impl RdMacSpiSys1 {
    pub const fn mac_1(self) -> u32 { get(self.0, 0, 16) }
    pub const fn mac_ext(self) -> u32 { get(self.0, 16, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdMacSpiSys2(pub u32);

impl RdMacSpiSys2 {
    pub const fn active_hp_dbias(self) -> u32 { get(self.0, 0, 5) }
    pub const fn active_lp_dbias(self) -> u32 { get(self.0, 5, 5) }
    pub const fn lslp_hp_dbg(self) -> u32 { get(self.0, 10, 2) }
    pub const fn lslp_hp_dbias(self) -> u32 { get(self.0, 12, 4) }
    pub const fn dslp_lp_dbg(self) -> u32 { get(self.0, 16, 3) }
    pub const fn dslp_lp_dbias(self) -> u32 { get(self.0, 19, 4) }
    pub const fn dbias_vol_gap(self) -> u32 { get(self.0, 23, 5) }
    pub const fn spi_pad_conf_1(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdMacSpiSys3(pub u32);

impl RdMacSpiSys3 {
    pub const fn spi_pad_conf_2(self) -> u32 { get(self.0, 0, 18) }
    pub const fn wafer_version_minor(self) -> u32 { get(self.0, 18, 4) }
    pub const fn wafer_version_major(self) -> u32 { get(self.0, 22, 2) }
    pub const fn pkg_version(self) -> u32 { get(self.0, 24, 3) }
    pub const fn blk_version_minor(self) -> u32 { get(self.0, 27, 3) }
    pub const fn blk_version_major(self) -> u32 { get(self.0, 30, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdMacSpiSys4(pub u32);

impl RdMacSpiSys4 {
    pub const fn flash_cap(self) -> u32 { get(self.0, 0, 3) }
    pub const fn flash_temp(self) -> u32 { get(self.0, 3, 2) }
    pub const fn flash_vendor(self) -> u32 { get(self.0, 5, 3) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdMacSpiSys5(pub u32);

impl RdMacSpiSys5 {
    pub const fn sys_data_part0_2(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart1Data0(pub u32);

impl RdSysPart1Data0 {
    pub const fn optional_unique_id(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart1Data1(pub u32);

impl RdSysPart1Data1 {
    pub const fn optional_unique_id_1(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart1Data2(pub u32);

impl RdSysPart1Data2 {
    pub const fn optional_unique_id_2(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart1Data3(pub u32);

impl RdSysPart1Data3 {
    pub const fn optional_unique_id_3(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart1Data4(pub u32);

impl RdSysPart1Data4 {
    pub const fn temp_calib(self) -> u32 { get(self.0, 0, 9) }
    pub const fn ocode(self) -> u32 { get(self.0, 9, 8) }
    pub const fn adc1_init_code_atten0(self) -> u32 { get(self.0, 17, 10) }
    pub const fn adc1_init_code_atten1(self) -> u32 { get(self.0, 27, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart1Data5(pub u32);

impl RdSysPart1Data5 {
    pub const fn adc1_init_code_atten1_1(self) -> u32 { get(self.0, 0, 5) }
    pub const fn adc1_init_code_atten2(self) -> u32 { get(self.0, 5, 10) }
    pub const fn adc1_init_code_atten3(self) -> u32 { get(self.0, 15, 10) }
    pub const fn adc1_cal_vol_atten0(self) -> u32 { get(self.0, 25, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart1Data6(pub u32);

impl RdSysPart1Data6 {
    pub const fn adc1_cal_vol_atten0_1(self) -> u32 { get(self.0, 0, 3) }
    pub const fn adc1_cal_vol_atten1(self) -> u32 { get(self.0, 3, 10) }
    pub const fn adc1_cal_vol_atten2(self) -> u32 { get(self.0, 13, 10) }
    pub const fn adc1_cal_vol_atten3(self) -> u32 { get(self.0, 23, 9) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart1Data7(pub u32);

impl RdSysPart1Data7 {
    pub const fn adc1_cal_vol_atten3_1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn adc1_init_code_atten0_ch0(self) -> u32 { get(self.0, 1, 4) }
    pub const fn adc1_init_code_atten0_ch1(self) -> u32 { get(self.0, 5, 4) }
    pub const fn adc1_init_code_atten0_ch2(self) -> u32 { get(self.0, 9, 4) }
    pub const fn adc1_init_code_atten0_ch3(self) -> u32 { get(self.0, 13, 4) }
    pub const fn adc1_init_code_atten0_ch4(self) -> u32 { get(self.0, 17, 4) }
    pub const fn adc1_init_code_atten0_ch5(self) -> u32 { get(self.0, 21, 4) }
    pub const fn adc1_init_code_atten0_ch6(self) -> u32 { get(self.0, 25, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdUsrData0(pub u32);

impl RdUsrData0 {
    pub const fn usr_data0(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdUsrData1(pub u32);

impl RdUsrData1 {
    pub const fn usr_data1(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdUsrData2(pub u32);

impl RdUsrData2 {
    pub const fn usr_data2(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdUsrData3(pub u32);

impl RdUsrData3 {
    pub const fn usr_data3(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdUsrData4(pub u32);

impl RdUsrData4 {
    pub const fn usr_data4(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdUsrData5(pub u32);

impl RdUsrData5 {
    pub const fn usr_data5(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdUsrData6(pub u32);

impl RdUsrData6 {
    pub const fn custom_mac(self) -> u32 { get(self.0, 8, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdUsrData7(pub u32);

impl RdUsrData7 {
    pub const fn custom_mac_1(self) -> u32 { get(self.0, 0, 24) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdKey0Data(pub u32);

impl RdKey0Data {
    pub const fn key0_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdKey1Data(pub u32);

impl RdKey1Data {
    pub const fn key1_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdKey2Data(pub u32);

impl RdKey2Data {
    pub const fn key2_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdKey3Data(pub u32);

impl RdKey3Data {
    pub const fn key3_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdKey4Data(pub u32);

impl RdKey4Data {
    pub const fn key4_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdKey5Data(pub u32);

impl RdKey5Data {
    pub const fn key5_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdSysPart2Data(pub u32);

impl RdSysPart2Data {
    pub const fn sys_data_part2(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatErr0(pub u32);

impl RdRepeatErr0 {
    pub const fn rd_dis_err(self) -> u32 { get(self.0, 0, 7) }
    pub const fn swap_uart_sdio_en_err(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn dis_icache_err(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn dis_usb_jtag_err(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn dis_download_icache_err(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn dis_usb_serial_jtag_err(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn dis_force_download_err(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn spi_download_mspi_dis_err(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn dis_twai_err(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn jtag_sel_enable_err(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn soft_dis_jtag_err(self) -> u32 { get(self.0, 16, 3) }
    pub const fn dis_pad_jtag_err(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn dis_download_manual_encrypt_err(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn usb_drefh_err(self) -> u32 { get(self.0, 21, 2) }
    pub const fn usb_drefl_err(self) -> u32 { get(self.0, 23, 2) }
    pub const fn usb_exchg_pins_err(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn vdd_spi_as_gpio_err(self) -> bool { get(self.0, 26, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatErr1(pub u32);

impl RdRepeatErr1 {
    pub const fn wdt_delay_sel_err(self) -> u32 { get(self.0, 16, 2) }
    pub const fn spi_boot_crypt_cnt_err(self) -> u32 { get(self.0, 18, 3) }
    pub const fn secure_boot_key_revoke0_err(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn secure_boot_key_revoke1_err(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn secure_boot_key_revoke2_err(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn key_purpose_0_err(self) -> u32 { get(self.0, 24, 4) }
    pub const fn key_purpose_1_err(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatErr2(pub u32);

impl RdRepeatErr2 {
    pub const fn key_purpose_2_err(self) -> u32 { get(self.0, 0, 4) }
    pub const fn key_purpose_3_err(self) -> u32 { get(self.0, 4, 4) }
    pub const fn key_purpose_4_err(self) -> u32 { get(self.0, 8, 4) }
    pub const fn key_purpose_5_err(self) -> u32 { get(self.0, 12, 4) }
    pub const fn sec_dpa_level_err(self) -> u32 { get(self.0, 16, 2) }
    pub const fn crypt_dpa_enable_err(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn secure_boot_en_err(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn secure_boot_aggressive_revoke_err(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn flash_tpuw_err(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatErr3(pub u32);

impl RdRepeatErr3 {
    pub const fn dis_download_mode_err(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn dis_direct_boot_err(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn usb_print_err(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn dis_usb_serial_jtag_download_mode_err(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn enable_security_download_err(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn uart_print_control_err(self) -> u32 { get(self.0, 6, 2) }
    pub const fn force_send_resume_err(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn secure_version_err(self) -> u32 { get(self.0, 14, 16) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRepeatErr4(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRsErr0(pub u32);

impl RdRsErr0 {
    pub const fn mac_spi_8m_err_num(self) -> u32 { get(self.0, 0, 3) }
    pub const fn mac_spi_8m_fail(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn sys_part1_num(self) -> u32 { get(self.0, 4, 3) }
    pub const fn sys_part1_fail(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn usr_data_err_num(self) -> u32 { get(self.0, 8, 3) }
    pub const fn usr_data_fail(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn key0_err_num(self) -> u32 { get(self.0, 12, 3) }
    pub const fn key0_fail(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn key1_err_num(self) -> u32 { get(self.0, 16, 3) }
    pub const fn key1_fail(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn key2_err_num(self) -> u32 { get(self.0, 20, 3) }
    pub const fn key2_fail(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn key3_err_num(self) -> u32 { get(self.0, 24, 3) }
    pub const fn key3_fail(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn key4_err_num(self) -> u32 { get(self.0, 28, 3) }
    pub const fn key4_fail(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdRsErr1(pub u32);

impl RdRsErr1 {
    pub const fn key5_err_num(self) -> u32 { get(self.0, 0, 3) }
    pub const fn key5_fail(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn sys_part2_err_num(self) -> u32 { get(self.0, 4, 3) }
    pub const fn sys_part2_fail(self) -> bool { get(self.0, 7, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clk(pub u32);

impl Clk {
    pub const fn mem_force_pd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mem_clk_force_on(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mem_clk_force_on(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mem_force_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn clk_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf(pub u32);

impl Conf {
    pub const fn op_code(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_op_code(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn state(self) -> u32 { get(self.0, 0, 4) }
    pub const fn otp_load_sw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn otp_vddq_c_sync2(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn otp_strobe_sw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn otp_csb_sw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn otp_pgenb_sw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn otp_vddq_is_sw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn blk0_valid_bit_cnt(self) -> u32 { get(self.0, 10, 10) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cmd(pub u32);

impl Cmd {
    pub const fn read_cmd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_read_cmd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pgm_cmd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pgm_cmd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn blk_num(self) -> u32 { get(self.0, 2, 4) }
    pub const fn set_blk_num(&mut self, value: u32) { set(&mut self.0, 2, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn read_done_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_read_done_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pgm_done_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pgm_done_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn read_done_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn pgm_done_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn read_done_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_read_done_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pgm_done_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pgm_done_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_read_done_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_pgm_done_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DacConf(pub u32);

impl DacConf {
    pub const fn dac_clk_div(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_dac_clk_div(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn dac_clk_pad_sel(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_dac_clk_pad_sel(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn dac_num(self) -> u32 { get(self.0, 9, 8) }
    pub const fn set_dac_num(&mut self, value: u32) { set(&mut self.0, 9, 8, value) }
    pub const fn oe_clr(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_oe_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdTimConf(pub u32);

impl RdTimConf {
    pub const fn thr_a(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_thr_a(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn trd(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_trd(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn tsur_a(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_tsur_a(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn read_init_num(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_read_init_num(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WrTimConf1(pub u32);

impl WrTimConf1 {
    pub const fn tsup_a(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tsup_a(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn pwr_on_num(self) -> u32 { get(self.0, 8, 16) }
    pub const fn set_pwr_on_num(&mut self, value: u32) { set(&mut self.0, 8, 16, value) }
    pub const fn thp_a(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_thp_a(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WrTimConf2(pub u32);

impl WrTimConf2 {
    pub const fn pwr_off_num(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_pwr_off_num(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn tpgm(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_tpgm(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WrTimConf0RsBypass(pub u32);

impl WrTimConf0RsBypass {
    pub const fn bypass_rs_correction(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_bypass_rs_correction(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn bypass_rs_blk_num(self) -> u32 { get(self.0, 1, 11) }
    pub const fn set_bypass_rs_blk_num(&mut self, value: u32) { set(&mut self.0, 1, 11, value) }
    pub const fn set_update(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn tpgm_inactive(self) -> u32 { get(self.0, 13, 8) }
    pub const fn set_tpgm_inactive(&mut self, value: u32) { set(&mut self.0, 13, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}
