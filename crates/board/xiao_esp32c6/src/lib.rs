/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Seeed Studio XIAO ESP32C6.
 */

#![no_std]

extern crate alloc;

mod console;

use alloc::vec;

use devkit_core::device::input::{Input, Key, Usage};
use devkit_core::device::{self, led::Led};
use driver_gpio_button::{Button, GpioButtons};
use driver_gpio_led::GpioLed;
use soc_esp32c6::gpio::{Input as InputPin, Output, Pull};

/// Called by `devkit::entry!` after the soc's `init`, before the application's
/// `main`.
pub fn init() {
    console::init();
    devkit_log::set_output(console::write);
    if let Err(error) = device::start(device::Config::default()) {
        devkit_log::error!("device thread: {error:?}");
        return;
    }
    match Output::new(15, true) {
        Ok(pin) => {
            Led::register(GpioLed::sync(pin, true));
        }
        Err(error) => devkit_log::error!("LED: {error:?}"),
    }
    match InputPin::new(9, Pull::Up) {
        Ok(pin) => {
            let key = Key { usage: Some(Usage::button(1)), position: None };
            Input::register(GpioButtons::new(vec![Button { pin, key, active_low: true }]));
        }
        Err(error) => devkit_log::error!("BOOT button: {error:?}"),
    }
}
