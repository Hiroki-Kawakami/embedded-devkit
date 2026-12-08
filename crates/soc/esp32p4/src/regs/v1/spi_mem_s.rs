/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/spi_mem_s_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct SpiMemS {
    address: usize,
}

impl SpiMemS {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn cmd(self) -> Reg<Cmd, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn ctrl1(self) -> Reg<Ctrl1, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn ctrl2(self) -> Reg<Ctrl2, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn clock(self) -> Reg<Clock, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn user(self) -> Reg<User, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn user1(self) -> Reg<User1, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn user2(self) -> Reg<User2, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn rd_status(self) -> Reg<RdStatus, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn misc(self) -> Reg<Misc, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn cache_fctrl(self) -> Reg<CacheFctrl, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn cache_sctrl(self) -> Reg<CacheSctrl, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn sram_cmd(self) -> Reg<SramCmd, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn sram_drd_cmd(self) -> Reg<SramDrdCmd, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn sram_dwr_cmd(self) -> Reg<SramDwrCmd, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn sram_clk(self) -> Reg<SramClk, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn fsm(self) -> Reg<Fsm, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0xc0) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0xc4) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn ddr(self) -> Reg<Ddr, RW> { unsafe { Reg::new(self.address + 0xd4) } }
    pub const fn smem_ddr(self) -> Reg<SmemDdr, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn fmem_pms_attr(self, n: usize) -> Reg<FmemPmsAttr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x100 + n * 0x4) } }
    pub const fn fmem_pms_addr(self, n: usize) -> Reg<FmemPmsAddr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x110 + n * 0x4) } }
    pub const fn fmem_pms_size(self, n: usize) -> Reg<FmemPmsSize, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x120 + n * 0x4) } }
    pub const fn smem_pms_attr(self, n: usize) -> Reg<SmemPmsAttr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x130 + n * 0x4) } }
    pub const fn smem_pms_addr(self, n: usize) -> Reg<SmemPmsAddr, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x140 + n * 0x4) } }
    pub const fn smem_pms_size(self, n: usize) -> Reg<SmemPmsSize, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x150 + n * 0x4) } }
    pub const fn pms_reject(self) -> Reg<PmsReject, RW> { unsafe { Reg::new(self.address + 0x164) } }
    pub const fn ecc_ctrl(self) -> Reg<EccCtrl, RW> { unsafe { Reg::new(self.address + 0x168) } }
    pub const fn ecc_err_addr(self) -> Reg<EccErrAddr, RW> { unsafe { Reg::new(self.address + 0x16c) } }
    pub const fn axi_err_addr(self) -> Reg<AxiErrAddr, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn smem_ecc_ctrl(self) -> Reg<SmemEccCtrl, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn smem_axi_addr_ctrl(self) -> Reg<SmemAxiAddrCtrl, R> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn axi_err_resp_en(self) -> Reg<AxiErrRespEn, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn timing_cali(self) -> Reg<TimingCali, RW> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn din_mode(self) -> Reg<DinMode, RW> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn din_num(self) -> Reg<DinNum, RW> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn dout_mode(self) -> Reg<DoutMode, RW> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn smem_timing_cali(self) -> Reg<SmemTimingCali, RW> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn smem_din_mode(self) -> Reg<SmemDinMode, RW> { unsafe { Reg::new(self.address + 0x194) } }
    pub const fn smem_din_num(self) -> Reg<SmemDinNum, RW> { unsafe { Reg::new(self.address + 0x198) } }
    pub const fn smem_dout_mode(self) -> Reg<SmemDoutMode, RW> { unsafe { Reg::new(self.address + 0x19c) } }
    pub const fn smem_ac(self) -> Reg<SmemAc, RW> { unsafe { Reg::new(self.address + 0x1a0) } }
    pub const fn smem_din_hex_mode(self) -> Reg<SmemDinHexMode, RW> { unsafe { Reg::new(self.address + 0x1a4) } }
    pub const fn smem_din_hex_num(self) -> Reg<SmemDinHexNum, RW> { unsafe { Reg::new(self.address + 0x1a8) } }
    pub const fn smem_dout_hex_mode(self) -> Reg<SmemDoutHexMode, RW> { unsafe { Reg::new(self.address + 0x1ac) } }
    pub const fn clock_gate(self) -> Reg<ClockGate, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn xts_plain_base(self) -> Reg<XtsPlainBase, RW> { unsafe { Reg::new(self.address + 0x300) } }
    pub const fn xts_linesize(self) -> Reg<XtsLinesize, RW> { unsafe { Reg::new(self.address + 0x340) } }
    pub const fn xts_destination(self) -> Reg<XtsDestination, RW> { unsafe { Reg::new(self.address + 0x344) } }
    pub const fn xts_physical_address(self) -> Reg<XtsPhysicalAddress, RW> { unsafe { Reg::new(self.address + 0x348) } }
    pub const fn xts_trigger(self) -> Reg<XtsTrigger, W> { unsafe { Reg::new(self.address + 0x34c) } }
    pub const fn xts_release(self) -> Reg<XtsRelease, W> { unsafe { Reg::new(self.address + 0x350) } }
    pub const fn xts_destroy(self) -> Reg<XtsDestroy, W> { unsafe { Reg::new(self.address + 0x354) } }
    pub const fn xts_state(self) -> Reg<XtsState, R> { unsafe { Reg::new(self.address + 0x358) } }
    pub const fn xts_date(self) -> Reg<XtsDate, RW> { unsafe { Reg::new(self.address + 0x35c) } }
    pub const fn mmu_item_content(self) -> Reg<MmuItemContent, RW> { unsafe { Reg::new(self.address + 0x37c) } }
    pub const fn mmu_item_index(self) -> Reg<MmuItemIndex, RW> { unsafe { Reg::new(self.address + 0x380) } }
    pub const fn mmu_power_ctrl(self) -> Reg<MmuPowerCtrl, RW> { unsafe { Reg::new(self.address + 0x384) } }
    pub const fn dpa_ctrl(self) -> Reg<DpaCtrl, RW> { unsafe { Reg::new(self.address + 0x388) } }
    pub const fn registerrnd_eco_high(self) -> Reg<RegisterrndEcoHigh, RW> { unsafe { Reg::new(self.address + 0x3f0) } }
    pub const fn registerrnd_eco_low(self) -> Reg<RegisterrndEcoLow, RW> { unsafe { Reg::new(self.address + 0x3f4) } }
    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x3fc) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cmd(pub u32);

