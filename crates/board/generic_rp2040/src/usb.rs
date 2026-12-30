/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The USB port, and the console on it: CDC ACM, and the reset interface that
 * picotool reboots the chip into BOOTSEL mode with.
 */

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;

use devkit::device::usb::{Controller, DeviceInfo, DevicePort, DeviceRole, Driver, Info, UsbPort};
use devkit::executor;
use devkit::hal;
use devkit::hal::usb::Speed;
use devkit::sync::Signal;
use devkit::time::Duration;
use devkit_usb::Setup;
use devkit_usb::cdc::device::{self as cdc, Buffers};
use devkit_usb::device::{ConfigBuilder, Device, Function, Task};
use soc_rp2040::usb::Usb;
use soc_rp2040::{flash, reboot};

/// Those of pico-sdk's USB serial port, which picotool looks for.
const VENDOR_ID: u16 = 0x2e8a;
const PRODUCT_ID: u16 = 0x000a;
const BUFFERS: Buffers = Buffers { tx: 1024, rx: 256 };

const CLASS_VENDOR: u8 = 0xff;
const RESET_SUBCLASS: u8 = 0x00;
const RESET_PROTOCOL: u8 = 0x01;
const RESET_REQUEST_BOOTSEL: u8 = 0x01;
const RESET_REQUEST_FLASH: u8 = 0x02;
const REQ_TYPE_MASK: u8 = 0x60;
/// Long enough for the status stage of the request to go out first.
const REBOOT_DELAY: Duration = Duration::from_millis(10);

struct Port;

impl Driver for Port {
    fn info(&self) -> &Info {
        &Info { device: Some(DeviceRole { speed: Speed::Full, detects_attach: false }), host: None }
    }

    fn device(&self) -> hal::Result<DevicePort> {
        let info = DeviceInfo {
            vendor_id: VENDOR_ID,
            product_id: PRODUCT_ID,
            bcd_device: 0x0100,
            manufacturer: String::from("Raspberry Pi"),
            product: String::from("RP2040"),
            // picotool finds the board by it, as it is that of BOOTSEL mode, too.
            serial: format!("{:016X}", flash::unique_id()),
            ..DeviceInfo::default()
        };
        Ok(DevicePort { controller: Controller::new(Usb::new()?), info })
    }
}

pub(crate) fn register() {
    UsbPort::register(Port);
}

/// Adds the console's CDC ACM and the reset interface to `device`, and uses the
/// CDC ACM as the console from now on, once the device runs. Panics if there is
/// no memory for its buffers.
pub fn add_console(device: &mut Device) -> hal::Result<()> {
    cdc::add_console(device, BUFFERS)?;
    device.add(ResetInterface::new())?;
    Ok(())
}

enum Reboot {
    Bootsel(u32),
    Application,
}

/// The vendor interface of pico-sdk that reboots the chip: into BOOTSEL mode,
/// without the interfaces that the request's value sets, or into the program
/// in flash.
pub struct ResetInterface {
    request: Signal<Reboot>,
}

impl ResetInterface {
    pub fn new() -> Self {
        Self { request: Signal::new() }
    }
}

impl Default for ResetInterface {
    fn default() -> Self {
        Self::new()
    }
}

impl Function for ResetInterface {
    fn describe(&mut self, config: &mut ConfigBuilder<'_>) {
        config.interface(CLASS_VENDOR, RESET_SUBCLASS, RESET_PROTOCOL, "Reset");
    }

    fn run(self: Arc<Self>) -> Option<Task> {
        Some(Box::pin(async move {
            let reboot = self.request.wait_async().await;
            executor::sleep(REBOOT_DELAY).await;
            match reboot {
                Reboot::Bootsel(disabled) => reboot::into_bootsel(disabled),
                Reboot::Application => reboot::into_application(),
            }
        }))
    }

    fn control(&self, request: &Setup, _data: &mut [u8]) -> Option<usize> {
        if request.request_type & REQ_TYPE_MASK == 0 {
            return None;
        }
        let reboot = match request.request {
            RESET_REQUEST_BOOTSEL => Reboot::Bootsel(u32::from(request.value & 0x7f)),
            RESET_REQUEST_FLASH => Reboot::Application,
            _ => return None,
        };
        self.request.signal(reboot);
        Some(0)
    }
}
