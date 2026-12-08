/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/mipi_csi_bridge_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct MipiCsiBridge {
    address: usize,
}

impl MipiCsiBridge {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn csi_en(self) -> Reg<CsiEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn dma_req_cfg(self) -> Reg<DmaReqCfg, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn buf_flow_ctl(self) -> Reg<BufFlowCtl, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn data_type_cfg(self) -> Reg<DataTypeCfg, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn frame_cfg(self) -> Reg<FrameCfg, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn endian_mode(self) -> Reg<EndianMode, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn dma_req_interval(self) -> Reg<DmaReqInterval, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn dmablk_size(self) -> Reg<DmablkSize, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn host_ctrl(self) -> Reg<HostCtrl, RW> { unsafe { Reg::new(self.address + 0x40) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkEn(pub u32);

impl ClkEn {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CsiEn(pub u32);

impl CsiEn {
    pub const fn csi_brg_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_csi_brg_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaReqCfg(pub u32);

impl DmaReqCfg {
    pub const fn dma_burst_len(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_dma_burst_len(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn dma_cfg_upd_by_blk(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_dma_cfg_upd_by_blk(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn dma_force_rd_status(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_dma_force_rd_status(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BufFlowCtl(pub u32);

impl BufFlowCtl {
    pub const fn csi_buf_afull_thrd(self) -> u32 { get(self.0, 0, 14) }
    pub const fn set_csi_buf_afull_thrd(&mut self, value: u32) { set(&mut self.0, 0, 14, value) }
    pub const fn csi_buf_depth(self) -> u32 { get(self.0, 16, 14) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DataTypeCfg(pub u32);

impl DataTypeCfg {
    pub const fn data_type_min(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_data_type_min(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn data_type_max(self) -> u32 { get(self.0, 8, 6) }
    pub const fn set_data_type_max(&mut self, value: u32) { set(&mut self.0, 8, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FrameCfg(pub u32);

impl FrameCfg {
    pub const fn vadr_num(self) -> u32 { get(self.0, 0, 12) }
    pub const fn set_vadr_num(&mut self, value: u32) { set(&mut self.0, 0, 12, value) }
    pub const fn hadr_num(self) -> u32 { get(self.0, 12, 12) }
    pub const fn set_hadr_num(&mut self, value: u32) { set(&mut self.0, 12, 12, value) }
    pub const fn has_hsync_e(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_has_hsync_e(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn vadr_num_check(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_vadr_num_check(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EndianMode(pub u32);

impl EndianMode {
    pub const fn byte_endian_order(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_byte_endian_order(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn bit_endian_order(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_bit_endian_order(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn vadr_num_gt_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vadr_num_gt_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vadr_num_lt_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_vadr_num_lt_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn discard_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_discard_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn csi_buf_overrun_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_csi_buf_overrun_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn csi_async_fifo_ovf_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_csi_async_fifo_ovf_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dma_cfg_has_updated_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dma_cfg_has_updated_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_vadr_num_gt_real_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_vadr_num_lt_real_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_discard_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_csi_buf_overrun_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_csi_async_fifo_ovf_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_dma_cfg_has_updated_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn vadr_num_gt_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn vadr_num_lt_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn discard_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn csi_buf_overrun_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn csi_async_fifo_ovf_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn dma_cfg_has_updated_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn vadr_num_gt_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vadr_num_gt_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vadr_num_lt_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_vadr_num_lt_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn discard_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_discard_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn csi_buf_overrun_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_csi_buf_overrun_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn csi_async_fifo_ovf_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_csi_async_fifo_ovf_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn dma_cfg_has_updated_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_dma_cfg_has_updated_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmaReqInterval(pub u32);

impl DmaReqInterval {
    pub const fn dma_req_interval(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_dma_req_interval(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DmablkSize(pub u32);

impl DmablkSize {
    pub const fn dmablk_size(self) -> u32 { get(self.0, 0, 13) }
    pub const fn set_dmablk_size(&mut self, value: u32) { set(&mut self.0, 0, 13, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct HostCtrl(pub u32);

impl HostCtrl {
    pub const fn csi_enableclk(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_csi_enableclk(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn csi_cfg_clk_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_csi_cfg_clk_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn loopbk_test_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_loopbk_test_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
}