impl Cmd {
    pub const fn mst_st(self) -> u32 { get(self.0, 0, 4) }
    pub const fn slv_st(self) -> u32 { get(self.0, 4, 4) }
    pub const fn usr(self) -> bool { get(self.0, 18, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn wdummy_dqs_always_out(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_wdummy_dqs_always_out(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn wdummy_always_out(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_wdummy_always_out(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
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
    pub const fn fastrd_mode(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fastrd_mode(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fread_dual(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fread_dual(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn q_pol(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_q_pol(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn d_pol(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_d_pol(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn fread_quad(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_fread_quad(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn wp_reg(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_wp_reg(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn fread_dio(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_fread_dio(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn fread_qio(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_fread_qio(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn dqs_ie_always_on(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_dqs_ie_always_on(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn data_ie_always_on(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_data_ie_always_on(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl1(pub u32);

impl Ctrl1 {
    pub const fn clk_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_clk_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn ar_size0_1_support_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_ar_size0_1_support_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn aw_size0_1_support_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_aw_size0_1_support_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn axi_rdata_back_fast(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_axi_rdata_back_fast(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn rresp_ecc_err_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_rresp_ecc_err_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ar_splice_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_ar_splice_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn aw_splice_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_aw_splice_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn ram0_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn dual_ram_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn fast_write_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_fast_write_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_rxfifo_rst(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_txfifo_rst(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl2(pub u32);

impl Ctrl2 {
    pub const fn cs_setup_time(self) -> u32 { get(self.0, 0, 5) }
    pub const fn set_cs_setup_time(&mut self, value: u32) { set(&mut self.0, 0, 5, value) }
    pub const fn cs_hold_time(self) -> u32 { get(self.0, 5, 5) }
    pub const fn set_cs_hold_time(&mut self, value: u32) { set(&mut self.0, 5, 5, value) }
    pub const fn ecc_cs_hold_time(self) -> u32 { get(self.0, 10, 3) }
    pub const fn set_ecc_cs_hold_time(&mut self, value: u32) { set(&mut self.0, 10, 3, value) }
    pub const fn ecc_skip_page_corner(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_ecc_skip_page_corner(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn ecc_16to18_byte_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_ecc_16to18_byte_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn split_trans_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_split_trans_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn cs_hold_delay(self) -> u32 { get(self.0, 25, 6) }
    pub const fn set_cs_hold_delay(&mut self, value: u32) { set(&mut self.0, 25, 6, value) }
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
    pub const fn cs_hold(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_cs_hold(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn cs_setup(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_cs_setup(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ck_out_edge(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ck_out_edge(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn usr_dummy_idle(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_usr_dummy_idle(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn usr_dummy(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_usr_dummy(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct User1(pub u32);

impl User1 {
    pub const fn usr_dummy_cyclelen(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_usr_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn usr_dbytelen(self) -> u32 { get(self.0, 6, 3) }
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
pub struct RdStatus(pub u32);

impl RdStatus {
    pub const fn wb_mode(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_wb_mode(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Misc(pub u32);

impl Misc {
    pub const fn fsub_pin(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_fsub_pin(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ssub_pin(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ssub_pin(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ck_idle_edge(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ck_idle_edge(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn cs_keep_active(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_cs_keep_active(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheFctrl(pub u32);

impl CacheFctrl {
    pub const fn axi_req_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_axi_req_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cache_usr_addr_4byte(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cache_usr_addr_4byte(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cache_flash_usr_cmd(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cache_flash_usr_cmd(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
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
    pub const fn same_aw_ar_addr_chk_en(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_same_aw_ar_addr_chk_en(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn close_axi_inf_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_close_axi_inf_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CacheSctrl(pub u32);

impl CacheSctrl {
    pub const fn cache_usr_saddr_4byte(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cache_usr_saddr_4byte(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn usr_sram_dio(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_usr_sram_dio(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn usr_sram_qio(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_usr_sram_qio(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn usr_wr_sram_dummy(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_usr_wr_sram_dummy(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn usr_rd_sram_dummy(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_usr_rd_sram_dummy(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn cache_sram_usr_rcmd(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_cache_sram_usr_rcmd(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn sram_rdummy_cyclelen(self) -> u32 { get(self.0, 6, 6) }
    pub const fn set_sram_rdummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 6, 6, value) }
    pub const fn sram_addr_bitlen(self) -> u32 { get(self.0, 14, 6) }
    pub const fn set_sram_addr_bitlen(&mut self, value: u32) { set(&mut self.0, 14, 6, value) }
    pub const fn cache_sram_usr_wcmd(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_cache_sram_usr_wcmd(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn sram_oct(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_sram_oct(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn sram_wdummy_cyclelen(self) -> u32 { get(self.0, 22, 6) }
    pub const fn set_sram_wdummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 22, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SramCmd(pub u32);

impl SramCmd {
    pub const fn sclk_mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_sclk_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn swb_mode(self) -> u32 { get(self.0, 2, 8) }
    pub const fn set_swb_mode(&mut self, value: u32) { set(&mut self.0, 2, 8, value) }
    pub const fn sdin_dual(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_sdin_dual(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn sdout_dual(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_sdout_dual(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn saddr_dual(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_saddr_dual(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn sdin_quad(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_sdin_quad(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn sdout_quad(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_sdout_quad(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn saddr_quad(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_saddr_quad(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn scmd_quad(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_scmd_quad(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn sdin_oct(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_sdin_oct(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn sdout_oct(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_sdout_oct(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn saddr_oct(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_saddr_oct(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn scmd_oct(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_scmd_oct(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn sdummy_rin(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_sdummy_rin(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn sdummy_wout(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_sdummy_wout(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn smem_wdummy_dqs_always_out(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_smem_wdummy_dqs_always_out(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn smem_wdummy_always_out(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_smem_wdummy_always_out(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn sdin_hex(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_sdin_hex(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn sdout_hex(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_sdout_hex(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn smem_dqs_ie_always_on(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_smem_dqs_ie_always_on(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn smem_data_ie_always_on(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_smem_data_ie_always_on(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SramDrdCmd(pub u32);

impl SramDrdCmd {
    pub const fn cache_sram_usr_rd_cmd_value(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cache_sram_usr_rd_cmd_value(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cache_sram_usr_rd_cmd_bitlen(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_cache_sram_usr_rd_cmd_bitlen(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SramDwrCmd(pub u32);

impl SramDwrCmd {
    pub const fn cache_sram_usr_wr_cmd_value(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cache_sram_usr_wr_cmd_value(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn cache_sram_usr_wr_cmd_bitlen(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_cache_sram_usr_wr_cmd_bitlen(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SramClk(pub u32);

impl SramClk {
    pub const fn sclkcnt_l(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_sclkcnt_l(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn sclkcnt_h(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_sclkcnt_h(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn sclkcnt_n(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_sclkcnt_n(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn sclk_equ_sysclk(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_sclk_equ_sysclk(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fsm(pub u32);

impl Fsm {
    pub const fn lock_delay_time(self) -> u32 { get(self.0, 7, 5) }
    pub const fn set_lock_delay_time(&mut self, value: u32) { set(&mut self.0, 7, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn slv_st_end_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slv_st_end_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mst_st_end_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mst_st_end_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ecc_err_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ecc_err_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pms_reject_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_pms_reject_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn axi_raddr_err_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_axi_raddr_err_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn axi_wr_flash_err_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_axi_wr_flash_err_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn axi_waddr_err_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_axi_waddr_err_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn dqs0_afifo_ovf_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_dqs0_afifo_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn dqs1_afifo_ovf_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_dqs1_afifo_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn bus_fifo1_udf_int_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_bus_fifo1_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn bus_fifo0_udf_int_ena(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bus_fifo0_udf_int_ena(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_slv_st_end_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_mst_st_end_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_ecc_err_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_pms_reject_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_axi_raddr_err_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_axi_wr_flash_err_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_axi_waddr_err_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_dqs0_afifo_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_dqs1_afifo_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn set_bus_fifo1_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn set_bus_fifo0_udf_int_clr(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn slv_st_end_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_slv_st_end_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mst_st_end_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mst_st_end_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn ecc_err_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_ecc_err_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn pms_reject_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_pms_reject_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn axi_raddr_err_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_axi_raddr_err_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn axi_wr_flash_err_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_axi_wr_flash_err_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn axi_waddr_err_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_axi_waddr_err_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn dqs0_afifo_ovf_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_dqs0_afifo_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn dqs1_afifo_ovf_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_dqs1_afifo_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn bus_fifo1_udf_int_raw(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_bus_fifo1_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn bus_fifo0_udf_int_raw(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_bus_fifo0_udf_int_raw(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn slv_st_end_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn mst_st_end_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn ecc_err_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn pms_reject_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn axi_raddr_err_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn axi_wr_flash_err_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn axi_waddr_err_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn dqs0_afifo_ovf_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn dqs1_afifo_ovf_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn bus_fifo1_udf_int_st(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn bus_fifo0_udf_int_st(self) -> bool { get(self.0, 31, 1) != 0 }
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
    pub const fn fmem_tx_ddr_msk_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fmem_tx_ddr_msk_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fmem_rx_ddr_msk_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fmem_rx_ddr_msk_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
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
pub struct SmemDdr(pub u32);

impl SmemDdr {
    pub const fn smem_ddr_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_smem_ddr_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn smem_var_dummy(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_smem_var_dummy(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn smem_ddr_rdat_swp(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_smem_ddr_rdat_swp(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn smem_ddr_wdat_swp(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_smem_ddr_wdat_swp(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn smem_ddr_cmd_dis(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_smem_ddr_cmd_dis(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn smem_outminbytelen(self) -> u32 { get(self.0, 5, 7) }
    pub const fn set_smem_outminbytelen(&mut self, value: u32) { set(&mut self.0, 5, 7, value) }
    pub const fn smem_tx_ddr_msk_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_smem_tx_ddr_msk_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn smem_rx_ddr_msk_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_smem_rx_ddr_msk_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn smem_usr_ddr_dqs_thd(self) -> u32 { get(self.0, 14, 7) }
    pub const fn set_smem_usr_ddr_dqs_thd(&mut self, value: u32) { set(&mut self.0, 14, 7, value) }
    pub const fn smem_ddr_dqs_loop(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_smem_ddr_dqs_loop(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn smem_clk_diff_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_smem_clk_diff_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn smem_dqs_ca_in(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_smem_dqs_ca_in(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn smem_hyperbus_dummy_2x(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_smem_hyperbus_dummy_2x(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn smem_clk_diff_inv(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_smem_clk_diff_inv(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn smem_octa_ram_addr(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_smem_octa_ram_addr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn smem_hyperbus_ca(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_smem_hyperbus_ca(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FmemPmsAttr(pub u32);

impl FmemPmsAttr {
    pub const fn fmem_pms_rd_attr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_fmem_pms_rd_attr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fmem_pms_wr_attr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_fmem_pms_wr_attr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn fmem_pms_ecc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_fmem_pms_ecc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FmemPmsAddr(pub u32);

impl FmemPmsAddr {
    pub const fn fmem_pms_addr_s(self) -> u32 { get(self.0, 0, 27) }
    pub const fn set_fmem_pms_addr_s(&mut self, value: u32) { set(&mut self.0, 0, 27, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FmemPmsSize(pub u32);

impl FmemPmsSize {
    pub const fn fmem_pms_size(self) -> u32 { get(self.0, 0, 15) }
    pub const fn set_fmem_pms_size(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemPmsAttr(pub u32);

impl SmemPmsAttr {
    pub const fn smem_pms_rd_attr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_smem_pms_rd_attr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn smem_pms_wr_attr(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_smem_pms_wr_attr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn smem_pms_ecc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_smem_pms_ecc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemPmsAddr(pub u32);

impl SmemPmsAddr {
    pub const fn smem_pms_addr_s(self) -> u32 { get(self.0, 0, 27) }
    pub const fn set_smem_pms_addr_s(&mut self, value: u32) { set(&mut self.0, 0, 27, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemPmsSize(pub u32);

impl SmemPmsSize {
    pub const fn smem_pms_size(self) -> u32 { get(self.0, 0, 15) }
    pub const fn set_smem_pms_size(&mut self, value: u32) { set(&mut self.0, 0, 15, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PmsReject(pub u32);

impl PmsReject {
    pub const fn reject_addr(self) -> u32 { get(self.0, 0, 27) }
    pub const fn set_reject_addr(&mut self, value: u32) { set(&mut self.0, 0, 27, value) }
    pub const fn pm_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_pm_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn pms_ld(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_pms_ld(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn pms_st(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_pms_st(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn pms_multi_hit(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_pms_multi_hit(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn pms_ivd(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_pms_ivd(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EccCtrl(pub u32);

impl EccCtrl {
    pub const fn ecc_err_cnt(self) -> u32 { get(self.0, 5, 6) }
    pub const fn set_ecc_err_cnt(&mut self, value: u32) { set(&mut self.0, 5, 6, value) }
    pub const fn fmem_ecc_err_int_num(self) -> u32 { get(self.0, 11, 6) }
    pub const fn set_fmem_ecc_err_int_num(&mut self, value: u32) { set(&mut self.0, 11, 6, value) }
    pub const fn fmem_ecc_err_int_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_fmem_ecc_err_int_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn fmem_page_size(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_fmem_page_size(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn fmem_ecc_addr_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_fmem_ecc_addr_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn usr_ecc_addr_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_usr_ecc_addr_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn ecc_continue_record_err_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ecc_continue_record_err_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn ecc_err_bits(self) -> u32 { get(self.0, 25, 7) }
    pub const fn set_ecc_err_bits(&mut self, value: u32) { set(&mut self.0, 25, 7, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EccErrAddr(pub u32);

impl EccErrAddr {
    pub const fn ecc_err_addr(self) -> u32 { get(self.0, 0, 27) }
    pub const fn set_ecc_err_addr(&mut self, value: u32) { set(&mut self.0, 0, 27, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiErrAddr(pub u32);

impl AxiErrAddr {
    pub const fn axi_err_addr(self) -> u32 { get(self.0, 0, 27) }
    pub const fn set_axi_err_addr(&mut self, value: u32) { set(&mut self.0, 0, 27, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemEccCtrl(pub u32);

impl SmemEccCtrl {
    pub const fn smem_ecc_err_int_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_smem_ecc_err_int_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn smem_page_size(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_smem_page_size(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn smem_ecc_addr_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_smem_ecc_addr_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemAxiAddrCtrl(pub u32);

impl SmemAxiAddrCtrl {
    pub const fn all_fifo_empty(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn rdata_afifo_rempty(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn raddr_afifo_rempty(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn wdata_afifo_rempty(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn wblen_afifo_rempty(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn all_axi_trans_afifo_empty(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiErrRespEn(pub u32);

impl AxiErrRespEn {
    pub const fn aw_resp_en_mmu_vld(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_aw_resp_en_mmu_vld(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn aw_resp_en_mmu_gid(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_aw_resp_en_mmu_gid(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn aw_resp_en_axi_size(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_aw_resp_en_axi_size(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn aw_resp_en_axi_flash(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_aw_resp_en_axi_flash(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn aw_resp_en_mmu_ecc(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_aw_resp_en_mmu_ecc(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn aw_resp_en_mmu_sens(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_aw_resp_en_mmu_sens(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn aw_resp_en_axi_wstrb(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_aw_resp_en_axi_wstrb(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn ar_resp_en_mmu_vld(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_ar_resp_en_mmu_vld(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn ar_resp_en_mmu_gid(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_ar_resp_en_mmu_gid(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn ar_resp_en_mmu_ecc(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_ar_resp_en_mmu_ecc(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn ar_resp_en_mmu_sens(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_ar_resp_en_mmu_sens(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ar_resp_en_axi_size(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ar_resp_en_axi_size(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimingCali(pub u32);

impl TimingCali {
    pub const fn timing_clk_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_timing_clk_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timing_cali(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timing_cali(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn extra_dummy_cyclelen(self) -> u32 { get(self.0, 2, 3) }
    pub const fn set_extra_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 2, 3, value) }
    pub const fn dll_timing_cali(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dll_timing_cali(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_timing_cali_update(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DinMode(pub u32);

impl DinMode {
    pub const fn din0_mode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_din0_mode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn din1_mode(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_din1_mode(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn din2_mode(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_din2_mode(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn din3_mode(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_din3_mode(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn din4_mode(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_din4_mode(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn din5_mode(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_din5_mode(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn din6_mode(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_din6_mode(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn din7_mode(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_din7_mode(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
    pub const fn dins_mode(self) -> u32 { get(self.0, 24, 3) }
    pub const fn set_dins_mode(&mut self, value: u32) { set(&mut self.0, 24, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DinNum(pub u32);

impl DinNum {
    pub const fn din0_num(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_din0_num(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn din1_num(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_din1_num(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn din2_num(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_din2_num(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn din3_num(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_din3_num(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn din4_num(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_din4_num(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn din5_num(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_din5_num(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn din6_num(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_din6_num(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn din7_num(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_din7_num(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn dins_num(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_dins_num(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DoutMode(pub u32);

impl DoutMode {
    pub const fn dout0_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dout0_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dout1_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dout1_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dout2_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dout2_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dout3_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_dout3_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn dout4_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_dout4_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dout5_mode(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dout5_mode(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn dout6_mode(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_dout6_mode(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn dout7_mode(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_dout7_mode(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn douts_mode(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_douts_mode(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemTimingCali(pub u32);

impl SmemTimingCali {
    pub const fn smem_timing_clk_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_smem_timing_clk_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn smem_timing_cali(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_smem_timing_cali(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn smem_extra_dummy_cyclelen(self) -> u32 { get(self.0, 2, 3) }
    pub const fn set_smem_extra_dummy_cyclelen(&mut self, value: u32) { set(&mut self.0, 2, 3, value) }
    pub const fn smem_dll_timing_cali(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_smem_dll_timing_cali(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemDinMode(pub u32);

impl SmemDinMode {
    pub const fn smem_din0_mode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_smem_din0_mode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn smem_din1_mode(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_smem_din1_mode(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn smem_din2_mode(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_smem_din2_mode(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn smem_din3_mode(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_smem_din3_mode(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn smem_din4_mode(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_smem_din4_mode(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn smem_din5_mode(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_smem_din5_mode(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn smem_din6_mode(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_smem_din6_mode(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn smem_din7_mode(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_smem_din7_mode(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
    pub const fn smem_dins_mode(self) -> u32 { get(self.0, 24, 3) }
    pub const fn set_smem_dins_mode(&mut self, value: u32) { set(&mut self.0, 24, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemDinNum(pub u32);

impl SmemDinNum {
    pub const fn smem_din0_num(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_smem_din0_num(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn smem_din1_num(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_smem_din1_num(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn smem_din2_num(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_smem_din2_num(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn smem_din3_num(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_smem_din3_num(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn smem_din4_num(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_smem_din4_num(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn smem_din5_num(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_smem_din5_num(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn smem_din6_num(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_smem_din6_num(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn smem_din7_num(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_smem_din7_num(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn smem_dins_num(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_smem_dins_num(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemDoutMode(pub u32);

impl SmemDoutMode {
    pub const fn smem_dout0_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_smem_dout0_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn smem_dout1_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_smem_dout1_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn smem_dout2_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_smem_dout2_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn smem_dout3_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_smem_dout3_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn smem_dout4_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_smem_dout4_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn smem_dout5_mode(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_smem_dout5_mode(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn smem_dout6_mode(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_smem_dout6_mode(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn smem_dout7_mode(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_smem_dout7_mode(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn smem_douts_mode(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_smem_douts_mode(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemAc(pub u32);

impl SmemAc {
    pub const fn smem_cs_setup(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_smem_cs_setup(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn smem_cs_hold(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_smem_cs_hold(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn smem_cs_setup_time(self) -> u32 { get(self.0, 2, 5) }
    pub const fn set_smem_cs_setup_time(&mut self, value: u32) { set(&mut self.0, 2, 5, value) }
    pub const fn smem_cs_hold_time(self) -> u32 { get(self.0, 7, 5) }
    pub const fn set_smem_cs_hold_time(&mut self, value: u32) { set(&mut self.0, 7, 5, value) }
    pub const fn smem_ecc_cs_hold_time(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_smem_ecc_cs_hold_time(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn smem_ecc_skip_page_corner(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_smem_ecc_skip_page_corner(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn smem_ecc_16to18_byte_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_smem_ecc_16to18_byte_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn smem_cs_hold_delay(self) -> u32 { get(self.0, 25, 6) }
    pub const fn set_smem_cs_hold_delay(&mut self, value: u32) { set(&mut self.0, 25, 6, value) }
    pub const fn smem_split_trans_en(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_smem_split_trans_en(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemDinHexMode(pub u32);

impl SmemDinHexMode {
    pub const fn smem_din08_mode(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_smem_din08_mode(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn smem_din09_mode(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_smem_din09_mode(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn smem_din10_mode(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_smem_din10_mode(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn smem_din11_mode(self) -> u32 { get(self.0, 9, 3) }
    pub const fn set_smem_din11_mode(&mut self, value: u32) { set(&mut self.0, 9, 3, value) }
    pub const fn smem_din12_mode(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_smem_din12_mode(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn smem_din13_mode(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_smem_din13_mode(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn smem_din14_mode(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_smem_din14_mode(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn smem_din15_mode(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_smem_din15_mode(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
    pub const fn smem_dins_hex_mode(self) -> u32 { get(self.0, 24, 3) }
    pub const fn set_smem_dins_hex_mode(&mut self, value: u32) { set(&mut self.0, 24, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemDinHexNum(pub u32);

impl SmemDinHexNum {
    pub const fn smem_din08_num(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_smem_din08_num(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn smem_din09_num(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_smem_din09_num(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn smem_din10_num(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_smem_din10_num(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn smem_din11_num(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_smem_din11_num(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn smem_din12_num(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_smem_din12_num(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn smem_din13_num(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_smem_din13_num(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn smem_din14_num(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_smem_din14_num(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn smem_din15_num(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_smem_din15_num(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn smem_dins_hex_num(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_smem_dins_hex_num(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SmemDoutHexMode(pub u32);

impl SmemDoutHexMode {
    pub const fn smem_dout08_mode(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_smem_dout08_mode(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn smem_dout09_mode(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_smem_dout09_mode(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn smem_dout10_mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_smem_dout10_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn smem_dout11_mode(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_smem_dout11_mode(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn smem_dout12_mode(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_smem_dout12_mode(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn smem_dout13_mode(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_smem_dout13_mode(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn smem_dout14_mode(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_smem_dout14_mode(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn smem_dout15_mode(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_smem_dout15_mode(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn smem_douts_hex_mode(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_smem_douts_hex_mode(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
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
pub struct XtsPlainBase(pub u32);

impl XtsPlainBase {
    pub const fn xts_plain(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_xts_plain(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtsLinesize(pub u32);

impl XtsLinesize {
    pub const fn xts_linesize(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_xts_linesize(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtsDestination(pub u32);

impl XtsDestination {
    pub const fn xts_destination(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_xts_destination(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtsPhysicalAddress(pub u32);

impl XtsPhysicalAddress {
    pub const fn xts_physical_address(self) -> u32 { get(self.0, 0, 26) }
    pub const fn set_xts_physical_address(&mut self, value: u32) { set(&mut self.0, 0, 26, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtsTrigger(pub u32);

impl XtsTrigger {
    pub const fn set_xts_trigger(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtsRelease(pub u32);

impl XtsRelease {
    pub const fn set_xts_release(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtsDestroy(pub u32);

impl XtsDestroy {
    pub const fn set_xts_destroy(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtsState(pub u32);

impl XtsState {
    pub const fn xts_state(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XtsDate(pub u32);

impl XtsDate {
    pub const fn xts_date(self) -> u32 { get(self.0, 0, 30) }
    pub const fn set_xts_date(&mut self, value: u32) { set(&mut self.0, 0, 30, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MmuItemContent(pub u32);

impl MmuItemContent {
    pub const fn mmu_item_content(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_mmu_item_content(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MmuItemIndex(pub u32);

impl MmuItemIndex {
    pub const fn mmu_item_index(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_mmu_item_index(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MmuPowerCtrl(pub u32);

impl MmuPowerCtrl {
    pub const fn mmu_mem_force_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mmu_mem_force_on(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mmu_mem_force_pd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mmu_mem_force_pd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mmu_mem_force_pu(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mmu_mem_force_pu(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn aux_ctrl(self) -> u32 { get(self.0, 16, 14) }
    pub const fn set_aux_ctrl(&mut self, value: u32) { set(&mut self.0, 16, 14, value) }
    pub const fn rdn_ena(self) -> bool { get(self.0, 30, 1) != 0 }
    pub const fn set_rdn_ena(&mut self, value: bool) { set(&mut self.0, 30, 1, value as u32) }
    pub const fn rdn_result(self) -> bool { get(self.0, 31, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DpaCtrl(pub u32);

impl DpaCtrl {
    pub const fn crypt_security_level(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_crypt_security_level(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn crypt_calc_d_dpa_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_crypt_calc_d_dpa_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn crypt_dpa_select_register(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_crypt_dpa_select_register(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegisterrndEcoHigh(pub u32);

impl RegisterrndEcoHigh {
    pub const fn registerrnd_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_registerrnd_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegisterrndEcoLow(pub u32);

impl RegisterrndEcoLow {
    pub const fn registerrnd_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_registerrnd_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}
