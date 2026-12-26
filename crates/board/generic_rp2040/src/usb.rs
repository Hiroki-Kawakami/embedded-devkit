/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The USB device, and the console on it: CDC ACM, and the reset interface that
 * picotool reboots the chip into BOOTSEL mode with.
 */

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;

use devkit::device::serial::Serial;
use devkit::executor;
use devkit::hal;
use devkit::sync::Signal;
use devkit::time::Duration;
pub use soc_rp2040::usb::Usb;
use soc_rp2040::{flash, reboot};
use usb_device::cdc::{Buffers, Cdc};
use usb_device::{ConfigBuilder, Device, DeviceInfo, Function, Setup, Task};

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

/// A device on the USB controller, with pico-sdk's vendor and product IDs, and
/// the serial number that picotool finds the board by, also in BOOTSEL mode. The
/// clocks must be set up.
pub fn device() -> hal::Result<Device<Usb>> {
    let info = DeviceInfo {
        vendor_id: VENDOR_ID,
        product_id: PRODUCT_ID,
        bcd_device: 0x0100,
        manufacturer: String::from("Raspberry Pi"),
        product: String::from("RP2040"),
        serial: format!("{:016X}", flash::unique_id()),
        ..DeviceInfo::default()
    };
    Ok(Device::new(Usb::new()?, info))
}

/// Adds the console's CDC ACM and the reset interface to `device`, and uses the
/// CDC ACM as the console from now on, once the device runs. Panics if there is
/// a console already, or no memory for its buffers.
pub fn add_console(device: &mut Device<Usb>) -> hal::Result<()> {
    let cdc = device.add(Cdc::new(BUFFERS).expect("no memory for the console's buffers"))?;
    device.add(ResetInterface::new())?;
    devkit::console::start(Serial::register(cdc.serial_port()));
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

impl Function<Usb> for ResetInterface {
    fn describe(&mut self, config: &mut ConfigBuilder<'_, Usb>) {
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
