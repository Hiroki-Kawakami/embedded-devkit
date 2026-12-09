/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PI4IOE5V6408, an I/O expander of 8 pins on I2C, whose pins are GPIO pins of
 * the HAL.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::sync::Arc;

use devkit_core::hal::gpio::{InputPin, OutputPin};
use devkit_core::hal::i2c::{Address, Bus, Device};
use devkit_core::hal::{Error, Result};
use devkit_core::sync::Mutex;

/// By the level of the ADDR pin.
pub const ADDRESS_LOW: Address = Address::seven(0x43);
pub const ADDRESS_HIGH: Address = Address::seven(0x44);
pub const MAX_FREQUENCY_HZ: u32 = 400_000;

const PINS: u8 = 8;

const CONTROL: u8 = 0x01;
const DIRECTION: u8 = 0x03;
const OUTPUT: u8 = 0x05;
const HIGH_IMPEDANCE: u8 = 0x07;
const PULL_ENABLE: u8 = 0x0b;
const PULL_UP: u8 = 0x0d;
const INPUT: u8 = 0x0f;
const INTERRUPT_MASK: u8 = 0x11;

const SOFTWARE_RESET: u8 = 1 << 0;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Pull {
    #[default]
    None,
    Up,
    Down,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Input(Pull),
    Output { high: bool },
}

impl Default for Mode {
    fn default() -> Self {
        Self::Input(Pull::None)
    }
}

struct State {
    output: u8,
    taken: u8,
}

/// The chip, whose pins are taken one by one as `Output`s and `Input`s.
pub struct Pi4ioe<B> {
    device: Device<B>,
    modes: [Mode; PINS as usize],
    state: Mutex<State>,
}

impl<B: Bus> Pi4ioe<B> {
    /// Resets the chip and sets up each pin, outputs at their levels before
    /// they drive. Interrupts stay masked.
    pub async fn new(device: Device<B>, modes: [Mode; PINS as usize]) -> Result<Arc<Self>> {
        let mut direction = 0;
        let mut output = 0;
        let mut pull_enable = 0;
        let mut pull_up = 0;
        for (pin, mode) in modes.iter().enumerate() {
            let bit = 1 << pin;
            match *mode {
                Mode::Output { high } => {
                    direction |= bit;
                    if high {
                        output |= bit;
                    }
                }
                Mode::Input(Pull::Up) => {
                    pull_enable |= bit;
                    pull_up |= bit;
                }
                Mode::Input(Pull::Down) => pull_enable |= bit,
                Mode::Input(Pull::None) => {}
            }
        }
        let chip = Self { device, modes, state: Mutex::new(State { output, taken: 0 }) };
        chip.write(CONTROL, SOFTWARE_RESET).await?;
        chip.read(CONTROL).await?;
        for (register, value) in [
            (OUTPUT, output),
            (HIGH_IMPEDANCE, 0),
            (PULL_UP, pull_up),
            (PULL_ENABLE, pull_enable),
            (INTERRUPT_MASK, 0xff),
            (DIRECTION, direction),
        ] {
            chip.write(register, value).await?;
        }
        Ok(Arc::new(chip))
    }

    /// `InvalidArgument` if the pin is not an output, `InUse` if it is taken.
    pub fn output(self: &Arc<Self>, pin: u8) -> Result<Output<B>> {
        if !matches!(self.modes.get(usize::from(pin)), Some(Mode::Output { .. })) {
            return Err(Error::InvalidArgument);
        }
        Ok(Output { pin: self.take(pin)? })
    }

    /// `InvalidArgument` if the pin is not an input, `InUse` if it is taken.
    pub fn input(self: &Arc<Self>, pin: u8) -> Result<Input<B>> {
        if !matches!(self.modes.get(usize::from(pin)), Some(Mode::Input(_))) {
            return Err(Error::InvalidArgument);
        }
        Ok(Input { pin: self.take(pin)? })
    }

    fn take(self: &Arc<Self>, pin: u8) -> Result<Taken<B>> {
        let mut state = self.state.lock();
        if state.taken & 1 << pin != 0 {
            return Err(Error::InUse);
        }
        state.taken |= 1 << pin;
        Ok(Taken { chip: Arc::clone(self), bit: 1 << pin })
    }

    async fn write(&self, register: u8, value: u8) -> Result<()> {
        self.device.write(&[register, value]).await
    }

    async fn read(&self, register: u8) -> Result<u8> {
        let mut value = [0];
        self.device.write_read(&[register], &mut value).await?;
        Ok(value[0])
    }
}

struct Taken<B: Bus> {
    chip: Arc<Pi4ioe<B>>,
    bit: u8,
}

impl<B: Bus> Drop for Taken<B> {
    fn drop(&mut self) {
        self.chip.state.lock().taken &= !self.bit;
    }
}

/// Keeps its level once dropped.
pub struct Output<B: Bus> {
    pin: Taken<B>,
}

impl<B: Bus> OutputPin for Output<B> {
    async fn set(&mut self, high: bool) -> Result<()> {
        let chip = &self.pin.chip;
        let mut state = chip.state.lock_async().await;
        let output = if high { state.output | self.pin.bit } else { state.output & !self.pin.bit };
        if output != state.output {
            chip.write(OUTPUT, output).await?;
            state.output = output;
        }
        Ok(())
    }
}

pub struct Input<B: Bus> {
    pin: Taken<B>,
}

impl<B: Bus> InputPin for Input<B> {
    async fn get(&mut self) -> Result<bool> {
        Ok(self.pin.chip.read(INPUT).await? & self.pin.bit != 0)
    }
}

#[cfg(test)]
mod tests;
