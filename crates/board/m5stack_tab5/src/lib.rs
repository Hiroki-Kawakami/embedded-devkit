/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * M5Stack Tab5.
 */

#![no_std]

extern crate alloc;

mod audio;
mod screen;

use alloc::sync::Arc;

pub use board_generic_esp32p4::{init_bootloader, init_early};
use devkit::device::block::BlockDevice;
use devkit::device::netif::Netif;
use devkit::device::sensor::Sensor;
use devkit::device::wireless::Wireless;
use devkit::device::{self, Direction, Mount};
use devkit::executor::join;
use devkit::hal;
use devkit::hal::i2c::{Address, Config as I2cConfig, Device, SharedBus};
use devkit::hal::sdmmc::{Config as SlotConfig, SharedHost, Width};
use devkit::time::Duration;
use driver_bmi270::Bmi270;
use driver_esp_hosted::EspHosted;
use driver_pi4ioe::{ADDRESS_HIGH, ADDRESS_LOW, MAX_FREQUENCY_HZ, Mode, Pi4ioe};
use driver_sd_card::SdCard;
use soc_esp32p4::gpio::Output;
use soc_esp32p4::i2c::{Config as BusConfig, I2c};
use soc_esp32p4::ldo::Ldo;
use soc_esp32p4::sdmmc::{Config as SdmmcConfig, Pins, Sdmmc, Slot0};

type Bus = Arc<SharedBus<I2c>>;

const I2C: BusConfig = BusConfig { sda: 31, scl: 32, pull_up: true, timeout: Duration::from_millis(50) };

const SPEAKER_ENABLE: u8 = 1;
const LCD_RESET: u8 = 4;
const TOUCH_RESET: u8 = 5;
const HEADPHONE_DETECT: u8 = 7;
const USB_5V_ENABLE: u8 = 3;

const IMU_MOUNT: Mount = Mount::new(Direction::Left, Direction::Up, Direction::Back);
const IMU_FREQUENCY_HZ: u32 = 400_000;

const SD_SLOT: SlotConfig = SlotConfig { slot: 0, width: Width::Four, frequency_hz: 40_000_000 };
const SD_LDO: usize = 4;
const C6_PINS: Pins = Pins { clk: 12, cmd: 13, data: [11, 10, 9, 8] };
const C6_SLOT: SlotConfig = SlotConfig { slot: 1, width: Width::Four, frequency_hz: 40_000_000 };
const C6_RESET: usize = 15;

/// Awaited by `devkit::entry!` before the application's `main`.
pub async fn init() {
    board_generic_esp32p4::init().await;
    let bus = match I2c::new(&I2C) {
        Ok(bus) => bus,
        Err(error) => {
            devkit::error!("I2C: {error:?}");
            return;
        }
    };
    let (expander, power) = match io_expanders(&bus).await {
        Ok(expanders) => expanders,
        Err(error) => {
            devkit::error!("I/O expanders: {error:?}");
            return;
        }
    };
    match power.output(USB_5V_ENABLE) {
        Ok(pin) => board_generic_esp32p4::usb::set_high_speed_supply(pin),
        Err(error) => devkit::error!("5 V of USB-A: {error:?}"),
    }
    match sd_host() {
        Ok(host) => {
            BlockDevice::register(SdCard::new(&host, SD_SLOT));
            if let Err(error) = wireless(&host) {
                devkit::error!("wireless: {error:?}");
            }
        }
        Err(error) => devkit::error!("SD host: {error:?}"),
    }
    if let Err(error) = imu(&bus).await {
        devkit::error!("IMU: {error:?}");
    }
    let audio = async {
        let lines = match audio::bus() {
            Ok(lines) => lines,
            Err(error) => {
                devkit::error!("I2S: {error:?}");
                return;
            }
        };
        let codec = device(&bus, driver_es8388::ADDRESS_LOW, driver_es8388::MAX_FREQUENCY_HZ);
        if let Err(error) = audio::init_output(&lines, codec, &expander).await {
            devkit::error!("audio output: {error:?}");
        }
        let adc = device(&bus, driver_es7210::ADDRESSES[0], driver_es7210::MAX_FREQUENCY_HZ);
        if let Err(error) = audio::init_input(&lines, adc).await {
            devkit::error!("audio input: {error:?}");
        }
    };
    join!(screen::init(&bus, &expander), audio);
}

/// The first has the resets of the LCD, the touch panel and the camera, the
/// speaker's amplifier and headphone detection; the second the power rails.
async fn io_expanders(bus: &Bus) -> hal::Result<(Arc<Pi4ioe<I2c>>, Arc<Pi4ioe<I2c>>)> {
    let device = |address| Device::new(bus, I2cConfig { address, frequency_hz: MAX_FREQUENCY_HZ });
    let output = |high| Mode::Output { high };
    let mut first = [Mode::default(); 8];
    first[0] = output(false);
    first[usize::from(SPEAKER_ENABLE)] = output(false);
    first[2] = output(true);
    first[usize::from(LCD_RESET)] = output(true);
    first[usize::from(TOUCH_RESET)] = output(true);
    first[6] = output(true);
    let mut second = [Mode::default(); 8];
    second[0] = output(true);
    second[usize::from(USB_5V_ENABLE)] = output(false);
    second[4] = output(false);
    second[5] = output(false);
    second[7] = output(false);
    Ok((Pi4ioe::new(device(ADDRESS_LOW), first).await?, Pi4ioe::new(device(ADDRESS_HIGH), second).await?))
}

fn device(bus: &Bus, address: Address, frequency_hz: u32) -> Device<I2c> {
    Device::new(bus, I2cConfig { address, frequency_hz })
}

async fn imu(bus: &Bus) -> device::Result<()> {
    let device = device(bus, driver_bmi270::ADDRESS_LOW, IMU_FREQUENCY_HZ);
    Sensor::register(Bmi270::new(device, Some(IMU_MOUNT)).await?)?;
    Ok(())
}

/// For the SD card and the ESP32-C6.
fn sd_host() -> hal::Result<Arc<SharedHost<Sdmmc>>> {
    let slot0 = Slot0 { supply: Some(Ldo::pass(SD_LDO)?) };
    Sdmmc::new(SdmmcConfig { slot0: Some(slot0), slot1: Some(C6_PINS), pull_up: true })
}

/// The ESP32-C6, powered by the second IO expander, stays in reset until its
/// Wi-Fi starts.
fn wireless(host: &Arc<SharedHost<Sdmmc>>) -> hal::Result<()> {
    let hosted = EspHosted::new(host, C6_SLOT, Output::new(C6_RESET, false)?);
    let station = Netif::register(hosted.station());
    Wireless::register(hosted.with_station(station.id()));
    Ok(())
}
