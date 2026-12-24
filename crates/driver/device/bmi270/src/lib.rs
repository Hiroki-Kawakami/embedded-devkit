/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * BMI270, an accelerometer and a gyroscope of three axes each, on I2C.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use devkit::device::Mount;
use devkit::device::sensor::{Channel, Demand, Driver, Info, Kind, Samples, Settings};
use devkit::executor::{sleep, timeout};
use devkit::hal::i2c::{Address, Bus, Device, Operation};
use devkit::hal::{Error, Result};
use devkit::time::{Duration, Instant};
use devkit::warn;

/// By the level of SDO.
pub const ADDRESS_LOW: Address = Address::seven(0x68);
pub const ADDRESS_HIGH: Address = Address::seven(0x69);
pub const MAX_FREQUENCY_HZ: u32 = 1_000_000;

/// What the chip needs in its memory after each reset to measure.
static CONFIG: &[u8] = include_bytes!("../config/bmi270.bin");
/// The address in the chip counts words of 2 bytes.
const CONFIG_CHUNK: usize = 256;

const CHIP_ID: u8 = 0x00;
const STATUS: u8 = 0x03;
const ACC_DATA: u8 = 0x0c;
const GYR_DATA: u8 = 0x12;
const INTERNAL_STATUS: u8 = 0x21;
const ACC_CONF: u8 = 0x40;
const ACC_RANGE: u8 = 0x41;
const GYR_CONF: u8 = 0x42;
const GYR_RANGE: u8 = 0x43;
const INIT_CTRL: u8 = 0x59;
const INIT_ADDR: u8 = 0x5b;
const INIT_DATA: u8 = 0x5e;
const PWR_CONF: u8 = 0x7c;
const PWR_CTRL: u8 = 0x7d;
const CMD: u8 = 0x7e;

const ID: u8 = 0x24;
const SOFT_RESET: u8 = 0xb6;
const READY_ACC: u8 = 1 << 7;
const READY_GYR: u8 = 1 << 6;
const INITIALIZED: u8 = 0x01;
const POWER_SAVE: u8 = 1 << 0;
const FAST_POWER_UP: u8 = 1 << 1;
const ENABLE_GYR: u8 = 1 << 1;
const ENABLE_ACC: u8 = 1 << 2;
const FILTER: u8 = 0x80 | 0x20;

const RESET: Duration = Duration::from_millis(2);
/// Between writes in the power save mode, and to leave it.
const POWER_SAVE_WRITE: Duration = Duration::from_millis(1);
const INITIALIZE: Duration = Duration::from_millis(10);
const INITIALIZE_TRIES: usize = 20;
const RETRY: Duration = Duration::from_secs(1);

/// Hz and the code in ACC_CONF and GYR_CONF.
const RATES: [(u32, u8); 7] = [(25, 0x06), (50, 0x07), (100, 0x08), (200, 0x09), (400, 0x0a), (800, 0x0b), (1600, 0x0c)];
/// In g, with the code in ACC_RANGE.
const ACCELERATIONS: [(f32, u8); 4] = [(2.0, 0), (4.0, 1), (8.0, 2), (16.0, 3)];
/// In degrees per second, with the code in GYR_RANGE.
const ANGULAR_RATES: [(f32, u8); 5] = [(125.0, 4), (250.0, 3), (500.0, 2), (1000.0, 1), (2000.0, 0)];
const DEFAULT_ACCELERATION: f32 = 8.0;
const DEFAULT_ANGULAR_RATE: f32 = 2000.0;
const FULL_SCALE: f32 = 32768.0;

const ACC_KINDS: [Kind; 3] = [Kind::AccelerationX, Kind::AccelerationY, Kind::AccelerationZ];
const GYR_KINDS: [Kind; 3] = [Kind::AngularRateX, Kind::AngularRateY, Kind::AngularRateZ];

pub struct Bmi270<B> {
    device: Device<B>,
    info: Info,
}

impl<B: Bus> Bmi270<B> {
    /// Resets the chip, which rests until something subscribes to it.
    pub async fn new(device: Device<B>, mount: Option<Mount>) -> Result<Self> {
        let info = Info { kinds: ACC_KINDS.into_iter().chain(GYR_KINDS).collect(), mount };
        let chip = Self { device, info };
        let mut id = [0];
        chip.read(CHIP_ID, &mut id).await?;
        if id[0] != ID {
            warn!("BMI270: unexpected chip ID {:#04x}", id[0]);
            return Err(Error::Unsupported);
        }
        chip.reset().await?;
        Ok(chip)
    }

    async fn read(&self, register: u8, data: &mut [u8]) -> Result<()> {
        self.device.write_read(&[register], data).await
    }

    async fn write(&self, register: u8, value: u8) -> Result<()> {
        self.device.write(&[register, value]).await
    }

    async fn reset(&self) -> Result<()> {
        self.write(CMD, SOFT_RESET).await?;
        sleep(RESET).await;
        Ok(())
    }

    async fn load(&self) -> Result<()> {
        self.reset().await?;
        self.wake().await?;
        self.write(INIT_CTRL, 0).await?;
        for (i, chunk) in CONFIG.chunks(CONFIG_CHUNK).enumerate() {
            let word = i * CONFIG_CHUNK / 2;
            self.device.write(&[INIT_ADDR, (word & 0xf) as u8, (word >> 4) as u8]).await?;
            self.device.transaction(&mut [Operation::Write(&[INIT_DATA]), Operation::Write(chunk)]).await?;
        }
        self.write(INIT_CTRL, 1).await?;
        for _ in 0..INITIALIZE_TRIES {
            sleep(INITIALIZE).await;
            let mut status = [0];
            self.read(INTERNAL_STATUS, &mut status).await?;
            if status[0] & 0xf == INITIALIZED {
                return Ok(());
            }
        }
        Err(Error::Timeout)
    }

