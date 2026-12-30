/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A device on the full-speed USB controller, for the application's functions.
 */

use alloc::format;
use alloc::string::String;

use devkit::hal;
use soc_esp32p4::usb::Pins;
pub use soc_esp32p4::usb::Usb;
use usb_device::{Device, DeviceInfo};

const VENDOR_ID: u16 = 0x303a;
const PRODUCT_ID: u16 = 0x4001;

#[cfg(generic_esp32p4_usb_pins = "gpio24_25")]
const PINS: Pins = Pins::Gpio24And25;
#[cfg(generic_esp32p4_usb_pins = "gpio26_27")]
const PINS: Pins = Pins::Gpio26And27;

/// A device on the USB controller, with Espressif's vendor ID and the MAC
/// address as its serial number. It takes its PHY once it starts. From a thread.
pub fn device() -> hal::Result<Device<Usb>> {
    let [a, b, c, d, e, f] = soc_esp32p4::mac_address();
    let info = DeviceInfo {
        vendor_id: VENDOR_ID,
        product_id: PRODUCT_ID,
        bcd_device: 0x0100,
        manufacturer: String::from("Espressif"),
        product: String::from("ESP32-P4"),
        serial: format!("{a:02X}:{b:02X}:{c:02X}:{d:02X}:{e:02X}:{f:02X}"),
        ..DeviceInfo::default()
    };
    Ok(Device::new(Usb::new(PINS)?, info))
}
