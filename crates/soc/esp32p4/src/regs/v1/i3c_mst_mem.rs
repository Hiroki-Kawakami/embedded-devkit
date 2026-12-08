/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/i3c_mst_mem_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct I3cMstMem {
    address: usize,
}

impl I3cMstMem {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn command_buf_port(self) -> Reg<CommandBufPort, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn response_buf_port(self) -> Reg<ResponseBufPort, R> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn rx_data_port(self) -> Reg<RxDataPort, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn tx_data_port(self) -> Reg<TxDataPort, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn ibi_status_buf(self) -> Reg<IbiStatusBuf, R> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn ibi_data_buf(self) -> Reg<IbiDataBuf, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn dev_addr_table_loc(self, n: usize) -> Reg<DevAddrTableLoc, RW> { assert!(1 <= n && n < 13); unsafe { Reg::new(self.address + 0xc0 + (n - 1) * 0x4) } }
    pub const fn dev_char_table_loc1(self, n: usize) -> Reg<DevCharTableLoc1, R> { assert!(1 <= n && n < 13); unsafe { Reg::new(self.address + 0x100 + (n - 1) * 0x10) } }
    pub const fn dev_char_table_loc2(self, n: usize) -> Reg<DevCharTableLoc2, R> { assert!(1 <= n && n < 13); unsafe { Reg::new(self.address + 0x104 + (n - 1) * 0x10) } }
    pub const fn dev_char_table_loc3(self, n: usize) -> Reg<DevCharTableLoc3, R> { assert!(1 <= n && n < 13); unsafe { Reg::new(self.address + 0x108 + (n - 1) * 0x10) } }
    pub const fn dev_char_table_loc4(self, n: usize) -> Reg<DevCharTableLoc4, R> { assert!(1 <= n && n < 13); unsafe { Reg::new(self.address + 0x10c + (n - 1) * 0x10) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CommandBufPort(pub u32);

impl CommandBufPort {
    pub const fn reg_command(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_command(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ResponseBufPort(pub u32);

impl ResponseBufPort {
    pub const fn response(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxDataPort(pub u32);

impl RxDataPort {
    pub const fn rx_data_port(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxDataPort(pub u32);

impl TxDataPort {
    pub const fn reg_tx_data_port(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_tx_data_port(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IbiStatusBuf(pub u32);

impl IbiStatusBuf {
    pub const fn data_length(self) -> u32 { get(self.0, 0, 8) }
    pub const fn ibi_id(self) -> u32 { get(self.0, 8, 8) }
    pub const fn ibi_sts(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IbiDataBuf(pub u32);

impl IbiDataBuf {
    pub const fn ibi_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DevAddrTableLoc(pub u32);

impl DevAddrTableLoc {
    pub const fn reg_dat_dev_static_addr(self) -> u32 { get(self.0, 0, 7) }
    pub const fn set_reg_dat_dev_static_addr(&mut self, value: u32) { set(&mut self.0, 0, 7, value) }
    pub const fn reg_dat_dev_dynamic_addr(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_reg_dat_dev_dynamic_addr(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn reg_dat_dev_nack_retry_cnt(self) -> u32 { get(self.0, 29, 2) }
    pub const fn set_reg_dat_dev_nack_retry_cnt(&mut self, value: u32) { set(&mut self.0, 29, 2, value) }
    pub const fn reg_dat_dev_i2c(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_reg_dat_dev_i2c(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DevCharTableLoc1(pub u32);

impl DevCharTableLoc1 {
    pub const fn dct_dev_loc1(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DevCharTableLoc2(pub u32);

impl DevCharTableLoc2 {
    pub const fn dct_dev_loc2(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DevCharTableLoc3(pub u32);

impl DevCharTableLoc3 {
    pub const fn dct_dev_loc3(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DevCharTableLoc4(pub u32);

impl DevCharTableLoc4 {
    pub const fn dct_dev_loc4(self) -> u32 { get(self.0, 0, 32) }
}
