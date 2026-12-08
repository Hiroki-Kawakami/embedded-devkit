/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/sdmmc_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Sdmmc {
    address: usize,
}

impl Sdmmc {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrl(self) -> Reg<Ctrl, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn clkdiv(self) -> Reg<Clkdiv, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn clksrc(self) -> Reg<Clksrc, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn clkena(self) -> Reg<Clkena, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn tmout(self) -> Reg<Tmout, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn ctype(self) -> Reg<Ctype, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn blksiz(self) -> Reg<Blksiz, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn bytcnt(self) -> Reg<Bytcnt, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn intmask(self) -> Reg<Intmask, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn cmdarg(self) -> Reg<Cmdarg, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn cmd(self) -> Reg<Cmd, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn resp(self, n: usize) -> Reg<Resp, R> { assert!(n < 4); unsafe { Reg::new(self.address + 0x30 + n * 0x4) } }
    pub const fn mintsts(self) -> Reg<Mintsts, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn rintsts(self) -> Reg<Rintsts, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn status(self) -> Reg<Status, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn fifoth(self) -> Reg<Fifoth, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn cdetect(self) -> Reg<Cdetect, R> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn wrtprt(self) -> Reg<Wrtprt, R> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn tcbcnt(self) -> Reg<Tcbcnt, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn tbbcnt(self) -> Reg<Tbbcnt, R> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn debnce(self) -> Reg<Debnce, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn usrid(self) -> Reg<Usrid, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn verid(self) -> Reg<Verid, R> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn hcon(self) -> Reg<Hcon, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn uhs(self) -> Reg<Uhs, RW> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn rst_n(self) -> Reg<RstN, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn bmod(self) -> Reg<Bmod, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn pldmnd(self) -> Reg<Pldmnd, W> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn dbaddr(self) -> Reg<Dbaddr, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn idsts(self) -> Reg<Idsts, RW> { unsafe { Reg::new(self.address + 0x8c) } }
    pub const fn idinten(self) -> Reg<Idinten, RW> { unsafe { Reg::new(self.address + 0x90) } }
    pub const fn dscaddr(self) -> Reg<Dscaddr, R> { unsafe { Reg::new(self.address + 0x94) } }
    pub const fn bufaddr(self) -> Reg<Bufaddr, R> { unsafe { Reg::new(self.address + 0x98) } }
    pub const fn cardthrctl(self) -> Reg<Cardthrctl, RW> { unsafe { Reg::new(self.address + 0x100) } }
    pub const fn emmcddr(self) -> Reg<Emmcddr, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn enshift(self) -> Reg<Enshift, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn buffifo(self) -> Reg<Buffifo, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn clk_edge_sel(self) -> Reg<ClkEdgeSel, RW> { unsafe { Reg::new(self.address + 0x800) } }
    pub const fn raw_ints(self) -> Reg<RawInts, R> { unsafe { Reg::new(self.address + 0x804) } }
    pub const fn dll_clk_conf(self) -> Reg<DllClkConf, RW> { unsafe { Reg::new(self.address + 0x808) } }
    pub const fn dll_conf(self) -> Reg<DllConf, RW> { unsafe { Reg::new(self.address + 0x80c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrl(pub u32);

impl Ctrl {
    pub const fn controller_reset(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_controller_reset(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn fifo_reset(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_fifo_reset(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dma_reset(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dma_reset(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn int_enable(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_int_enable(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn read_wait(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_read_wait(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn send_irq_response(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_send_irq_response(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn abort_read_data(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_abort_read_data(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn send_ccsd(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_send_ccsd(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn send_auto_stop_ccsd(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_send_auto_stop_ccsd(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn ceata_device_interrupt_status(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_ceata_device_interrupt_status(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clkdiv(pub u32);

impl Clkdiv {
    pub const fn clk_divider0(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_clk_divider0(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn clk_divider1(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_clk_divider1(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
    pub const fn clk_divider2(self) -> u32 { get(self.0, 16, 8) }
    pub const fn set_clk_divider2(&mut self, value: u32) { set(&mut self.0, 16, 8, value) }
    pub const fn clk_divider3(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_clk_divider3(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clksrc(pub u32);

impl Clksrc {
    pub const fn clksrc(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_clksrc(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clkena(pub u32);

impl Clkena {
    pub const fn cclk_enable(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_cclk_enable(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn lp_enable(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_lp_enable(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tmout(pub u32);

impl Tmout {
    pub const fn response_timeout(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_response_timeout(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn data_timeout(self) -> u32 { get(self.0, 8, 24) }
    pub const fn set_data_timeout(&mut self, value: u32) { set(&mut self.0, 8, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctype(pub u32);

impl Ctype {
    pub const fn card_width4(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_card_width4(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn card_width8(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_card_width8(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Blksiz(pub u32);

impl Blksiz {
    pub const fn block_size(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_block_size(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bytcnt(pub u32);

impl Bytcnt {
    pub const fn byte_count(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_byte_count(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intmask(pub u32);

impl Intmask {
    pub const fn int_mask(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_int_mask(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn sdio_int_mask(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_sdio_int_mask(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cmdarg(pub u32);

impl Cmdarg {
    pub const fn cmdarg(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cmdarg(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cmd(pub u32);

impl Cmd {
    pub const fn cmd_index(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_cmd_index(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn response_expect(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_response_expect(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn response_length(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_response_length(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn check_response_crc(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_check_response_crc(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn data_expected(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_data_expected(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn read_write(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_read_write(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn transfer_mode(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_transfer_mode(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn send_auto_stop(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_send_auto_stop(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn wait_prvdata_complete(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_wait_prvdata_complete(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn stop_abort_cmd(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_stop_abort_cmd(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn send_initialization(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_send_initialization(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn card_number(self) -> u32 { get(self.0, 16, 5) }
    pub const fn set_card_number(&mut self, value: u32) { set(&mut self.0, 16, 5, value) }
    pub const fn update_clock_registers_only(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_update_clock_registers_only(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn read_ceata_device(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_read_ceata_device(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn ccs_expected(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_ccs_expected(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn use_hole_reg(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_use_hole_reg(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
    pub const fn start_cmd(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_start_cmd(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Resp(pub u32);

impl Resp {
    pub const fn response_reg(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mintsts(pub u32);

impl Mintsts {
    pub const fn int_status_msk(self) -> u32 { get(self.0, 0, 16) }
    pub const fn sdio_interrupt_msk(self) -> u32 { get(self.0, 16, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rintsts(pub u32);

impl Rintsts {
    pub const fn int_status_raw(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_int_status_raw(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
    pub const fn sdio_interrupt_raw(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_sdio_interrupt_raw(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub u32);

impl Status {
    pub const fn fifo_rx_watermark(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn fifo_tx_watermark(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn fifo_empty(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn fifo_full(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn command_fsm_states(self) -> u32 { get(self.0, 4, 4) }
    pub const fn data_3_status(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn data_busy(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn data_state_mc_busy(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn response_index(self) -> u32 { get(self.0, 11, 6) }
    pub const fn fifo_count(self) -> u32 { get(self.0, 17, 13) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fifoth(pub u32);

impl Fifoth {
    pub const fn tx_wmark(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_tx_wmark(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn rx_wmark(self) -> u32 { get(self.0, 16, 11) }
    pub const fn set_rx_wmark(&mut self, value: u32) { set(&mut self.0, 16, 11, value) }
    pub const fn dma_multiple_transaction_size(self) -> u32 { get(self.0, 28, 3) }
    pub const fn set_dma_multiple_transaction_size(&mut self, value: u32) { set(&mut self.0, 28, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cdetect(pub u32);

impl Cdetect {
    pub const fn card_detect_n(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wrtprt(pub u32);

impl Wrtprt {
    pub const fn write_protect(self) -> u32 { get(self.0, 0, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tcbcnt(pub u32);

impl Tcbcnt {
    pub const fn tcbcnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tbbcnt(pub u32);

impl Tbbcnt {
    pub const fn tbbcnt(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Debnce(pub u32);

impl Debnce {
    pub const fn debounce_count(self) -> u32 { get(self.0, 0, 24) }
    pub const fn set_debounce_count(&mut self, value: u32) { set(&mut self.0, 0, 24, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Usrid(pub u32);

impl Usrid {
    pub const fn usrid(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_usrid(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Verid(pub u32);

impl Verid {
    pub const fn versionid(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Hcon(pub u32);

impl Hcon {
    pub const fn card_type_reg(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn card_num_reg(self) -> u32 { get(self.0, 1, 5) }
    pub const fn bus_type_reg(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn data_width_reg(self) -> u32 { get(self.0, 7, 3) }
    pub const fn addr_width_reg(self) -> u32 { get(self.0, 10, 6) }
    pub const fn dma_width_reg(self) -> u32 { get(self.0, 18, 3) }
    pub const fn ram_indise_reg(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn hold_reg(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn num_clk_div_reg(self) -> u32 { get(self.0, 24, 2) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Uhs(pub u32);

impl Uhs {
    pub const fn ddr_reg(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_ddr_reg(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RstN(pub u32);

impl RstN {
    pub const fn card_reset(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_card_reset(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bmod(pub u32);

impl Bmod {
    pub const fn bmod_swr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_bmod_swr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn bmod_fb(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_bmod_fb(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn bmod_de(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_bmod_de(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn bmod_pbl(self) -> u32 { get(self.0, 8, 3) }
    pub const fn set_bmod_pbl(&mut self, value: u32) { set(&mut self.0, 8, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pldmnd(pub u32);

impl Pldmnd {
    pub const fn set_pldmnd_pd(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dbaddr(pub u32);

impl Dbaddr {
    pub const fn dbaddr(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_dbaddr(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Idsts(pub u32);

impl Idsts {
    pub const fn idsts_ti(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_idsts_ti(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn idsts_ri(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_idsts_ri(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn idsts_fbe(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_idsts_fbe(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn idsts_du(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_idsts_du(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn idsts_ces(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_idsts_ces(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn idsts_nis(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_idsts_nis(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn idsts_ais(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_idsts_ais(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn idsts_fbe_code(self) -> u32 { get(self.0, 10, 3) }
    pub const fn set_idsts_fbe_code(&mut self, value: u32) { set(&mut self.0, 10, 3, value) }
    pub const fn idsts_fsm(self) -> u32 { get(self.0, 13, 4) }
    pub const fn set_idsts_fsm(&mut self, value: u32) { set(&mut self.0, 13, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Idinten(pub u32);

impl Idinten {
    pub const fn idinten_ti(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_idinten_ti(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn idinten_ri(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_idinten_ri(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn idinten_fbe(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_idinten_fbe(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn idinten_du(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_idinten_du(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn idinten_ces(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_idinten_ces(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn idinten_ni(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_idinten_ni(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn idinten_ai(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_idinten_ai(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dscaddr(pub u32);

impl Dscaddr {
    pub const fn dscaddr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bufaddr(pub u32);

impl Bufaddr {
    pub const fn bufaddr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Cardthrctl(pub u32);

impl Cardthrctl {
    pub const fn cardrdthren_reg(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cardrdthren_reg(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cardclrinten_reg(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cardclrinten_reg(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cardwrthren_reg(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_cardwrthren_reg(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn cardthreshold_reg(self) -> u32 { get(self.0, 16, 16) }
    pub const fn set_cardthreshold_reg(&mut self, value: u32) { set(&mut self.0, 16, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Emmcddr(pub u32);

impl Emmcddr {
    pub const fn halfstartbit_reg(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_halfstartbit_reg(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn hs400_mode_reg(self) -> bool { get(self.0, 31, 1) != 0 }
    pub const fn set_hs400_mode_reg(&mut self, value: bool) { set(&mut self.0, 31, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Enshift(pub u32);

impl Enshift {
    pub const fn enable_shift_reg(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_enable_shift_reg(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Buffifo(pub u32);

impl Buffifo {
    pub const fn buffifo(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_buffifo(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEdgeSel(pub u32);

impl ClkEdgeSel {
    pub const fn cclkin_edge_drv_sel(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_cclkin_edge_drv_sel(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn cclkin_edge_sam_sel(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_cclkin_edge_sam_sel(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn cclkin_edge_slf_sel(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_cclkin_edge_slf_sel(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn ccllkin_edge_h(self) -> u32 { get(self.0, 9, 4) }
    pub const fn set_ccllkin_edge_h(&mut self, value: u32) { set(&mut self.0, 9, 4, value) }
    pub const fn ccllkin_edge_l(self) -> u32 { get(self.0, 13, 4) }
    pub const fn set_ccllkin_edge_l(&mut self, value: u32) { set(&mut self.0, 13, 4, value) }
    pub const fn ccllkin_edge_n(self) -> u32 { get(self.0, 17, 4) }
    pub const fn set_ccllkin_edge_n(&mut self, value: u32) { set(&mut self.0, 17, 4, value) }
    pub const fn esdio_mode(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_esdio_mode(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn esd_mode(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_esd_mode(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn cclk_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_cclk_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn ultra_high_speed_mode(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_ultra_high_speed_mode(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RawInts(pub u32);

impl RawInts {
    pub const fn raw_ints(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DllClkConf(pub u32);

impl DllClkConf {
    pub const fn dll_cclk_in_slf_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dll_cclk_in_slf_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dll_cclk_in_drv_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_dll_cclk_in_drv_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn dll_cclk_in_sam_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_dll_cclk_in_sam_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn dll_cclk_in_slf_phase(self) -> u32 { get(self.0, 3, 6) }
    pub const fn set_dll_cclk_in_slf_phase(&mut self, value: u32) { set(&mut self.0, 3, 6, value) }
    pub const fn dll_cclk_in_drv_phase(self) -> u32 { get(self.0, 9, 6) }
    pub const fn set_dll_cclk_in_drv_phase(&mut self, value: u32) { set(&mut self.0, 9, 6, value) }
    pub const fn dll_cclk_in_sam_phase(self) -> u32 { get(self.0, 15, 6) }
    pub const fn set_dll_cclk_in_sam_phase(&mut self, value: u32) { set(&mut self.0, 15, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DllConf(pub u32);

impl DllConf {
    pub const fn dll_cal_stop(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dll_cal_stop(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn dll_cal_end(self) -> bool { get(self.0, 1, 1) != 0 }
}
