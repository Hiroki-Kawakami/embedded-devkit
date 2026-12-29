/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Raspberry Pi Pico, and Pico W with `wireless`.
 */

#![no_std]

#[cfg(raspberrypi_pico_wireless)]
mod wireless;

pub use board_generic_rp2040::{init_bootloader, init_early, usb};

/// Awaited by `devkit::entry!` before the application's `main`.
pub async fn init() {
    board_generic_rp2040::init().await;
    #[cfg(not(raspberrypi_pico_wireless))]
    led();
    #[cfg(raspberrypi_pico_wireless)]
    if let Err(error) = wireless::init() {
        devkit::error!("CYW43439: {error:?}");
    }
}

#[cfg(not(raspberrypi_pico_wireless))]
fn led() {
    use devkit::device::led::Led;
    use driver_gpio_led::GpioLed;
    use soc_rp2040::gpio::Output;

    match Output::new(25, false) {
        Ok(pin) => {
            Led::register(GpioLed::sync(pin, false));
        }
        Err(error) => devkit::error!("LED: {error:?}"),
    }
}
