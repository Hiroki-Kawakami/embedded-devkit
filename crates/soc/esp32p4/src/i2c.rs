/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The I2C controller as a bus of the HAL, on any pins through the GPIO matrix,
 * from the crystal.
 */

use alloc::sync::Arc;
use core::ptr;

use devkit::claim::{Claim, Claims};
use devkit::executor;
use devkit::hal::i2c::{self, Bus, Operation, SharedBus};
use devkit::hal::{self, Error};
use devkit::time::Duration;
use driver_espressif::i2c::{Controller, Timing, handler};

use crate::gpio::{GPIO, Pin, Pull};
use crate::interrupt::{Interrupt, Source};
use crate::regs::HP_SYS_CLKRST;

const XTAL_HZ: u32 = 40_000_000;
const SCL_SIGNAL: u32 = 68;
const SDA_SIGNAL: u32 = 69;
const MAX_FREQUENCY_HZ: u32 = 1_000_000;

static CLAIMS: Claims = Claims::new();
static CONTROLLER: Controller = unsafe { Controller::new(0x500c_4000) };

pub struct Config {
    pub sda: usize,
    pub scl: usize,
    /// The internal pull-ups, which are weak: for short buses at low speeds,
    /// without resistors of their own.
    pub pull_up: bool,
    /// How long a transaction may take before it fails with `Timeout`.
    pub timeout: Duration,
}

/// The controller and its pins. It stops when dropped, which must be done in a
/// thread.
///
/// Transactions fail with `Unsupported` for an empty operation, which the
/// controller cannot do, and for frequencies above 1 MHz or too low for the
/// clock.
pub struct I2c {
    _sda: Pin,
    _scl: Pin,
    timeout: Duration,
    /// What the controller is clocked for.
    frequency_hz: Option<u32>,
    _interrupt: Interrupt,
    _claim: Claim,
}

impl I2c {
    /// `InvalidArgument` if there are no such pins.
    pub fn new(config: &Config) -> hal::Result<Arc<SharedBus<Self>>> {
        let claim = CLAIMS.claim(0)?;
        let mut sda = Pin::new(config.sda)?;
        let mut scl = Pin::new(config.scl)?;
        let arg = ptr::from_ref(&CONTROLLER).cast_mut().cast();
        let interrupt = unsafe { Interrupt::new(Source::I2c0, None, handler, arg) }?;

        HP_SYS_CLKRST.soc_clk_ctrl2().modify(|w| w.set_reg_i2c0_apb_clk_en(true));
        HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_i2c0(true));
        HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_i2c0(false));
        CONTROLLER.init();

        let pull = if config.pull_up { Pull::Up } else { Pull::None };
        for (pin, signal) in [(&mut sda, SDA_SIGNAL), (&mut scl, SCL_SIGNAL)] {
            pin.set_pull(pull);
            GPIO.set_level(pin.number(), true);
            GPIO.set_open_drain(pin.number(), true);
            pin.connect_output(signal);
            pin.connect_input(signal as usize);
            GPIO.set_output_enable(pin.number(), true);
        }
        interrupt.enable();
        let timeout = config.timeout;
        let bus = Self { _sda: sda, _scl: scl, timeout, frequency_hz: None, _interrupt: interrupt, _claim: claim };
        Ok(SharedBus::new(bus))
    }

    fn set_frequency(&mut self, frequency_hz: u32) -> hal::Result<()> {
        if self.frequency_hz == Some(frequency_hz) {
            return Ok(());
        }
        if frequency_hz > MAX_FREQUENCY_HZ {
            return Err(Error::Unsupported);
        }
        let timing = Timing::new(XTAL_HZ, frequency_hz).ok_or(Error::Unsupported)?;
        HP_SYS_CLKRST.peri_clk_ctrl10().modify(|w| {
            w.set_reg_i2c0_clk_src_sel(false);
            w.set_reg_i2c0_clk_div_num(timing.clock_divider - 1);
            w.set_reg_i2c0_clk_div_numerator(0);
            w.set_reg_i2c0_clk_div_denominator(0);
            w.set_reg_i2c0_clk_en(true);
        });
        CONTROLLER.set_timing(&timing);
        self.frequency_hz = Some(frequency_hz);
        Ok(())
    }
}

impl Drop for I2c {
    fn drop(&mut self) {
        CONTROLLER.reset();
        HP_SYS_CLKRST.peri_clk_ctrl10().modify(|w| w.set_reg_i2c0_clk_en(false));
        HP_SYS_CLKRST.soc_clk_ctrl2().modify(|w| w.set_reg_i2c0_apb_clk_en(false));
    }
}

impl Bus for I2c {
    async fn transaction(&mut self, config: &i2c::Config, operations: &mut [Operation<'_>]) -> hal::Result<()> {
        self.set_frequency(config.frequency_hz)?;
        let reset = ResetOnDrop;
        let result = executor::timeout(self.timeout, CONTROLLER.transaction(config.address, operations)).await;
        core::mem::forget(reset);
        match result {
            Ok(result) => result,
            Err(_) => {
                CONTROLLER.recover();
                Err(Error::Timeout)
            }
        }
    }
}

/// Stops a transaction whose future is dropped.
struct ResetOnDrop;

impl Drop for ResetOnDrop {
    fn drop(&mut self) {
        CONTROLLER.reset();
    }
}
