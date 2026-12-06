/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Raspberry Pi Pico.
 */

#![no_std]

mod console;

use devkit_core::device::{self, led::Led};
use driver_gpio_led::GpioLed;
use soc_rp2040::gpio::Output;

/// Called by `devkit::entry!` after the soc's `init`, before the application's
/// `main`.
pub fn init() {
    console::init();
    devkit_log::set_output(console::write);
    if let Err(error) = device::start(device::Config::default()) {
        devkit_log::error!("device thread: {error:?}");
        return;
    }
    match Output::new(25, false) {
        Ok(pin) => {
            Led::register(GpioLed::sync(pin, false));
        }
        Err(error) => devkit_log::error!("LED: {error:?}"),
    }
}
