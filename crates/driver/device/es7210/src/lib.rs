/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ES7210, an ADC for four microphones with I2S for the sound and I2C for the
 * control, as a slave of the clocks.
 */

#![cfg_attr(not(test), no_std)]

use core::time::Duration;

use devkit::device::audio::{Channels, Format, FormatRange, Gain, Inputs, Samples};
use devkit::device::{Error, Result};
use devkit::executor::sleep;
use devkit::hal;
use devkit::hal::i2c::{Address, Bus, Device};
use driver_i2s_audio::InputCodec;

/// By the levels of the AD0 and AD1 pins.
pub const ADDRESSES: [Address; 4] =
    [Address::seven(0x40), Address::seven(0x41), Address::seven(0x42), Address::seven(0x43)];
pub const MAX_FREQUENCY_HZ: u32 = 100_000;

/// The inputs, by the names of their pins.
pub const MIC1: u8 = 0;
pub const MIC2: u8 = 1;
pub const MIC3: u8 = 2;
pub const MIC4: u8 = 3;

const RESET: u8 = 0x00;
const CLOCK_OFF: u8 = 0x01;
const MAIN_CLOCK: u8 = 0x02;
const POWER_DOWN: u8 = 0x06;
const OVERSAMPLING: u8 = 0x07;
const MODE: u8 = 0x08;
const START_TIME: u8 = 0x09;
const POWER_UP_TIME: u8 = 0x0a;
const INTERFACE1: u8 = 0x11;
const INTERFACE2: u8 = 0x12;
const HIGH_PASS: [(u8, u8); 4] = [(0x23, 0x2a), (0x22, 0x0a), (0x20, 0x0a), (0x21, 0x2a)];
const ANALOG: u8 = 0x40;
const BIAS12: u8 = 0x41;
const BIAS34: u8 = 0x42;
/// Those of the inputs follow each other, here and from `INPUT_POWER` on.
const GAIN: u8 = 0x43;
const INPUT_POWER: u8 = 0x47;
const POWER12: u8 = 0x4b;
const POWER34: u8 = 0x4c;

const RESET_ALL: u8 = 0xff;
const RESET_STATE: u8 = 0x71;
const RUN: u8 = 0x41;
const CLOCKS_OFF: u8 = 0x7f;
const CLOCKS_OF_INPUTS: u8 = 0x3f;
const CLOCKS_12: u8 = 0x0b;
const CLOCKS_34: u8 = 0x15;
const MASTER: u8 = 1 << 0;
/// MCLK is 256 times the rate.
const MCLK_256: u8 = 0xc1;
const OVERSAMPLING_32: u8 = 0x20;
const START_CYCLES: u8 = 0x30;
/// 16 bits in the format of Philips.
const PHILIPS_16: u8 = 0x60;
const TDM: u8 = 0x02;
const ANALOG_ON: u8 = 0x43;
const ANALOG_OFF: u8 = 0xc0;
const BIAS_2_87_V: u8 = 0x70;
const SELECTED: u8 = 0x10;
const INPUT_ON: u8 = 0x08;
const OFF: u8 = 0xff;
const ON: u8 = 0x00;
const DOWN: u8 = 0x07;

/// The bias of the microphones comes up with a thump, after 0.14 s of silence.
const SETTLE_TIME: Duration = Duration::from_millis(170);

const RANGE: Gain = Gain { min_db: 0.0, max_db: 36.0, step_db: 3.0, fades: false };
/// The codes are 3 dB apart up to 33 dB, with one for 34.5 dB before this one.
const CODE_36_DB: u8 = 13;

/// Its registers are set up in `new`. It is off while the device is not open.
pub struct Es7210<B> {
    device: Device<B>,
}

