/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * M5Stack Tab5.
 */

#![no_std]

extern crate alloc;

mod audio;

use alloc::sync::Arc;

pub use board_generic_esp32p4::{init_bootloader, init_early};
use devkit::device::block::BlockDevice;
use devkit::device::display::{Display, Size};
use devkit::device::netif::Netif;
use devkit::device::sensor::Sensor;
use devkit::device::touch::{Axis, ChipAxis, Mapping, Touch};
use devkit::device::wireless::Wireless;
use devkit::device::{self, Direction, Mount};
use devkit::executor::{join, sleep};
use devkit::hal::gpio::OutputPin;
use devkit::hal::i2c::{Address, Config as I2cConfig, Device, SharedBus};
use devkit::hal::sdmmc::{Config as SlotConfig, SharedHost, Width};
use devkit::hal::{self, Error};
use devkit::time::Duration;
use driver_bmi270::Bmi270;
use driver_esp_hosted::EspHosted;
use driver_gt911::Gt911;
use driver_ili9881c::Ili9881c;
use driver_mipi_dsi_display::{MipiDsiDisplay, Panel};
use driver_pi4ioe::{ADDRESS_HIGH, ADDRESS_LOW, MAX_FREQUENCY_HZ, Mode, Pi4ioe};
use driver_pwm_brightness::{Config as BrightnessConfig, PwmBrightness};
use driver_sd_card::SdCard;
use driver_st712x::{St712xTouch, St7121, St7123};
use soc_esp32p4::gpio::{Input, Output, Pull};
use soc_esp32p4::i2c::{Config as BusConfig, I2c};
use soc_esp32p4::ldo::Ldo;
use soc_esp32p4::ledc::{Config as PwmConfig, Pwm};
use soc_esp32p4::mipi_dsi::Dsi;
use soc_esp32p4::sdmmc::{Config as SdmmcConfig, Pins, Sdmmc, Slot0};

type Bus = Arc<SharedBus<I2c>>;

const I2C: BusConfig = BusConfig { sda: 31, scl: 32, pull_up: true, timeout: Duration::from_millis(50) };

const SPEAKER_ENABLE: u8 = 1;
const LCD_RESET: u8 = 4;
const TOUCH_RESET: u8 = 5;
const HEADPHONE_DETECT: u8 = 7;
const TOUCH_INT: usize = 23;

const ST7121_VERSION: u8 = 1;

const SCREEN: Size = Size::new(720, 1280);
const PPI: u16 = 294;
const SCREEN_MOUNT: Mount = Mount::new(Direction::Right, Direction::Down, Direction::Back);
const IMU_MOUNT: Mount = Mount::new(Direction::Left, Direction::Up, Direction::Back);
const IMU_FREQUENCY_HZ: u32 = 400_000;
const PHY_LDO: usize = 3;
const PHY_MILLIVOLTS: u32 = 2500;
const BACKLIGHT: PwmConfig = PwmConfig { pin: 22, frequency_hz: 5000, bits: 12 };
// The boost converter of the backlight holds a floor of current while it is
// on: below this duty, at 5 kHz, it gets no dimmer.
const BACKLIGHT_MIN_DUTY: u32 = 1300;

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
    let expander = match io_expanders(&bus).await {
        Ok(expander) => expander,
        Err(error) => {
            devkit::error!("I/O expanders: {error:?}");
            return;
        }
    };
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
        let codec = device(&bus, driver_es8388::ADDRESS_LOW, driver_es8388::MAX_FREQUENCY_HZ);
        if let Err(error) = audio::init(codec, &expander).await {
            devkit::error!("audio: {error:?}");
        }
    };
    join!(screen(&bus, &expander), audio);
}

async fn screen(bus: &Bus, expander: &Arc<Pi4ioe<I2c>>) {
    let (display, lcd) = match display(bus, expander).await {
        Ok(display) => display,
        Err(error) => {
            devkit::error!("display: {error:?}");
            return;
        }
    };
    if let Err(error) = touch(bus, lcd, &display).await {
        devkit::error!("touch: {error:?}");
    }
}

#[derive(Clone, Copy)]
enum Lcd {
    St7121,
    St7123,
    Ili9881c,
}

/// The first has the resets of the LCD, the touch panel and the camera, the
/// speaker's amplifier and headphone detection; the second the power rails.
async fn io_expanders(bus: &Bus) -> hal::Result<Arc<Pi4ioe<I2c>>> {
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
    second[3] = output(false);
    second[4] = output(false);
    second[5] = output(false);
    second[7] = output(false);
    let first = Pi4ioe::new(device(ADDRESS_LOW), first).await?;
    Pi4ioe::new(device(ADDRESS_HIGH), second).await?;
    Ok(first)
}

