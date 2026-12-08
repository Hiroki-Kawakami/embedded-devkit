/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32p4/register/hw_ver1/soc/mipi_csi_host_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct MipiCsiHost {
    address: usize,
}

impl MipiCsiHost {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn version(self) -> Reg<Version, R> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn n_lanes(self) -> Reg<NLanes, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn csi2_resetn(self) -> Reg<Csi2Resetn, RW> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn int_st_main(self) -> Reg<IntStMain, W> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn phy_shutdownz(self) -> Reg<PhyShutdownz, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn dphy_rstz(self) -> Reg<DphyRstz, RW> { unsafe { Reg::new(self.address + 0x44) } }
    pub const fn phy_rx(self) -> Reg<PhyRx, R> { unsafe { Reg::new(self.address + 0x48) } }
    pub const fn phy_stopstate(self) -> Reg<PhyStopstate, R> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn phy_test_ctrl0(self) -> Reg<PhyTestCtrl0, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn phy_test_ctrl1(self) -> Reg<PhyTestCtrl1, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn vc_extension(self) -> Reg<VcExtension, RW> { unsafe { Reg::new(self.address + 0xc8) } }
    pub const fn phy_cal(self) -> Reg<PhyCal, W> { unsafe { Reg::new(self.address + 0xcc) } }
    pub const fn int_st_phy_fatal(self) -> Reg<IntStPhyFatal, W> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn int_msk_phy_fatal(self) -> Reg<IntMskPhyFatal, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn int_force_phy_fatal(self) -> Reg<IntForcePhyFatal, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn int_st_pkt_fatal(self) -> Reg<IntStPktFatal, W> { unsafe { Reg::new(self.address + 0xf0) } }
    pub const fn int_msk_pkt_fatal(self) -> Reg<IntMskPktFatal, RW> { unsafe { Reg::new(self.address + 0xf4) } }
    pub const fn int_force_pkt_fatal(self) -> Reg<IntForcePktFatal, RW> { unsafe { Reg::new(self.address + 0xf8) } }
    pub const fn int_st_phy(self) -> Reg<IntStPhy, W> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn int_msk_phy(self) -> Reg<IntMskPhy, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn int_force_phy(self) -> Reg<IntForcePhy, RW> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn int_st_bndry_frame_fatal(self) -> Reg<IntStBndryFrameFatal, W> { unsafe { Reg::new(self.address + 0x280) } }
    pub const fn int_msk_bndry_frame_fatal(self) -> Reg<IntMskBndryFrameFatal, RW> { unsafe { Reg::new(self.address + 0x284) } }
    pub const fn int_force_bndry_frame_fatal(self) -> Reg<IntForceBndryFrameFatal, RW> { unsafe { Reg::new(self.address + 0x288) } }
    pub const fn int_st_seq_frame_fatal(self) -> Reg<IntStSeqFrameFatal, W> { unsafe { Reg::new(self.address + 0x290) } }
    pub const fn int_msk_seq_frame_fatal(self) -> Reg<IntMskSeqFrameFatal, RW> { unsafe { Reg::new(self.address + 0x294) } }
    pub const fn int_force_seq_frame_fatal(self) -> Reg<IntForceSeqFrameFatal, RW> { unsafe { Reg::new(self.address + 0x298) } }
    pub const fn int_st_crc_frame_fatal(self) -> Reg<IntStCrcFrameFatal, W> { unsafe { Reg::new(self.address + 0x2a0) } }
    pub const fn int_msk_crc_frame_fatal(self) -> Reg<IntMskCrcFrameFatal, RW> { unsafe { Reg::new(self.address + 0x2a4) } }
    pub const fn int_force_crc_frame_fatal(self) -> Reg<IntForceCrcFrameFatal, RW> { unsafe { Reg::new(self.address + 0x2a8) } }
    pub const fn int_st_pld_crc_fatal(self) -> Reg<IntStPldCrcFatal, W> { unsafe { Reg::new(self.address + 0x2b0) } }
    pub const fn int_msk_pld_crc_fatal(self) -> Reg<IntMskPldCrcFatal, RW> { unsafe { Reg::new(self.address + 0x2b4) } }
    pub const fn int_force_pld_crc_fatal(self) -> Reg<IntForcePldCrcFatal, RW> { unsafe { Reg::new(self.address + 0x2b8) } }
    pub const fn int_st_data_id(self) -> Reg<IntStDataId, W> { unsafe { Reg::new(self.address + 0x2c0) } }
    pub const fn int_msk_data_id(self) -> Reg<IntMskDataId, RW> { unsafe { Reg::new(self.address + 0x2c4) } }
    pub const fn int_force_data_id(self) -> Reg<IntForceDataId, RW> { unsafe { Reg::new(self.address + 0x2c8) } }
    pub const fn int_st_ecc_corrected(self) -> Reg<IntStEccCorrected, W> { unsafe { Reg::new(self.address + 0x2d0) } }
    pub const fn int_msk_ecc_corrected(self) -> Reg<IntMskEccCorrected, RW> { unsafe { Reg::new(self.address + 0x2d4) } }
    pub const fn int_force_ecc_corrected(self) -> Reg<IntForceEccCorrected, RW> { unsafe { Reg::new(self.address + 0x2d8) } }
    pub const fn scrambling(self) -> Reg<Scrambling, RW> { unsafe { Reg::new(self.address + 0x300) } }
    pub const fn scrambling_seed(self, n: usize) -> Reg<ScramblingSeed, RW> { assert!(1 <= n && n < 3); unsafe { Reg::new(self.address + 0x304 + (n - 1) * 0x4) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn version(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct NLanes(pub u32);

impl NLanes {
    pub const fn n_lanes(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_n_lanes(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Csi2Resetn(pub u32);

impl Csi2Resetn {
    pub const fn csi2_resetn(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_csi2_resetn(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStMain(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyShutdownz(pub u32);

impl PhyShutdownz {
    pub const fn phy_shutdownz(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_phy_shutdownz(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DphyRstz(pub u32);

impl DphyRstz {
    pub const fn dphy_rstz(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_dphy_rstz(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyRx(pub u32);

impl PhyRx {
    pub const fn phy_rxulpsesc_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn phy_rxulpsesc_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn phy_rxulpsclknot(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn phy_rxclkactivehs(self) -> bool { get(self.0, 17, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyStopstate(pub u32);

impl PhyStopstate {
    pub const fn phy_stopstatedata_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn phy_stopstatedata_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn phy_stopstateclk(self) -> bool { get(self.0, 16, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyTestCtrl0(pub u32);

impl PhyTestCtrl0 {
    pub const fn phy_testclr(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_phy_testclr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn phy_testclk(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_phy_testclk(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyTestCtrl1(pub u32);

impl PhyTestCtrl1 {
    pub const fn phy_testdin(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_phy_testdin(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn phy_testdout(self) -> u32 { get(self.0, 8, 8) }
    pub const fn phy_testen(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_phy_testen(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VcExtension(pub u32);

impl VcExtension {
    pub const fn vcx(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vcx(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhyCal(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStPhyFatal(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskPhyFatal(pub u32);

impl IntMskPhyFatal {
    pub const fn mask_phy_errsotsynchs_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_phy_errsotsynchs_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_phy_errsotsynchs_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_phy_errsotsynchs_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForcePhyFatal(pub u32);

impl IntForcePhyFatal {
    pub const fn force_phy_errsotsynchs_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_phy_errsotsynchs_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_phy_errsotsynchs_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_phy_errsotsynchs_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStPktFatal(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskPktFatal(pub u32);

impl IntMskPktFatal {
    pub const fn mask_err_ecc_double(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_err_ecc_double(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_shorter_payload(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_shorter_payload(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForcePktFatal(pub u32);

impl IntForcePktFatal {
    pub const fn force_err_ecc_double(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_err_ecc_double(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_shorter_payload(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_shorter_payload(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStPhy(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskPhy(pub u32);

impl IntMskPhy {
    pub const fn mask_phy_errsoths_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_phy_errsoths_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_phy_errsoths_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_phy_errsoths_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_phy_erresc_0(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_mask_phy_erresc_0(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn mask_phy_erresc_1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_mask_phy_erresc_1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForcePhy(pub u32);

impl IntForcePhy {
    pub const fn force_phy_errsoths_0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_phy_errsoths_0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_phy_errsoths_1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_phy_errsoths_1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_phy_erresc_0(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_force_phy_erresc_0(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn force_phy_erresc_1(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_force_phy_erresc_1(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStBndryFrameFatal(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskBndryFrameFatal(pub u32);

impl IntMskBndryFrameFatal {
    pub const fn mask_err_f_bndry_match_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mask_err_f_bndry_match_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mask_err_f_bndry_match_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForceBndryFrameFatal(pub u32);

impl IntForceBndryFrameFatal {
    pub const fn force_err_f_bndry_match_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn force_err_f_bndry_match_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_force_err_f_bndry_match_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStSeqFrameFatal(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskSeqFrameFatal(pub u32);

impl IntMskSeqFrameFatal {
    pub const fn mask_err_f_seq_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_err_f_seq_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_err_f_seq_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mask_err_f_seq_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mask_err_f_seq_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mask_err_f_seq_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mask_err_f_seq_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mask_err_f_seq_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mask_err_f_seq_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mask_err_f_seq_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mask_err_f_seq_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mask_err_f_seq_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mask_err_f_seq_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mask_err_f_seq_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mask_err_f_seq_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mask_err_f_seq_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mask_err_f_seq_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForceSeqFrameFatal(pub u32);

impl IntForceSeqFrameFatal {
    pub const fn force_err_f_seq_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_err_f_seq_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_err_f_seq_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_err_f_seq_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_err_f_seq_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_err_f_seq_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_err_f_seq_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_err_f_seq_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_err_f_seq_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_err_f_seq_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_err_f_seq_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_err_f_seq_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn force_err_f_seq_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_force_err_f_seq_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn force_err_f_seq_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_force_err_f_seq_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn force_err_f_seq_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_err_f_seq_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn force_err_f_seq_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_force_err_f_seq_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn force_err_f_seq_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_force_err_f_seq_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn force_err_f_seq_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_force_err_f_seq_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn force_err_f_seq_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_force_err_f_seq_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn force_err_f_seq_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_force_err_f_seq_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn force_err_f_seq_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_force_err_f_seq_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn force_err_f_seq_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_force_err_f_seq_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStCrcFrameFatal(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskCrcFrameFatal(pub u32);

impl IntMskCrcFrameFatal {
    pub const fn mask_err_frame_data_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_err_frame_data_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_err_frame_data_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mask_err_frame_data_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mask_err_frame_data_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mask_err_frame_data_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mask_err_frame_data_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mask_err_frame_data_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mask_err_frame_data_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mask_err_frame_data_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mask_err_frame_data_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mask_err_frame_data_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mask_err_frame_data_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mask_err_frame_data_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mask_err_frame_data_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mask_err_frame_data_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mask_err_frame_data_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForceCrcFrameFatal(pub u32);

impl IntForceCrcFrameFatal {
    pub const fn force_err_frame_data_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_err_frame_data_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_err_frame_data_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_err_frame_data_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_err_frame_data_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_err_frame_data_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_err_frame_data_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_err_frame_data_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_err_frame_data_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_err_frame_data_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_err_frame_data_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_err_frame_data_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn force_err_frame_data_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_force_err_frame_data_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn force_err_frame_data_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_force_err_frame_data_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn force_err_frame_data_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_err_frame_data_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn force_err_frame_data_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_force_err_frame_data_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn force_err_frame_data_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_force_err_frame_data_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn force_err_frame_data_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_force_err_frame_data_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn force_err_frame_data_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_force_err_frame_data_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn force_err_frame_data_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_force_err_frame_data_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn force_err_frame_data_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_force_err_frame_data_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn force_err_frame_data_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_force_err_frame_data_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStPldCrcFatal(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskPldCrcFatal(pub u32);

impl IntMskPldCrcFatal {
    pub const fn mask_err_crc_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_err_crc_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_err_crc_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_err_crc_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_err_crc_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mask_err_crc_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mask_err_crc_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mask_err_crc_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mask_err_crc_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mask_err_crc_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mask_err_crc_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mask_err_crc_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mask_err_crc_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mask_err_crc_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mask_err_crc_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mask_err_crc_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mask_err_crc_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mask_err_crc_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mask_err_crc_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mask_err_crc_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mask_err_crc_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mask_err_crc_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mask_err_crc_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mask_err_crc_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mask_err_crc_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mask_err_crc_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mask_err_crc_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mask_err_crc_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mask_err_crc_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mask_err_crc_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mask_err_crc_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mask_err_crc_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForcePldCrcFatal(pub u32);

impl IntForcePldCrcFatal {
    pub const fn force_err_crc_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_err_crc_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_err_crc_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_err_crc_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_err_crc_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_err_crc_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_err_crc_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_err_crc_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_err_crc_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_err_crc_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_err_crc_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_err_crc_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn force_err_crc_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_force_err_crc_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn force_err_crc_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_force_err_crc_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn force_err_crc_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_err_crc_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn force_err_crc_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_force_err_crc_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn force_err_crc_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_force_err_crc_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn force_err_crc_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_force_err_crc_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn force_err_crc_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_force_err_crc_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn force_err_crc_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_force_err_crc_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn force_err_crc_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_force_err_crc_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn force_err_crc_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_force_err_crc_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStDataId(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskDataId(pub u32);

impl IntMskDataId {
    pub const fn mask_err_id_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_err_id_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_err_id_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_err_id_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_err_id_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mask_err_id_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mask_err_id_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mask_err_id_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mask_err_id_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mask_err_id_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mask_err_id_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mask_err_id_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mask_err_id_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mask_err_id_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mask_err_id_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mask_err_id_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mask_err_id_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mask_err_id_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mask_err_id_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mask_err_id_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mask_err_id_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mask_err_id_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mask_err_id_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mask_err_id_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mask_err_id_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mask_err_id_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mask_err_id_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mask_err_id_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mask_err_id_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mask_err_id_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mask_err_id_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mask_err_id_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForceDataId(pub u32);

impl IntForceDataId {
    pub const fn force_err_id_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_err_id_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_err_id_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_err_id_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_err_id_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_err_id_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_err_id_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_err_id_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_err_id_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_err_id_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_err_id_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_err_id_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn force_err_id_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_force_err_id_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn force_err_id_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_force_err_id_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn force_err_id_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_err_id_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn force_err_id_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_force_err_id_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn force_err_id_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_force_err_id_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn force_err_id_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_force_err_id_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn force_err_id_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_force_err_id_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn force_err_id_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_force_err_id_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn force_err_id_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_force_err_id_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn force_err_id_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_force_err_id_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntStEccCorrected(pub u32);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntMskEccCorrected(pub u32);

impl IntMskEccCorrected {
    pub const fn mask_err_ecc_corrected_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn mask_err_ecc_corrected_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_mask_err_ecc_corrected_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntForceEccCorrected(pub u32);

impl IntForceEccCorrected {
    pub const fn force_err_ecc_corrected_vc0(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc0(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc1(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc1(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc2(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc2(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc3(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc3(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc4(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc4(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc5(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc5(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc6(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc6(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc7(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc7(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc8(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc8(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc9(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc9(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc10(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc10(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc11(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc11(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc12(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc12(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc13(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc13(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc14(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc14(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn force_err_ecc_corrected_vc15(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_force_err_ecc_corrected_vc15(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Scrambling(pub u32);

impl Scrambling {
    pub const fn scramble_enable(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_scramble_enable(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ScramblingSeed(pub u32);

impl ScramblingSeed {
    pub const fn scramble_seed_lane(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_scramble_seed_lane(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}
