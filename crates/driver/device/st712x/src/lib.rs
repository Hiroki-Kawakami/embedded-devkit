/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * ST7121 and ST7123, controllers of MIPI DSI panels with touch, with the
 * setup and timing of the 720x1280 modules of the M5Stack Tab5.
 */

#![cfg_attr(not(test), no_std)]

mod st7121;
mod st7123;
mod touch;

use devkit_core::device::Result;
use devkit_core::device::display::{Format, Formats, Size};
use devkit_core::executor::sleep;
use devkit_core::hal::mipi_dsi::{self, Host, Link, Timing};
use devkit_core::time::Duration;
use driver_mipi_dsi_display::Panel;
pub use touch::{ADDRESS, Int, MAX_FREQUENCY_HZ, NoInt, POLL_PERIOD, St712xTouch};

const SWRESET: u8 = 0x01;
const AFTER_RESET: Duration = Duration::from_millis(120);
// Without a COLMOD: the panels take the format that each packet of video
// comes in.
const FORMATS: Formats = Formats::of(&[Format::Rgb565, Format::Bgr888]);
const LINK: Link = Link { lanes: 2, lane_rate_hz: 965_000_000 };

pub struct St7121 {
    pub size: Size,
    pub ppi: u16,
}

pub struct St7123 {
    pub size: Size,
    pub ppi: u16,
}

async fn send<H: Host>(host: &mut H, commands: &[(u8, &[u8])]) -> Result<()> {
    for &(command, parameters) in commands {
        host.write_dcs(command, parameters).await?;
    }
    Ok(())
}

async fn reset<H: Host>(host: &mut H) -> Result<()> {
    host.write_dcs(SWRESET, &[]).await?;
    sleep(AFTER_RESET).await;
    Ok(())
}

impl Panel for St7121 {
    fn size(&self) -> Size {
        self.size
    }

    fn ppi(&self) -> u16 {
        self.ppi
    }

    fn formats(&self) -> Formats {
        FORMATS
    }

    fn link(&self, _format: Format) -> Link {
        LINK
    }

    fn timing(&self, _format: Format) -> Timing {
        Timing {
            pixel_clock_hz: 77_000_000,
            width: 0,
            height: 0,
            h_sync: 40,
            h_back_porch: 140,
            h_front_porch: 40,
            v_sync: 20,
            v_back_porch: 24,
            v_front_porch: 160,
        }
    }

    async fn init<H: Host>(&self, host: &mut H, _format: mipi_dsi::Format) -> Result<()> {
        reset(host).await?;
        send(host, st7121::INIT).await?;
        host.write_dcs(0x11, &[]).await?;
        sleep(Duration::from_millis(80)).await;
        host.write_dcs(0x29, &[]).await?;
        sleep(Duration::from_millis(800)).await;
        host.write_dcs(0x35, &[0x00]).await?;
        Ok(())
    }
}

impl Panel for St7123 {
    fn size(&self) -> Size {
        self.size
    }

    fn ppi(&self) -> u16 {
        self.ppi
    }

    fn formats(&self) -> Formats {
        FORMATS
    }

    fn link(&self, _format: Format) -> Link {
        LINK
    }

    fn timing(&self, _format: Format) -> Timing {
        Timing {
            pixel_clock_hz: 74_000_000,
            width: 0,
            height: 0,
            h_sync: 2,
            h_back_porch: 80,
            h_front_porch: 40,
            v_sync: 2,
            v_back_porch: 8,
            v_front_porch: 196,
        }
    }

    async fn init<H: Host>(&self, host: &mut H, _format: mipi_dsi::Format) -> Result<()> {
        reset(host).await?;
        send(host, st7123::INIT).await?;
        host.write_dcs(0x36, &[0x00]).await?;
        host.write_dcs(0x11, &[0x00]).await?;
        sleep(Duration::from_millis(100)).await;
        host.write_dcs(0x29, &[0x00]).await?;
        host.write_dcs(0x35, &[0x00]).await?;
        sleep(Duration::from_millis(100)).await;
        Ok(())
    }
}