async fn display(bus: &Bus, expander: &Arc<Pi4ioe<I2c>>) -> hal::Result<(Display, Lcd)> {
    let (reset, host) = join!(reset_panel_and_touch(expander), async { dsi_and_backlight() });
    reset?;
    let (dsi, brightness) = host?;
    fn register(dsi: Dsi, panel: impl Panel, brightness: PwmBrightness<Pwm>) -> Display {
        Display::register(MipiDsiDisplay::new(dsi, panel).with_brightness(brightness).with_mount(SCREEN_MOUNT))
    }
    if let Some(version) = st712x_version(bus).await {
        if version == ST7121_VERSION {
            Ok((register(dsi, St7121 { size: SCREEN, ppi: PPI }, brightness), Lcd::St7121))
        } else {
            Ok((register(dsi, St7123 { size: SCREEN, ppi: PPI }, brightness), Lcd::St7123))
        }
    } else if device(bus, driver_gt911::ADDRESS_HIGH, driver_gt911::MAX_FREQUENCY_HZ).read(&mut [0]).await.is_ok() {
        Ok((register(dsi, Ili9881c { size: SCREEN, ppi: PPI }, brightness), Lcd::Ili9881c))
    } else {
        devkit::error!("display: no known touch panel tells which LCD this is");
        Err(Error::Unsupported)
    }
}

fn device(bus: &Bus, address: Address, frequency_hz: u32) -> Device<I2c> {
    Device::new(bus, I2cConfig { address, frequency_hz })
}

async fn imu(bus: &Bus) -> device::Result<()> {
    let device = device(bus, driver_bmi270::ADDRESS_LOW, IMU_FREQUENCY_HZ);
    Sensor::register(Bmi270::new(device, Some(IMU_MOUNT)).await?)?;
    Ok(())
}

async fn touch(bus: &Bus, lcd: Lcd, display: &Display) -> device::Result<()> {
    let int = Input::new(TOUCH_INT, Pull::Up)?;
    let mapping = Some(Mapping {
        display: display.id(),
        x: Axis { from: ChipAxis::X, edges: (0, SCREEN.width) },
        y: Axis { from: ChipAxis::Y, edges: (0, SCREEN.height) },
    });
    match lcd {
        Lcd::St7121 | Lcd::St7123 => {
            let device = device(bus, driver_st712x::ADDRESS, driver_st712x::MAX_FREQUENCY_HZ);
            Touch::register(St712xTouch::new(device, mapping).await?.with_interrupt(int))?;
        }
        Lcd::Ili9881c => {
            let device = device(bus, driver_gt911::ADDRESS_HIGH, driver_gt911::MAX_FREQUENCY_HZ);
            Touch::register(Gt911::new(device, mapping).await?.with_interrupt(int))?;
        }
    }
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

fn dsi_and_backlight() -> hal::Result<(Dsi, PwmBrightness<Pwm>)> {
    let dsi = Dsi::new(Some(Ldo::new(PHY_LDO, PHY_MILLIVOLTS)?))?;
    let config = BrightnessConfig { min_duty: BACKLIGHT_MIN_DUTY, max_duty: None };
    let brightness = PwmBrightness::new(Pwm::new(&BACKLIGHT)?, &config).map_err(|_| Error::InvalidArgument)?;
    Ok((dsi, brightness))
}

/// The touch panel of the ILI9881C's LCD takes its address from its INT pin
/// as its reset ends, which telling the LCDs apart relies on.
async fn reset_panel_and_touch(expander: &Arc<Pi4ioe<I2c>>) -> hal::Result<()> {
    let mut lcd = expander.output(LCD_RESET)?;
    let mut touch = expander.output(TOUCH_RESET)?;
    let mut int = Output::new(TOUCH_INT, true)?;
    lcd.set(false).await?;
    touch.set(false).await?;
    sleep(Duration::from_millis(100)).await;
    lcd.set(true).await?;
    touch.set(true).await?;
    sleep(Duration::from_millis(20)).await;
    int.set(false);
    sleep(Duration::from_millis(100)).await;
    drop(int);
    let _int = Input::new(TOUCH_INT, Pull::None)?;
    sleep(Duration::from_millis(50)).await;
    Ok(())
}

async fn st712x_version(bus: &Bus) -> Option<u8> {
    let touch = device(bus, driver_st712x::ADDRESS, driver_st712x::MAX_FREQUENCY_HZ);
    let mut version = [0];
    touch.write_read(&[0x00, 0x00], &mut version).await.ok()?;
    Some(version[0])
}
