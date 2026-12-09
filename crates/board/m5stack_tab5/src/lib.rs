/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * M5Stack Tab5.
 */

#![no_std]

extern crate alloc;

use alloc::sync::Arc;

pub use board_generic_esp32p4::{init_bootloader, init_early};
use devkit_core::device::display::{Display, Size};
use devkit_core::executor::{join, sleep};
use devkit_core::hal::gpio::OutputPin;
use devkit_core::hal::i2c::{Address, Config as I2cConfig, Device, SharedBus};
use devkit_core::hal::{self, Error};
use devkit_core::time::Duration;
use driver_ili9881c::Ili9881c;
use driver_mipi_dsi_display::{MipiDsiDisplay, Panel};
use driver_pi4ioe::{ADDRESS_HIGH, ADDRESS_LOW, MAX_FREQUENCY_HZ, Mode, Pi4ioe};
use driver_pwm_brightness::{Config as BrightnessConfig, PwmBrightness};
use driver_st712x::{St7121, St7123};
use soc_esp32p4::gpio::{Input, Output, Pull};
use soc_esp32p4::i2c::{Config as BusConfig, I2c};
use soc_esp32p4::ldo::Ldo;
use soc_esp32p4::ledc::{Config as PwmConfig, Pwm};
use soc_esp32p4::mipi_dsi::Dsi;

type Bus = Arc<SharedBus<I2c>>;

const I2C: BusConfig = BusConfig { sda: 31, scl: 32, pull_up: true, timeout: Duration::from_millis(50) };

const LCD_RESET: u8 = 4;
const TOUCH_RESET: u8 = 5;
const TOUCH_INT: usize = 23;

const ST712X: Address = Address::seven(0x55);
const ST712X_HZ: u32 = 100_000;
const ST7121_VERSION: u8 = 1;
const GT911: Address = Address::seven(0x14);
const GT911_HZ: u32 = 400_000;

const SCREEN: Size = Size::new(720, 1280);
const PPI: u16 = 294;
const PHY_LDO: usize = 3;
const PHY_MILLIVOLTS: u32 = 2500;
const BACKLIGHT: PwmConfig = PwmConfig { pin: 22, frequency_hz: 5000, bits: 12 };
// The boost converter of the backlight holds a floor of current while it is
// on: below this duty, at 5 kHz, it gets no dimmer.
const BACKLIGHT_MIN_DUTY: u32 = 1300;

/// Awaited by `devkit::entry!` before the application's `main`.
pub async fn init() {
    board_generic_esp32p4::init().await;
    let bus = match I2c::new(&I2C) {
        Ok(i2c) => SharedBus::new(i2c),
        Err(error) => {
            devkit_log::error!("I2C: {error:?}");
            return;
        }
    };
    let expander = match io_expanders(&bus).await {
        Ok(expander) => expander,
        Err(error) => {
            devkit_log::error!("I/O expanders: {error:?}");
            return;
        }
    };
    if let Err(error) = display(&bus, &expander).await {
        devkit_log::error!("display: {error:?}");
    }
}

/// The first has the resets of the LCD, the touch panel and the camera, the
/// speaker's amplifier and headphone detection; the second the power rails.
/// The amplifier stays off.
async fn io_expanders(bus: &Bus) -> hal::Result<Arc<Pi4ioe<I2c>>> {
    let device = |address| Device::new(bus.clone(), I2cConfig { address, frequency_hz: MAX_FREQUENCY_HZ });
    let output = |high| Mode::Output { high };
    let mut first = [Mode::default(); 8];
    first[0] = output(false);
    first[1] = output(false);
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

async fn display(bus: &Bus, expander: &Arc<Pi4ioe<I2c>>) -> hal::Result<()> {
    let (reset, host) = join!(reset_panel_and_touch(expander), async { dsi_and_backlight() });
    reset?;
    let (dsi, brightness) = host?;
    fn register(dsi: Dsi, panel: impl Panel, brightness: PwmBrightness<Pwm>) {
        Display::register(MipiDsiDisplay::new(dsi, panel).with_brightness(brightness));
    }
    if let Some(version) = st712x_version(bus).await {
        if version == ST7121_VERSION {
            register(dsi, St7121 { size: SCREEN, ppi: PPI }, brightness);
        } else {
            register(dsi, St7123 { size: SCREEN, ppi: PPI }, brightness);
        }
    } else if Device::new(bus.clone(), I2cConfig { address: GT911, frequency_hz: GT911_HZ }).read(&mut [0]).await.is_ok() {
        register(dsi, Ili9881c { size: SCREEN, ppi: PPI }, brightness);
    } else {
        devkit_log::error!("display: no known touch panel tells which LCD this is");
        return Err(Error::Unsupported);
    }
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
    let touch = Device::new(bus.clone(), I2cConfig { address: ST712X, frequency_hz: ST712X_HZ });
    let mut version = [0];
    touch.write_read(&[0x00, 0x00], &mut version).await.ok()?;
    Some(version[0])
}
