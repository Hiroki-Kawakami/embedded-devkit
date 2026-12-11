/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ptr::null_mut;

use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::hal::gpio::{InputPin, OutputPin, SyncOutputPin, Trigger, WaitPin};
use devkit_core::hal::{self, Error};
use devkit_core::sync::{OnceLock, Signal};
pub use driver_espressif::gpio::Pull;
use driver_espressif::gpio::{Gpio, Instance, Interrupt as PinInterrupt};

use crate::interrupt::{Interrupt, Source};

pub const PIN_COUNT: usize = 55;

pub(crate) const GPIO: Gpio = unsafe {
    Gpio::new(Instance { gpio: 0x500e_0000, io_mux: 0x500e_1000, software_output: 256, matrix_function: 1 })
};

static CLAIMS: Claims<{ PIN_COUNT.div_ceil(32) }> = Claims::new();
static BANK_INTERRUPT: OnceLock<Interrupt> = OnceLock::new();
static WAKE: [Signal<()>; PIN_COUNT] = [const { Signal::new() }; PIN_COUNT];

/// A pin, which is connected to the GPIO matrix with nothing driving it until
/// it is used, and again after it is dropped.
pub struct Pin {
    number: usize,
    _claim: Claim,
}

impl Pin {
    /// `InvalidArgument` if there is no such pin.
    pub fn new(number: usize) -> hal::Result<Self> {
        if number >= PIN_COUNT {
            return Err(Error::InvalidArgument);
        }
        let claim = CLAIMS.claim(number)?;
        GPIO.set_output_enable(number, false);
        GPIO.use_matrix(number);
        Ok(Self { number, _claim: claim })
    }

    pub fn number(&self) -> usize {
        self.number
    }

    pub fn set_pull(&mut self, pull: Pull) {
        GPIO.set_pull(self.number, pull);
    }

    /// What the pad reads, whatever drives it.
    pub fn is_high(&self) -> bool {
        GPIO.level(self.number)
    }

    /// Makes peripheral output `signal` drive the pin.
    pub fn connect_output(&mut self, signal: u32) {
        GPIO.connect_output(self.number, signal);
    }

    /// Makes the pin the source of peripheral input `signal`.
    pub fn connect_input(&mut self, signal: usize) {
        GPIO.connect_input(signal, self.number);
    }
}

/// Makes peripheral output `signal` drive pin `number`, starting high, without
/// a `Pin`: for consoles that run before pins are owned.
pub(crate) fn connect_output_unowned(number: usize, signal: u32) -> hal::Result<()> {
    if number >= PIN_COUNT {
        return Err(Error::InvalidArgument);
    }
    GPIO.use_matrix(number);
    GPIO.set_level(number, true);
    GPIO.connect_output(number, signal);
    GPIO.set_output_enable(number, true);
    Ok(())
}

impl Drop for Pin {
    fn drop(&mut self) {
        GPIO.set_output_enable(self.number, false);
        GPIO.use_matrix(self.number);
        GPIO.set_pull(self.number, Pull::None);
    }
}

/// A pin that software drives. It stops driving when dropped.
pub struct Output {
    pin: Pin,
}

impl Output {
    /// `InvalidArgument` if there is no such pin.
    pub fn new(number: usize, high: bool) -> hal::Result<Self> {
        let pin = Pin::new(number)?;
        GPIO.set_level(number, high);
        GPIO.set_output_enable(number, true);
        Ok(Self { pin })
    }

    pub fn set(&mut self, high: bool) {
        GPIO.set_level(self.pin.number, high);
    }
}

impl OutputPin for Output {
    async fn set(&mut self, high: bool) -> hal::Result<()> {
        Output::set(self, high);
        Ok(())
    }
}

impl SyncOutputPin for Output {
    fn set(&self, high: bool) {
        GPIO.set_level(self.pin.number, high);
    }
}

/// A pin that software reads, and waits for. The interrupt of all pins is
/// taken when the first one is made, and kept for good.
pub struct Input {
    pin: Pin,
}

impl Input {
    /// `InvalidArgument` if there is no such pin.
    pub fn new(number: usize, pull: Pull) -> hal::Result<Self> {
        let mut pin = Pin::new(number)?;
        bank_interrupt()?;
        pin.set_pull(pull);
        Ok(Self { pin })
    }

    pub fn set_pull(&mut self, pull: Pull) {
        self.pin.set_pull(pull);
    }

    pub fn is_high(&self) -> bool {
        self.pin.is_high()
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        GPIO.set_interrupt(self.pin.number, None);
    }
}

impl InputPin for Input {
    async fn get(&mut self) -> hal::Result<bool> {
        Ok(self.is_high())
    }
}

impl WaitPin for Input {
    async fn wait(&mut self, trigger: Trigger) -> hal::Result<()> {
        let interrupt = match trigger {
            Trigger::Low if !self.is_high() => return Ok(()),
            Trigger::High if self.is_high() => return Ok(()),
            Trigger::Low => PinInterrupt::Low,
            Trigger::High => PinInterrupt::High,
            Trigger::Falling => PinInterrupt::Falling,
            Trigger::Rising => PinInterrupt::Rising,
            Trigger::AnyEdge => PinInterrupt::AnyEdge,
        };
        let number = self.pin.number;
        let _armed = Armed(number);
        WAKE[number].try_take();
        GPIO.set_interrupt(number, Some(interrupt));
        WAKE[number].wait_async().await;
        Ok(())
    }
}

/// Turns the interrupt of a wait off if the handler did not.
struct Armed(usize);

impl Drop for Armed {
    fn drop(&mut self) {
        GPIO.set_interrupt(self.0, None);
    }
}

fn bank_interrupt() -> Result<&'static Interrupt, InUse> {
    BANK_INTERRUPT.get_or_try_init(|| {
        let interrupt = unsafe { Interrupt::new(Source::GpioIntr0, None, handler, null_mut()) }?;
        interrupt.enable();
        Ok(interrupt)
    })
}

// Turns off the interrupt of a pin that fired, as a level would fire again
// right away, and leaves the rest to the wait.
unsafe fn handler(_: *mut ()) {
    let mut fired = GPIO.pending_interrupts();
    while fired != 0 {
        let pin = fired.trailing_zeros() as usize;
        fired &= fired - 1;
        GPIO.set_interrupt(pin, None);
        if pin < PIN_COUNT {
            WAKE[pin].signal(());
        }
    }
}