    async fn wake(&self) -> Result<()> {
        self.write(PWR_CONF, 0).await?;
        sleep(POWER_SAVE_WRITE).await;
        Ok(())
    }

    /// Keeps what `load` wrote.
    async fn rest(&self) -> Result<()> {
        self.write(PWR_CTRL, 0).await?;
        self.write(PWR_CONF, POWER_SAVE).await?;
        sleep(POWER_SAVE_WRITE).await;
        Ok(())
    }

    async fn configure(&self, demand: &Demand) -> Result<Settings> {
        let (hz, rate) = rate(demand.period);
        let (acceleration, acc_range) = range(&ACCELERATIONS, demand.range(&ACC_KINDS).unwrap_or(DEFAULT_ACCELERATION));
        let (angular_rate, gyr_range) = range(&ANGULAR_RATES, demand.range(&GYR_KINDS).unwrap_or(DEFAULT_ANGULAR_RATE));

        self.wake().await?;
        // While they run, the sensors go on for up to 300 ms after a change to
        // report values of the range before as new.
        self.write(PWR_CTRL, 0).await?;
        self.write(ACC_CONF, FILTER | rate).await?;
        self.write(ACC_RANGE, acc_range).await?;
        self.write(GYR_CONF, FILTER | rate).await?;
        self.write(GYR_RANGE, gyr_range).await?;
        self.read(STATUS, &mut [0; Reading::LEN]).await?;
        self.write(PWR_CTRL, ENABLE_ACC | ENABLE_GYR).await?;
        self.write(PWR_CONF, FAST_POWER_UP).await?;

        let channel = |range: f32| move |kind| Channel { kind, scale: range / FULL_SCALE, range: (i16::MIN.into(), i16::MAX.into()) };
        let mut channels: Vec<_> = ACC_KINDS.into_iter().map(channel(acceleration)).collect();
        channels.extend(GYR_KINDS.into_iter().map(channel(angular_rate)));
        Ok(Settings { period: demand.period.max(Duration::from_micros((1_000_000 / hz).into())), channels })
    }

    /// Until the demand changes.
    async fn measure(&self, period: Duration, samples: &Samples, failing: &mut bool) -> Result<()> {
        let mut values = vec![None; self.info.kinds.len()];
        let mut next = Instant::now() + period;
        loop {
            if timeout(next.duration_since(Instant::now()), samples.changed()).await.is_ok() {
                return Ok(());
            }
            let time = Instant::now();
            let mut reading = Reading([0; Reading::LEN]);
            self.read(STATUS, &mut reading.0).await?;
            if reading.ready(READY_GYR) {
                reading.values(GYR_DATA, &mut values[ACC_KINDS.len()..]);
            }
            if !reading.ready(READY_ACC) {
                // The clock of the chip is its own: soon after rather than a
                // period later, which would miss samples.
                next = time + period / 4;
                continue;
            }
            reading.values(ACC_DATA, &mut values[..ACC_KINDS.len()]);
            samples.emit(&values, time);
            *failing = false;
            next = (next + period).max(time);
        }
    }

    async fn serve(&self, demand: &Demand, samples: &Samples, loaded: &mut bool, failing: &mut bool) -> Result<()> {
        if !*loaded {
            self.load().await?;
            *loaded = true;
        }
        let settings = self.configure(demand).await?;
        let period = settings.period;
        samples.set(Some(settings));
        self.measure(period, samples, failing).await?;
        if samples.demand().is_none() {
            samples.set(None);
            self.rest().await?;
        }
        Ok(())
    }
}

/// From STATUS to the end of the data.
struct Reading([u8; Self::LEN]);

impl Reading {
    const LEN: usize = (GYR_DATA + 6 - STATUS) as usize;

    fn ready(&self, sensor: u8) -> bool {
        self.0[0] & sensor != 0
    }

    fn values(&self, register: u8, out: &mut [Option<i32>]) {
        let data = &self.0[usize::from(register - STATUS)..];
        for (out, raw) in out.iter_mut().zip(data.as_chunks::<2>().0) {
            *out = Some(i16::from_le_bytes(*raw).into());
        }
    }
}

/// The slowest that is at least as fast, or the fastest there is.
fn rate(period: Duration) -> (u32, u8) {
    let fits = |&&(hz, _): &&(u32, u8)| period.as_micros() * u128::from(hz) >= 1_000_000;
    *RATES.iter().find(fits).unwrap_or(&RATES[RATES.len() - 1])
}

/// The narrowest that reaches as far, or the widest there is.
fn range(ranges: &[(f32, u8)], wanted: f32) -> (f32, u8) {
    *ranges.iter().find(|(range, _)| *range >= wanted).unwrap_or(&ranges[ranges.len() - 1])
}

impl<B: Bus> Driver for Bmi270<B> {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, samples: &Samples) {
        let (mut loaded, mut failing) = (false, false);
        loop {
            let demand = samples.wanted().await;
            if let Err(error) = self.serve(&demand, samples, &mut loaded, &mut failing).await {
                samples.set(None);
                if !failing {
                    warn!("BMI270: {error:?}");
                }
                failing = true;
                // It may have lost its power, and what was loaded with it.
                loaded = false;
                sleep(RETRY).await;
            }
        }
    }
}

#[cfg(test)]
mod tests;
