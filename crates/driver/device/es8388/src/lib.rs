/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ES8388, an audio codec with I2S for the sound and I2C for the control: its
 * DAC, as a slave of the clocks.
 */

#![cfg_attr(not(test), no_std)]

use core::sync::atomic::{AtomicU32, Ordering};
use core::time::Duration;

use devkit::device::Result;
use devkit::device::audio::{Channels, Format, FormatRange, Gain, Mute, Sample, Samples};
use devkit::executor::sleep;
use devkit::hal;
use devkit::hal::i2c::{Address, Bus, Device};
use driver_i2s_audio::Codec;

/// By the level of the CE pin.
pub const ADDRESS_LOW: Address = Address::seven(0x10);
pub const ADDRESS_HIGH: Address = Address::seven(0x11);
pub const MAX_FREQUENCY_HZ: u32 = 100_000;

const CONTROL1: u8 = 0x00;
const CONTROL2: u8 = 0x01;
const CHIP_POWER: u8 = 0x02;
const ADC_POWER: u8 = 0x03;
const DAC_POWER: u8 = 0x04;
const MASTER_MODE: u8 = 0x08;
const DAC_CONTROL1: u8 = 0x17;
const DAC_CONTROL2: u8 = 0x18;
const DAC_CONTROL3: u8 = 0x19;
const LEFT_DAC_VOLUME: u8 = 0x1a;
const RIGHT_DAC_VOLUME: u8 = 0x1b;
const DAC_CONTROL16: u8 = 0x26;
const DAC_CONTROL17: u8 = 0x27;
const DAC_CONTROL20: u8 = 0x2a;
const DAC_CONTROL21: u8 = 0x2b;
const DAC_CONTROL23: u8 = 0x2d;
/// Those of LOUT1, ROUT1, LOUT2 and ROUT2 follow each other.
const LOUT1_VOLUME: u8 = 0x2e;

/// Vmid through the dividers of 5k and 50k.
const VMID_CHARGE: u8 = 0x07;
const VMID_RUN: u8 = 0x05;
const REFERENCE_ON: u8 = 0x40;
const CHIP_IDLE: u8 = 0xf2;
const DAC_ONLY: u8 = 0xaa;
const ADC_OFF: u8 = 0xff;
const OUTPUTS_OFF: u8 = 0xc0;
/// MCLK is 256 times the rate.
const MCLK_256: u8 = 0x02;
/// Without the DLL, which is bad for low rates.
const DLL_OFF: [(u8, u8); 3] = [(0x35, 0xa0), (0x37, 0xd0), (0x39, 0xd0)];
const SAME_LRCK: u8 = 0x80;
const TO_MIXER: u8 = 0x90;
const VOLUME_0_DB: u8 = 0x1e;

/// The soft ramp, of 0.5 dB every 4 frames.
const SOFT_RAMP: u8 = 0x32;
const MUTED: u8 = 1 << 2;
const RAMP_FRAMES_PER_STEP: u32 = 4;
const RAMP_MARGIN: Duration = Duration::from_millis(4);

const CHARGE_TIME: Duration = Duration::from_millis(100);
const SETTLE_TIME: Duration = Duration::from_millis(30);
/// From turning on the output drivers until what they do is over.
const OUTPUT_TIME: Duration = Duration::from_millis(50);

const GAIN: Gain = Gain { min_db: -96.0, max_db: 0.0, step_db: 0.5, fades: true };
const GAIN_STEPS: u32 = 192;

/// The pins that are used, any of these together.
pub const LOUT1: u8 = 1 << 5;
pub const ROUT1: u8 = 1 << 4;
pub const LOUT2: u8 = 1 << 3;
pub const ROUT2: u8 = 1 << 2;

/// The reference voltages come up in `new` and stay on; only the drivers of the
/// output pins follow the device.
pub struct Es8388<B> {
    device: Device<B>,
    outputs: u8,
    /// 0 before the first `configure`.
    rate: AtomicU32,
}

