/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use crate::regs::{IO_BANK0, PADS_BANK0};
use crate::resets;

/// What a pin is connected to. Which signal of the peripheral depends on the
/// pin (RP2040 datasheet, 2.19.2).
#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Function {
    Spi = 1,
    Uart = 2,
    I2c = 3,
    Pwm = 4,
    Sio = 5,
    Pio0 = 6,
    Pio1 = 7,
    Clock = 8,
    Usb = 9,
}

pub fn set_function(pin: usize, function: Function) {
    resets::release(|w| {
        w.set_io_bank0(true);
        w.set_pads_bank0(true);
    });
    PADS_BANK0.gpio(pin).modify(|w| {
        w.set_ie(true);
        w.set_od(false);
    });
    IO_BANK0.gpio_ctrl(pin).write(|w| w.set_funcsel(function as u32));
}
