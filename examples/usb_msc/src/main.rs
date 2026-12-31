/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A USB drive of 64 KiB in RAM, with a file on it. With `usb_msc.disk` set to
 * "sd_card", it is the card in the board's slot instead, WHICH THE HOST CAN
 * CHANGE. The test of the simulator's USB uses it, too.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::String;

use devkit::device::usb::UsbPort;
use devkit::executor::{block_on, sleep};
use devkit::info;
use devkit::time::Duration;
use devkit_usb::device::Device;
use devkit_usb::msc::device::Msc;

#[cfg(usb_msc_disk = "ram")]
mod ram_disk;

devkit::entry!(main);

#[cfg(usb_msc_disk = "ram")]
fn disk() -> ram_disk::RamDisk {
    ram_disk::RamDisk::new().unwrap()
}

#[cfg(usb_msc_disk = "sd_card")]
fn disk() -> devkit_usb::msc::device::BlockDisk {
    use devkit::device::block::{BlockDevice, Kind};

    let slot = BlockDevice::find(|info| info.kind == Kind::SdCard).next().expect("the board has no slot for SD cards");
    devkit_usb::msc::device::BlockDisk::new(slot)
}

fn main() -> ! {
    let port = UsbPort::first().expect("the board has no USB port");
    let mut device = Device::new(port.device().expect("the USB port cannot be used"));
    device.info_mut().product = String::from("Drive");
    let drive = device.add(Msc::new(disk()).unwrap().names("devkit", "Drive")).unwrap();
    let _running = device.start().unwrap();

    block_on(async {
        let mut was_in_use = false;
        loop {
            let is_in_use = drive.is_in_use();
            if is_in_use != was_in_use {
                info!("the host {} the medium", if is_in_use { "has" } else { "let go of" });
                was_in_use = is_in_use;
            }
            sleep(Duration::from_millis(100)).await;
        }
    })
}
