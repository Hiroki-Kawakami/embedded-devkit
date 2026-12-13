/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Raspberry Pi Pico 2, and Pico 2 W with `wireless`.
 */

#![no_std]

#[cfg(raspberrypi_pico2_wireless)]
mod nvram;

pub use board_generic_rp2350::{init_bootloader, init_early, usb};

/// Awaited by `devkit::entry!` before the application's `main`.
pub async fn init() {
    board_generic_rp2350::init().await;
    #[cfg(not(raspberrypi_pico2_wireless))]
    led();
    #[cfg(raspberrypi_pico2_wireless)]
    if let Err(error) = wireless::init() {
        devkit::error!("CYW43439: {error:?}");
    }
}

#[cfg(not(raspberrypi_pico2_wireless))]
fn led() {
    use devkit::device::led::Led;
    use driver_gpio_led::GpioLed;
    use soc_rp2350::gpio::Output;

    match Output::new(25, false) {
        Ok(pin) => {
            Led::register(GpioLed::sync(pin, false));
        }
        Err(error) => devkit::error!("LED: {error:?}"),
    }
}

#[cfg(raspberrypi_pico2_wireless)]
mod wireless {
    use devkit::device::led::Led;
    use devkit::device::netif::Netif;
    use devkit::device::wireless::Wireless;
    use devkit::hal::Result;
    use devkit::hal::spi::{Config, Device, Mode, SharedBus};
    use devkit_config::soc_rp2350::SYS_CLOCK_HZ;
    use driver_cyw43::{CYW43439_CLM, CYW43439_WIFI, Cyw43, Firmware};
    use driver_gpio_led::GpioLed;
    use soc_rp2350::gpio::{Output, Reader};
    use soc_rp2350::pio::HalfDuplexSpi;

    use crate::nvram::NVRAM;

    const WL_ON: usize = 23;
    const WL_DATA: usize = 24;
    const WL_CS: usize = 25;
    const WL_CLOCK: usize = 29;
    const LED: u8 = 0;
    const SPI: Config = Config { frequency_hz: SYS_CLOCK_HZ / 6, mode: Mode::Mode0 };

    /// The chip comes up on its own thread, after `init` returns.
    pub fn init() -> Result<()> {
        let bus = SharedBus::new(HalfDuplexSpi::new(WL_CLOCK, WL_DATA)?);
        let spi = Device::new(bus, SPI, Output::new(WL_CS, true)?);
        let firmware = Firmware { wifi: CYW43439_WIFI, clm: CYW43439_CLM, nvram: NVRAM };
        let cyw43 = Cyw43::new(spi, Output::new(WL_ON, false)?, Reader::new(WL_DATA, None)?, firmware)?;
        Led::register(GpioLed::new(cyw43.gpio(LED)?, false));
        let station = Netif::register(cyw43.station());
        Wireless::register(cyw43.with_station(station.id()));
        Ok(())
    }
}
