/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The LED PWM controller (LEDC): the timers and channels of its low-speed
 * group, of the generation that the SoC chooses with the setting `ledc`.
 */

#[cfg(espressif_ledc = "v1")]
pub mod v1;
#[cfg(espressif_ledc = "v1")]
use v1 as generation;
#[cfg(espressif_ledc = "v2")]
pub mod v2;
#[cfg(espressif_ledc = "v2")]
use v2 as generation;

use devkit::hal::{Error, Result};
use devkit::sync::Spinlock;
pub use generation::CHANNELS;
use generation::{regs, set_steps, write_step};

pub const TIMERS: usize = 4;
pub const MAX_BITS: u32 = 20;
const DUTY_FRACTION: u32 = 4;
const DIVIDER_FRACTION: u32 = 8;
const DIVIDER_MAX: u64 = (1 << 18) - 1;
const STEPS: u32 = 16;
/// A fade of one step, which holds the duty.
const STEADY: u32 = 1 | 1 << 1 | 1 << 21;

#[derive(Clone, Copy)]
struct Timer {
    frequency_hz: u32,
    bits: u32,
    users: u32,
}

/// The controller. The SoC clocks it, owns its channels and routes their
/// outputs to pins.
pub struct Ledc {
    base: usize,
    timers: Spinlock<[Timer; TIMERS]>,
}

impl Ledc {
    /// # Safety
    /// `base` is where the registers are.
    pub const unsafe fn new(base: usize) -> Self {
        Self { base, timers: Spinlock::new([Timer { frequency_hz: 0, bits: 0, users: 0 }; TIMERS]) }
    }

    fn regs(&self) -> regs::Ledc {
        unsafe { regs::Ledc::new(self.base) }
    }

    /// A timer of `frequency_hz` and a duty of `bits` bits, from a clock of
    /// `source_hz`: one that runs so already, or a free one. `Unsupported` if
    /// the clock cannot be divided so, `InUse` if all run otherwise.
    pub fn take_timer(&self, source_hz: u32, frequency_hz: u32, bits: u32) -> Result<usize> {
        if bits == 0 || bits > MAX_BITS || frequency_hz == 0 {
            return Err(Error::Unsupported);
        }
        let divider = (u64::from(source_hz) << DIVIDER_FRACTION) / (u64::from(frequency_hz) << bits);
        if !(1 << DIVIDER_FRACTION..=DIVIDER_MAX).contains(&divider) {
            return Err(Error::Unsupported);
        }
        self.timers.with(|timers| {
            let same = |t: &Timer| t.users > 0 && t.frequency_hz == frequency_hz && t.bits == bits;
            if let Some(timer) = timers.iter().position(same) {
                timers[timer].users += 1;
                return Ok(timer);
            }
            let timer = timers.iter().position(|t| t.users == 0).ok_or(Error::InUse)?;
            timers[timer] = Timer { frequency_hz, bits, users: 1 };
            let conf = self.regs().timer_conf(timer);
            conf.write(|w| {
                w.set_timer_duty_res(bits);
                w.set_clk_div_timer(divider as u32);
            });
            conf.modify(|w| w.set_timer_para_up(true));
            conf.modify(|w| w.set_timer_rst(true));
            conf.modify(|w| w.set_timer_rst(false));
            Ok(timer)
        })
    }

    /// Of a channel that `take_timer` gave it, which no longer uses it.
    pub fn release_timer(&self, timer: usize) {
        self.timers.with(|timers| {
            timers[timer].users -= 1;
            if timers[timer].users == 0 {
                self.regs().timer_conf(timer).modify(|w| w.set_timer_pause(true));
            }
        });
    }

    /// Drives the output of `channel` from `timer`, at `duty` out of
    /// `1 << bits`.
    pub fn start(&self, channel: usize, timer: usize, duty: u32) {
        let ledc = self.regs();
        ledc.ch_hpoint(channel).write(|w| w.set_hpoint_ch(0));
        ledc.ch_conf0(channel).write(|w| {
            w.set_timer_sel_ch(timer as u32);
            w.set_idle_lv_ch(false);
        });
        for index in 1..STEPS {
            write_step(self.base, channel, index, 0);
        }
        self.set_duty(channel, duty);
    }

    /// From the next period on.
    pub fn set_duty(&self, channel: usize, duty: u32) {
        let ledc = self.regs();
        ledc.ch_duty(channel).write(|w| w.set_duty_ch(duty << DUTY_FRACTION));
        write_step(self.base, channel, 0, STEADY);
        set_steps(self.base, channel, 1);
        ledc.ch_conf1(channel).write(|w| w.set_duty_start_ch(true));
        ledc.ch_conf0(channel).modify(|w| {
            w.set_sig_out_en_ch(true);
            w.set_para_up_ch(true);
        });
    }

    /// Holds the output low.
    pub fn stop(&self, channel: usize) {
        self.regs().ch_conf0(channel).modify(|w| {
            w.set_idle_lv_ch(false);
            w.set_sig_out_en_ch(false);
            w.set_para_up_ch(true);
        });
    }
}
