/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The first LEDC, of up to 6 channels, which take the steps of their fades
 * through registers of their own.
 */

#[rustfmt::skip]
pub mod regs;

use devkit_core::time::{Duration, Instant};

pub const CHANNELS: usize = 6;
const STEP_SETTLE: Duration = Duration::from_micros(5);

// ESP-IDF writes the address before and after the data, with a pause each
// time.
pub(super) fn write_step(base: usize, channel: usize, index: u32, step: u32) {
    let ledc = unsafe { regs::Ledc::new(base) };
    let settle = || {
        let start = Instant::now();
        while start.elapsed() < STEP_SETTLE {}
    };
    ledc.ch_gamma_wr_addr(channel).write(|w| w.set_ch_gamma_wr_addr(index));
    settle();
    ledc.ch_gamma_wr(channel).write_value(regs::ChGammaWr(step));
    ledc.ch_gamma_wr_addr(channel).write(|w| w.set_ch_gamma_wr_addr(index));
    settle();
}

pub(super) fn set_steps(base: usize, channel: usize, count: u32) {
    let ledc = unsafe { regs::Ledc::new(base) };
    ledc.ch_gamma_conf(channel).modify(|w| w.set_ch_gamma_entry_num(count));
}
