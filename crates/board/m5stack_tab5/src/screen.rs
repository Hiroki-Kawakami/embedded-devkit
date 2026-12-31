/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The LCD with its backlight, and the touch panel on it.
 */

use alloc::sync::Arc;

use devkit::device::display::{Display, Size};
use devkit::device::input::{self, ChipAxis, Mapping, MappingAxis};
use devkit::device::{Direction, Mount, Result};
use devkit::executor::{join, sleep};
use devkit::hal::gpio::OutputPin;
use devkit::hal::{self, Error};
use devkit::time::Duration;
use driver_gt911::Gt911;
use driver_ili9881c::Ili9881c;
use driver_mipi_dsi_display::{MipiDsiDisplay, Panel};
use driver_pi4ioe::Pi4ioe;
use driver_pwm_brightness::{Config as BrightnessConfig, PwmBrightness};
use driver_st712x::{St712xTouch, St7121, St7123};
use soc_esp32p4::gpio::{Input, Output, Pull};
use soc_esp32p4::i2c::I2c;
use soc_esp32p4::ldo::Ldo;
use soc_esp32p4::ledc::{Config as PwmConfig, Pwm};
use soc_esp32p4::mipi_dsi::Dsi;

use crate::{Bus, LCD_RESET, TOUCH_RESET, device};

const TOUCH_INT: usize = 23;

const ST7121_VERSION: u8 = 1;

const SCREEN: Size = Size::new(720, 1280);
const PPI: u16 = 294;
const SCREEN_MOUNT: Mount = Mount::new(Direction::Right, Direction::Down, Direction::Back);
const PHY_LDO: usize = 3;
const PHY_MILLIVOLTS: u32 = 2500;
const BACKLIGHT: PwmConfig = PwmConfig { pin: 22, frequency_hz: 5000, bits: 12 };
// The boost converter of the backlight holds a floor of current while it is
// on: below this duty, at 5 kHz, it gets no dimmer.
const BACKLIGHT_MIN_DUTY: u32 = 1300;

#[derive(Clone, Copy)]
enum Lcd {
    St7121,
    St7123,
    Ili9881c,
}

pub(crate) async fn init(bus: &Bus, expander: &Arc<Pi4ioe<I2c>>) {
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

async fn touch(bus: &Bus, lcd: Lcd, display: &Display) -> Result<()> {
    let int = Input::new(TOUCH_INT, Pull::Up)?;
    let mapping = Some(Mapping {
        display: display.id(),
        x: MappingAxis { from: ChipAxis::X, edges: (0, SCREEN.width) },
        y: MappingAxis { from: ChipAxis::Y, edges: (0, SCREEN.height) },
    });
    match lcd {
        Lcd::St7121 | Lcd::St7123 => {
            let device = device(bus, driver_st712x::ADDRESS, driver_st712x::MAX_FREQUENCY_HZ);
            input::Input::register(St712xTouch::new(device, mapping).await?.with_interrupt(int))?;
        }
        Lcd::Ili9881c => {
            let device = device(bus, driver_gt911::ADDRESS_HIGH, driver_gt911::MAX_FREQUENCY_HZ);
            input::Input::register(Gt911::new(device, mapping).await?.with_interrupt(int))?;
        }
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
    let touch = device(bus, driver_st712x::ADDRESS, driver_st712x::MAX_FREQUENCY_HZ);
    let mut version = [0];
    touch.write_read(&[0x00, 0x00], &mut version).await.ok()?;
    Some(version[0])
}
