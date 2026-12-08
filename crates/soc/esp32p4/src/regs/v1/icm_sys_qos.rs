/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/icm_sys_qos_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct IcmSysQos {
    address: usize,
}

impl IcmSysQos {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn verid_fileds(self) -> Reg<VeridFileds, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn hw_cfg_reg(self) -> Reg<HwCfgReg, R> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn cmd(self) -> Reg<Cmd, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn data(self) -> Reg<Data, RW> { unsafe { Reg::new(self.address + 0xc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VeridFileds(pub u32);

impl VeridFileds {
    pub const fn reg_verid(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HwCfgReg(pub u32);

impl HwCfgReg {
    pub const fn reg_axi_hwcfg_qos_support(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn reg_axi_hwcfg_apb3_support(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn reg_axi_hwcfg_axi4_support(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn reg_axi_hwcfg_lock_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn reg_axi_hwcfg_trust_zone_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn reg_axi_hwcfg_decoder_type(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn reg_axi_hwcfg_remap_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn reg_axi_hwcfg_bi_dir_cmd_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn reg_axi_hwcfg_low_power_inf_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn reg_axi_hwcfg_axi_num_masters(self) -> u32 { get(self.0, 12, 5) }
    pub const fn reg_axi_hwcfg_axi_num_slaves(self) -> u32 { get(self.0, 20, 5) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cmd(pub u32);

impl Cmd {
    pub const fn reg_axi_cmd(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_reg_axi_cmd(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn reg_rd_wr_chan(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_reg_rd_wr_chan(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn reg_axi_master_port(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_reg_axi_master_port(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn reg_axi_err_bit(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn reg_axi_soft_reset_bit(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_reg_axi_soft_reset_bit(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn reg_axi_rd_wr_cmd(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_reg_axi_rd_wr_cmd(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn reg_axi_cmd_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_axi_cmd_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Data(pub u32);

impl Data {
    pub const fn reg_data(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_data(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}
