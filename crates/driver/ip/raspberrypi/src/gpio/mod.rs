/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The user GPIO bank (IO_BANK0, its pads, and its pins in SIO), of the
 * generation that the SoC chooses with the setting `gpio`.
 */

mod regs;
mod share;
#[cfg(raspberrypi_gpio = "v0")]
pub mod v0;
#[cfg(raspberrypi_gpio = "v0")]
use v0 as generation;
#[cfg(raspberrypi_gpio = "v1")]
pub mod v1;
#[cfg(raspberrypi_gpio = "v1")]
use v1 as generation;

use devkit::reg::{RW, Reg};

use crate::AliasBits;
pub use generation::MAX_PINS;
use generation::regs::{IoBank, Pads, Sio};
pub use share::Shares;

/// Where the SoC has them.
#[derive(Clone, Copy)]
pub struct Instance {
    pub io_bank: usize,
    pub pads: usize,
    pub sio: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pull {
    None,
    Up,
    Down,
}

/// What makes a pin interrupt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Interrupt {
    Low = 0b0001,
    High = 0b0010,
    Falling = 0b0100,
    Rising = 0b1000,
    AnyEdge = 0b1100,
}

const FUNCTION_NONE: u32 = 31;
const PINS_PER_REGISTER: usize = 8;
const EDGES: u32 = 0xcccc_cccc;
const BANK: usize = 32;

#[derive(Clone, Copy)]
pub struct Gpio {
    io_bank: IoBank,
    pads: Pads,
    sio: Sio,
}

impl Gpio {
    /// # Safety
    /// `instance` must describe the GPIO bank of the SoC.
    pub const unsafe fn new(instance: Instance) -> Self {
        unsafe {
            Self {
                io_bank: IoBank::new(instance.io_bank),
                pads: Pads::new(instance.pads),
                sio: Sio::new(instance.sio),
            }
        }
    }

    /// Connects the pin to `function`, with its input buffer and its output
    /// driver on.
    pub fn connect(self, pin: usize, function: u32) {
        self.pads.gpio(pin).modify(|w| {
            w.set_ie(true);
            w.set_od(false);
        });
        self.io_bank.gpio_ctrl(pin).write(|w| w.set_funcsel(function));
        // Pads keep their state until this is cleared.
        #[cfg(raspberrypi_gpio = "v1")]
        self.pads.gpio(pin).clear_bits(|w| w.set_iso(true));
    }

    pub fn disconnect(self, pin: usize) {
        self.io_bank.gpio_ctrl(pin).write(|w| w.set_funcsel(FUNCTION_NONE));
    }

    /// Turns the pad's input on, for peripherals that read the pin whatever it
    /// is connected to.
    pub fn enable_input(self, pin: usize) {
        self.pads.gpio(pin).modify(|w| w.set_ie(true));
        #[cfg(raspberrypi_gpio = "v1")]
        self.pads.gpio(pin).clear_bits(|w| w.set_iso(true));
    }

    pub fn disable_input(self, pin: usize) {
        self.pads.gpio(pin).modify(|w| w.set_ie(false));
    }

    pub fn set_pull(self, pin: usize, pull: Pull) {
        self.pads.gpio(pin).modify(|w| {
            w.set_pue(pull == Pull::Up);
            w.set_pde(pull == Pull::Down);
        });
    }

    /// What the pad reads, whatever drives it.
    pub fn level(self, pin: usize) -> bool {
        self.sio.gpio_in(pin / BANK).read() & 1 << (pin % BANK) != 0
    }

    /// Only while the pin is connected to SIO.
    pub fn set_level(self, pin: usize, high: bool) {
        let register = if high { self.sio.gpio_out_set(pin / BANK) } else { self.sio.gpio_out_clr(pin / BANK) };
        register.write_value(1 << (pin % BANK));
    }

    /// Only while the pin is connected to SIO.
    pub fn set_output_enable(self, pin: usize, enable: bool) {
        let register = if enable { self.sio.gpio_oe_set(pin / BANK) } else { self.sio.gpio_oe_clr(pin / BANK) };
        register.write_value(1 << (pin % BANK));
    }

    /// Makes the pin interrupt `core` on `interrupt`, after clearing an edge
    /// that it had latched.
    pub fn listen(self, core: usize, pin: usize, interrupt: Interrupt) {
        let (register, shift) = interrupt_bits(pin);
        let bits = (interrupt as u32) << shift;
        self.io_bank.intr(register).write(|w| w.0 = bits & EDGES);
        self.enables(core, register).set_bits(|w| w.0 = bits);
    }

    pub fn stop_listening(self, core: usize, pin: usize) {
        let (register, shift) = interrupt_bits(pin);
        self.enables(core, register).clear_bits(|w| w.0 = 0xf << shift);
    }

    /// Stops the pins that interrupted `core` from listening, as a level
    /// would fire again right away, and calls `f` with each.
    pub fn take_fired(self, core: usize, mut f: impl FnMut(usize)) {
        for register in 0..MAX_PINS.div_ceil(PINS_PER_REGISTER) {
            let fired = self.pending(core, register);
            if fired == 0 {
                continue;
            }
            let mut pins = 0;
            for pin in 0..PINS_PER_REGISTER {
                if fired >> (pin * 4) & 0xf != 0 {
                    pins |= 0xf << (pin * 4);
                }
            }
            self.enables(core, register).clear_bits(|w| w.0 = pins);
            self.io_bank.intr(register).write(|w| w.0 = fired & EDGES);
            for pin in 0..PINS_PER_REGISTER {
                if fired >> (pin * 4) & 0xf != 0 {
                    f(register * PINS_PER_REGISTER + pin);
                }
            }
        }
    }

    fn enables(self, core: usize, register: usize) -> Reg<regs::Bits, RW> {
        if core == 0 { self.io_bank.proc0_inte(register) } else { self.io_bank.proc1_inte(register) }
    }

    fn pending(self, core: usize, register: usize) -> u32 {
        if core == 0 { self.io_bank.proc0_ints(register) } else { self.io_bank.proc1_ints(register) }.read().0
    }
}

fn interrupt_bits(pin: usize) -> (usize, usize) {
    (pin / PINS_PER_REGISTER, pin % PINS_PER_REGISTER * 4)
}
