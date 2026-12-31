/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A USB keyboard and mouse in one. While a host uses it, the pointer goes around
 * a small square, the right Control key is tapped at each corner, and nothing
 * else is typed or clicked. The test of the simulator's USB uses it, too.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::String;

use devkit::device::input::{Usage, page};
use devkit::device::usb::UsbPort;
use devkit::executor::{block_on, sleep};
use devkit::time::Duration;
use devkit::{hal, info};
use devkit_usb::device::Device;
use devkit_usb::hid::device::{Keyboard, Mouse};

const RIGHT_CONTROL: Usage = Usage::new(page::KEYBOARD, 0xe4);
const SIDES: [(i16, i16); 4] = [(20, 0), (0, 20), (-20, 0), (0, -20)];

devkit::entry!(main);

fn main() -> ! {
    let port = UsbPort::first().expect("the board has no USB port");
    let mut device = Device::new(port.device().expect("the USB port cannot be used"));
    device.info_mut().product = String::from("Keyboard and mouse");
    let keyboard = device.add(Keyboard::new()).unwrap();
    let mouse = device.add(Mouse::new()).unwrap();
    let running = device.start().unwrap();

    block_on(async {
        loop {
            sleep(Duration::from_millis(500)).await;
            if !running.is_configured() {
                continue;
            }
            // It fails as the host goes.
            let result = go_around(&keyboard, &mouse).await;
            info!("went around: {result:?}");
        }
    })
}

async fn go_around(keyboard: &Keyboard, mouse: &Mouse) -> hal::Result<()> {
    for (x, y) in SIDES {
        for _ in 0..10 {
            mouse.move_by(x / 10, y / 10).await?;
            sleep(Duration::from_millis(10)).await;
        }
        keyboard.press(RIGHT_CONTROL).await?;
        sleep(Duration::from_millis(50)).await;
        keyboard.release(RIGHT_CONTROL).await?;
        sleep(Duration::from_millis(100)).await;
    }
    Ok(())
}