impl<B: Bus> Es8388<B> {
    /// `outputs` are bits such as `LOUT1`. Takes 0.13 s if the chip was off.
    pub async fn new(device: Device<B>, outputs: u8) -> hal::Result<Self> {
        let chip = Self { device, outputs, rate: AtomicU32::new(0) };
        chip.write(DAC_CONTROL3, SOFT_RAMP | MUTED).await?;
        // The chip keeps its state over a reset of the SoC.
        let is_on = chip.read(CONTROL2).await? == REFERENCE_ON;
        for (register, value) in [
            (CHIP_POWER, CHIP_IDLE),
            (DAC_POWER, OUTPUTS_OFF),
            (MASTER_MODE, 0),
            (DAC_CONTROL21, SAME_LRCK),
            (CONTROL1, if is_on { VMID_RUN } else { VMID_CHARGE }),
            (CONTROL2, REFERENCE_ON),
        ] {
            chip.write(register, value).await?;
        }
        for (register, value) in DLL_OFF {
            chip.write(register, value).await?;
        }
        for (register, value) in [
            (DAC_CONTROL2, MCLK_256),
            (DAC_CONTROL16, 0),
            (DAC_CONTROL17, TO_MIXER),
            (DAC_CONTROL20, TO_MIXER),
            (DAC_CONTROL23, 0),
            (LEFT_DAC_VOLUME, 0),
            (RIGHT_DAC_VOLUME, 0),
            (ADC_POWER, ADC_OFF),
        ] {
            chip.write(register, value).await?;
        }
        for register in LOUT1_VOLUME..LOUT1_VOLUME + 4 {
            chip.write(register, VOLUME_0_DB).await?;
        }
        if !is_on {
            // The outputs are only quiet when they turn on if Vmid has charged
            // what is connected to them, which takes far longer through 50k.
            sleep(CHARGE_TIME).await;
            chip.write(CONTROL1, VMID_RUN).await?;
            sleep(SETTLE_TIME).await;
        }
        chip.write(CHIP_POWER, DAC_ONLY).await?;
        Ok(chip)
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

impl<B: Bus> Codec for Es8388<B> {
    fn formats(&self) -> FormatRange {
        FormatRange {
            rates: 8000..=96_000,
            samples: Samples::S16 | Samples::S24 | Samples::S32,
            channels: Channels::STEREO | Channels::MONO,
        }
    }

    fn gain(&self) -> Option<Gain> {
        Some(GAIN)
    }

    fn mute(&self) -> Option<Mute> {
        Some(Mute { fades: true })
    }

    async fn configure(&self, format: &Format) -> Result<()> {
        self.rate.store(format.rate, Ordering::Relaxed);
        let word_length = match format.sample {
            Sample::S24 => 0,
            Sample::S16 => 3,
            Sample::S32 => 4,
        };
        Ok(self.write(DAC_CONTROL1, word_length << 3).await?)
    }

    // Without MCLK, the DAC puts out noise of full scale if the drivers are on,
    // muted or not.
    async fn enable_output(&self) -> Result<()> {
        self.write(DAC_POWER, self.outputs).await?;
        sleep(OUTPUT_TIME).await;
        Ok(())
    }

    async fn disable_output(&self) -> Result<()> {
        Ok(self.write(DAC_POWER, OUTPUTS_OFF).await?)
    }

    async fn set_gain(&self, db: f32) -> Result<()> {
        let steps = (-db / GAIN.step_db + 0.5) as u8;
        self.write(LEFT_DAC_VOLUME, steps).await?;
        Ok(self.write(RIGHT_DAC_VOLUME, steps).await?)
    }

    async fn set_mute(&self, muted: bool) -> Result<()> {
        self.write(DAC_CONTROL3, if muted { SOFT_RAMP | MUTED } else { SOFT_RAMP }).await?;
        let rate = self.rate.load(Ordering::Relaxed);
        if muted && rate != 0 {
            let frames = GAIN_STEPS * RAMP_FRAMES_PER_STEP;
            sleep(Duration::from_millis((frames * 1000).div_ceil(rate).into()) + RAMP_MARGIN).await;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
