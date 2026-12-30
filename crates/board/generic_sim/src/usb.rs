/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::string::String;

use devkit::device::usb::{DeviceInfo, DeviceRole, UsbPort};
use devkit::hal::usb::Speed;
use driver_sim_usb::{SimUsb, SimUsbHost};

/// That of pid.codes for tests.
const VENDOR_ID: u16 = 0x1209;
const PRODUCT_ID: u16 = 0x0001;

const ROLE: DeviceRole = DeviceRole {
    speed: if cfg!(generic_sim_usb_speed = "high") { Speed::High } else { Speed::Full },
    detects_attach: cfg!(generic_sim_usb_detects_attach),
};

pub(crate) fn register() {
    let info = DeviceInfo {
        vendor_id: VENDOR_ID,
        product_id: PRODUCT_ID,
        bcd_device: 0x0100,
        manufacturer: String::from("devkit"),
        product: String::from("Simulator"),
        serial: String::from("1"),
        ..DeviceInfo::default()
    };
    UsbPort::register(SimUsb::new(ROLE, info));
    if cfg!(generic_sim_usb_host) {
        UsbPort::register(SimUsbHost::new());
    }
}
