/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The GPIO matrix and the IO MUX, of the generation that the SoC chooses with
 * the setting `gpio`, for pins 0 to 63.
 */

#[cfg(espressif_gpio = "v1")]
pub mod v1;
#[cfg(espressif_gpio = "v1")]
use v1 as generation;
#[cfg(espressif_gpio = "v2")]
pub mod v2;
#[cfg(espressif_gpio = "v2")]
use v2 as generation;

use generation::{io_mux, regs};

/// Where the SoC has them, and what differs between SoCs.
#[derive(Clone, Copy)]
pub struct Instance {
    pub gpio: usize,
    pub io_mux: usize,
    /// The output signal through which software drives a pin.
    pub software_output: u32,
    /// The IO MUX function that connects a pin to the GPIO matrix.
    pub matrix_function: u32,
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
    Rising = 1,
    Falling = 2,
    AnyEdge = 3,
    Low = 4,
    High = 5,
}

/// The interrupt enable bit of the CPU.
const CPU_INTERRUPT: u32 = 1;
/// Pins 32 and above are in the second bank of the registers that have a bit
/// for each pin.
const BANK: usize = 32;

#[derive(Clone, Copy)]
pub struct Gpio {
    gpio: regs::Gpio,
    io_mux: io_mux::IoMux,
    software_output: u32,
    matrix_function: u32,
}

impl Gpio {
    /// # Safety
    /// `instance` must describe the GPIO of the SoC.
    pub const unsafe fn new(instance: Instance) -> Self {
        unsafe {
            Self {
                gpio: regs::Gpio::new(instance.gpio),
                io_mux: io_mux::IoMux::new(instance.io_mux),
                software_output: instance.software_output,
                matrix_function: instance.matrix_function,
            }
        }
    }

    /// Connects the pin to the GPIO matrix, with its input buffer on, and
    /// makes software drive it if it drives it at all.
    pub fn use_matrix(&self, pin: usize) {
        self.io_mux.gpio(pin).modify(|w| {
            w.set_mcu_sel(self.matrix_function);
            w.set_fun_ie(true);
        });
        self.gpio.func_out_sel_cfg(pin).write(|w| w.set_func_out_sel(self.software_output));
    }

    /// Connects the pin directly to the signal `function` of the IO MUX.
    pub fn use_io_mux(&self, pin: usize, function: u32, input: bool) {
        self.io_mux.gpio(pin).modify(|w| {
            w.set_mcu_sel(function);
            w.set_fun_ie(input);
        });
    }

    /// Makes the peripheral output `signal` drive the pin through the matrix,
    /// and enable its driver.
    pub fn connect_output(&self, pin: usize, signal: u32) {
        self.gpio.func_out_sel_cfg(pin).write(|w| w.set_func_out_sel(signal));
    }

    /// Makes the pin the source of the peripheral input `signal`, through the
    /// matrix.
    pub fn connect_input(&self, signal: usize, pin: usize) {
        self.gpio.func_in_sel_cfg(signal).write(|w| {
            w.set_func_in_sel(pin as u32);
            w.set_sig_in_sel(true);
        });
    }

    pub fn set_pull(&self, pin: usize, pull: Pull) {
        self.io_mux.gpio(pin).modify(|w| {
            w.set_fun_pu(pull == Pull::Up);
            w.set_fun_pd(pull == Pull::Down);
        });
    }

    /// From 0, the weakest, to 3.
    pub fn set_drive_strength(&self, pin: usize, strength: u32) {
        self.io_mux.gpio(pin).modify(|w| w.set_fun_drv(strength.min(3)));
    }

    /// Drives the pin only low, as I2C needs.
    pub fn set_open_drain(&self, pin: usize, open_drain: bool) {
        self.gpio.pin(pin).modify(|w| w.set_pin_pad_driver(open_drain));
    }

    pub fn set_output_enable(&self, pin: usize, enable: bool) {
        let bit = 1 << (pin % BANK);
        match (pin < BANK, enable) {
            (true, true) => self.gpio.enable_w1ts().write(|w| w.0 = bit),
            (true, false) => self.gpio.enable_w1tc().write(|w| w.0 = bit),
            (false, true) => self.gpio.enable1_w1ts().write(|w| w.0 = bit),
            (false, false) => self.gpio.enable1_w1tc().write(|w| w.0 = bit),
        }
    }

    pub fn set_level(&self, pin: usize, high: bool) {
        let bit = 1 << (pin % BANK);
        match (pin < BANK, high) {
            (true, true) => self.gpio.out_w1ts().write(|w| w.0 = bit),
            (true, false) => self.gpio.out_w1tc().write(|w| w.0 = bit),
            (false, true) => self.gpio.out1_w1ts().write(|w| w.0 = bit),
            (false, false) => self.gpio.out1_w1tc().write(|w| w.0 = bit),
        }
    }

    /// What the pad reads, whatever drives it.
    pub fn level(&self, pin: usize) -> bool {
        let bits = if pin < BANK { self.gpio.r#in().read().0 } else { self.gpio.in1().read().0 };
        bits & 1 << (pin % BANK) != 0
    }

    /// Makes the pin interrupt on `interrupt`, or not at all, and clears what
    /// it had pending.
    pub fn set_interrupt(&self, pin: usize, interrupt: Option<Interrupt>) {
        self.gpio.pin(pin).modify(|w| {
            w.set_pin_int_type(interrupt.map_or(0, |i| i as u32));
            w.set_pin_int_ena(if interrupt.is_some() { CPU_INTERRUPT } else { 0 });
        });
        self.clear_interrupts(1 << pin);
    }

    /// The pins with an interrupt pending, as bits.
    pub fn pending_interrupts(&self) -> u64 {
        (self.gpio.status1().read().0 as u64) << BANK | self.gpio.status().read().0 as u64
    }

    pub fn clear_interrupts(&self, pins: u64) {
        if pins as u32 != 0 {
            self.gpio.status_w1tc().write(|w| w.0 = pins as u32);
        }
        if (pins >> BANK) as u32 != 0 {
            self.gpio.status1_w1tc().write(|w| w.0 = (pins >> BANK) as u32);
        }
    }
}
