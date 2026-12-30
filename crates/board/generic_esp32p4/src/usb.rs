/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The port of the full-speed USB controller.
 */

use alloc::format;
use alloc::string::String;

use devkit::device::usb::{Controller, DeviceInfo, DevicePort, DeviceRole, Driver, Info, UsbPort};
use devkit::hal;
use devkit::hal::usb::Speed;
use soc_esp32p4::usb::{Pins, Usb};

const VENDOR_ID: u16 = 0x303a;
const PRODUCT_ID: u16 = 0x4001;

#[cfg(generic_esp32p4_usb_pins = "gpio24_25")]
const PINS: Pins = Pins::Gpio24And25;
#[cfg(generic_esp32p4_usb_pins = "gpio26_27")]
const PINS: Pins = Pins::Gpio26And27;

struct Port;

impl Driver for Port {
    fn info(&self) -> &Info {
        &Info { device: Some(DeviceRole { speed: Speed::Full, detects_attach: false }), host: None }
    }

    fn device(&self) -> hal::Result<DevicePort> {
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
        Ok(DevicePort { controller: Controller::new(Usb::new(PINS)?), info })
    }
}

pub(crate) fn register() {
    UsbPort::register(Port);
}
