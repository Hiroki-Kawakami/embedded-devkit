/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * GT911, a touch controller of up to 5 fingers on I2C.
 */

#![cfg_attr(not(test), no_std)]

use core::future::{Future, poll_fn};
use core::pin::pin;
use core::task::Poll;

use devkit::device::display::Size;
use devkit::device::input::{Contact, Driver, Info, Kind, Mapping, Reports, Surface};
use devkit::executor::{sleep, sleep_aligned, sleep_until};
use devkit::hal::Result;
use devkit::hal::gpio::{Trigger, WaitPin};
use devkit::hal::i2c::{Address, Bus, Device};
use devkit::sync::Mutex;
use devkit::time::{Duration, Instant};
use devkit::{info, warn};

/// By the level of INT as the reset ends.
pub const ADDRESS_HIGH: Address = Address::seven(0x14);
pub const ADDRESS_LOW: Address = Address::seven(0x5d);
pub const MAX_FREQUENCY_HZ: u32 = 400_000;
/// Without INT.
pub const POLL_PERIOD: Duration = Duration::from_millis(10);

const MAX_CONTACTS: usize = 5;
const CONFIG: u16 = 0x8047;
const PRODUCT_ID: u16 = 0x8140;
const STATUS: u16 = 0x814e;
const POINTS: u16 = 0x814f;
const READY: u8 = 0x80;
const COUNT: u8 = 0x0f;
const POINT_SIZE: usize = 8;
const RETRY: Duration = Duration::from_millis(100);

/// Read every `POLL_PERIOD`.
pub struct NoInt;

/// Read when INT tells of a new sample.
pub struct Int<P> {
    pin: Mutex<P>,
}

pub struct Gt911<B, I = NoInt> {
    device: Device<B>,
    surface: Surface,
    trigger: Trigger,
    int: I,
}

impl<B: Bus> Gt911<B> {
    /// The board resets the chip, which takes its address from INT, before.
    pub async fn new(device: Device<B>, display: Option<Mapping>) -> Result<Self> {
        let mut config = [0; 7];
        read(&device, CONFIG, &mut config).await?;
        let size = Size::new(u16::from_le_bytes([config[1], config[2]]), u16::from_le_bytes([config[3], config[4]]));
        let max_contacts = (config[5] & 0x0f).clamp(1, MAX_CONTACTS as u8);
        let trigger = match config[6] & 0b11 {
            0 => Trigger::Rising,
            1 => Trigger::Falling,
            2 => Trigger::Low,
            _ => Trigger::High,
        };
        let mut id = [0; 6];
        read(&device, PRODUCT_ID, &mut id).await?;
        let name = core::str::from_utf8(&id[..4]).unwrap_or("?").trim_end_matches('\0');
        let firmware = u16::from_le_bytes([id[4], id[5]]);
        info!("GT911: {name}, firmware {firmware:#06x}, {}x{}, INT {trigger:?}", size.width, size.height);
        Ok(Self { device, surface: Surface { size, max_contacts, display }, trigger, int: NoInt })
    }

    /// `pin` is INT, which the chip drives as its configuration says once a
    /// sample is ready.
    pub fn with_interrupt<P: WaitPin>(self, pin: P) -> Gt911<B, Int<P>> {
        Gt911 { device: self.device, surface: self.surface, trigger: self.trigger, int: Int { pin: Mutex::new(pin) } }
    }
}

impl<B: Bus, I> Gt911<B, I> {
    /// The fingers of a new sample, or `None` if there is none.
    async fn sample(&self, contacts: &mut [Contact; MAX_CONTACTS]) -> Result<Option<usize>> {
        let mut status = [0];
        read(&self.device, STATUS, &mut status).await?;
        if status[0] & READY == 0 {
            return Ok(None);
        }
        let count = usize::from(status[0] & COUNT).min(MAX_CONTACTS);
        let mut raw = [0; MAX_CONTACTS * POINT_SIZE];
        let points = read(&self.device, POINTS, &mut raw[..count * POINT_SIZE]).await;
        // Cleared even after a failed read, or the chip keeps the sample and
        // reports no other.
        let [high, low] = STATUS.to_be_bytes();
        self.device.write(&[high, low, 0]).await?;
        points?;
        for (contact, raw) in contacts.iter_mut().zip(raw.as_chunks::<POINT_SIZE>().0).take(count) {
            *contact = Contact {
                x: u16::from_le_bytes([raw[1], raw[2]]),
                y: u16::from_le_bytes([raw[3], raw[4]]),
                id: raw[0],
            };
        }
        Ok(Some(count))
    }
}

async fn read<B: Bus>(device: &Device<B>, register: u16, data: &mut [u8]) -> Result<()> {
    if data.is_empty() {
        return Ok(());
    }
    device.write_read(&register.to_be_bytes(), data).await
}

impl<B: Bus> Driver for Gt911<B, NoInt> {
    fn info(&self) -> Info<'_> {
        Info { kind: Kind::Touch, surface: Some(self.surface), grid: None, elements: &() }
    }

    async fn run(&self, reports: &Reports) {
        let mut reader = Reader::new();
        loop {
            let start = Instant::now();
            if reader.read(self, reports).await {
                sleep_until(start + POLL_PERIOD).await;
            } else {
                sleep_aligned(POLL_PERIOD).await;
            }
        }
    }
}

impl<B: Bus, P: WaitPin> Driver for Gt911<B, Int<P>> {
    fn info(&self) -> Info<'_> {
        Info { kind: Kind::Touch, surface: Some(self.surface), grid: None, elements: &() }
    }

    async fn run(&self, reports: &Reports) {
        let mut pin = self.int.pin.lock_async().await;
        let mut reader = Reader::new();
        loop {
            // Waiting from before the read, so that INT during it counts.
            let mut wait = pin!(pin.wait(self.trigger));
            let early = poll_fn(|cx| Poll::Ready(wait.as_mut().poll(cx))).await;
            reader.read(self, reports).await;
            let waited = match early {
                Poll::Ready(result) => result,
                Poll::Pending => wait.await,
            };
            if let Err(error) = waited {
                if !reader.failing {
                    warn!("GT911: waiting for INT: {error:?}");
                }
                reader.failing = true;
                sleep(RETRY).await;
            }
        }
    }
}

struct Reader {
    contacts: [Contact; MAX_CONTACTS],
    touched: bool,
    failing: bool,
}

impl Reader {
    fn new() -> Self {
        Self { contacts: [Contact::default(); MAX_CONTACTS], touched: false, failing: false }
    }

    /// Reports a new sample. Returns whether a finger touches.
    async fn read<B: Bus, I>(&mut self, chip: &Gt911<B, I>, reports: &Reports) -> bool {
        let time = Instant::now();
        match chip.sample(&mut self.contacts).await {
            Ok(Some(count)) => {
                reports.contacts(&self.contacts[..count], time);
                self.touched = count > 0;
                self.failing = false;
            }
            Ok(None) => self.failing = false,
            Err(error) => {
                if !self.failing {
                    warn!("GT911: {error:?}");
                }
                self.failing = true;
            }
        }
        self.touched
    }
}

#[cfg(test)]
mod tests;
