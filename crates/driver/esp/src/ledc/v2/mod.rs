/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The second LEDC, of up to 8 channels, which keeps the steps of their fades
 * in a RAM after its registers.
 */

#[rustfmt::skip]
pub mod regs;

use devkit_core::reg::{RW, Reg};

pub const CHANNELS: usize = 8;
const STEP_RAM: usize = 0x400;
const STEPS_PER_CHANNEL: usize = 16;

pub(super) fn write_step(base: usize, channel: usize, index: u32, step: u32) {
    let address = base + STEP_RAM + (channel * STEPS_PER_CHANNEL + index as usize) * 4;
    unsafe { Reg::<u32, RW>::new(address) }.write_value(step);
}

pub(super) fn set_steps(base: usize, channel: usize, count: u32) {
    let ledc = unsafe { regs::Ledc::new(base) };
    ledc.ch_gamma_conf(channel).modify(|w| w.set_ch_gamma_entry_num(count));
}
