/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/dma_pms_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct DmaPms {
    address: usize,
}

impl DmaPms {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn date(self) -> Reg<Date, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn clk_en(self) -> Reg<ClkEn, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn region_low(self, n: usize) -> Reg<RegionLow, RW> { assert!(n < 32); unsafe { Reg::new(self.address + 0x8 + n * 0x8) } }
    pub const fn region_high(self, n: usize) -> Reg<RegionHigh, RW> { assert!(n < 32); unsafe { Reg::new(self.address + 0xc + n * 0x8) } }
    pub const fn gdma_ch_r_pms(self, n: usize) -> Reg<GdmaChRPms, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x108 + n * 0x8) } }
    pub const fn gdma_ch_w_pms(self, n: usize) -> Reg<GdmaChWPms, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x10c + n * 0x8) } }
    pub const fn ahb_pdma_adc_r_pms(self) -> Reg<AhbPdmaAdcRPms, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn ahb_pdma_adc_w_pms(self) -> Reg<AhbPdmaAdcWPms, RW> { unsafe { Reg::new(self.address + 0x12c) } }
    pub const fn ahb_pdma_i2s_r_pms(self, n: usize) -> Reg<AhbPdmaI2sRPms, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x130 + n * 0x8) } }
    pub const fn ahb_pdma_i2s_w_pms(self, n: usize) -> Reg<AhbPdmaI2sWPms, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x134 + n * 0x8) } }
    pub const fn ahb_pdma_i3c_mst_r_pms(self) -> Reg<AhbPdmaI3cMstRPms, RW> { unsafe { Reg::new(self.address + 0x148) } }
    pub const fn ahb_pdma_i3c_mst_w_pms(self) -> Reg<AhbPdmaI3cMstWPms, RW> { unsafe { Reg::new(self.address + 0x14c) } }
    pub const fn ahb_pdma_uhci0_r_pms(self) -> Reg<AhbPdmaUhci0RPms, RW> { unsafe { Reg::new(self.address + 0x150) } }
    pub const fn ahb_pdma_uhci0_w_pms(self) -> Reg<AhbPdmaUhci0WPms, RW> { unsafe { Reg::new(self.address + 0x154) } }
    pub const fn ahb_pdma_rmt_r_pms(self) -> Reg<AhbPdmaRmtRPms, RW> { unsafe { Reg::new(self.address + 0x158) } }
    pub const fn ahb_pdma_rmt_w_pms(self) -> Reg<AhbPdmaRmtWPms, RW> { unsafe { Reg::new(self.address + 0x170) } }
    pub const fn axi_pdma_lcdcam_r_pms(self) -> Reg<AxiPdmaLcdcamRPms, RW> { unsafe { Reg::new(self.address + 0x174) } }
    pub const fn axi_pdma_lcdcam_w_pms(self) -> Reg<AxiPdmaLcdcamWPms, RW> { unsafe { Reg::new(self.address + 0x178) } }
    pub const fn axi_pdma_gpspi2_r_pms(self) -> Reg<AxiPdmaGpspi2RPms, RW> { unsafe { Reg::new(self.address + 0x17c) } }
    pub const fn axi_pdma_gpspi2_w_pms(self) -> Reg<AxiPdmaGpspi2WPms, RW> { unsafe { Reg::new(self.address + 0x180) } }
    pub const fn axi_pdma_gpspi3_r_pms(self) -> Reg<AxiPdmaGpspi3RPms, RW> { unsafe { Reg::new(self.address + 0x184) } }
    pub const fn axi_pdma_gpspi3_w_pms(self) -> Reg<AxiPdmaGpspi3WPms, RW> { unsafe { Reg::new(self.address + 0x188) } }
    pub const fn axi_pdma_parlio_r_pms(self) -> Reg<AxiPdmaParlioRPms, RW> { unsafe { Reg::new(self.address + 0x18c) } }
    pub const fn axi_pdma_parlio_w_pms(self) -> Reg<AxiPdmaParlioWPms, RW> { unsafe { Reg::new(self.address + 0x190) } }
    pub const fn axi_pdma_aes_r_pms(self) -> Reg<AxiPdmaAesRPms, RW> { unsafe { Reg::new(self.address + 0x194) } }
    pub const fn axi_pdma_aes_w_pms(self) -> Reg<AxiPdmaAesWPms, RW> { unsafe { Reg::new(self.address + 0x198) } }
    pub const fn axi_pdma_sha_r_pms(self) -> Reg<AxiPdmaShaRPms, RW> { unsafe { Reg::new(self.address + 0x19c) } }
    pub const fn axi_pdma_sha_w_pms(self) -> Reg<AxiPdmaShaWPms, RW> { unsafe { Reg::new(self.address + 0x1a0) } }
    pub const fn dma2d_jpeg_pms_r(self) -> Reg<Dma2dJpegPmsR, RW> { unsafe { Reg::new(self.address + 0x1a4) } }
    pub const fn dma2d_jpeg_pms_w(self) -> Reg<Dma2dJpegPmsW, RW> { unsafe { Reg::new(self.address + 0x1a8) } }
    pub const fn usb_pms_r(self) -> Reg<UsbPmsR, RW> { unsafe { Reg::new(self.address + 0x1ac) } }
    pub const fn usb_pms_w(self) -> Reg<UsbPmsW, RW> { unsafe { Reg::new(self.address + 0x1b0) } }
    pub const fn gmac_pms_r(self) -> Reg<GmacPmsR, RW> { unsafe { Reg::new(self.address + 0x1b4) } }
    pub const fn gmac_pms_w(self) -> Reg<GmacPmsW, RW> { unsafe { Reg::new(self.address + 0x1b8) } }
    pub const fn sdmmc_pms_r(self) -> Reg<SdmmcPmsR, RW> { unsafe { Reg::new(self.address + 0x1bc) } }
    pub const fn sdmmc_pms_w(self) -> Reg<SdmmcPmsW, RW> { unsafe { Reg::new(self.address + 0x1c0) } }
    pub const fn usbotg11_pms_r(self) -> Reg<Usbotg11PmsR, RW> { unsafe { Reg::new(self.address + 0x1c4) } }
    pub const fn usbotg11_pms_w(self) -> Reg<Usbotg11PmsW, RW> { unsafe { Reg::new(self.address + 0x1c8) } }
    pub const fn trace_pms_r(self, n: usize) -> Reg<TracePmsR, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x1cc + n * 0x8) } }
    pub const fn trace_pms_w(self, n: usize) -> Reg<TracePmsW, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x1d0 + n * 0x8) } }
    pub const fn l2mem_mon_pms_r(self) -> Reg<L2memMonPmsR, RW> { unsafe { Reg::new(self.address + 0x1dc) } }
    pub const fn l2mem_mon_pms_w(self) -> Reg<L2memMonPmsW, RW> { unsafe { Reg::new(self.address + 0x1e0) } }
    pub const fn spm_mon_pms_r(self) -> Reg<SpmMonPmsR, RW> { unsafe { Reg::new(self.address + 0x1e4) } }
    pub const fn spm_mon_pms_w(self) -> Reg<SpmMonPmsW, RW> { unsafe { Reg::new(self.address + 0x1e8) } }
    pub const fn h264_pms_r(self) -> Reg<H264PmsR, RW> { unsafe { Reg::new(self.address + 0x1fc) } }
    pub const fn h264_pms_w(self) -> Reg<H264PmsW, RW> { unsafe { Reg::new(self.address + 0x200) } }
    pub const fn dma2d_ppa_pms_r(self) -> Reg<Dma2dPpaPmsR, RW> { unsafe { Reg::new(self.address + 0x204) } }
    pub const fn dma2d_ppa_pms_w(self) -> Reg<Dma2dPpaPmsW, RW> { unsafe { Reg::new(self.address + 0x208) } }
    pub const fn dma2d_dummy_pms_r(self) -> Reg<Dma2dDummyPmsR, RW> { unsafe { Reg::new(self.address + 0x20c) } }
    pub const fn dma2d_dummy_pms_w(self) -> Reg<Dma2dDummyPmsW, RW> { unsafe { Reg::new(self.address + 0x210) } }
    pub const fn ahb_pdma_dummy_r_pms(self) -> Reg<AhbPdmaDummyRPms, RW> { unsafe { Reg::new(self.address + 0x214) } }
    pub const fn ahb_pdma_dummy_w_pms(self) -> Reg<AhbPdmaDummyWPms, RW> { unsafe { Reg::new(self.address + 0x218) } }
    pub const fn axi_pdma_dummy_r_pms(self) -> Reg<AxiPdmaDummyRPms, RW> { unsafe { Reg::new(self.address + 0x21c) } }
    pub const fn axi_pdma_dummy_w_pms(self) -> Reg<AxiPdmaDummyWPms, RW> { unsafe { Reg::new(self.address + 0x220) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Date(pub u32);

impl Date {
    pub const fn date(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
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
pub struct RegionLow(pub u32);

impl RegionLow {
    pub const fn region_low(self) -> u32 { get(self.0, 12, 20) }
    pub const fn set_region_low(&mut self, value: u32) { set(&mut self.0, 12, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegionHigh(pub u32);

impl RegionHigh {
    pub const fn region_high(self) -> u32 { get(self.0, 12, 20) }
    pub const fn set_region_high(&mut self, value: u32) { set(&mut self.0, 12, 20, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GdmaChRPms(pub u32);

impl GdmaChRPms {
    pub const fn gdma_ch_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_gdma_ch_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GdmaChWPms(pub u32);

impl GdmaChWPms {
    pub const fn gdma_ch_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_gdma_ch_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaAdcRPms(pub u32);

impl AhbPdmaAdcRPms {
    pub const fn ahb_pdma_adc_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_adc_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaAdcWPms(pub u32);

impl AhbPdmaAdcWPms {
    pub const fn ahb_pdma_adc_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_adc_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaI2sRPms(pub u32);

impl AhbPdmaI2sRPms {
    pub const fn ahb_pdma_i2s_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_i2s_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaI2sWPms(pub u32);

impl AhbPdmaI2sWPms {
    pub const fn ahb_pdma_i2s_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_i2s_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaI3cMstRPms(pub u32);

impl AhbPdmaI3cMstRPms {
    pub const fn ahb_pdma_i3c_mst_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_i3c_mst_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaI3cMstWPms(pub u32);

impl AhbPdmaI3cMstWPms {
    pub const fn ahb_pdma_i3c_mst_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_i3c_mst_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaUhci0RPms(pub u32);

impl AhbPdmaUhci0RPms {
    pub const fn ahb_pdma_uhci0_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_uhci0_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaUhci0WPms(pub u32);

impl AhbPdmaUhci0WPms {
    pub const fn ahb_pdma_uhci0_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_uhci0_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaRmtRPms(pub u32);

impl AhbPdmaRmtRPms {
    pub const fn ahb_pdma_rmt_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_rmt_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaRmtWPms(pub u32);

impl AhbPdmaRmtWPms {
    pub const fn ahb_pdma_rmt_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_rmt_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaLcdcamRPms(pub u32);

impl AxiPdmaLcdcamRPms {
    pub const fn axi_pdma_lcdcam_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_lcdcam_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaLcdcamWPms(pub u32);

impl AxiPdmaLcdcamWPms {
    pub const fn axi_pdma_lcdcam_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_lcdcam_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaGpspi2RPms(pub u32);

impl AxiPdmaGpspi2RPms {
    pub const fn axi_pdma_gpspi2_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_gpspi2_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaGpspi2WPms(pub u32);

impl AxiPdmaGpspi2WPms {
    pub const fn axi_pdma_gpspi2_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_gpspi2_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaGpspi3RPms(pub u32);

impl AxiPdmaGpspi3RPms {
    pub const fn axi_pdma_gpspi3_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_gpspi3_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaGpspi3WPms(pub u32);

impl AxiPdmaGpspi3WPms {
    pub const fn axi_pdma_gpspi3_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_gpspi3_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaParlioRPms(pub u32);

impl AxiPdmaParlioRPms {
    pub const fn axi_pdma_parlio_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_parlio_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaParlioWPms(pub u32);

impl AxiPdmaParlioWPms {
    pub const fn axi_pdma_parlio_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_parlio_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaAesRPms(pub u32);

impl AxiPdmaAesRPms {
    pub const fn axi_pdma_aes_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_aes_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaAesWPms(pub u32);

impl AxiPdmaAesWPms {
    pub const fn axi_pdma_aes_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_aes_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaShaRPms(pub u32);

impl AxiPdmaShaRPms {
    pub const fn axi_pdma_sha_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_sha_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaShaWPms(pub u32);

impl AxiPdmaShaWPms {
    pub const fn axi_pdma_sha_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_sha_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma2dJpegPmsR(pub u32);

impl Dma2dJpegPmsR {
    pub const fn dma2d_jpeg_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_dma2d_jpeg_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma2dJpegPmsW(pub u32);

impl Dma2dJpegPmsW {
    pub const fn dma2d_jpeg_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_dma2d_jpeg_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbPmsR(pub u32);

impl UsbPmsR {
    pub const fn usb_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_usb_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UsbPmsW(pub u32);

impl UsbPmsW {
    pub const fn usb_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_usb_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GmacPmsR(pub u32);

impl GmacPmsR {
    pub const fn gmac_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_gmac_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GmacPmsW(pub u32);

impl GmacPmsW {
    pub const fn gmac_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_gmac_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdmmcPmsR(pub u32);

impl SdmmcPmsR {
    pub const fn sdmmc_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdmmc_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SdmmcPmsW(pub u32);

impl SdmmcPmsW {
    pub const fn sdmmc_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_sdmmc_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Usbotg11PmsR(pub u32);

impl Usbotg11PmsR {
    pub const fn usbotg11_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_usbotg11_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Usbotg11PmsW(pub u32);

impl Usbotg11PmsW {
    pub const fn usbotg11_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_usbotg11_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TracePmsR(pub u32);

impl TracePmsR {
    pub const fn trace_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_trace_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TracePmsW(pub u32);

impl TracePmsW {
    pub const fn trace_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_trace_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2memMonPmsR(pub u32);

impl L2memMonPmsR {
    pub const fn l2mem_mon_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l2mem_mon_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct L2memMonPmsW(pub u32);

impl L2memMonPmsW {
    pub const fn l2mem_mon_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_l2mem_mon_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpmMonPmsR(pub u32);

impl SpmMonPmsR {
    pub const fn spm_mon_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_spm_mon_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SpmMonPmsW(pub u32);

impl SpmMonPmsW {
    pub const fn spm_mon_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_spm_mon_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct H264PmsR(pub u32);

impl H264PmsR {
    pub const fn h264_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_h264_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct H264PmsW(pub u32);

impl H264PmsW {
    pub const fn h264_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_h264_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma2dPpaPmsR(pub u32);

impl Dma2dPpaPmsR {
    pub const fn dma2d_ppa_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_dma2d_ppa_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma2dPpaPmsW(pub u32);

impl Dma2dPpaPmsW {
    pub const fn dma2d_ppa_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_dma2d_ppa_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma2dDummyPmsR(pub u32);

impl Dma2dDummyPmsR {
    pub const fn dma2d_dummy_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_dma2d_dummy_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dma2dDummyPmsW(pub u32);

impl Dma2dDummyPmsW {
    pub const fn dma2d_dummy_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_dma2d_dummy_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaDummyRPms(pub u32);

impl AhbPdmaDummyRPms {
    pub const fn ahb_pdma_dummy_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_dummy_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AhbPdmaDummyWPms(pub u32);

impl AhbPdmaDummyWPms {
    pub const fn ahb_pdma_dummy_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_ahb_pdma_dummy_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaDummyRPms(pub u32);

impl AxiPdmaDummyRPms {
    pub const fn axi_pdma_dummy_r_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_dummy_r_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AxiPdmaDummyWPms(pub u32);

impl AxiPdmaDummyWPms {
    pub const fn axi_pdma_dummy_w_pms(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_axi_pdma_dummy_w_pms(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}
