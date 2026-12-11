/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Raspberry Pi Pico 2.
 */

#![no_std]

pub use board_generic_rp2350::{init_bootloader, init_early};
use devkit_core::device::led::Led;
use driver_gpio_led::GpioLed;
use soc_rp2350::gpio::Output;

/// Awaited by `devkit::entry!` before the application's `main`.
pub async fn init() {
    board_generic_rp2350::init().await;
    match Output::new(25, false) {
        Ok(pin) => {
            Led::register(GpioLed::sync(pin, false));
        }
        Err(error) => devkit_log::error!("LED: {error:?}"),
    }
}
