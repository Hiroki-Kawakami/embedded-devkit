/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Raspberry Pi Pico 2, and Pico 2 W with `wireless`.
 */

#![no_std]

#[cfg(raspberrypi_pico2_wireless)]
mod wireless;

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
