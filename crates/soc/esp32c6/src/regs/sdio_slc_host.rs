/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/sdio_slc_host_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct SdioSlcHost {
    address: usize,
}

impl SdioSlcHost {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn func2_0(self) -> Reg<Func20, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn func2_1(self) -> Reg<Func21, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn func2_2(self) -> Reg<Func22, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn gpio_status(self, n: usize) -> Reg<GpioStatus, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x34 + n * 0x4) } }
    pub const fn gpio_in(self, n: usize) -> Reg<GpioIn, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x3c + n * 0x4) } }
    pub const fn slchost_token_rdata(self, n: usize) -> Reg<SlchostTokenRdata, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x44 + n * 0x80) } }
    pub const fn slc_host_pf(self, n: usize) -> Reg<SlcHostPf, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0x48 + n * 0x4) } }
    pub const fn slc0host_int_raw(self) -> Reg<Slc0hostIntRaw, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn slc1host_int_raw(self) -> Reg<Slc1hostIntRaw, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn slc0host_int_st(self) -> Reg<Slc0hostIntSt, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn slc1host_int_st(self) -> Reg<Slc1hostIntSt, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn pkt_len(self) -> Reg<PktLen, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn state_w0(self) -> Reg<StateW0, R> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn state_w1(self) -> Reg<StateW1, R> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn conf_w0(self) -> Reg<ConfW0, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn conf_w1(self) -> Reg<ConfW1, RW> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn conf_w2(self) -> Reg<ConfW2, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn conf_w3(self) -> Reg<ConfW3, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn conf_w4(self) -> Reg<ConfW4, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn conf_w5(self) -> Reg<ConfW5, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn win_cmd(self) -> Reg<WinCmd, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn conf_w6(self) -> Reg<ConfW6, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn conf_w7(self) -> Reg<ConfW7, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn pkt_len2(self, n: usize) -> Reg<PktLen2, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x90 + n * 0x4) } }
    pub const fn conf_w8(self) -> Reg<ConfW8, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn conf_w9(self) -> Reg<ConfW9, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn conf_w10(self) -> Reg<ConfW10, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn conf_w11(self) -> Reg<ConfW11, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn conf_w12(self) -> Reg<ConfW12, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn conf_w13(self) -> Reg<ConfW13, RW> { unsafe { Reg::new(self.address + 0xb0) } }
    pub const fn conf_w14(self) -> Reg<ConfW14, RW> { unsafe { Reg::new(self.address + 0xb4) } }
    pub const fn conf_w15(self) -> Reg<ConfW15, RW> { unsafe { Reg::new(self.address + 0xb8) } }
    pub const fn check_sum(self, n: usize) -> Reg<CheckSum, R> { assert!(n < 2); unsafe { Reg::new(self.address + 0xbc + n * 0x4) } }
    pub const fn slchost_token_wdata(self, n: usize) -> Reg<SlchostTokenWdata, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xc8 + n * 0x4) } }
    pub const fn token_con(self) -> Reg<TokenCon, W> { unsafe { Reg::new(self.address + 0xd0) } }
    pub const fn slc0host_int_clr(self) -> Reg<Slc0hostIntClr, W> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn slc1host_int_clr(self) -> Reg<Slc1hostIntClr, W> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn slc0host_func1_int_ena(self) -> Reg<Slc0hostFunc1IntEna, RW> { unsafe { Reg::new(self.address + 0xdc) } }
    pub const fn slc1host_func1_int_ena(self) -> Reg<Slc1hostFunc1IntEna, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn slc0host_func2_int_ena(self) -> Reg<Slc0hostFunc2IntEna, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn slc1host_func2_int_ena(self) -> Reg<Slc1hostFunc2IntEna, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn slc0host_int_ena(self) -> Reg<Slc0hostIntEna, RW> { unsafe { Reg::new(self.address + 0xec) } }
    pub const fn slc1host_int_ena(self) -> Reg<Slc1hostIntEna, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn slchost_rx_infor(self, n: usize) -> Reg<SlchostRxInfor, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0xf4 + n * 0x4) } }
    pub const fn slc0host_len_wd(self) -> Reg<Slc0hostLenWd, RW> { unsafe { Reg::new(self.address + 0xfc) } }
    pub const fn slc_apbwin_wdata(self) -> Reg<SlcApbwinWdata, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn slc_apbwin_conf(self) -> Reg<SlcApbwinConf, RW> { unsafe { Reg::new(self.address + 0x104) } }
    pub const fn slc_apbwin_rdata(self) -> Reg<SlcApbwinRdata, R> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn rdclr(self, n: usize) -> Reg<Rdclr, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x10c + n * 0x4) } }
    pub const fn slc0host_int_ena1(self) -> Reg<Slc0hostIntEna1, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn slc1host_int_ena1(self) -> Reg<Slc1hostIntEna1, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn slchostdate(self) -> Reg<Slchostdate, RW> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn slchostid(self) -> Reg<Slchostid, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn conf(self) -> Reg<Conf, RW> { unsafe { Reg::new(self.address + 0x1f0) } }
    pub const fn inf_st(self) -> Reg<InfSt, RW> { unsafe { Reg::new(self.address + 0x1f4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func20(pub u32);

impl Func20 {
    pub const fn slc_func2_int(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc_func2_int(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func21(pub u32);

impl Func21 {
    pub const fn slc_func2_int_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc_func2_int_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Func22(pub u32);

impl Func22 {
    pub const fn slc_func1_mdstat(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc_func1_mdstat(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioStatus(pub u32);

impl GpioStatus {
    pub const fn gpio_sdio_int(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpioIn(pub u32);

impl GpioIn {
    pub const fn gpio_sdio_in(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlchostTokenRdata(pub u32);

impl SlchostTokenRdata {
    pub const fn slc_token0(self) -> u32 { get(self.0, 0, 12) }
    pub const fn slc_rx_pf_valid(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn hostslchost_slc_token1(self) -> u32 { get(self.0, 16, 12) }
    pub const fn slc_rx_pf_eof(self) -> u32 { get(self.0, 28, 4) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcHostPf(pub u32);

impl SlcHostPf {
    pub const fn slc_pf_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0hostIntRaw(pub u32);

impl Slc0hostIntRaw {
    pub const fn slc0_tohost_bit0_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc0_tohost_bit0_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc0_tohost_bit1_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc0_tohost_bit1_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc0_tohost_bit2_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc0_tohost_bit2_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc0_tohost_bit3_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc0_tohost_bit3_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc0_tohost_bit4_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc0_tohost_bit4_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc0_tohost_bit5_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc0_tohost_bit5_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc0_tohost_bit6_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc0_tohost_bit6_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc0_tohost_bit7_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc0_tohost_bit7_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc0_token0_1to0_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc0_token0_1to0_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc0_token1_1to0_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc0_token1_1to0_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc0_token0_0to1_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc0_token0_0to1_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc0_token1_0to1_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc0_token1_0to1_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc0host_rx_sof_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc0host_rx_sof_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc0host_rx_eof_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc0host_rx_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc0host_rx_start_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc0host_rx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc0host_tx_start_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc0host_tx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc0_rx_udf_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc0_rx_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc0_tx_ovf_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc0_tx_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc0_rx_pf_valid_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc0_rx_pf_valid_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc0_ext_bit0_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc0_ext_bit0_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc0_ext_bit1_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc0_ext_bit1_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc0_ext_bit2_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc0_ext_bit2_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc0_ext_bit3_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc0_ext_bit3_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc0_rx_new_packet_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc0_rx_new_packet_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc0_host_rd_retry_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc0_host_rd_retry_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio_sdio_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio_sdio_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1hostIntRaw(pub u32);

impl Slc1hostIntRaw {
    pub const fn slc1_tohost_bit0_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc1_tohost_bit0_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc1_tohost_bit1_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc1_tohost_bit1_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc1_tohost_bit2_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc1_tohost_bit2_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc1_tohost_bit3_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc1_tohost_bit3_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc1_tohost_bit4_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc1_tohost_bit4_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc1_tohost_bit5_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc1_tohost_bit5_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc1_tohost_bit6_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc1_tohost_bit6_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc1_tohost_bit7_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc1_tohost_bit7_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc1_token0_1to0_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc1_token0_1to0_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc1_token1_1to0_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc1_token1_1to0_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc1_token0_0to1_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc1_token0_0to1_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc1_token1_0to1_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc1_token1_0to1_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc1host_rx_sof_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc1host_rx_sof_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc1host_rx_eof_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc1host_rx_eof_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc1host_rx_start_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc1host_rx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc1host_tx_start_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc1host_tx_start_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc1_rx_udf_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_rx_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_tx_ovf_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_tx_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc1_rx_pf_valid_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc1_rx_pf_valid_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc1_ext_bit0_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc1_ext_bit0_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_ext_bit1_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_ext_bit1_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_ext_bit2_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc1_ext_bit2_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc1_ext_bit3_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc1_ext_bit3_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc1_wifi_rx_new_packet_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc1_wifi_rx_new_packet_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc1_host_rd_retry_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc1_host_rd_retry_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn slc1_bt_rx_new_packet_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_slc1_bt_rx_new_packet_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0hostIntSt(pub u32);

impl Slc0hostIntSt {
    pub const fn slc0_tohost_bit0_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slc0_tohost_bit1_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slc0_tohost_bit2_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slc0_tohost_bit3_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn slc0_tohost_bit4_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn slc0_tohost_bit5_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slc0_tohost_bit6_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn slc0_tohost_bit7_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn slc0_token0_1to0_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn slc0_token1_1to0_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn slc0_token0_0to1_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn slc0_token1_0to1_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn slc0host_rx_sof_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn slc0host_rx_eof_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn slc0host_rx_start_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn slc0host_tx_start_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn slc0_rx_udf_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slc0_tx_ovf_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn slc0_rx_pf_valid_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn slc0_ext_bit0_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn slc0_ext_bit1_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn slc0_ext_bit2_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn slc0_ext_bit3_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn slc0_rx_new_packet_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn slc0_host_rd_retry_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn gpio_sdio_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1hostIntSt(pub u32);

impl Slc1hostIntSt {
    pub const fn slc1_tohost_bit0_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn slc1_tohost_bit1_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn slc1_tohost_bit2_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slc1_tohost_bit3_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn slc1_tohost_bit4_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn slc1_tohost_bit5_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn slc1_tohost_bit6_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn slc1_tohost_bit7_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn slc1_token0_1to0_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn slc1_token1_1to0_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn slc1_token0_0to1_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn slc1_token1_0to1_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn slc1host_rx_sof_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn slc1host_rx_eof_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn slc1host_rx_start_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn slc1host_tx_start_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn slc1_rx_udf_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn slc1_tx_ovf_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn slc1_rx_pf_valid_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn slc1_ext_bit0_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn slc1_ext_bit1_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn slc1_ext_bit2_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn slc1_ext_bit3_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn slc1_wifi_rx_new_packet_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn slc1_host_rd_retry_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn slc1_bt_rx_new_packet_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PktLen(pub u32);

impl PktLen {
    pub const fn hostslchost_slc0_len(self) -> u32 { get(self.0, 0, 20) }
    pub const fn hostslchost_slc0_len_check(self) -> u32 { get(self.0, 20, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StateW0(pub u32);

impl StateW0 {
    pub const fn slchost_state0(self) -> u32 { get(self.0, 0, 8) }
    pub const fn slchost_state1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn slchost_state2(self) -> u32 { get(self.0, 16, 8) }
    pub const fn slchost_state3(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StateW1(pub u32);

impl StateW1 {
    pub const fn slchost_state4(self) -> u32 { get(self.0, 0, 8) }
    pub const fn slchost_state5(self) -> u32 { get(self.0, 8, 8) }
    pub const fn slchost_state6(self) -> u32 { get(self.0, 16, 8) }
    pub const fn slchost_state7(self) -> u32 { get(self.0, 24, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW0(pub u32);

impl ConfW0 {
    pub const fn slchost_conf0(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf0(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf1(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf2(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf2(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf3(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf3(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW1(pub u32);

impl ConfW1 {
    pub const fn slchost_conf4(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf4(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf5(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf5(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf6(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf6(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf7(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf7(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW2(pub u32);

impl ConfW2 {
    pub const fn slchost_conf8(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf8(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf9(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf9(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf10(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf10(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf11(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf11(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW3(pub u32);

impl ConfW3 {
    pub const fn slchost_conf12(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf12(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf13(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf13(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf14(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf14(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf15(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf15(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW4(pub u32);

impl ConfW4 {
    pub const fn slchost_conf16(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf16(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf17(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf17(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf18(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf18(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf19(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf19(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW5(pub u32);

impl ConfW5 {
    pub const fn slchost_conf20(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf20(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf21(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf21(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf22(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf22(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf23(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf23(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WinCmd(pub u32);

impl WinCmd {
    pub const fn slchost_win_cmd(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_slchost_win_cmd(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW6(pub u32);

impl ConfW6 {
    pub const fn slchost_conf24(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf24(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf25(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf25(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf26(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf26(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf27(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf27(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW7(pub u32);

impl ConfW7 {
    pub const fn slchost_conf28(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf28(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf29(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf29(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf30(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf30(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf31(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf31(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PktLen2(pub u32);

impl PktLen2 {
    pub const fn hostslchost_slc0_len(self) -> u32 { get(self.0, 0, 20) }
    pub const fn hostslchost_slc0_len_check(self) -> u32 { get(self.0, 20, 12) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW8(pub u32);

impl ConfW8 {
    pub const fn slchost_conf32(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf32(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf33(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf33(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf34(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf34(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf35(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf35(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW9(pub u32);

impl ConfW9 {
    pub const fn slchost_conf36(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf36(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf37(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf37(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf38(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf38(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf39(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf39(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW10(pub u32);

impl ConfW10 {
    pub const fn slchost_conf40(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf40(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf41(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf41(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf42(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf42(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf43(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf43(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW11(pub u32);

impl ConfW11 {
    pub const fn slchost_conf44(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf44(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf45(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf45(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf46(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf46(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf47(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf47(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW12(pub u32);

impl ConfW12 {
    pub const fn slchost_conf48(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf48(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf49(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf49(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf50(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf50(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf51(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf51(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW13(pub u32);

impl ConfW13 {
    pub const fn slchost_conf52(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf52(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf53(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf53(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf54(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf54(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf55(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf55(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW14(pub u32);

impl ConfW14 {
    pub const fn slchost_conf56(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf56(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf57(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf57(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf58(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf58(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf59(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf59(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ConfW15(pub u32);

impl ConfW15 {
    pub const fn slchost_conf60(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_slchost_conf60(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn slchost_conf61(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_slchost_conf61(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn slchost_conf62(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_slchost_conf62(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn slchost_conf63(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_slchost_conf63(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CheckSum(pub u32);

impl CheckSum {
    pub const fn slchost_check_sum(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlchostTokenWdata(pub u32);

impl SlchostTokenWdata {
    pub const fn slchost_token0_wd(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_slchost_token0_wd(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn slchost_token1_wd(self) -> u32 { get(self.0, 16, 12) }
    pub const fn set_slchost_token1_wd(&mut self, value: u32) { set(&mut self.0, 16, 12, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TokenCon(pub u32);

impl TokenCon {
    pub const fn set_slc0host_token0_dec(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_slc0host_token1_dec(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_slc0host_token0_wr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_slc0host_token1_wr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_slc1host_token0_dec(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_slc1host_token1_dec(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_slc1host_token0_wr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_slc1host_token1_wr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_slc0host_len_wr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0hostIntClr(pub u32);

impl Slc0hostIntClr {
    pub const fn set_slc0_tohost_bit0_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_slc0_tohost_bit1_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_slc0_tohost_bit2_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_slc0_tohost_bit3_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_slc0_tohost_bit4_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_slc0_tohost_bit5_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_slc0_tohost_bit6_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_slc0_tohost_bit7_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_slc0_token0_1to0_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_slc0_token1_1to0_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_slc0_token0_0to1_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_slc0_token1_0to1_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_slc0host_rx_sof_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_slc0host_rx_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_slc0host_rx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_slc0host_tx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_slc0_rx_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_slc0_tx_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_slc0_rx_pf_valid_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_slc0_ext_bit0_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_slc0_ext_bit1_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_slc0_ext_bit2_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_slc0_ext_bit3_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_slc0_rx_new_packet_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_slc0_host_rd_retry_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_gpio_sdio_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1hostIntClr(pub u32);

impl Slc1hostIntClr {
    pub const fn set_slc1_tohost_bit0_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_slc1_tohost_bit1_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_slc1_tohost_bit2_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_slc1_tohost_bit3_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_slc1_tohost_bit4_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_slc1_tohost_bit5_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_slc1_tohost_bit6_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_slc1_tohost_bit7_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_slc1_token0_1to0_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_slc1_token1_1to0_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_slc1_token0_0to1_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_slc1_token1_0to1_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_slc1host_rx_sof_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_slc1host_rx_eof_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_slc1host_rx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_slc1host_tx_start_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_slc1_rx_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_slc1_tx_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_slc1_rx_pf_valid_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_slc1_ext_bit0_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_slc1_ext_bit1_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_slc1_ext_bit2_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_slc1_ext_bit3_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_slc1_wifi_rx_new_packet_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_slc1_host_rd_retry_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_slc1_bt_rx_new_packet_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0hostFunc1IntEna(pub u32);

impl Slc0hostFunc1IntEna {
    pub const fn fn1_slc0_tohost_bit0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fn1_slc0_tohost_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fn1_slc0_tohost_bit1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_fn1_slc0_tohost_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn fn1_slc0_tohost_bit2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_fn1_slc0_tohost_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn fn1_slc0_tohost_bit3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_fn1_slc0_tohost_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn fn1_slc0_tohost_bit4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_fn1_slc0_tohost_bit4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn fn1_slc0_tohost_bit5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_fn1_slc0_tohost_bit5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn fn1_slc0_tohost_bit6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_fn1_slc0_tohost_bit6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn fn1_slc0_tohost_bit7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_fn1_slc0_tohost_bit7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn fn1_slc0_token0_1to0_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_fn1_slc0_token0_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fn1_slc0_token1_1to0_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fn1_slc0_token1_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fn1_slc0_token0_0to1_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_fn1_slc0_token0_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fn1_slc0_token1_0to1_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_fn1_slc0_token1_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn fn1_slc0host_rx_sof_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fn1_slc0host_rx_sof_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fn1_slc0host_rx_eof_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fn1_slc0host_rx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fn1_slc0host_rx_start_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fn1_slc0host_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn fn1_slc0host_tx_start_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_fn1_slc0host_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn fn1_slc0_rx_udf_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_fn1_slc0_rx_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn fn1_slc0_tx_ovf_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_fn1_slc0_tx_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn fn1_slc0_rx_pf_valid_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_fn1_slc0_rx_pf_valid_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn fn1_slc0_ext_bit0_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_fn1_slc0_ext_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn fn1_slc0_ext_bit1_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_fn1_slc0_ext_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn fn1_slc0_ext_bit2_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_fn1_slc0_ext_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn fn1_slc0_ext_bit3_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_fn1_slc0_ext_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn fn1_slc0_rx_new_packet_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_fn1_slc0_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn fn1_slc0_host_rd_retry_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_fn1_slc0_host_rd_retry_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn fn1_gpio_sdio_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_fn1_gpio_sdio_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1hostFunc1IntEna(pub u32);

impl Slc1hostFunc1IntEna {
    pub const fn fn1_slc1_tohost_bit0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fn1_slc1_tohost_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fn1_slc1_tohost_bit1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_fn1_slc1_tohost_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn fn1_slc1_tohost_bit2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_fn1_slc1_tohost_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn fn1_slc1_tohost_bit3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_fn1_slc1_tohost_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn fn1_slc1_tohost_bit4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_fn1_slc1_tohost_bit4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn fn1_slc1_tohost_bit5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_fn1_slc1_tohost_bit5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn fn1_slc1_tohost_bit6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_fn1_slc1_tohost_bit6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn fn1_slc1_tohost_bit7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_fn1_slc1_tohost_bit7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn fn1_slc1_token0_1to0_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_fn1_slc1_token0_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fn1_slc1_token1_1to0_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fn1_slc1_token1_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fn1_slc1_token0_0to1_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_fn1_slc1_token0_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fn1_slc1_token1_0to1_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_fn1_slc1_token1_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn fn1_slc1host_rx_sof_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fn1_slc1host_rx_sof_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fn1_slc1host_rx_eof_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fn1_slc1host_rx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fn1_slc1host_rx_start_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fn1_slc1host_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn fn1_slc1host_tx_start_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_fn1_slc1host_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn fn1_slc1_rx_udf_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_fn1_slc1_rx_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn fn1_slc1_tx_ovf_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_fn1_slc1_tx_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn fn1_slc1_rx_pf_valid_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_fn1_slc1_rx_pf_valid_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn fn1_slc1_ext_bit0_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_fn1_slc1_ext_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn fn1_slc1_ext_bit1_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_fn1_slc1_ext_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn fn1_slc1_ext_bit2_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_fn1_slc1_ext_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn fn1_slc1_ext_bit3_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_fn1_slc1_ext_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn fn1_slc1_wifi_rx_new_packet_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_fn1_slc1_wifi_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn fn1_slc1_host_rd_retry_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_fn1_slc1_host_rd_retry_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn fn1_slc1_bt_rx_new_packet_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_fn1_slc1_bt_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0hostFunc2IntEna(pub u32);

impl Slc0hostFunc2IntEna {
    pub const fn fn2_slc0_tohost_bit0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fn2_slc0_tohost_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fn2_slc0_tohost_bit1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_fn2_slc0_tohost_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn fn2_slc0_tohost_bit2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_fn2_slc0_tohost_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn fn2_slc0_tohost_bit3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_fn2_slc0_tohost_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn fn2_slc0_tohost_bit4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_fn2_slc0_tohost_bit4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn fn2_slc0_tohost_bit5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_fn2_slc0_tohost_bit5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn fn2_slc0_tohost_bit6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_fn2_slc0_tohost_bit6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn fn2_slc0_tohost_bit7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_fn2_slc0_tohost_bit7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn fn2_slc0_token0_1to0_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_fn2_slc0_token0_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fn2_slc0_token1_1to0_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fn2_slc0_token1_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fn2_slc0_token0_0to1_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_fn2_slc0_token0_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fn2_slc0_token1_0to1_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_fn2_slc0_token1_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn fn2_slc0host_rx_sof_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fn2_slc0host_rx_sof_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fn2_slc0host_rx_eof_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fn2_slc0host_rx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fn2_slc0host_rx_start_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fn2_slc0host_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn fn2_slc0host_tx_start_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_fn2_slc0host_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn fn2_slc0_rx_udf_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_fn2_slc0_rx_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn fn2_slc0_tx_ovf_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_fn2_slc0_tx_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn fn2_slc0_rx_pf_valid_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_fn2_slc0_rx_pf_valid_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn fn2_slc0_ext_bit0_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_fn2_slc0_ext_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn fn2_slc0_ext_bit1_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_fn2_slc0_ext_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn fn2_slc0_ext_bit2_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_fn2_slc0_ext_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn fn2_slc0_ext_bit3_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_fn2_slc0_ext_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn fn2_slc0_rx_new_packet_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_fn2_slc0_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn fn2_slc0_host_rd_retry_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_fn2_slc0_host_rd_retry_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn fn2_gpio_sdio_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_fn2_gpio_sdio_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1hostFunc2IntEna(pub u32);

impl Slc1hostFunc2IntEna {
    pub const fn fn2_slc1_tohost_bit0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fn2_slc1_tohost_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fn2_slc1_tohost_bit1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_fn2_slc1_tohost_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn fn2_slc1_tohost_bit2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_fn2_slc1_tohost_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn fn2_slc1_tohost_bit3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_fn2_slc1_tohost_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn fn2_slc1_tohost_bit4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_fn2_slc1_tohost_bit4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn fn2_slc1_tohost_bit5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_fn2_slc1_tohost_bit5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn fn2_slc1_tohost_bit6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_fn2_slc1_tohost_bit6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn fn2_slc1_tohost_bit7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_fn2_slc1_tohost_bit7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn fn2_slc1_token0_1to0_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_fn2_slc1_token0_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fn2_slc1_token1_1to0_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fn2_slc1_token1_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fn2_slc1_token0_0to1_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_fn2_slc1_token0_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fn2_slc1_token1_0to1_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_fn2_slc1_token1_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn fn2_slc1host_rx_sof_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fn2_slc1host_rx_sof_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fn2_slc1host_rx_eof_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fn2_slc1host_rx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fn2_slc1host_rx_start_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fn2_slc1host_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn fn2_slc1host_tx_start_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_fn2_slc1host_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn fn2_slc1_rx_udf_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_fn2_slc1_rx_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn fn2_slc1_tx_ovf_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_fn2_slc1_tx_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn fn2_slc1_rx_pf_valid_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_fn2_slc1_rx_pf_valid_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn fn2_slc1_ext_bit0_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_fn2_slc1_ext_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn fn2_slc1_ext_bit1_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_fn2_slc1_ext_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn fn2_slc1_ext_bit2_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_fn2_slc1_ext_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn fn2_slc1_ext_bit3_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_fn2_slc1_ext_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn fn2_slc1_wifi_rx_new_packet_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_fn2_slc1_wifi_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn fn2_slc1_host_rd_retry_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_fn2_slc1_host_rd_retry_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn fn2_slc1_bt_rx_new_packet_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_fn2_slc1_bt_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0hostIntEna(pub u32);

impl Slc0hostIntEna {
    pub const fn slc0_tohost_bit0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc0_tohost_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc0_tohost_bit1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc0_tohost_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc0_tohost_bit2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc0_tohost_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc0_tohost_bit3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc0_tohost_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc0_tohost_bit4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc0_tohost_bit4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc0_tohost_bit5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc0_tohost_bit5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc0_tohost_bit6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc0_tohost_bit6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc0_tohost_bit7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc0_tohost_bit7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc0_token0_1to0_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc0_token0_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc0_token1_1to0_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc0_token1_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc0_token0_0to1_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc0_token0_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc0_token1_0to1_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc0_token1_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc0host_rx_sof_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc0host_rx_sof_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc0host_rx_eof_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc0host_rx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc0host_rx_start_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc0host_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc0host_tx_start_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc0host_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc0_rx_udf_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc0_rx_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc0_tx_ovf_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc0_tx_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc0_rx_pf_valid_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc0_rx_pf_valid_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc0_ext_bit0_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc0_ext_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc0_ext_bit1_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc0_ext_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc0_ext_bit2_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc0_ext_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc0_ext_bit3_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc0_ext_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc0_rx_new_packet_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc0_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc0_host_rd_retry_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc0_host_rd_retry_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio_sdio_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio_sdio_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1hostIntEna(pub u32);

impl Slc1hostIntEna {
    pub const fn slc1_tohost_bit0_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc1_tohost_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc1_tohost_bit1_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc1_tohost_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc1_tohost_bit2_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc1_tohost_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc1_tohost_bit3_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc1_tohost_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc1_tohost_bit4_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc1_tohost_bit4_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc1_tohost_bit5_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc1_tohost_bit5_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc1_tohost_bit6_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc1_tohost_bit6_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc1_tohost_bit7_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc1_tohost_bit7_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc1_token0_1to0_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc1_token0_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc1_token1_1to0_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc1_token1_1to0_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc1_token0_0to1_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc1_token0_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc1_token1_0to1_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc1_token1_0to1_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc1host_rx_sof_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc1host_rx_sof_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc1host_rx_eof_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc1host_rx_eof_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc1host_rx_start_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc1host_rx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc1host_tx_start_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc1host_tx_start_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc1_rx_udf_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_rx_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_tx_ovf_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_tx_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc1_rx_pf_valid_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc1_rx_pf_valid_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc1_ext_bit0_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc1_ext_bit0_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_ext_bit1_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_ext_bit1_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_ext_bit2_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc1_ext_bit2_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc1_ext_bit3_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc1_ext_bit3_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc1_wifi_rx_new_packet_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc1_wifi_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc1_host_rd_retry_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc1_host_rd_retry_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn slc1_bt_rx_new_packet_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_slc1_bt_rx_new_packet_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlchostRxInfor(pub u32);

impl SlchostRxInfor {
    pub const fn slchost_rx_infor(self) -> u32 { get(self.0, 0, 20) }
    pub const fn set_slchost_rx_infor(&mut self, value: u32) { set(&mut self.0, 0, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0hostLenWd(pub u32);

impl Slc0hostLenWd {
    pub const fn slc0host_len_wd(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc0host_len_wd(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcApbwinWdata(pub u32);

impl SlcApbwinWdata {
    pub const fn slc_apbwin_wdata(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slc_apbwin_wdata(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcApbwinConf(pub u32);

impl SlcApbwinConf {
    pub const fn slc_apbwin_addr(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_slc_apbwin_addr(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
    pub const fn slc_apbwin_wr(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_slc_apbwin_wr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn slc_apbwin_start(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_slc_apbwin_start(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlcApbwinRdata(pub u32);

impl SlcApbwinRdata {
    pub const fn slc_apbwin_rdata(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rdclr(pub u32);

impl Rdclr {
    pub const fn slchost_slc_bit7_clraddr(self) -> u32 { get(self.0, 0, 9) }
    pub const fn set_slchost_slc_bit7_clraddr(&mut self, value: u32) { set(&mut self.0, 0, 9, value) }
    pub const fn slchost_slc_bit6_clraddr(self) -> u32 { get(self.0, 9, 9) }
    pub const fn set_slchost_slc_bit6_clraddr(&mut self, value: u32) { set(&mut self.0, 9, 9, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc0hostIntEna1(pub u32);

impl Slc0hostIntEna1 {
    pub const fn slc0_tohost_bit0_int_ena1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc0_tohost_bit0_int_ena1(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc0_tohost_bit1_int_ena1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc0_tohost_bit1_int_ena1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc0_tohost_bit2_int_ena1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc0_tohost_bit2_int_ena1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc0_tohost_bit3_int_ena1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc0_tohost_bit3_int_ena1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc0_tohost_bit4_int_ena1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc0_tohost_bit4_int_ena1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc0_tohost_bit5_int_ena1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc0_tohost_bit5_int_ena1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc0_tohost_bit6_int_ena1(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc0_tohost_bit6_int_ena1(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc0_tohost_bit7_int_ena1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc0_tohost_bit7_int_ena1(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc0_token0_1to0_int_ena1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc0_token0_1to0_int_ena1(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc0_token1_1to0_int_ena1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc0_token1_1to0_int_ena1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc0_token0_0to1_int_ena1(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc0_token0_0to1_int_ena1(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc0_token1_0to1_int_ena1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc0_token1_0to1_int_ena1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc0host_rx_sof_int_ena1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc0host_rx_sof_int_ena1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc0host_rx_eof_int_ena1(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc0host_rx_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc0host_rx_start_int_ena1(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc0host_rx_start_int_ena1(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc0host_tx_start_int_ena1(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc0host_tx_start_int_ena1(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc0_rx_udf_int_ena1(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc0_rx_udf_int_ena1(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc0_tx_ovf_int_ena1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc0_tx_ovf_int_ena1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc0_rx_pf_valid_int_ena1(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc0_rx_pf_valid_int_ena1(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc0_ext_bit0_int_ena1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc0_ext_bit0_int_ena1(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc0_ext_bit1_int_ena1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc0_ext_bit1_int_ena1(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc0_ext_bit2_int_ena1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc0_ext_bit2_int_ena1(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc0_ext_bit3_int_ena1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc0_ext_bit3_int_ena1(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc0_rx_new_packet_int_ena1(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc0_rx_new_packet_int_ena1(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc0_host_rd_retry_int_ena1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc0_host_rd_retry_int_ena1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn gpio_sdio_int_ena1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_gpio_sdio_int_ena1(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slc1hostIntEna1(pub u32);

impl Slc1hostIntEna1 {
    pub const fn slc1_tohost_bit0_int_ena1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_slc1_tohost_bit0_int_ena1(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn slc1_tohost_bit1_int_ena1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_slc1_tohost_bit1_int_ena1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn slc1_tohost_bit2_int_ena1(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_slc1_tohost_bit2_int_ena1(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slc1_tohost_bit3_int_ena1(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slc1_tohost_bit3_int_ena1(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn slc1_tohost_bit4_int_ena1(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_slc1_tohost_bit4_int_ena1(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn slc1_tohost_bit5_int_ena1(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_slc1_tohost_bit5_int_ena1(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn slc1_tohost_bit6_int_ena1(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_slc1_tohost_bit6_int_ena1(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn slc1_tohost_bit7_int_ena1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_slc1_tohost_bit7_int_ena1(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn slc1_token0_1to0_int_ena1(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_slc1_token0_1to0_int_ena1(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn slc1_token1_1to0_int_ena1(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_slc1_token1_1to0_int_ena1(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn slc1_token0_0to1_int_ena1(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slc1_token0_0to1_int_ena1(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn slc1_token1_0to1_int_ena1(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_slc1_token1_0to1_int_ena1(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn slc1host_rx_sof_int_ena1(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_slc1host_rx_sof_int_ena1(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn slc1host_rx_eof_int_ena1(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_slc1host_rx_eof_int_ena1(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn slc1host_rx_start_int_ena1(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_slc1host_rx_start_int_ena1(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn slc1host_tx_start_int_ena1(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_slc1host_tx_start_int_ena1(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn slc1_rx_udf_int_ena1(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_slc1_rx_udf_int_ena1(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn slc1_tx_ovf_int_ena1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_slc1_tx_ovf_int_ena1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn slc1_rx_pf_valid_int_ena1(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_slc1_rx_pf_valid_int_ena1(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn slc1_ext_bit0_int_ena1(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_slc1_ext_bit0_int_ena1(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn slc1_ext_bit1_int_ena1(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_slc1_ext_bit1_int_ena1(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn slc1_ext_bit2_int_ena1(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_slc1_ext_bit2_int_ena1(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn slc1_ext_bit3_int_ena1(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_slc1_ext_bit3_int_ena1(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn slc1_wifi_rx_new_packet_int_ena1(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_slc1_wifi_rx_new_packet_int_ena1(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn slc1_host_rd_retry_int_ena1(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_slc1_host_rd_retry_int_ena1(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn slc1_bt_rx_new_packet_int_ena1(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_slc1_bt_rx_new_packet_int_ena1(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slchostdate(pub u32);

impl Slchostdate {
    pub const fn slchost_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slchost_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Slchostid(pub u32);

impl Slchostid {
    pub const fn slchost_id(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_slchost_id(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Conf(pub u32);

impl Conf {
    pub const fn frc_sdio11(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_frc_sdio11(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn frc_sdio20(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_frc_sdio20(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn frc_neg_samp(self) -> u32 { get(self.0, 10, 5) }
    pub const fn set_frc_neg_samp(&mut self, value: u32) { set(&mut self.0, 10, 5, value) }
    pub const fn frc_pos_samp(self) -> u32 { get(self.0, 15, 5) }
    pub const fn set_frc_pos_samp(&mut self, value: u32) { set(&mut self.0, 15, 5, value) }
    pub const fn frc_quick_in(self) -> u32 { get(self.0, 20, 5) }
    pub const fn set_frc_quick_in(&mut self, value: u32) { set(&mut self.0, 20, 5, value) }
    pub const fn sdio20_int_delay(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_sdio20_int_delay(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn sdio_pad_pullup(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_sdio_pad_pullup(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn hspeed_con_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_hspeed_con_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct InfSt(pub u32);

impl InfSt {
    pub const fn sdio20_mode(self) -> u32 { get(self.0, 0, 5) }
    pub const fn sdio_neg_samp(self) -> u32 { get(self.0, 5, 5) }
    pub const fn sdio_quick_in(self) -> u32 { get(self.0, 10, 5) }
    pub const fn dll_on_sw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_dll_on_sw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn dll_on(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_dll_on(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn clk_mode_sw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_clk_mode_sw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn clk_mode(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_clk_mode(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
}
