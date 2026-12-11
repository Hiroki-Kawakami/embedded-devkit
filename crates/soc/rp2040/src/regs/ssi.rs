/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Ssi {
    address: usize,
}

impl Ssi {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ctrlr0(self) -> Reg<Ctrlr0, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn ctrlr1(self) -> Reg<Ctrlr1, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn ssienr(self) -> Reg<Ssienr, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn mwcr(self) -> Reg<Mwcr, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn ser(self) -> Reg<Ser, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn baudr(self) -> Reg<Baudr, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn txftlr(self) -> Reg<Txftlr, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn rxftlr(self) -> Reg<Rxftlr, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn txflr(self) -> Reg<Txflr, R> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn rxflr(self) -> Reg<Rxflr, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn sr(self) -> Reg<Sr, R> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn imr(self) -> Reg<Imr, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn isr(self) -> Reg<Isr, R> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn risr(self) -> Reg<Risr, R> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn txoicr(self) -> Reg<Txoicr, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn rxoicr(self) -> Reg<Rxoicr, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn rxuicr(self) -> Reg<Rxuicr, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn msticr(self) -> Reg<Msticr, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn icr(self) -> Reg<Icr, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn dmacr(self) -> Reg<Dmacr, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn dmatdlr(self) -> Reg<Dmatdlr, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn dmardlr(self) -> Reg<Dmardlr, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn idr(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn ssi_version_id(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn dr0(self) -> Reg<u32, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn rx_sample_dly(self) -> Reg<RxSampleDly, RW> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn spi_ctrlr0(self) -> Reg<SpiCtrlr0, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn txd_drive_edge(self) -> Reg<TxdDriveEdge, RW> { unsafe { Reg::new(self.address + 0xf8) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrlr0(pub u32);

impl Ctrlr0 {
    pub const fn dfs(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_dfs(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn frf(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_frf(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn scph(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_scph(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn scpol(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_scpol(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tmod(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_tmod(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn slv_oe(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_slv_oe(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn srl(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_srl(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn cfs(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_cfs(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn dfs_32(self) -> u32 { get(self.0, 16, 5) }
    pub const fn set_dfs_32(&mut self, value: u32) { set(&mut self.0, 16, 5, value) }
    pub const fn spi_frf(self) -> u32 { get(self.0, 21, 2) }
    pub const fn set_spi_frf(&mut self, value: u32) { set(&mut self.0, 21, 2, value) }
    pub const fn sste(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_sste(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ctrlr1(pub u32);

impl Ctrlr1 {
    pub const fn ndf(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_ndf(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ssienr(pub u32);

impl Ssienr {
    pub const fn ssi_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ssi_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Mwcr(pub u32);

impl Mwcr {
    pub const fn mwmod(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mwmod(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mdd(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mdd(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mhs(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mhs(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ser(pub u32);

impl Ser {
    pub const fn ser(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ser(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Baudr(pub u32);

impl Baudr {
    pub const fn sckdv(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_sckdv(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Txftlr(pub u32);

impl Txftlr {
    pub const fn tft(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tft(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rxftlr(pub u32);

impl Rxftlr {
    pub const fn rft(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rft(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Txflr(pub u32);

impl Txflr {
    pub const fn tftfl(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rxflr(pub u32);

impl Rxflr {
    pub const fn rxtfl(self) -> u32 { get(self.0, 0, 8) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Sr(pub u32);

impl Sr {
    pub const fn busy(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tfnf(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn tfe(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn rfne(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rff(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn txe(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn dcol(self) -> bool { get(self.0, 6, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Imr(pub u32);

impl Imr {
    pub const fn txeim(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_txeim(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn txoim(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_txoim(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn rxuim(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_rxuim(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn rxoim(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_rxoim(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn rxfim(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rxfim(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mstim(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mstim(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Isr(pub u32);

impl Isr {
    pub const fn txeis(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn txois(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rxuis(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn rxois(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rxfis(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn mstis(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Risr(pub u32);

impl Risr {
    pub const fn txeir(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn txoir(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn rxuir(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn rxoir(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn rxfir(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn mstir(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Txoicr(pub u32);

impl Txoicr {
    pub const fn txoicr(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rxoicr(pub u32);

impl Rxoicr {
    pub const fn rxoicr(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Rxuicr(pub u32);

impl Rxuicr {
    pub const fn rxuicr(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Msticr(pub u32);

impl Msticr {
    pub const fn msticr(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Icr(pub u32);

impl Icr {
    pub const fn icr(self) -> bool { get(self.0, 0, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dmacr(pub u32);

impl Dmacr {
    pub const fn rdmae(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_rdmae(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tdmae(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tdmae(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dmatdlr(pub u32);

impl Dmatdlr {
    pub const fn dmatdl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_dmatdl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dmardlr(pub u32);

impl Dmardlr {
    pub const fn dmardl(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_dmardl(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RxSampleDly(pub u32);

impl RxSampleDly {
    pub const fn rsd(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_rsd(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpiCtrlr0(pub u32);

impl SpiCtrlr0 {
    pub const fn trans_type(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_trans_type(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn addr_l(self) -> u32 { get(self.0, 2, 4) }
    pub const fn set_addr_l(&mut self, value: u32) { set(&mut self.0, 2, 4, value) }
    pub const fn inst_l(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_inst_l(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn wait_cycles(self) -> u32 { get(self.0, 11, 5) }
    pub const fn set_wait_cycles(&mut self, value: u32) { set(&mut self.0, 11, 5, value) }
    pub const fn spi_ddr_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_spi_ddr_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn inst_ddr_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_inst_ddr_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn spi_rxds_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_spi_rxds_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn xip_cmd(self) -> u32 { get(self.0, 24, 8) }
    pub const fn set_xip_cmd(&mut self, value: u32) { set(&mut self.0, 24, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TxdDriveEdge(pub u32);

impl TxdDriveEdge {
    pub const fn tde(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_tde(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}
