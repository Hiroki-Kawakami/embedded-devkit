/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/icm_sys_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct IcmSys {
    address: usize,
}

impl IcmSys {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn ver_date(self) -> Reg<VerDate, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn dlock_status(self) -> Reg<DlockStatus, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn mst_arb_priority_reg0(self) -> Reg<MstArbPriorityReg0, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn slv_arb_priority(self) -> Reg<SlvArbPriority, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn mst_arqos_reg0(self) -> Reg<MstArqosReg0, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn mst_awqos_reg0(self) -> Reg<MstAwqosReg0, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn sys_addrhole_addr(self) -> Reg<SysAddrholeAddr, R> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn sys_addrhole_info(self) -> Reg<SysAddrholeInfo, R> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn cpu_addrhole_addr(self) -> Reg<CpuAddrholeAddr, R> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn cpu_addrhole_info(self) -> Reg<CpuAddrholeInfo, R> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn dlock_timeout(self) -> Reg<DlockTimeout, RW> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn rdn_eco_cs(self) -> Reg<RdnEcoCs, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn rdn_eco_low(self) -> Reg<RdnEcoLow, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn rdn_eco_high(self) -> Reg<RdnEcoHigh, RW> { unsafe { Reg::new(self.address + 0x58) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VerDate(pub u32);

impl VerDate {
    pub const fn reg_ver_date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_reg_ver_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn(pub u32);

impl ClkEn {
    pub const fn reg_clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DlockStatus(pub u32);

impl DlockStatus {
    pub const fn reg_dlock_mst(self) -> u32 { get(self.0, 0, 4) }
    pub const fn reg_dlock_slv(self) -> u32 { get(self.0, 4, 3) }
    pub const fn reg_dlock_id(self) -> u32 { get(self.0, 7, 4) }
    pub const fn reg_dlock_wr(self) -> bool { get(self.0, 11, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn reg_dlock_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_dlock_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_icm_sys_addrhole_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_icm_sys_addrhole_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_icm_cpu_addrhole_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_icm_cpu_addrhole_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn reg_dlock_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn reg_icm_sys_addrhole_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn reg_icm_cpu_addrhole_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn reg_dlock_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_dlock_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_icm_sys_addrhole_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_reg_icm_sys_addrhole_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn reg_icm_cpu_addrhole_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_reg_icm_cpu_addrhole_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_reg_dlock_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_reg_icm_sys_addrhole_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_reg_icm_cpu_addrhole_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MstArbPriorityReg0(pub u32);

impl MstArbPriorityReg0 {
    pub const fn reg_cpu_priority(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_cpu_priority(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_cache_priority(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_cache_priority(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_dma2d_priority(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_reg_dma2d_priority(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn reg_gdma_mst1_priority(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_reg_gdma_mst1_priority(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn reg_gdma_mst2_priority(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_reg_gdma_mst2_priority(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn reg_h264_m1_priority(self) -> u32 { get(self.0, 20, 4) }
    pub const fn set_reg_h264_m1_priority(&mut self, value: u32) { set(&mut self.0, 20, 4, value) }
    pub const fn reg_h264_m2_priority(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_reg_h264_m2_priority(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn reg_axi_pdma_priority(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_reg_axi_pdma_priority(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SlvArbPriority(pub u32);

impl SlvArbPriority {
    pub const fn reg_l2mem_priority(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_reg_l2mem_priority(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn reg_flash_mspi_priority(self) -> u32 { get(self.0, 12, 3) }
    pub const fn set_reg_flash_mspi_priority(&mut self, value: u32) { set(&mut self.0, 12, 3, value) }
    pub const fn reg_psram_mspi_priority(self) -> u32 { get(self.0, 15, 3) }
    pub const fn set_reg_psram_mspi_priority(&mut self, value: u32) { set(&mut self.0, 15, 3, value) }
    pub const fn reg_lcd_priority(self) -> u32 { get(self.0, 18, 3) }
    pub const fn set_reg_lcd_priority(&mut self, value: u32) { set(&mut self.0, 18, 3, value) }
    pub const fn reg_cam_priority(self) -> u32 { get(self.0, 21, 3) }
    pub const fn set_reg_cam_priority(&mut self, value: u32) { set(&mut self.0, 21, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MstArqosReg0(pub u32);

impl MstArqosReg0 {
    pub const fn reg_cpu_arqos(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_cpu_arqos(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_cache_arqos(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_cache_arqos(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_dma2d_arqos(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_reg_dma2d_arqos(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn reg_gdma_mst1_arqos(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_reg_gdma_mst1_arqos(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn reg_gdma_mst2_arqos(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_reg_gdma_mst2_arqos(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn reg_h264_dma2d_m1_arqos(self) -> u32 { get(self.0, 20, 4) }
    pub const fn set_reg_h264_dma2d_m1_arqos(&mut self, value: u32) { set(&mut self.0, 20, 4, value) }
    pub const fn reg_h264_dma2d_m2_arqos(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_reg_h264_dma2d_m2_arqos(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn reg_axi_pdma_int_arqos(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_reg_axi_pdma_int_arqos(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct MstAwqosReg0(pub u32);

impl MstAwqosReg0 {
    pub const fn reg_cpu_awqos(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_reg_cpu_awqos(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn reg_cache_awqos(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_reg_cache_awqos(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn reg_dma2d_awqos(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_reg_dma2d_awqos(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn reg_gdma_mst1_awqos(self) -> u32 { get(self.0, 12, 4) }
    pub const fn set_reg_gdma_mst1_awqos(&mut self, value: u32) { set(&mut self.0, 12, 4, value) }
    pub const fn reg_gdma_mst2_awqos(self) -> u32 { get(self.0, 16, 4) }
    pub const fn set_reg_gdma_mst2_awqos(&mut self, value: u32) { set(&mut self.0, 16, 4, value) }
    pub const fn reg_h264_dma2d_m1_awqos(self) -> u32 { get(self.0, 20, 4) }
    pub const fn set_reg_h264_dma2d_m1_awqos(&mut self, value: u32) { set(&mut self.0, 20, 4, value) }
    pub const fn reg_h264_dma2d_m2_awqos(self) -> u32 { get(self.0, 24, 4) }
    pub const fn set_reg_h264_dma2d_m2_awqos(&mut self, value: u32) { set(&mut self.0, 24, 4, value) }
    pub const fn reg_pdma_int_awqos(self) -> u32 { get(self.0, 28, 4) }
    pub const fn set_reg_pdma_int_awqos(&mut self, value: u32) { set(&mut self.0, 28, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysAddrholeAddr(pub u32);

impl SysAddrholeAddr {
    pub const fn reg_icm_sys_addrhole_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SysAddrholeInfo(pub u32);

impl SysAddrholeInfo {
    pub const fn reg_icm_sys_addrhole_id(self) -> u32 { get(self.0, 0, 8) }
    pub const fn reg_icm_sys_addrhole_wr(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn reg_icm_sys_addrhole_secure(self) -> bool { get(self.0, 9, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuAddrholeAddr(pub u32);

impl CpuAddrholeAddr {
    pub const fn reg_icm_cpu_addrhole_addr(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CpuAddrholeInfo(pub u32);

impl CpuAddrholeInfo {
    pub const fn reg_icm_cpu_addrhole_id(self) -> u32 { get(self.0, 0, 5) }
    pub const fn reg_icm_cpu_addrhole_wr(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn reg_icm_cpu_addrhole_secure(self) -> bool { get(self.0, 9, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DlockTimeout(pub u32);

impl DlockTimeout {
    pub const fn reg_dlock_timeout(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_reg_dlock_timeout(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoCs(pub u32);

impl RdnEcoCs {
    pub const fn reg_rdn_eco_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reg_rdn_eco_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reg_rdn_eco_result(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoLow(pub u32);

impl RdnEcoLow {
    pub const fn rdn_eco_low(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_low(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RdnEcoHigh(pub u32);

impl RdnEcoHigh {
    pub const fn rdn_eco_high(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_rdn_eco_high(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}
