/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers, as RP2350.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{R, RW, Reg, get, set};

#[derive(Clone, Copy)]
pub struct Powman {
    address: usize,
}

impl Powman {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn badpasswd(self) -> Reg<Badpasswd, RW> { unsafe { Reg::new(self.address + 0x0) } }
    pub const fn vreg_ctrl(self) -> Reg<VregCtrl, RW> { unsafe { Reg::new(self.address + 0x4) } }
    pub const fn vreg_sts(self) -> Reg<VregSts, R> { unsafe { Reg::new(self.address + 0x8) } }
    pub const fn vreg(self) -> Reg<Vreg, RW> { unsafe { Reg::new(self.address + 0xc) } }
    pub const fn vreg_lp_entry(self) -> Reg<VregLpEntry, RW> { unsafe { Reg::new(self.address + 0x10) } }
    pub const fn vreg_lp_exit(self) -> Reg<VregLpExit, RW> { unsafe { Reg::new(self.address + 0x14) } }
    pub const fn bod_ctrl(self) -> Reg<BodCtrl, RW> { unsafe { Reg::new(self.address + 0x18) } }
    pub const fn bod(self) -> Reg<Bod, RW> { unsafe { Reg::new(self.address + 0x1c) } }
    pub const fn bod_lp_entry(self) -> Reg<BodLpEntry, RW> { unsafe { Reg::new(self.address + 0x20) } }
    pub const fn bod_lp_exit(self) -> Reg<BodLpExit, RW> { unsafe { Reg::new(self.address + 0x24) } }
    pub const fn lposc(self) -> Reg<Lposc, RW> { unsafe { Reg::new(self.address + 0x28) } }
    pub const fn chip_reset(self) -> Reg<ChipReset, RW> { unsafe { Reg::new(self.address + 0x2c) } }
    pub const fn wdsel(self) -> Reg<Wdsel, RW> { unsafe { Reg::new(self.address + 0x30) } }
    pub const fn seq_cfg(self) -> Reg<SeqCfg, RW> { unsafe { Reg::new(self.address + 0x34) } }
    pub const fn state(self) -> Reg<State, RW> { unsafe { Reg::new(self.address + 0x38) } }
    pub const fn pow_fastdiv(self) -> Reg<PowFastdiv, RW> { unsafe { Reg::new(self.address + 0x3c) } }
    pub const fn pow_delay(self) -> Reg<PowDelay, RW> { unsafe { Reg::new(self.address + 0x40) } }
    pub const fn ext_ctrl(self, n: usize) -> Reg<ExtCtrl, RW> { assert!(n < 2); unsafe { Reg::new(self.address + 0x44 + n * 0x4) } }
    pub const fn ext_time_ref(self) -> Reg<ExtTimeRef, RW> { unsafe { Reg::new(self.address + 0x4c) } }
    pub const fn lposc_freq_khz_int(self) -> Reg<LposcFreqKhzInt, RW> { unsafe { Reg::new(self.address + 0x50) } }
    pub const fn lposc_freq_khz_frac(self) -> Reg<LposcFreqKhzFrac, RW> { unsafe { Reg::new(self.address + 0x54) } }
    pub const fn xosc_freq_khz_int(self) -> Reg<XoscFreqKhzInt, RW> { unsafe { Reg::new(self.address + 0x58) } }
    pub const fn xosc_freq_khz_frac(self) -> Reg<XoscFreqKhzFrac, RW> { unsafe { Reg::new(self.address + 0x5c) } }
    pub const fn set_time_63to48(self) -> Reg<SetTime63to48, RW> { unsafe { Reg::new(self.address + 0x60) } }
    pub const fn set_time_47to32(self) -> Reg<SetTime47to32, RW> { unsafe { Reg::new(self.address + 0x64) } }
    pub const fn set_time_31to16(self) -> Reg<SetTime31to16, RW> { unsafe { Reg::new(self.address + 0x68) } }
    pub const fn set_time_15to0(self) -> Reg<SetTime15to0, RW> { unsafe { Reg::new(self.address + 0x6c) } }
    pub const fn read_time_upper(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x70) } }
    pub const fn read_time_lower(self) -> Reg<u32, R> { unsafe { Reg::new(self.address + 0x74) } }
    pub const fn alarm_time_63to48(self) -> Reg<AlarmTime63to48, RW> { unsafe { Reg::new(self.address + 0x78) } }
    pub const fn alarm_time_47to32(self) -> Reg<AlarmTime47to32, RW> { unsafe { Reg::new(self.address + 0x7c) } }
    pub const fn alarm_time_31to16(self) -> Reg<AlarmTime31to16, RW> { unsafe { Reg::new(self.address + 0x80) } }
    pub const fn alarm_time_15to0(self) -> Reg<AlarmTime15to0, RW> { unsafe { Reg::new(self.address + 0x84) } }
    pub const fn timer(self) -> Reg<Timer, RW> { unsafe { Reg::new(self.address + 0x88) } }
    pub const fn pwrup(self, n: usize) -> Reg<Pwrup, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0x8c + n * 0x4) } }
    pub const fn current_pwrup_req(self) -> Reg<CurrentPwrupReq, R> { unsafe { Reg::new(self.address + 0x9c) } }
    pub const fn last_swcore_pwrup(self) -> Reg<LastSwcorePwrup, R> { unsafe { Reg::new(self.address + 0xa0) } }
    pub const fn dbg_pwrcfg(self) -> Reg<DbgPwrcfg, RW> { unsafe { Reg::new(self.address + 0xa4) } }
    pub const fn bootdis(self) -> Reg<Bootdis, RW> { unsafe { Reg::new(self.address + 0xa8) } }
    pub const fn dbgconfig(self) -> Reg<Dbgconfig, RW> { unsafe { Reg::new(self.address + 0xac) } }
    pub const fn scratch(self, n: usize) -> Reg<u32, RW> { assert!(n < 8); unsafe { Reg::new(self.address + 0xb0 + n * 0x4) } }
    pub const fn boot(self, n: usize) -> Reg<u32, RW> { assert!(n < 4); unsafe { Reg::new(self.address + 0xd0 + n * 0x4) } }
    pub const fn intr(self) -> Reg<Intr, RW> { unsafe { Reg::new(self.address + 0xe0) } }
    pub const fn inte(self) -> Reg<Inte, RW> { unsafe { Reg::new(self.address + 0xe4) } }
    pub const fn intf(self) -> Reg<Intf, RW> { unsafe { Reg::new(self.address + 0xe8) } }
    pub const fn ints(self) -> Reg<Ints, R> { unsafe { Reg::new(self.address + 0xec) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Badpasswd(pub u32);

impl Badpasswd {
    pub const fn badpasswd(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_badpasswd(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VregCtrl(pub u32);

impl VregCtrl {
    pub const fn ht_th(self) -> u32 { get(self.0, 4, 3) }
    pub const fn set_ht_th(&mut self, value: u32) { set(&mut self.0, 4, 3, value) }
    pub const fn disable_voltage_limit(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_disable_voltage_limit(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn isolate(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_isolate(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn unlock(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_unlock(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn rst_n(self) -> bool { get(self.0, 15, 1) != 0 }
    pub const fn set_rst_n(&mut self, value: bool) { set(&mut self.0, 15, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VregSts(pub u32);

impl VregSts {
    pub const fn startup(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn vout_ok(self) -> bool { get(self.0, 4, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Vreg(pub u32);

impl Vreg {
    pub const fn hiz(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hiz(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn vsel(self) -> u32 { get(self.0, 4, 5) }
    pub const fn set_vsel(&mut self, value: u32) { set(&mut self.0, 4, 5, value) }
    pub const fn update_in_progress(self) -> bool { get(self.0, 15, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VregLpEntry(pub u32);

impl VregLpEntry {
    pub const fn hiz(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hiz(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn vsel(self) -> u32 { get(self.0, 4, 5) }
    pub const fn set_vsel(&mut self, value: u32) { set(&mut self.0, 4, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct VregLpExit(pub u32);

impl VregLpExit {
    pub const fn hiz(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hiz(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn mode(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_mode(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn vsel(self) -> u32 { get(self.0, 4, 5) }
    pub const fn set_vsel(&mut self, value: u32) { set(&mut self.0, 4, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BodCtrl(pub u32);

impl BodCtrl {
    pub const fn isolate(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_isolate(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bod(pub u32);

impl Bod {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vsel(self) -> u32 { get(self.0, 4, 5) }
    pub const fn set_vsel(&mut self, value: u32) { set(&mut self.0, 4, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BodLpEntry(pub u32);

impl BodLpEntry {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vsel(self) -> u32 { get(self.0, 4, 5) }
    pub const fn set_vsel(&mut self, value: u32) { set(&mut self.0, 4, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct BodLpExit(pub u32);

impl BodLpExit {
    pub const fn en(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_en(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn vsel(self) -> u32 { get(self.0, 4, 5) }
    pub const fn set_vsel(&mut self, value: u32) { set(&mut self.0, 4, 5, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Lposc(pub u32);

impl Lposc {
    pub const fn mode(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_mode(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn trim(self) -> u32 { get(self.0, 4, 6) }
    pub const fn set_trim(&mut self, value: u32) { set(&mut self.0, 4, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ChipReset(pub u32);

impl ChipReset {
    pub const fn double_tap(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_double_tap(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn rescue_flag(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_rescue_flag(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn had_por(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn had_bor(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn had_run_low(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn had_dp_reset_req(self) -> bool { get(self.0, 19, 1) != 0 }
    pub const fn had_rescue(self) -> bool { get(self.0, 21, 1) != 0 }
    pub const fn had_watchdog_reset_powman_async(self) -> bool { get(self.0, 22, 1) != 0 }
    pub const fn had_watchdog_reset_powman(self) -> bool { get(self.0, 23, 1) != 0 }
    pub const fn had_watchdog_reset_swcore(self) -> bool { get(self.0, 24, 1) != 0 }
    pub const fn had_swcore_pd(self) -> bool { get(self.0, 25, 1) != 0 }
    pub const fn had_glitch_detect(self) -> bool { get(self.0, 26, 1) != 0 }
    pub const fn had_hzd_sys_reset_req(self) -> bool { get(self.0, 27, 1) != 0 }
    pub const fn had_watchdog_reset_psm(self) -> bool { get(self.0, 28, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Wdsel(pub u32);

impl Wdsel {
    pub const fn reset_powman_async(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_reset_powman_async(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn reset_powman(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_reset_powman(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn reset_swcore(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_reset_swcore(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn reset_psm(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_reset_psm(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SeqCfg(pub u32);

impl SeqCfg {
    pub const fn hw_pwrup_sram1(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_hw_pwrup_sram1(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn hw_pwrup_sram0(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_hw_pwrup_sram0(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn use_vreg_lp(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_use_vreg_lp(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn use_vreg_hp(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_use_vreg_hp(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn use_bod_lp(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_use_bod_lp(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn use_bod_hp(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_use_bod_hp(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn run_lposc_in_lp(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_run_lposc_in_lp(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn use_fast_powck(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_use_fast_powck(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn using_vreg_lp(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn using_bod_lp(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn using_fast_powck(self) -> bool { get(self.0, 20, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct State(pub u32);

impl State {
    pub const fn current(self) -> u32 { get(self.0, 0, 4) }
    pub const fn req(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_req(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn req_ignored(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_req_ignored(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn pwrup_while_waiting(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_pwrup_while_waiting(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn bad_sw_req(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn bad_hw_req(self) -> bool { get(self.0, 11, 1) != 0 }
    pub const fn waiting(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn changing(self) -> bool { get(self.0, 13, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowFastdiv(pub u32);

impl PowFastdiv {
    pub const fn pow_fastdiv(self) -> u32 { get(self.0, 0, 11) }
    pub const fn set_pow_fastdiv(&mut self, value: u32) { set(&mut self.0, 0, 11, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PowDelay(pub u32);

impl PowDelay {
    pub const fn swcore_step(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_swcore_step(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
    pub const fn xip_step(self) -> u32 { get(self.0, 4, 4) }
    pub const fn set_xip_step(&mut self, value: u32) { set(&mut self.0, 4, 4, value) }
    pub const fn sram_step(self) -> u32 { get(self.0, 8, 8) }
    pub const fn set_sram_step(&mut self, value: u32) { set(&mut self.0, 8, 8, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtCtrl(pub u32);

impl ExtCtrl {
    pub const fn gpio_select(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_gpio_select(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn init(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_init(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn init_state(self) -> bool { get(self.0, 12, 1) != 0 }
    pub const fn set_init_state(&mut self, value: bool) { set(&mut self.0, 12, 1, value as u32) }
    pub const fn lp_entry_state(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_lp_entry_state(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn lp_exit_state(self) -> bool { get(self.0, 14, 1) != 0 }
    pub const fn set_lp_exit_state(&mut self, value: bool) { set(&mut self.0, 14, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct ExtTimeRef(pub u32);

impl ExtTimeRef {
    pub const fn source_sel(self) -> u32 { get(self.0, 0, 2) }
    pub const fn set_source_sel(&mut self, value: u32) { set(&mut self.0, 0, 2, value) }
    pub const fn drive_lpck(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_drive_lpck(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LposcFreqKhzInt(pub u32);

impl LposcFreqKhzInt {
    pub const fn lposc_freq_khz_int(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_lposc_freq_khz_int(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LposcFreqKhzFrac(pub u32);

impl LposcFreqKhzFrac {
    pub const fn lposc_freq_khz_frac(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_lposc_freq_khz_frac(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XoscFreqKhzInt(pub u32);

impl XoscFreqKhzInt {
    pub const fn xosc_freq_khz_int(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_xosc_freq_khz_int(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct XoscFreqKhzFrac(pub u32);

impl XoscFreqKhzFrac {
    pub const fn xosc_freq_khz_frac(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_xosc_freq_khz_frac(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetTime63to48(pub u32);

impl SetTime63to48 {
    pub const fn set_time_63to48(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_set_time_63to48(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetTime47to32(pub u32);

impl SetTime47to32 {
    pub const fn set_time_47to32(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_set_time_47to32(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetTime31to16(pub u32);

impl SetTime31to16 {
    pub const fn set_time_31to16(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_set_time_31to16(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct SetTime15to0(pub u32);

impl SetTime15to0 {
    pub const fn set_time_15to0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_set_time_15to0(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AlarmTime63to48(pub u32);

impl AlarmTime63to48 {
    pub const fn alarm_time_63to48(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_alarm_time_63to48(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AlarmTime47to32(pub u32);

impl AlarmTime47to32 {
    pub const fn alarm_time_47to32(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_alarm_time_47to32(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AlarmTime31to16(pub u32);

impl AlarmTime31to16 {
    pub const fn alarm_time_31to16(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_alarm_time_31to16(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct AlarmTime15to0(pub u32);

impl AlarmTime15to0 {
    pub const fn alarm_time_15to0(self) -> u32 { get(self.0, 0, 16) }
    pub const fn set_alarm_time_15to0(&mut self, value: u32) { set(&mut self.0, 0, 16, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timer(pub u32);

impl Timer {
    pub const fn nonsec_write(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_nonsec_write(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn run(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_run(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn clear(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_clear(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn alarm_enab(self) -> bool { get(self.0, 4, 1) != 0 }
    pub const fn set_alarm_enab(&mut self, value: bool) { set(&mut self.0, 4, 1, value as u32) }
    pub const fn pwrup_on_alarm(self) -> bool { get(self.0, 5, 1) != 0 }
    pub const fn set_pwrup_on_alarm(&mut self, value: bool) { set(&mut self.0, 5, 1, value as u32) }
    pub const fn alarm(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_alarm(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn use_lposc(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_use_lposc(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn use_xosc(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_use_xosc(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn use_gpio_1khz(self) -> bool { get(self.0, 10, 1) != 0 }
    pub const fn set_use_gpio_1khz(&mut self, value: bool) { set(&mut self.0, 10, 1, value as u32) }
    pub const fn use_gpio_1hz(self) -> bool { get(self.0, 13, 1) != 0 }
    pub const fn set_use_gpio_1hz(&mut self, value: bool) { set(&mut self.0, 13, 1, value as u32) }
    pub const fn using_xosc(self) -> bool { get(self.0, 16, 1) != 0 }
    pub const fn using_lposc(self) -> bool { get(self.0, 17, 1) != 0 }
    pub const fn using_gpio_1khz(self) -> bool { get(self.0, 18, 1) != 0 }
    pub const fn using_gpio_1hz(self) -> bool { get(self.0, 19, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pwrup(pub u32);

impl Pwrup {
    pub const fn source(self) -> u32 { get(self.0, 0, 6) }
    pub const fn set_source(&mut self, value: u32) { set(&mut self.0, 0, 6, value) }
    pub const fn enable(self) -> bool { get(self.0, 6, 1) != 0 }
    pub const fn set_enable(&mut self, value: bool) { set(&mut self.0, 6, 1, value as u32) }
    pub const fn direction(self) -> bool { get(self.0, 7, 1) != 0 }
    pub const fn set_direction(&mut self, value: bool) { set(&mut self.0, 7, 1, value as u32) }
    pub const fn mode(self) -> bool { get(self.0, 8, 1) != 0 }
    pub const fn set_mode(&mut self, value: bool) { set(&mut self.0, 8, 1, value as u32) }
    pub const fn status(self) -> bool { get(self.0, 9, 1) != 0 }
    pub const fn set_status(&mut self, value: bool) { set(&mut self.0, 9, 1, value as u32) }
    pub const fn raw_status(self) -> bool { get(self.0, 10, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct CurrentPwrupReq(pub u32);

impl CurrentPwrupReq {
    pub const fn current_pwrup_req(self) -> u32 { get(self.0, 0, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct LastSwcorePwrup(pub u32);

impl LastSwcorePwrup {
    pub const fn last_swcore_pwrup(self) -> u32 { get(self.0, 0, 7) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct DbgPwrcfg(pub u32);

impl DbgPwrcfg {
    pub const fn ignore(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_ignore(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bootdis(pub u32);

impl Bootdis {
    pub const fn now(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_now(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn next(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_next(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Dbgconfig(pub u32);

impl Dbgconfig {
    pub const fn dp_instid(self) -> u32 { get(self.0, 0, 4) }
    pub const fn set_dp_instid(&mut self, value: u32) { set(&mut self.0, 0, 4, value) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intr(pub u32);

impl Intr {
    pub const fn vreg_output_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vreg_output_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timer(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn state_req_ignored(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn pwrup_while_waiting(self) -> bool { get(self.0, 3, 1) != 0 }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Inte(pub u32);

impl Inte {
    pub const fn vreg_output_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vreg_output_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timer(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timer(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn state_req_ignored(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_state_req_ignored(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pwrup_while_waiting(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pwrup_while_waiting(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Intf(pub u32);

impl Intf {
    pub const fn vreg_output_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn set_vreg_output_low(&mut self, value: bool) { set(&mut self.0, 0, 1, value as u32) }
    pub const fn timer(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn set_timer(&mut self, value: bool) { set(&mut self.0, 1, 1, value as u32) }
    pub const fn state_req_ignored(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn set_state_req_ignored(&mut self, value: bool) { set(&mut self.0, 2, 1, value as u32) }
    pub const fn pwrup_while_waiting(self) -> bool { get(self.0, 3, 1) != 0 }
    pub const fn set_pwrup_while_waiting(&mut self, value: bool) { set(&mut self.0, 3, 1, value as u32) }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct Ints(pub u32);

impl Ints {
    pub const fn vreg_output_low(self) -> bool { get(self.0, 0, 1) != 0 }
    pub const fn timer(self) -> bool { get(self.0, 1, 1) != 0 }
    pub const fn state_req_ignored(self) -> bool { get(self.0, 2, 1) != 0 }
    pub const fn pwrup_while_waiting(self) -> bool { get(self.0, 3, 1) != 0 }
}
