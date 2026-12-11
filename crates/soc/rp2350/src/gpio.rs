/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ptr::null_mut;

use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::hal::gpio::{InputPin, OutputPin, SyncOutputPin, Trigger, WaitPin};
use devkit_core::hal::{self, Error};
use devkit_core::sync::{OnceLock, Signal};
pub use driver_raspberrypi::gpio::Pull;
use driver_raspberrypi::gpio::{Gpio, Instance, Interrupt as PinInterrupt};

use crate::cores::core;
use crate::interrupt::{Interrupt, Irq};
use crate::resets;

#[cfg(devkit_package = "qfn60")]
const PIN_COUNT: usize = 30;
#[cfg(devkit_package = "qfn80")]
const PIN_COUNT: usize = 48;

pub(crate) const GPIO: Gpio =
    unsafe { Gpio::new(Instance { io_bank: 0x4002_8000, pads: 0x4003_8000, sio: 0xd000_0000 }) };

static CLAIMS: Claims<{ PIN_COUNT.div_ceil(32) }> = Claims::new();
static BANK_INTERRUPT: OnceLock<Interrupt> = OnceLock::new();
static WAKE: [Signal<()>; PIN_COUNT] = [const { Signal::new() }; PIN_COUNT];

/// What a pin is connected to. Which signal of the peripheral depends on the
/// pin (RP2350 datasheet, chapter 9).
#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Function {
    Hstx = 0,
    Spi = 1,
    Uart = 2,
    I2c = 3,
    Pwm = 4,
    Sio = 5,
    Pio0 = 6,
    Pio1 = 7,
    Pio2 = 8,
    /// QMI's second chip select, clock inputs and outputs, or trace.
    Clock = 9,
    Usb = 10,
    /// The TX and RX of a UART on the pins of its CTS and RTS.
    UartAux = 11,
}

/// A pin, which is connected to nothing until `set_function` and after it is
/// dropped.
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
        release_banks();
        GPIO.disconnect(number);
        Ok(Self { number, _claim: claim })
    }

    pub fn number(&self) -> usize {
        self.number
    }

    pub fn set_function(&mut self, function: Function) {
        GPIO.connect(self.number, function as u32);
    }

    pub fn set_pull(&mut self, pull: Pull) {
        GPIO.set_pull(self.number, pull);
    }

    /// What the pad reads, whatever drives it.
    pub fn is_high(&self) -> bool {
        GPIO.level(self.number)
    }

    /// Only while it is connected to `Function::Sio`.
    pub(crate) fn set_level(&self, high: bool) {
        GPIO.set_level(self.number, high);
    }

    /// Only while it is connected to `Function::Sio`.
    pub(crate) fn set_output_enable(&self, enable: bool) {
        GPIO.set_output_enable(self.number, enable);
    }
}

impl Drop for Pin {
    fn drop(&mut self) {
        GPIO.disconnect(self.number);
    }
}

fn release_banks() {
    resets::release(|w| {
        w.set_io_bank0(true);
        w.set_pads_bank0(true);
    });
}

/// Without a `Pin`, for consoles that run before pins are owned.
pub(crate) fn set_function_unowned(number: usize, function: Function) {
    release_banks();
    GPIO.connect(number, function as u32);
}

/// A pin that software drives. It stops driving when dropped.
pub struct Output {
    pin: Pin,
}

impl Output {
    /// `InvalidArgument` if there is no such pin.
    pub fn new(number: usize, high: bool) -> hal::Result<Self> {
        let mut pin = Pin::new(number)?;
        pin.set_level(high);
        pin.set_function(Function::Sio);
        pin.set_output_enable(true);
        Ok(Self { pin })
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        self.pin.set_output_enable(false);
    }
}

impl OutputPin for Output {
    async fn set(&mut self, high: bool) -> hal::Result<()> {
        SyncOutputPin::set(self, high);
        Ok(())
    }
}

impl SyncOutputPin for Output {
    fn set(&self, high: bool) {
        self.pin.set_level(high);
    }
}

/// A pin that software reads, and waits for. The interrupt of all pins,
/// `IoBank0`, is taken when the first one is made, on the calling core, and
/// kept for good.
pub struct Input {
    pin: Pin,
}

impl Input {
    /// `InvalidArgument` if there is no such pin.
    pub fn new(number: usize, pull: Pull) -> hal::Result<Self> {
        let mut pin = Pin::new(number)?;
        bank_interrupt()?;
        pin.set_pull(pull);
        pin.set_output_enable(false);
        pin.set_function(Function::Sio);
        Ok(Self { pin })
    }

    pub fn is_high(&self) -> bool {
        self.pin.is_high()
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        if let Some(interrupt) = BANK_INTERRUPT.get() {
            GPIO.stop_listening(interrupt.core() as usize, self.pin.number);
        }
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
        let Some(bank) = BANK_INTERRUPT.get() else { unreachable!() };
        let armed = Armed { core: bank.core() as usize, pin: number };
        WAKE[number].try_take();
        GPIO.listen(armed.core, number, interrupt);
        WAKE[number].wait_async().await;
        Ok(())
    }
}

/// Turns the interrupt of a wait off if the handler did not.
struct Armed {
    core: usize,
    pin: usize,
}

impl Drop for Armed {
    fn drop(&mut self) {
        GPIO.stop_listening(self.core, self.pin);
    }
}

fn bank_interrupt() -> Result<&'static Interrupt, InUse> {
    BANK_INTERRUPT.get_or_try_init(|| {
        let interrupt = unsafe { Interrupt::new(Irq::IoBank0, None, handler, null_mut()) }?;
        interrupt.enable();
        Ok(interrupt)
    })
}

unsafe fn handler(_: *mut ()) {
    GPIO.take_fired(core(), |pin| WAKE[pin].signal(()));
}
