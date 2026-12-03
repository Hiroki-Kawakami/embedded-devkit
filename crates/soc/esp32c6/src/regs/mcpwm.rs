/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/mcpwm_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{R, RW, W, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Mcpwm {
    address: usize,
}

impl Mcpwm {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn clk_cfg(self) -> Reg<ClkCfg, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn timer_cfg0(self, n: usize) -> Reg<TimerCfg0, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x4 + n * 0x10) } }
    pub const fn timer_cfg1(self, n: usize) -> Reg<TimerCfg1, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x8 + n * 0x10) } }
    pub const fn timer_sync(self, n: usize) -> Reg<TimerSync, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xc + n * 0x10) } }
    pub const fn timer_status(self, n: usize) -> Reg<TimerStatus, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x10 + n * 0x10) } }
    pub const fn timer_synci_cfg(self) -> Reg<TimerSynciCfg, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn operator_timersel(self) -> Reg<OperatorTimersel, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn gen_stmp_cfg(self, n: usize) -> Reg<GenStmpCfg, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x3c + n * 0x38) } }
    pub const fn gen_tstmp_a(self, n: usize) -> Reg<GenTstmpA, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x40 + n * 0x38) } }
    pub const fn gen_tstmp_b(self, n: usize) -> Reg<GenTstmpB, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x44 + n * 0x38) } }
    pub const fn gen_cfg0(self, n: usize) -> Reg<GenCfg0, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x48 + n * 0x38) } }
    pub const fn gen_force(self, n: usize) -> Reg<GenForce, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x4c + n * 0x38) } }
    pub const fn gen_a(self, n: usize) -> Reg<GenA, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x50 + n * 0x38) } }
    pub const fn gen_b(self, n: usize) -> Reg<GenB, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x54 + n * 0x38) } }
    pub const fn dt_cfg(self, n: usize) -> Reg<DtCfg, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x58 + n * 0x38) } }
    pub const fn dt_fed_cfg(self, n: usize) -> Reg<DtFedCfg, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x5c + n * 0x38) } }
    pub const fn dt_red_cfg(self, n: usize) -> Reg<DtRedCfg, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x60 + n * 0x38) } }
    pub const fn carrier_cfg(self, n: usize) -> Reg<CarrierCfg, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x64 + n * 0x38) } }
    pub const fn fh0_cfg0(self) -> Reg<Fh0Cfg0, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn fh_cfg1(self, n: usize) -> Reg<FhCfg1, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0x6c + n * 0x38) } }
    pub const fn fh_status(self, n: usize) -> Reg<FhStatus, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0x70 + n * 0x38) } }
    pub const fn fh1_cfg0(self) -> Reg<Fh1Cfg0, RW> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn fh2_cfg0(self) -> Reg<Fh2Cfg0, RW> { unsafe { Reg::new(self.address + 0xd8) } }
    pub const fn fault_detect(self) -> Reg<FaultDetect, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn cap_timer_cfg(self) -> Reg<CapTimerCfg, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn cap_timer_phase(self) -> Reg<CapTimerPhase, RW> { unsafe { Reg::new(self.address + 0xec) } }
    pub const fn cap_ch_cfg(self, n: usize) -> Reg<CapChCfg, RW> { assert!(n < 3); unsafe { Reg::new(self.address + 0xf0 + n * 0x4) } }
    pub const fn cap_ch(self, n: usize) -> Reg<CapCh, R> { assert!(n < 3); unsafe { Reg::new(self.address + 0xfc + n * 0x4) } }
    pub const fn cap_status(self) -> Reg<CapStatus, R> { unsafe { Reg::new(self.address + 0x108) } }
    pub const fn update_cfg(self) -> Reg<UpdateCfg, RW> { unsafe { Reg::new(self.address + 0x10c) } }
    pub const fn int_ena(self) -> Reg<IntEna, RW> { unsafe { Reg::new(self.address + 0x110) } }
    pub const fn int_raw(self) -> Reg<IntRaw, RW> { unsafe { Reg::new(self.address + 0x114) } }
    pub const fn int_st(self) -> Reg<IntSt, R> { unsafe { Reg::new(self.address + 0x118) } }
    pub const fn int_clr(self) -> Reg<IntClr, W> { unsafe { Reg::new(self.address + 0x11c) } }
    pub const fn evt_en(self) -> Reg<EvtEn, RW> { unsafe { Reg::new(self.address + 0x120) } }
    pub const fn task_en(self) -> Reg<TaskEn, RW> { unsafe { Reg::new(self.address + 0x124) } }
    pub const fn clk(self) -> Reg<Clk, RW> { unsafe { Reg::new(self.address + 0x128) } }
    pub const fn version(self) -> Reg<Version, RW> { unsafe { Reg::new(self.address + 0x12c) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ClkCfg(pub u32);

impl ClkCfg {
    pub const fn clk_prescale(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_clk_prescale(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerCfg0(pub u32);

impl TimerCfg0 {
    pub const fn timer_prescale(self) -> u32 { get(self.0, 0, 8) }
    pub const fn set_timer_prescale(&mut self, value: u32) { set(&mut self.0, 0, 8, value) }
    pub const fn timer_period(self) -> u32 { get(self.0, 8, 16) }
    pub const fn set_timer_period(&mut self, value: u32) { set(&mut self.0, 8, 16, value) }
    pub const fn timer_period_upmethod(self) -> u32 { get(self.0, 24, 2) }
    pub const fn set_timer_period_upmethod(&mut self, value: u32) { set(&mut self.0, 24, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerCfg1(pub u32);

impl TimerCfg1 {
    pub const fn timer_start(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_timer_start(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn timer_mod(self) -> u32 { get(self.0, 3, 2) }
    pub const fn set_timer_mod(&mut self, value: u32) { set(&mut self.0, 3, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerSync(pub u32);

impl TimerSync {
    pub const fn timer_synci_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_timer_synci_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timer_sync_sw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timer_sync_sw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn timer_synco_sel(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_timer_synco_sel(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn timer_phase(self) -> u32 { get(self.0, 4, 16) }
    pub const fn set_timer_phase(&mut self, value: u32) { set(&mut self.0, 4, 16, value) }
    pub const fn timer_phase_direction(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_timer_phase_direction(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerStatus(pub u32);

impl TimerStatus {
    pub const fn timer_value(self) -> u32 { get(self.0, 0, 16) }
    pub const fn timer_direction(self) -> bool { get(self.0, 16, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TimerSynciCfg(pub u32);

impl TimerSynciCfg {
    pub const fn timer0_syncisel(self) -> u32 { get(self.0, 0, 3) }
    pub const fn set_timer0_syncisel(&mut self, value: u32) { set(&mut self.0, 0, 3, value) }
    pub const fn timer1_syncisel(self) -> u32 { get(self.0, 3, 3) }
    pub const fn set_timer1_syncisel(&mut self, value: u32) { set(&mut self.0, 3, 3, value) }
    pub const fn timer2_syncisel(self) -> u32 { get(self.0, 6, 3) }
    pub const fn set_timer2_syncisel(&mut self, value: u32) { set(&mut self.0, 6, 3, value) }
    pub const fn external_synci0_invert(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_external_synci0_invert(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn external_synci1_invert(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_external_synci1_invert(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn external_synci2_invert(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_external_synci2_invert(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct OperatorTimersel(pub u32);

impl OperatorTimersel {
    pub const fn operator0_timersel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_operator0_timersel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn operator1_timersel(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_operator1_timersel(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn operator2_timersel(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_operator2_timersel(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenStmpCfg(pub u32);

impl GenStmpCfg {
    pub const fn cmpr_a_upmethod(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_cmpr_a_upmethod(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn cmpr_b_upmethod(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_cmpr_b_upmethod(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn cmpr_a_shdw_full(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_cmpr_a_shdw_full(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn cmpr_b_shdw_full(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_cmpr_b_shdw_full(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenTstmpA(pub u32);

impl GenTstmpA {
    pub const fn cmpr_a(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cmpr_a(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenTstmpB(pub u32);

impl GenTstmpB {
    pub const fn cmpr_b(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_cmpr_b(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenCfg0(pub u32);

impl GenCfg0 {
    pub const fn gen_cfg_upmethod(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_gen_cfg_upmethod(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn gen_t0_sel(self) -> u32 { get(self.0, 4, 3) }
    pub const fn set_gen_t0_sel(&mut self, value: u32) { set(&mut self.0, 4, 3, value) }
    pub const fn gen_t1_sel(self) -> u32 { get(self.0, 7, 3) }
    pub const fn set_gen_t1_sel(&mut self, value: u32) { set(&mut self.0, 7, 3, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenForce(pub u32);

impl GenForce {
    pub const fn gen_cntuforce_upmethod(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gen_cntuforce_upmethod(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn gen_a_cntuforce_mode(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_gen_a_cntuforce_mode(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn gen_b_cntuforce_mode(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_gen_b_cntuforce_mode(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn gen_a_nciforce(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_gen_a_nciforce(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn gen_a_nciforce_mode(self) -> u32 { get(self.0, 11, 2) }
    pub const fn set_gen_a_nciforce_mode(&mut self, value: u32) { set(&mut self.0, 11, 2, value) }
    pub const fn gen_b_nciforce(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_gen_b_nciforce(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn gen_b_nciforce_mode(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_gen_b_nciforce_mode(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenA(pub u32);

impl GenA {
    pub const fn gen_a_utez(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_gen_a_utez(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn gen_a_utep(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_gen_a_utep(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn gen_a_utea(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_gen_a_utea(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn gen_a_uteb(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_gen_a_uteb(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn gen_a_ut0(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_gen_a_ut0(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn gen_a_ut1(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_gen_a_ut1(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn gen_a_dtez(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_gen_a_dtez(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn gen_a_dtep(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_gen_a_dtep(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn gen_a_dtea(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_gen_a_dtea(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn gen_a_dteb(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_gen_a_dteb(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn gen_a_dt0(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_gen_a_dt0(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn gen_a_dt1(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_gen_a_dt1(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct GenB(pub u32);

impl GenB {
    pub const fn gen_b_utez(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_gen_b_utez(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn gen_b_utep(self) -> u32 { get(self.0, 2, 2) }
    pub const fn set_gen_b_utep(&mut self, value: u32) { set(&mut self.0, 2, 2, value) }
    pub const fn gen_b_utea(self) -> u32 { get(self.0, 4, 2) }
    pub const fn set_gen_b_utea(&mut self, value: u32) { set(&mut self.0, 4, 2, value) }
    pub const fn gen_b_uteb(self) -> u32 { get(self.0, 6, 2) }
    pub const fn set_gen_b_uteb(&mut self, value: u32) { set(&mut self.0, 6, 2, value) }
    pub const fn gen_b_ut0(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_gen_b_ut0(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn gen_b_ut1(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_gen_b_ut1(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn gen_b_dtez(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_gen_b_dtez(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn gen_b_dtep(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_gen_b_dtep(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn gen_b_dtea(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_gen_b_dtea(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn gen_b_dteb(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_gen_b_dteb(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn gen_b_dt0(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_gen_b_dt0(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn gen_b_dt1(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_gen_b_dt1(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DtCfg(pub u32);

impl DtCfg {
    pub const fn db_fed_upmethod(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_db_fed_upmethod(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn db_red_upmethod(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_db_red_upmethod(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn db_deb_mode(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_db_deb_mode(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn db_a_outswap(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_db_a_outswap(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn db_b_outswap(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_db_b_outswap(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn db_red_insel(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_db_red_insel(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn db_fed_insel(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_db_fed_insel(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn db_red_outinvert(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_db_red_outinvert(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn db_fed_outinvert(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_db_fed_outinvert(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn db_a_outbypass(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_db_a_outbypass(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn db_b_outbypass(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_db_b_outbypass(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn db_clk_sel(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_db_clk_sel(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DtFedCfg(pub u32);

impl DtFedCfg {
    pub const fn db_fed(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_db_fed(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DtRedCfg(pub u32);

impl DtRedCfg {
    pub const fn db_red(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_db_red(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CarrierCfg(pub u32);

impl CarrierCfg {
    pub const fn chopper_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_chopper_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn chopper_prescale(self) -> u32 { get(self.0, 1, 4) }
    pub const fn set_chopper_prescale(&mut self, value: u32) { set(&mut self.0, 1, 4, value) }
    pub const fn chopper_duty(self) -> u32 { get(self.0, 5, 3) }
    pub const fn set_chopper_duty(&mut self, value: u32) { set(&mut self.0, 5, 3, value) }
    pub const fn chopper_oshtwth(self) -> u32 { get(self.0, 8, 4) }
    pub const fn set_chopper_oshtwth(&mut self, value: u32) { set(&mut self.0, 8, 4, value) }
    pub const fn chopper_out_invert(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_chopper_out_invert(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn chopper_in_invert(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_chopper_in_invert(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fh0Cfg0(pub u32);

impl Fh0Cfg0 {
    pub const fn tz0_sw_cbc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tz0_sw_cbc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tz0_f2_cbc(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tz0_f2_cbc(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tz0_f1_cbc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tz0_f1_cbc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tz0_f0_cbc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tz0_f0_cbc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tz0_sw_ost(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tz0_sw_ost(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tz0_f2_ost(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tz0_f2_ost(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tz0_f1_ost(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tz0_f1_ost(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tz0_f0_ost(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tz0_f0_ost(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tz0_a_cbc_d(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_tz0_a_cbc_d(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn tz0_a_cbc_u(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_tz0_a_cbc_u(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn tz0_a_ost_d(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_tz0_a_ost_d(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn tz0_a_ost_u(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_tz0_a_ost_u(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn tz0_b_cbc_d(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_tz0_b_cbc_d(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn tz0_b_cbc_u(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_tz0_b_cbc_u(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn tz0_b_ost_d(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_tz0_b_ost_d(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn tz0_b_ost_u(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_tz0_b_ost_u(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FhCfg1(pub u32);

impl FhCfg1 {
    pub const fn tz_clr_ost(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tz_clr_ost(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tz_cbcpulse(self) -> u32 { get(self.0, 1, 2) }
    pub const fn set_tz_cbcpulse(&mut self, value: u32) { set(&mut self.0, 1, 2, value) }
    pub const fn tz_force_cbc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tz_force_cbc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tz_force_ost(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tz_force_ost(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FhStatus(pub u32);

impl FhStatus {
    pub const fn tz_cbc_on(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn tz_ost_on(self) -> bool { get(self.0, 1, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fh1Cfg0(pub u32);

impl Fh1Cfg0 {
    pub const fn tz1_sw_cbc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tz1_sw_cbc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tz1_f2_cbc(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tz1_f2_cbc(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tz1_f1_cbc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tz1_f1_cbc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tz1_f0_cbc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tz1_f0_cbc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tz1_sw_ost(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tz1_sw_ost(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tz1_f2_ost(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tz1_f2_ost(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tz1_f1_ost(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tz1_f1_ost(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tz1_f0_ost(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tz1_f0_ost(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tz1_a_cbc_d(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_tz1_a_cbc_d(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn tz1_a_cbc_u(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_tz1_a_cbc_u(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn tz1_a_ost_d(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_tz1_a_ost_d(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn tz1_a_ost_u(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_tz1_a_ost_u(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn tz1_b_cbc_d(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_tz1_b_cbc_d(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn tz1_b_cbc_u(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_tz1_b_cbc_u(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn tz1_b_ost_d(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_tz1_b_ost_d(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn tz1_b_ost_u(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_tz1_b_ost_u(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Fh2Cfg0(pub u32);

impl Fh2Cfg0 {
    pub const fn tz2_sw_cbc(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_tz2_sw_cbc(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn tz2_f2_cbc(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_tz2_f2_cbc(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn tz2_f1_cbc(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_tz2_f1_cbc(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn tz2_f0_cbc(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_tz2_f0_cbc(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn tz2_sw_ost(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_tz2_sw_ost(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn tz2_f2_ost(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_tz2_f2_ost(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn tz2_f1_ost(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_tz2_f1_ost(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn tz2_f0_ost(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_tz2_f0_ost(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn tz2_a_cbc_d(self) -> u32 { get(self.0, 8, 2) }
    pub const fn set_tz2_a_cbc_d(&mut self, value: u32) { set(&mut self.0, 8, 2, value) }
    pub const fn tz2_a_cbc_u(self) -> u32 { get(self.0, 10, 2) }
    pub const fn set_tz2_a_cbc_u(&mut self, value: u32) { set(&mut self.0, 10, 2, value) }
    pub const fn tz2_a_ost_d(self) -> u32 { get(self.0, 12, 2) }
    pub const fn set_tz2_a_ost_d(&mut self, value: u32) { set(&mut self.0, 12, 2, value) }
    pub const fn tz2_a_ost_u(self) -> u32 { get(self.0, 14, 2) }
    pub const fn set_tz2_a_ost_u(&mut self, value: u32) { set(&mut self.0, 14, 2, value) }
    pub const fn tz2_b_cbc_d(self) -> u32 { get(self.0, 16, 2) }
    pub const fn set_tz2_b_cbc_d(&mut self, value: u32) { set(&mut self.0, 16, 2, value) }
    pub const fn tz2_b_cbc_u(self) -> u32 { get(self.0, 18, 2) }
    pub const fn set_tz2_b_cbc_u(&mut self, value: u32) { set(&mut self.0, 18, 2, value) }
    pub const fn tz2_b_ost_d(self) -> u32 { get(self.0, 20, 2) }
    pub const fn set_tz2_b_ost_d(&mut self, value: u32) { set(&mut self.0, 20, 2, value) }
    pub const fn tz2_b_ost_u(self) -> u32 { get(self.0, 22, 2) }
    pub const fn set_tz2_b_ost_u(&mut self, value: u32) { set(&mut self.0, 22, 2, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct FaultDetect(pub u32);

impl FaultDetect {
    pub const fn f0_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_f0_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn f1_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_f1_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn f2_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_f2_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn f0_pole(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_f0_pole(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn f1_pole(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_f1_pole(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn f2_pole(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_f2_pole(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn event_f0(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn event_f1(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn event_f2(self) -> bool { get(self.0, 8, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CapTimerCfg(pub u32);

impl CapTimerCfg {
    pub const fn cap_timer_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cap_timer_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cap_synci_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_cap_synci_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn cap_synci_sel(self) -> u32 { get(self.0, 2, 3) }
    pub const fn set_cap_synci_sel(&mut self, value: u32) { set(&mut self.0, 2, 3, value) }
    pub const fn set_cap_sync_sw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CapTimerPhase(pub u32);

impl CapTimerPhase {
    pub const fn cap_phase(self) -> u32 { get(self.0, 0, 32) }
    pub const fn set_cap_phase(&mut self, value: u32) { set(&mut self.0, 0, 32, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CapChCfg(pub u32);

impl CapChCfg {
    pub const fn cap_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_cap_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn cap_mode(self) -> u32 { get(self.0, 1, 2) }
    pub const fn set_cap_mode(&mut self, value: u32) { set(&mut self.0, 1, 2, value) }
    pub const fn cap_prescale(self) -> u32 { get(self.0, 3, 8) }
    pub const fn set_cap_prescale(&mut self, value: u32) { set(&mut self.0, 3, 8, value) }
    pub const fn cap_in_invert(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_cap_in_invert(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_cap_sw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CapCh(pub u32);

impl CapCh {
    pub const fn cap_value(self) -> u32 { get(self.0, 0, 32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CapStatus(pub u32);

impl CapStatus {
    pub const fn cap0_edge(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn cap1_edge(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn cap2_edge(self) -> bool { get(self.0, 2, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UpdateCfg(pub u32);

impl UpdateCfg {
    pub const fn global_up_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_global_up_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn global_force_up(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_global_force_up(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn op0_up_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_op0_up_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn op0_force_up(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_op0_force_up(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn op1_up_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_op1_up_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn op1_force_up(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_op1_force_up(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn op2_up_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_op2_up_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn op2_force_up(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_op2_force_up(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntEna(pub u32);

impl IntEna {
    pub const fn timer0_stop_int_ena(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_timer0_stop_int_ena(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timer1_stop_int_ena(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timer1_stop_int_ena(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn timer2_stop_int_ena(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_timer2_stop_int_ena(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn timer0_tez_int_ena(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_timer0_tez_int_ena(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn timer1_tez_int_ena(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_timer1_tez_int_ena(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn timer2_tez_int_ena(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_timer2_tez_int_ena(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn timer0_tep_int_ena(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_timer0_tep_int_ena(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn timer1_tep_int_ena(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_timer1_tep_int_ena(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn timer2_tep_int_ena(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_timer2_tep_int_ena(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fault0_int_ena(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fault0_int_ena(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fault1_int_ena(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_fault1_int_ena(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fault2_int_ena(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_fault2_int_ena(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn fault0_clr_int_ena(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fault0_clr_int_ena(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fault1_clr_int_ena(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fault1_clr_int_ena(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fault2_clr_int_ena(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fault2_clr_int_ena(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn cmpr0_tea_int_ena(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_cmpr0_tea_int_ena(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn cmpr1_tea_int_ena(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_cmpr1_tea_int_ena(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn cmpr2_tea_int_ena(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_cmpr2_tea_int_ena(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn cmpr0_teb_int_ena(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_cmpr0_teb_int_ena(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn cmpr1_teb_int_ena(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_cmpr1_teb_int_ena(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn cmpr2_teb_int_ena(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_cmpr2_teb_int_ena(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn tz0_cbc_int_ena(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_tz0_cbc_int_ena(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn tz1_cbc_int_ena(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tz1_cbc_int_ena(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn tz2_cbc_int_ena(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_tz2_cbc_int_ena(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn tz0_ost_int_ena(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_tz0_ost_int_ena(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn tz1_ost_int_ena(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_tz1_ost_int_ena(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn tz2_ost_int_ena(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_tz2_ost_int_ena(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn cap0_int_ena(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_cap0_int_ena(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn cap1_int_ena(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_cap1_int_ena(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn cap2_int_ena(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_cap2_int_ena(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntRaw(pub u32);

impl IntRaw {
    pub const fn timer0_stop_int_raw(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_timer0_stop_int_raw(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timer1_stop_int_raw(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timer1_stop_int_raw(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn timer2_stop_int_raw(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_timer2_stop_int_raw(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn timer0_tez_int_raw(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_timer0_tez_int_raw(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn timer1_tez_int_raw(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_timer1_tez_int_raw(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn timer2_tez_int_raw(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_timer2_tez_int_raw(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn timer0_tep_int_raw(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_timer0_tep_int_raw(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn timer1_tep_int_raw(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_timer1_tep_int_raw(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn timer2_tep_int_raw(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_timer2_tep_int_raw(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn fault0_int_raw(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_fault0_int_raw(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn fault1_int_raw(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_fault1_int_raw(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn fault2_int_raw(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_fault2_int_raw(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn fault0_clr_int_raw(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_fault0_clr_int_raw(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn fault1_clr_int_raw(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_fault1_clr_int_raw(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn fault2_clr_int_raw(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_fault2_clr_int_raw(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn cmpr0_tea_int_raw(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_cmpr0_tea_int_raw(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn cmpr1_tea_int_raw(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_cmpr1_tea_int_raw(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn cmpr2_tea_int_raw(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_cmpr2_tea_int_raw(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn cmpr0_teb_int_raw(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_cmpr0_teb_int_raw(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn cmpr1_teb_int_raw(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_cmpr1_teb_int_raw(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn cmpr2_teb_int_raw(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_cmpr2_teb_int_raw(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn tz0_cbc_int_raw(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_tz0_cbc_int_raw(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn tz1_cbc_int_raw(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_tz1_cbc_int_raw(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn tz2_cbc_int_raw(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_tz2_cbc_int_raw(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn tz0_ost_int_raw(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_tz0_ost_int_raw(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn tz1_ost_int_raw(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_tz1_ost_int_raw(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn tz2_ost_int_raw(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_tz2_ost_int_raw(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn cap0_int_raw(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_cap0_int_raw(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn cap1_int_raw(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_cap1_int_raw(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn cap2_int_raw(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_cap2_int_raw(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntSt(pub u32);

impl IntSt {
    pub const fn timer0_stop_int_st(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn timer1_stop_int_st(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn timer2_stop_int_st(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn timer0_tez_int_st(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn timer1_tez_int_st(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn timer2_tez_int_st(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn timer0_tep_int_st(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn timer1_tep_int_st(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn timer2_tep_int_st(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn fault0_int_st(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn fault1_int_st(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn fault2_int_st(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn fault0_clr_int_st(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn fault1_clr_int_st(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn fault2_clr_int_st(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn cmpr0_tea_int_st(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn cmpr1_tea_int_st(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn cmpr2_tea_int_st(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn cmpr0_teb_int_st(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn cmpr1_teb_int_st(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn cmpr2_teb_int_st(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn tz0_cbc_int_st(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn tz1_cbc_int_st(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn tz2_cbc_int_st(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn tz0_ost_int_st(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn tz1_ost_int_st(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn tz2_ost_int_st(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn cap0_int_st(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn cap1_int_st(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn cap2_int_st(self) -> bool { get(self.0, 29, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct IntClr(pub u32);

impl IntClr {
    pub const fn set_timer0_stop_int_clr(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn set_timer1_stop_int_clr(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn set_timer2_stop_int_clr(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn set_timer0_tez_int_clr(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn set_timer1_tez_int_clr(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn set_timer2_tez_int_clr(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn set_timer0_tep_int_clr(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn set_timer1_tep_int_clr(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn set_timer2_tep_int_clr(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn set_fault0_int_clr(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn set_fault1_int_clr(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn set_fault2_int_clr(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn set_fault0_clr_int_clr(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn set_fault1_clr_int_clr(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn set_fault2_clr_int_clr(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn set_cmpr0_tea_int_clr(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn set_cmpr1_tea_int_clr(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn set_cmpr2_tea_int_clr(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn set_cmpr0_teb_int_clr(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn set_cmpr1_teb_int_clr(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn set_cmpr2_teb_int_clr(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn set_tz0_cbc_int_clr(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn set_tz1_cbc_int_clr(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn set_tz2_cbc_int_clr(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn set_tz0_ost_int_clr(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn set_tz1_ost_int_clr(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn set_tz2_ost_int_clr(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn set_cap0_int_clr(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn set_cap1_int_clr(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn set_cap2_int_clr(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct EvtEn(pub u32);

impl EvtEn {
    pub const fn evt_timer0_stop_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_evt_timer0_stop_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn evt_timer1_stop_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_evt_timer1_stop_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn evt_timer2_stop_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_evt_timer2_stop_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn evt_timer0_tez_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_evt_timer0_tez_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn evt_timer1_tez_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_evt_timer1_tez_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn evt_timer2_tez_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_evt_timer2_tez_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn evt_timer0_tep_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_evt_timer0_tep_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn evt_timer1_tep_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_evt_timer1_tep_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn evt_timer2_tep_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_evt_timer2_tep_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn evt_op0_tea_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_evt_op0_tea_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn evt_op1_tea_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_evt_op1_tea_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn evt_op2_tea_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_evt_op2_tea_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn evt_op0_teb_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_evt_op0_teb_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn evt_op1_teb_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_evt_op1_teb_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn evt_op2_teb_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_evt_op2_teb_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn evt_f0_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_evt_f0_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn evt_f1_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_evt_f1_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn evt_f2_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_evt_f2_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn evt_f0_clr_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_evt_f0_clr_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn evt_f1_clr_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_evt_f1_clr_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn evt_f2_clr_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_evt_f2_clr_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn evt_tz0_cbc_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_evt_tz0_cbc_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
    pub const fn evt_tz1_cbc_en(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn set_evt_tz1_cbc_en(&mut self, value: bool) { set(&mut self.0, 22, 1, value as u32) }
    pub const fn evt_tz2_cbc_en(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn set_evt_tz2_cbc_en(&mut self, value: bool) { set(&mut self.0, 23, 1, value as u32) }
    pub const fn evt_tz0_ost_en(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn set_evt_tz0_ost_en(&mut self, value: bool) { set(&mut self.0, 24, 1, value as u32) }
    pub const fn evt_tz1_ost_en(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn set_evt_tz1_ost_en(&mut self, value: bool) { set(&mut self.0, 25, 1, value as u32) }
    pub const fn evt_tz2_ost_en(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn set_evt_tz2_ost_en(&mut self, value: bool) { set(&mut self.0, 26, 1, value as u32) }
    pub const fn evt_cap0_en(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn set_evt_cap0_en(&mut self, value: bool) { set(&mut self.0, 27, 1, value as u32) }
    pub const fn evt_cap1_en(self) -> bool { get(self.0, 28, 1) != 0 }
    pub const fn set_evt_cap1_en(&mut self, value: bool) { set(&mut self.0, 28, 1, value as u32) }
    pub const fn evt_cap2_en(self) -> bool { get(self.0, 29, 1) != 0 }
    pub const fn set_evt_cap2_en(&mut self, value: bool) { set(&mut self.0, 29, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct TaskEn(pub u32);

impl TaskEn {
    pub const fn task_cmpr0_a_up_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_task_cmpr0_a_up_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn task_cmpr1_a_up_en(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_task_cmpr1_a_up_en(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn task_cmpr2_a_up_en(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_task_cmpr2_a_up_en(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn task_cmpr0_b_up_en(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_task_cmpr0_b_up_en(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
    pub const fn task_cmpr1_b_up_en(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_task_cmpr1_b_up_en(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn task_cmpr2_b_up_en(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_task_cmpr2_b_up_en(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn task_gen_stop_en(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_task_gen_stop_en(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn task_timer0_sync_en(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_task_timer0_sync_en(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn task_timer1_sync_en(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_task_timer1_sync_en(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn task_timer2_sync_en(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_task_timer2_sync_en(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn task_timer0_period_up_en(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_task_timer0_period_up_en(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn task_timer1_period_up_en(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn set_task_timer1_period_up_en(&mut self, value: bool) { set(&mut self.0, 11, 1, value as u32) }
    pub const fn task_timer2_period_up_en(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_task_timer2_period_up_en(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn task_tz0_ost_en(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_task_tz0_ost_en(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn task_tz1_ost_en(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_task_tz1_ost_en(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
    pub const fn task_tz2_ost_en(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_task_tz2_ost_en(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
    pub const fn task_clr0_ost_en(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn set_task_clr0_ost_en(&mut self, value: bool) { set(&mut self.0, 16, 1, value as u32) }
    pub const fn task_clr1_ost_en(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn set_task_clr1_ost_en(&mut self, value: bool) { set(&mut self.0, 17, 1, value as u32) }
    pub const fn task_clr2_ost_en(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn set_task_clr2_ost_en(&mut self, value: bool) { set(&mut self.0, 18, 1, value as u32) }
    pub const fn task_cap0_en(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn set_task_cap0_en(&mut self, value: bool) { set(&mut self.0, 19, 1, value as u32) }
    pub const fn task_cap1_en(self) -> bool { get(self.0, 20, 1) != 0 }
    pub const fn set_task_cap1_en(&mut self, value: bool) { set(&mut self.0, 20, 1, value as u32) }
    pub const fn task_cap2_en(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn set_task_cap2_en(&mut self, value: bool) { set(&mut self.0, 21, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Clk(pub u32);

impl Clk {
    pub const fn clk_en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_clk_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Version(pub u32);

impl Version {
    pub const fn date(self) -> u32 { get(self.0, 0, 28) }
    pub const fn set_date(&mut self, value: u32) { set(&mut self.0, 0, 28, value) }
}
