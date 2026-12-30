/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The ports of the two USB controllers, each a device or a host.
 */

use alloc::format;
use alloc::string::String;

use devkit::device::usb::{
    AnyHostController, Controller, DeviceInfo, DevicePort, DeviceRole, Driver, HostPort, HostRole, Info, UsbPort,
};
use devkit::hal;
use devkit::hal::gpio::OutputPin;
use devkit::hal::usb::Speed;
use soc_esp32p4::usb::{Pins, Supply, UsbDevice, UsbHost};

const VENDOR_ID: u16 = 0x303a;
const PRODUCT_ID: u16 = 0x4001;

#[cfg(generic_esp32p4_usb_pins = "gpio24_25")]
const PINS: Pins = Pins::Gpio24And25;
#[cfg(generic_esp32p4_usb_pins = "gpio26_27")]
const PINS: Pins = Pins::Gpio26And27;

static FULL_SPEED_SUPPLY: Supply = Supply::new();
static HIGH_SPEED_SUPPLY: Supply = Supply::new();

/// `pin` switches the 5 V that the full-speed port gives to devices: it is high
/// while the port is a host that is started. Panics if there is one already.
pub fn set_full_speed_supply(pin: impl OutputPin) {
    FULL_SPEED_SUPPLY.set(pin);
}

/// As `set_full_speed_supply`, of the high-speed port.
pub fn set_high_speed_supply(pin: impl OutputPin) {
    HIGH_SPEED_SUPPLY.set(pin);
}

struct FullSpeedPort;

impl Driver for FullSpeedPort {
    fn info(&self) -> &Info {
        const { &info(Speed::Full) }
    }

    fn device(&self) -> hal::Result<DevicePort> {
        Ok(DevicePort { controller: Controller::new(UsbDevice::full_speed(PINS)?), info: device_info() })
    }

    fn host(&self) -> hal::Result<HostPort> {
        Ok(HostPort { controller: AnyHostController::new(UsbHost::full_speed(PINS, &FULL_SPEED_SUPPLY)?) })
    }
}

struct HighSpeedPort;

impl Driver for HighSpeedPort {
    fn info(&self) -> &Info {
        const { &info(Speed::High) }
    }

    fn device(&self) -> hal::Result<DevicePort> {
        Ok(DevicePort { controller: Controller::new(UsbDevice::high_speed()?), info: device_info() })
    }

    fn host(&self) -> hal::Result<HostPort> {
        Ok(HostPort { controller: AnyHostController::new(UsbHost::high_speed(&HIGH_SPEED_SUPPLY)?) })
    }
}

const fn info(speed: Speed) -> Info {
    Info { device: Some(DeviceRole { speed, detects_attach: false }), host: Some(HostRole { speed }) }
}

fn device_info() -> DeviceInfo {
    let [a, b, c, d, e, f] = soc_esp32p4::mac_address();
    DeviceInfo {
        vendor_id: VENDOR_ID,
        product_id: PRODUCT_ID,
        bcd_device: 0x0100,
        manufacturer: String::from("Espressif"),
        product: String::from("ESP32-P4"),
        serial: format!("{a:02X}:{b:02X}:{c:02X}:{d:02X}:{e:02X}:{f:02X}"),
        ..DeviceInfo::default()
    }
}

/// The full-speed one is first.
pub(crate) fn register() {
    UsbPort::register(FullSpeedPort);
    UsbPort::register(HighSpeedPort);
}