impl<B: Bus> Es7210<B> {
    pub async fn new(device: Device<B>) -> hal::Result<Self> {
        let chip = Self { device };
        chip.write_all(&[(RESET, RESET_ALL), (RESET, RUN), (CLOCK_OFF, CLOCKS_OF_INPUTS)]).await?;
        chip.write_all(&[(START_TIME, START_CYCLES), (POWER_UP_TIME, START_CYCLES)]).await?;
        chip.write_all(&HIGH_PASS).await?;
        let mode = chip.read(MODE).await?;
        chip.write_all(&[
            (MODE, mode & !MASTER),
            (BIAS12, BIAS_2_87_V),
            (BIAS34, BIAS_2_87_V),
            (OVERSAMPLING, OVERSAMPLING_32),
            (MAIN_CLOCK, MCLK_256),
            (INTERFACE1, PHILIPS_16),
            (INTERFACE2, TDM),
        ])
        .await?;
        chip.turn_off().await?;
        Ok(chip)
    }

    async fn turn_off(&self) -> hal::Result<()> {
        for input in MIC1..=MIC4 {
            self.write(INPUT_POWER + input, OFF).await?;
        }
        self.write_all(&[
            (POWER12, OFF),
            (POWER34, OFF),
            (ANALOG, ANALOG_OFF),
            (CLOCK_OFF, CLOCKS_OFF),
            (POWER_DOWN, DOWN),
        ])
        .await
    }

    async fn write_all(&self, writes: &[(u8, u8)]) -> hal::Result<()> {
        for &(register, value) in writes {
            self.write(register, value).await?;
        }
        Ok(())
    }

    async fn write(&self, register: u8, value: u8) -> hal::Result<()> {
        self.device.write(&[register, value]).await
    }

    async fn read(&self, register: u8) -> hal::Result<u8> {
        let mut value = [0];
        self.device.write_read(&[register], &mut value).await?;
        Ok(value[0])
    }
}

/// The step next to `db`, with the input selected.
fn gain(db: f32) -> u8 {
    let step = (db.clamp(RANGE.min_db, RANGE.max_db) / RANGE.step_db + 0.5) as u8;
    SELECTED | if step == 12 { CODE_36_DB } else { step }
}

impl<B: Bus> InputCodec for Es7210<B> {
    fn formats(&self) -> FormatRange {
        let channels = (1..=self.slots()).fold(Channels::empty(), |all, count| all | Channels::of(count));
        FormatRange { rates: 8000..=96_000, samples: Samples::S16, channels }
    }

    fn slots(&self) -> u8 {
        4
    }

    fn slot(&self, input: u8) -> Option<u8> {
        match input {
            MIC1 => Some(0),
            MIC2 => Some(2),
            MIC3 => Some(1),
            MIC4 => Some(3),
            _ => None,
        }
    }

    fn gain(&self) -> Option<Gain> {
        Some(RANGE)
    }

    async fn configure(&self, _: &Format, inputs: &Inputs) -> Result<()> {
        let inputs = inputs.as_slice();
        let uses = |pair: [u8; 2]| inputs.iter().any(|input| pair.contains(&input.number));
        let (uses12, uses34) = (uses([MIC1, MIC2]), uses([MIC3, MIC4]));
        let clocks = if uses12 { CLOCKS_12 } else { 0 } | if uses34 { CLOCKS_34 } else { 0 };
        self.write_all(&[(CLOCK_OFF, CLOCKS_OF_INPUTS & !clocks), (POWER_DOWN, 0), (ANALOG, ANALOG_ON)]).await?;
        for number in MIC1..=MIC4 {
            let input = inputs.iter().find(|input| input.number == number);
            self.write(INPUT_POWER + number, if input.is_some() { INPUT_ON } else { OFF }).await?;
            self.write(GAIN + number, input.map_or(0, |input| gain(input.gain_db))).await?;
        }
        let power = |on| if on { ON } else { OFF };
        Ok(self.write_all(&[(POWER12, power(uses12)), (POWER34, power(uses34))]).await?)
    }

    async fn enable_input(&self) -> Result<()> {
        self.write_all(&[(RESET, RESET_STATE), (RESET, RUN)]).await?;
        sleep(SETTLE_TIME).await;
        Ok(())
    }

    async fn power_off(&self) -> Result<()> {
        Ok(self.turn_off().await?)
    }

    async fn set_gain(&self, input: u8, db: f32) -> Result<()> {
        if input > MIC4 {
            return Err(Error::InvalidArgument);
        }
        Ok(self.write(GAIN + input, gain(db)).await?)
    }
}

#[cfg(test)]
mod tests;
