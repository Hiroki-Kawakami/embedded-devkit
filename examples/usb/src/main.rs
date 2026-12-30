/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A USB serial port that sends back what it gets, and logs what the host does.
 * The test of the simulator's USB uses it, too.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::String;
use alloc::vec;

use devkit::device::usb::UsbPort;
use devkit::info;
use devkit::thread::{self, sleep};
use devkit::time::Duration;
use devkit_usb::cdc::device::{Buffers, Cdc};
use devkit_usb::device::Device;

devkit::entry!(main);

fn main() -> ! {
    let port = UsbPort::first().expect("the board has no USB port");
    let mut device = Device::new(port.device().expect("the USB port cannot be used"));
    device.info_mut().product = String::from("Echo");
    let cdc = device.add(Cdc::new(Buffers { tx: 4096, rx: 4096 }).unwrap()).unwrap();
    let running = device.start().unwrap();

    thread::spawn(move || {
        let mut buffer = vec![0; 1024];
        loop {
            let len = cdc.read(&mut buffer);
            cdc.write(&buffer[..len]);
        }
    });

    let mut last = None;
    loop {
        let state = (running.is_attached(), running.is_configured(), running.is_suspended());
        if last.replace(state) != Some(state) {
            let (attached, configured, suspended) = state;
            info!("attached: {attached:?}, configured: {configured}, suspended: {suspended}");
        }
        sleep(Duration::from_millis(10));
    }
}
