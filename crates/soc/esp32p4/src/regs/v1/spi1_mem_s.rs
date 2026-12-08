/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/spi1_mem_s_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Spi1MemS {
    address: usize,
}

impl Spi1MemS {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cmd(self) -> Reg<Cmd, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn addr(self) -> Reg<Addr, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn ctrl1(self) -> Reg<Ctrl1, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn ctrl2(self) -> Reg<Ctrl2, W> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn clock(self) -> Reg<Clock, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn user(self) -> Reg<User, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn user1(self) -> Reg<User1, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn user2(self) -> Reg<User2, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn mosi_dlen(self) -> Reg<MosiDlen, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn miso_dlen(self) -> Reg<MisoDlen, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn rd_status(self) -> Reg<RdStatus, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn misc(self) -> Reg<Misc, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn tx_crc(self) -> Reg<TxCrc, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn cache_fctrl(self) -> Reg<CacheFctrl, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn w(self, n: usize) -> Reg<WReg, RW> { assert!(n < 16); unsafe { Reg::new(self.address + 0x58 + n * 0x4) } }
    pub const fn flash_waiti_ctrl(self) -> Reg<FlashWaitiCtrl, RW> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn flash_sus_ctrl(self) -> Reg<FlashSusCtrl, RW> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn flash_sus_cmd(self) -> Reg<FlashSusCmd, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn sus_status(self) -> Reg<SusStatus, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn ddr(self) -> Reg<Ddr, RW> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn timing_cali(self) -> Reg<TimingCali, RW> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cmd(pub u32);

impl Cmd {
    pub const fn mst_st(self) -> u32 { get(self.0, 0, 4) }
    pub const fn slv_st(self) -> u32 { get(self.0, 4, 4) }
    pub const fn flash_pe(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_flash_pe(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn usr(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_usr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn flash_hpm(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_flash_hpm(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn flash_res(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_flash_res(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn flash_dp(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_flash_dp(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn flash_ce(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_flash_ce(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn flash_be(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_flash_be(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn flash_se(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_flash_se(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn flash_pp(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_flash_pp(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn flash_wrsr(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_flash_wrsr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn flash_rdsr(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_flash_rdsr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn flash_rdid(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_flash_rdid(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn flash_wrdi(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_flash_wrdi(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn flash_wren(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_flash_wren(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn flash_read(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_flash_read(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Addr(pub u32);

impl Addr {
    pub const fn usr_addr_value(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_usr_addr_value(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn fdummy_rin(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_fdummy_rin(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn fdummy_wout(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_fdummy_wout(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn fdout_oct(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_fdout_oct(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn fdin_oct(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_fdin_oct(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn faddr_oct(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_faddr_oct(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn fcmd_quad(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_fcmd_quad(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fcmd_oct(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fcmd_oct(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fcs_crc_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_fcs_crc_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn tx_crc_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_tx_crc_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn fastrd_mode(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fastrd_mode(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fread_dual(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fread_dual(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn resandres(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_resandres(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn q_pol(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_q_pol(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn d_pol(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_d_pol(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn fread_quad(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_fread_quad(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn wp_reg(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_wp_reg(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn wrsr_2b(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_wrsr_2b(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn fread_dio(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_fread_dio(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn fread_qio(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_fread_qio(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl1(pub u32);

impl Ctrl1 {
    pub const fn clk_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_clk_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn cs_hold_dly_res(self) -> u32 { get(self.0, 2, 10) }
    pub const fn set_cs_hold_dly_res(&mut self, value: u32) { set(&mut self.0, 2, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl2(pub u32);

impl Ctrl2 {
    pub const fn set_sync_reset(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clock(pub u32);

impl Clock {
    pub const fn clkcnt_l(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_clkcnt_l(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn clkcnt_h(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_clkcnt_h(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn clkcnt_n(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_clkcnt_n(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn clk_equ_sysclk(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_clk_equ_sysclk(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct User(pub u32);

impl User {
    pub const fn ck_out_edge(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ck_out_edge(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fwrite_dual(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fwrite_dual(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fwrite_quad(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fwrite_quad(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fwrite_dio(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fwrite_dio(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn fwrite_qio(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_fwrite_qio(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn usr_miso_highpart(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_usr_miso_highpart(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn usr_mosi_highpart(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_usr_mosi_highpart(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn usr_dummy_idle(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_usr_dummy_idle(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn usr_mosi(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_usr_mosi(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn usr_miso(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_usr_miso(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn usr_dummy(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_usr_dummy(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn usr_addr(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_usr_addr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn usr_command(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_usr_command(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct User1(pub u32);

impl User1 {
    pub const fn usr_dummy_cyclelen(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_usr_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn usr_addr_bitlen(self) -> u32 { get(self.0, 26, 6) }
    pub const fn set_usr_addr_bitlen(&mut self, value: u32) { set(&mut self.0, 26, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct User2(pub u32);

impl User2 {
    pub const fn usr_command_value(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_usr_command_value(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn usr_command_bitlen(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_usr_command_bitlen(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MosiDlen(pub u32);

impl MosiDlen {
    pub const fn usr_mosi_dbitlen(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_usr_mosi_dbitlen(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MisoDlen(pub u32);

impl MisoDlen {
    pub const fn usr_miso_dbitlen(self) -> u32 { get(self.0, 0, 10) }
    pub const fn set_usr_miso_dbitlen(&mut self, value: u32) { set(&mut self.0, 0, 10, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdStatus(pub u32);

impl RdStatus {
    pub const fn status(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_status(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn wb_mode(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_wb_mode(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Misc(pub u32);

impl Misc {
    pub const fn cs0_dis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cs0_dis(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cs1_dis(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cs1_dis(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn ck_idle_edge(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ck_idle_edge(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn cs_keep_active(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_cs_keep_active(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxCrc(pub u32);

impl TxCrc {
    pub const fn tx_crc_data(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheFctrl(pub u32);

impl CacheFctrl {
    pub const fn cache_usr_addr_4byte(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cache_usr_addr_4byte(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn fdin_dual(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_fdin_dual(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn fdout_dual(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_fdout_dual(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn faddr_dual(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_faddr_dual(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn fdin_quad(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_fdin_quad(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn fdout_quad(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_fdout_quad(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn faddr_quad(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_faddr_quad(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct WReg(pub u32);

impl WReg {
    pub const fn buf(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_buf(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashWaitiCtrl(pub u32);

impl FlashWaitiCtrl {
    pub const fn waiti_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_waiti_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn waiti_dummy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_waiti_dummy(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn waiti_addr_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_waiti_addr_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn waiti_addr_cyclelen(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_waiti_addr_cyclelen(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
    pub const fn waiti_cmd_2b(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_waiti_cmd_2b(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn waiti_dummy_cyclelen(self) -> u32 { get(self.0, 10, 6) }
    pub const fn set_waiti_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 10, 6, value) }
    pub const fn waiti_cmd(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_waiti_cmd(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashSusCtrl(pub u32);

impl FlashSusCtrl {
    pub const fn flash_per(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_flash_per(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn flash_pes(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_flash_pes(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn flash_per_wait_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_flash_per_wait_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn flash_pes_wait_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_flash_pes_wait_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn pes_per_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_pes_per_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn flash_pes_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_flash_pes_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pesr_end_msk(self) -> u32 { get(self.0, 6, 16) }
    pub const fn set_pesr_end_msk(&mut self, value: u32) { set(&mut self.0, 6, 16, value) }
    pub const fn fmem_rd_sus_2b(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_fmem_rd_sus_2b(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn per_end_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_per_end_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn pes_end_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_pes_end_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn sus_timeout_cnt(self) -> u32 { get(self.0, 25, 7) }
    pub const fn set_sus_timeout_cnt(&mut self, value: u32) { set(&mut self.0, 25, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FlashSusCmd(pub u32);

impl FlashSusCmd {
    pub const fn flash_pes_command(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_flash_pes_command(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn wait_pesr_command(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_wait_pesr_command(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SusStatus(pub u32);

impl SusStatus {
    pub const fn flash_sus(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_flash_sus(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn wait_pesr_cmd_2b(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_wait_pesr_cmd_2b(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn flash_hpm_dly_128(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_flash_hpm_dly_128(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn flash_res_dly_128(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_flash_res_dly_128(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn flash_dp_dly_128(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_flash_dp_dly_128(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn flash_per_dly_128(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_flash_per_dly_128(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn flash_pes_dly_128(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_flash_pes_dly_128(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn spi0_lock_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_spi0_lock_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn flash_pesr_cmd_2b(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_flash_pesr_cmd_2b(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn flash_per_command(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_flash_per_command(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn per_end_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_per_end_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pes_end_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pes_end_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn wpe_end_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_wpe_end_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slv_st_end_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slv_st_end_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mst_st_end_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mst_st_end_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn brown_out_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_brown_out_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_per_end_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_pes_end_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_wpe_end_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_slv_st_end_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_mst_st_end_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_brown_out_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn per_end_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_per_end_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn pes_end_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_pes_end_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn wpe_end_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_wpe_end_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn slv_st_end_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slv_st_end_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mst_st_end_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mst_st_end_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn brown_out_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_brown_out_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn per_end_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn pes_end_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn wpe_end_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn slv_st_end_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn mst_st_end_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn brown_out_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ddr(pub u32);

impl Ddr {
    pub const fn fmem_ddr_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fmem_ddr_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fmem_var_dummy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_fmem_var_dummy(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn fmem_ddr_rdat_swp(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_fmem_ddr_rdat_swp(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn fmem_ddr_wdat_swp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_fmem_ddr_wdat_swp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn fmem_ddr_cmd_dis(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_fmem_ddr_cmd_dis(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn fmem_outminbytelen(self) -> u32 { get(self.0, 5, 7) }
    pub const fn set_fmem_outminbytelen(&mut self, value: u32) { set(&mut self.0, 5, 7, value) }
    pub const fn fmem_usr_ddr_dqs_thd(self) -> u32 { get(self.0, 14, 7) }
    pub const fn set_fmem_usr_ddr_dqs_thd(&mut self, value: u32) { set(&mut self.0, 14, 7, value) }
    pub const fn fmem_ddr_dqs_loop(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_fmem_ddr_dqs_loop(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn fmem_clk_diff_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_fmem_clk_diff_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn fmem_dqs_ca_in(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_fmem_dqs_ca_in(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn fmem_hyperbus_dummy_2x(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_fmem_hyperbus_dummy_2x(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn fmem_clk_diff_inv(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_fmem_clk_diff_inv(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn fmem_octa_ram_addr(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_fmem_octa_ram_addr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn fmem_hyperbus_ca(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_fmem_hyperbus_ca(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimingCali(pub u32);

impl TimingCali {
    pub const fn timing_cali(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timing_cali(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn extra_dummy_cyclelen(self) -> u32 { get(self.0, 2, 3) }
    pub const fn set_extra_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 2, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClockGate(pub u32);

impl ClockGate {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}
