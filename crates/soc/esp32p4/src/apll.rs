/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * APLL, the PLL for the clocks of audio.
 */

use core::ops::RangeInclusive;

use devkit::claim::{Claim, Claims};
use devkit::hal::{self, Error};
use devkit::sync::critical;
use devkit::time::{Duration, Instant};

use crate::regi2c::{self, APLL};
use crate::regs::{LP_AON_CLKRST, PMU};

const IR_CAL_DELAY: u8 = 0;
const OR_CAL_END: u8 = 3;
const OR_OUTPUT_DIV: u8 = 4;
const SDM_STOP: u8 = 5;
const DSDM2: u8 = 7;
const DSDM1: u8 = 8;
const DSDM0: u8 = 9;

const CAL_END: u8 = 1 << 7;
const OUTPUT_DIV_MASK: u8 = 0x1f;
const DSDM2_MASK: u8 = 0x3f;

const XTAL_HZ: u64 = 40_000_000;
/// From the oscillator to the output, with an output divider of 0.
const DIVIDER: u64 = 4;
const OSCILLATOR_HZ: RangeInclusive<u64> = 350_000_000..=500_000_000;
pub(crate) const MAX_HZ: u32 = 125_000_000;
const CALIBRATION_TIMEOUT: Duration = Duration::from_millis(10);

static CLAIMS: Claims = Claims::new();

/// Runs until it is dropped.
pub(crate) struct Apll {
    _claim: Claim,
}

impl Apll {
    /// At `hz`, from 87.5 MHz to `MAX_HZ`.
    pub(crate) fn start(hz: u32) -> hal::Result<Self> {
        let oscillator = u64::from(hz) * DIVIDER;
        if !OSCILLATOR_HZ.contains(&oscillator) {
            return Err(Error::Unsupported);
        }
        let apll = Self { _claim: CLAIMS.claim(0)? };
        critical(|| {
            LP_AON_CLKRST.hp_clk_ctrl().modify(|w| w.set_hp_audio_pll_clk_en(true));
            PMU.imm_hp_ck_power().modify(|w| {
                w.set_tie_high_xpd_apll(true);
                w.set_tie_high_xpd_apll_i2c(true);
            });
            PMU.imm_hp_ck_power().modify(|w| w.set_tie_high_global_apll_icg(true));
        });
        // The oscillator runs at the crystal's rate times 4 + factor / 65536.
        let factor = (((oscillator - 4 * XTAL_HZ) << 16) + XTAL_HZ / 2) / XTAL_HZ;
        let [.., high, middle, low] = factor.to_be_bytes();
        let calibrated = regi2c::with(|| {
            let kept = regi2c::read(&APLL, DSDM2) & !DSDM2_MASK;
            regi2c::write(&APLL, DSDM2, kept | high);
            regi2c::write(&APLL, DSDM0, low);
            regi2c::write(&APLL, DSDM1, middle);
            regi2c::write(&APLL, SDM_STOP, 0x09);
            regi2c::write(&APLL, SDM_STOP, 0x49);
            let kept = regi2c::read(&APLL, OR_OUTPUT_DIV) & !OUTPUT_DIV_MASK;
            regi2c::write(&APLL, OR_OUTPUT_DIV, kept);
            for delay in [0x0f, 0x3f, 0x1f] {
                regi2c::write(&APLL, IR_CAL_DELAY, delay);
            }
            let start = Instant::now();
            while regi2c::read(&APLL, OR_CAL_END) & CAL_END == 0 {
                if start.elapsed() > CALIBRATION_TIMEOUT {
                    return false;
                }
            }
            true
        });
        if calibrated { Ok(apll) } else { Err(Error::Timeout) }
    }
}

impl Drop for Apll {
    fn drop(&mut self) {
        critical(|| {
            LP_AON_CLKRST.hp_clk_ctrl().modify(|w| w.set_hp_audio_pll_clk_en(false));
            PMU.imm_hp_ck_power().modify(|w| w.set_tie_low_global_apll_icg(true));
            PMU.imm_hp_ck_power().modify(|w| {
                w.set_tie_low_xpd_apll(true);
                w.set_tie_low_xpd_apll_i2c(true);
            });
        });
    }
}
