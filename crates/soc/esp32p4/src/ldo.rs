/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The LDOs of the PMU, for pins VO1 to VO4, whose voltage software sets.
 */

use devkit::claim::{Claim, Claims};
use devkit::hal::{self, Error};
use devkit::reg::{RW, Reg};
use devkit::time::{Duration, Instant};

use crate::regs::pmu::{ExtLdoP00pa, ExtLdoP00paAna};
use crate::regs::{EFUSE, PMU};

const CHANNELS: usize = 4;
/// Of the PMU's six sets of registers, which each channel has.
const REGISTERS: [usize; CHANNELS] = [0, 3, 1, 4];
const MILLIVOLTS: core::ops::RangeInclusive<u32> = 500..=2700;
const STABLE: Duration = Duration::from_micros(200);

static CLAIMS: Claims = Claims::new();

/// An LDO, on at a voltage until dropped.
pub struct Ldo {
    channel: usize,
    _claim: Claim,
}

impl Ldo {
    /// Channel 1 to 4 is pin VO1 to VO4. `InvalidArgument` for no such
    /// channel or a voltage beyond 0.5 V to 2.7 V.
    pub fn new(channel: usize, millivolts: u32) -> hal::Result<Self> {
        if !(1..=CHANNELS).contains(&channel) || !MILLIVOLTS.contains(&millivolts) {
            return Err(Error::InvalidArgument);
        }
        let claim = CLAIMS.claim(channel - 1)?;
        enable(channel, millivolts);
        Ok(Self { channel, _claim: claim })
    }

    /// At the voltage of the LDO's own supply, usually 3.3 V.
    pub fn pass(channel: usize) -> hal::Result<Self> {
        if !(1..=CHANNELS).contains(&channel) {
            return Err(Error::InvalidArgument);
        }
        let claim = CLAIMS.claim(channel - 1)?;
        enable_with(channel, 0, 0, true);
        Ok(Self { channel, _claim: claim })
    }
}

impl Drop for Ldo {
    fn drop(&mut self) {
        control(self.channel).modify(|w| w.set_0pa_xpd_0(false));
    }
}

/// Keeps a channel for good, as one that powers the chip's own parts.
pub(crate) fn keep(channel: usize) {
    if let Ok(claim) = CLAIMS.claim(channel - 1) {
        core::mem::forget(claim);
    }
}

pub(crate) fn is_on(channel: usize) -> bool {
    control(channel).read()._0pa_xpd_0()
}

fn enable(channel: usize, millivolts: u32) {
    let (dref, mul) = dref_mul(channel - 1, millivolts);
    enable_with(channel, dref, mul, false);
}

/// At Vref * (1 + mul / 4), of a Vref that `dref` chooses, or at the voltage
/// of its supply if `pass`, without a claim.
pub(crate) fn enable_with(channel: usize, dref: u32, mul: u32, pass: bool) {
    let (control, analog) = (control(channel), analog(channel));
    analog.modify(|w| w.set_ana_0pa_en_cur_lim_0(true));
    control.modify(|w| w.set_0pa_tieh_0(pass));
    analog.modify(|w| {
        w.set_ana_0pa_dref_0(dref);
        w.set_ana_0pa_mul_0(mul);
    });
    // Software, not the eFuse, chooses the output, which is dref and mul.
    control.modify(|w| {
        w.set_0pa_force_tieh_sel_0(true);
        w.set_0pa_tieh_sel_0(0);
    });
    analog.modify(|w| w.set_ana_0pa_en_vdet_0(true));
    control.modify(|w| w.set_0pa_xpd_0(true));
    analog.modify(|w| w.set_ana_0pa_en_cur_lim_0(false));
    let start = Instant::now();
    while start.elapsed() < STABLE {}
}

fn control(channel: usize) -> Reg<ExtLdoP00pa, RW> {
    unsafe { Reg::new(PMU.ext_ldo_p0_0pa(1).address() + REGISTERS[channel - 1] * 8) }
}

fn analog(channel: usize) -> Reg<ExtLdoP00paAna, RW> {
    unsafe { Reg::new(PMU.ext_ldo_p0_0pa_ana(1).address() + REGISTERS[channel - 1] * 8) }
}

/// Those of the eFuse for 1.8 V on VO1 and VO2, else the closest, as the
/// eFuse corrects it on VO3 and VO4.
fn dref_mul(unit: usize, millivolts: u32) -> (u32, u32) {
    let (sys2, sys3, sys4) = (EFUSE.rd_mac_sys_2().read(), EFUSE.rd_mac_sys_3().read(), EFUSE.rd_mac_sys_4().read());
    let calibrated = sys2.blk_version_major() > 0 || sys2.blk_version_minor() > 0;
    if calibrated && millivolts == 1800 {
        let (dref, mul) = match unit {
            0 => (sys2.ldo_vo1_dref(), sys3.ldo_vo1_mul()),
            1 => (sys2.ldo_vo2_dref(), sys3.ldo_vo2_mul()),
            _ => (0, 0),
        };
        if dref != 0 && mul != 0 {
            return (dref, mul);
        }
    }
    let (k, vos, c) = match (calibrated, unit) {
        (true, 2) => (sys3.ldo_vo3_k(), sys3.ldo_vo3_vos(), sys3.ldo_vo3_c()),
        (true, 3) => ((sys4.ldo_vo4_k_1() << 6) + sys3.ldo_vo4_k(), sys4.ldo_vo4_vos(), sys4.ldo_vo4_c()),
        _ => (0, 0, 0),
    };
    let signed = |value: u32, sign: u32, base: i64| -> i64 {
        let magnitude = i64::from(value & (sign - 1));
        if value & sign != 0 { base - magnitude } else { base + magnitude }
    };
    let k = if k != 0 { signed(k, 0x80, 975) } else { 1000 };
    let vos = if vos != 0 { signed(vos, 0x20, -3) } else { 0 };
    let c = if c != 0 { signed(c, 0x20, 990) } else { 1000 };
    let mut best = (i64::MAX, 0, 0);
    for dref in 0..16 {
        let vref_20 = if dref < 9 { 10 + dref } else { 20 + (dref - 9) * 2 };
        for mul in 0..8 {
            let out = (vref_20 * k + 20 * vos) * (4000 + mul * c);
            let diff = (i64::from(millivolts) * 80_000 - out).abs();
            if diff < best.0 {
                best = (diff, dref as u32, mul as u32);
            }
        }
    }
    (best.1, best.2)
}
