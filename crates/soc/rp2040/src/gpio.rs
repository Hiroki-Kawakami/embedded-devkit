/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use devkit_core::claim::{Claim, Claims, InUse};

use crate::regs::{IO_BANK0, PADS_BANK0};
use crate::resets;

const PIN_COUNT: usize = 30;
const FUNCTION_NONE: u32 = 31;

static CLAIMS: Claims = Claims::new();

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

/// A pin, which is connected to nothing until `set_function` and after it is
/// dropped.
pub struct Pin {
    number: usize,
    _claim: Claim,
}

impl Pin {
    /// Panics if there is no such pin.
    pub fn new(number: usize) -> Result<Self, InUse> {
        assert!(number < PIN_COUNT, "no such pin");
        let claim = CLAIMS.claim(number)?;
        resets::release(|w| {
            w.set_io_bank0(true);
            w.set_pads_bank0(true);
        });
        let pin = Self { number, _claim: claim };
        pin.connect(FUNCTION_NONE);
        Ok(pin)
    }

    pub fn set_function(&mut self, function: Function) {
        PADS_BANK0.gpio(self.number).modify(|w| {
            w.set_ie(true);
            w.set_od(false);
        });
        self.connect(function as u32);
    }

    fn connect(&self, function: u32) {
        IO_BANK0.gpio_ctrl(self.number).write(|w| w.set_funcsel(function));
    }
}

impl Drop for Pin {
    fn drop(&mut self) {
        self.connect(FUNCTION_NONE);
    }
}
