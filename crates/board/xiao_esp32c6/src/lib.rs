/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Seeed Studio XIAO ESP32C6.
 */

#![no_std]

extern crate alloc;

use alloc::vec;

pub use board_generic_esp32c6::{init_bootloader, init_early};
use devkit::device::input::{Input, Usage};
use devkit::device::led::Led;
use driver_gpio_button::{Button, GpioButtons};
use driver_gpio_led::GpioLed;
use soc_esp32c6::gpio::{Input as InputPin, Output, Pull};

const RF_SWITCH_POWER: usize = 3;
const RF_SWITCH_ANTENNA: usize = 14;

/// Awaited by `devkit::entry!` before the application's `main`.
pub async fn init() {
    rf_switch();
    board_generic_esp32c6::init().await;
    match Output::new(15, true) {
        Ok(pin) => {
            Led::register(GpioLed::sync(pin, true));
        }
        Err(error) => devkit::error!("LED: {error:?}"),
    }
    match InputPin::new(9, Pull::Up) {
        Ok(pin) => {
            let button = Button { pin, key: Usage::button(1).into(), active_low: true };
            if let Err(error) = Input::register(GpioButtons::new(vec![button])) {
                devkit::error!("BOOT button: {error:?}");
            }
        }
        Err(error) => devkit::error!("BOOT button: {error:?}"),
    }
}

/// Powers the switch between the antennas, which is on while its pin is low,
/// and picks one.
fn rf_switch() {
    let external = cfg!(xiao_esp32c6_antenna = "external");
    for (pin, high) in [(RF_SWITCH_POWER, false), (RF_SWITCH_ANTENNA, external)] {
        match Output::new(pin, high) {
            Ok(pin) => core::mem::forget(pin),
            Err(error) => devkit::error!("RF switch: {error:?}"),
        }
    }
}
