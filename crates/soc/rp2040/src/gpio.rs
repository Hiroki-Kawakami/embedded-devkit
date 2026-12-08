/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ptr::null_mut;

use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::hal::gpio::{InputPin, OutputPin, SyncOutputPin, Trigger, WaitPin};
use devkit_core::hal::{self, Error};
use devkit_core::reg::{R, RW, Reg};
use devkit_core::sync::{OnceLock, Signal};

use crate::AtomicBits;
use crate::cores::core;
use crate::interrupt::{Interrupt, Irq};
use crate::regs::{IO_BANK0, PADS_BANK0, SIO};
use crate::resets;

const PIN_COUNT: usize = 30;
const FUNCTION_NONE: u32 = 31;
/// Of the interrupt registers, each with four bits for a pin: level low, level
/// high, edge low and edge high.
const PINS_PER_REGISTER: usize = 8;
const EDGES: u32 = 0xcccc_cccc;

static CLAIMS: Claims = Claims::new();
static BANK_INTERRUPT: OnceLock<Interrupt> = OnceLock::new();
static WAKE: [Signal<()>; PIN_COUNT] = [const { Signal::new() }; PIN_COUNT];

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pull {
    None,
    Up,
    Down,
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
        resets::release(|w| {
            w.set_io_bank0(true);
            w.set_pads_bank0(true);
        });
        let pin = Self { number, _claim: claim };
        pin.connect(FUNCTION_NONE);
        Ok(pin)
    }

    pub fn number(&self) -> usize {
        self.number
    }

    pub fn set_function(&mut self, function: Function) {
        set_function(self.number, function);
    }

    pub fn set_pull(&mut self, pull: Pull) {
        PADS_BANK0.gpio(self.number).modify(|w| {
            w.set_pue(pull == Pull::Up);
            w.set_pde(pull == Pull::Down);
        });
    }

    /// What the pad reads, whatever drives it.
    pub fn is_high(&self) -> bool {
        SIO.gpio_in().read().0 & self.mask() != 0
    }

    fn mask(&self) -> u32 {
        1 << self.number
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

fn set_function(number: usize, function: Function) {
    PADS_BANK0.gpio(number).modify(|w| {
        w.set_ie(true);
        w.set_od(false);
    });
    IO_BANK0.gpio_ctrl(number).write(|w| w.set_funcsel(function as u32));
}

/// Without a `Pin`, for consoles that run before pins are owned.
pub(crate) fn set_function_unowned(number: usize, function: Function) {
    resets::release(|w| {
        w.set_io_bank0(true);
        w.set_pads_bank0(true);
    });
    set_function(number, function);
}

/// A pin that software drives. It stops driving when dropped.
pub struct Output {
    pin: Pin,
}

impl Output {
    /// `InvalidArgument` if there is no such pin.
    pub fn new(number: usize, high: bool) -> hal::Result<Self> {
        let mut pin = Pin::new(number)?;
        let mask = pin.mask();
        if high {
            SIO.gpio_out_set().write(|w| w.0 = mask);
        } else {
            SIO.gpio_out_clr().write(|w| w.0 = mask);
        }
        pin.set_function(Function::Sio);
        SIO.gpio_oe_set().write(|w| w.0 = mask);
        Ok(Self { pin })
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        SIO.gpio_oe_clr().write(|w| w.0 = self.pin.mask());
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
        let mask = self.pin.mask();
        if high {
            SIO.gpio_out_set().write(|w| w.0 = mask);
        } else {
            SIO.gpio_out_clr().write(|w| w.0 = mask);
        }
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
        SIO.gpio_oe_clr().write(|w| w.0 = pin.mask());
        pin.set_function(Function::Sio);
        Ok(Self { pin })
    }

    pub fn is_high(&self) -> bool {
        self.pin.is_high()
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        let (register, shift) = interrupt_bits(self.pin.number);
        if let Some(interrupt) = BANK_INTERRUPT.get() {
            enables(interrupt.core() as usize, register).clear_bits(|w| *w = 0xf << shift);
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
        let bits = match trigger {
            Trigger::Low if !self.is_high() => return Ok(()),
            Trigger::High if self.is_high() => return Ok(()),
            Trigger::Low => 0b0001,
            Trigger::High => 0b0010,
            Trigger::Falling => 0b0100,
            Trigger::Rising => 0b1000,
            Trigger::AnyEdge => 0b1100,
        };
        let number = self.pin.number;
        let (register, shift) = interrupt_bits(number);
        let bits = bits << shift;
        let Some(interrupt) = BANK_INTERRUPT.get() else { unreachable!() };
        let armed = Armed { enables: enables(interrupt.core() as usize, register), bits };
        WAKE[number].try_take();
        raw_interrupts(register).write_value(bits & EDGES);
        armed.enables.set_bits(|w| *w = bits);
        WAKE[number].wait_async().await;
        Ok(())
    }
}

/// Turns the interrupt of a wait off if the handler did not.
struct Armed {
    enables: Reg<u32, RW>,
    bits: u32,
}

impl Drop for Armed {
    fn drop(&mut self) {
        self.enables.clear_bits(|w| *w = self.bits);
    }
}

fn bank_interrupt() -> Result<&'static Interrupt, InUse> {
    BANK_INTERRUPT.get_or_try_init(|| {
        let interrupt = unsafe { Interrupt::new(Irq::IoBank0, None, handler, null_mut()) }?;
        interrupt.enable();
        Ok(interrupt)
    })
}

/// The register of the pin's interrupt bits, and where they start.
fn interrupt_bits(number: usize) -> (usize, usize) {
    (number / PINS_PER_REGISTER, number % PINS_PER_REGISTER * 4)
}

fn raw_interrupts(register: usize) -> Reg<u32, RW> {
    unsafe { Reg::new(IO_BANK0.intr0().address() + register * 4) }
}

fn enables(core: usize, register: usize) -> Reg<u32, RW> {
    unsafe { Reg::new(IO_BANK0.proc_inte0(core).address() + register * 4) }
}

fn pending(core: usize, register: usize) -> Reg<u32, R> {
    unsafe { Reg::new(IO_BANK0.proc_ints0(core).address() + register * 4) }
}

// Turns off all interrupts of a pin that fired, as a level would fire again
// right away, and leaves the rest to the wait.
unsafe fn handler(_: *mut ()) {
    let core = core();
    for register in 0..PIN_COUNT.div_ceil(PINS_PER_REGISTER) {
        let fired = pending(core, register).read();
        if fired == 0 {
            continue;
        }
        let mut pins = 0;
        for pin in 0..PINS_PER_REGISTER {
            if fired >> (pin * 4) & 0xf != 0 {
                pins |= 0xf << (pin * 4);
            }
        }
        enables(core, register).clear_bits(|w| *w = pins);
        raw_interrupts(register).write_value(fired & EDGES);
        for pin in 0..PINS_PER_REGISTER {
            if fired >> (pin * 4) & 0xf != 0 {
                WAKE[register * PINS_PER_REGISTER + pin].signal(());
            }
        }
    }
}
