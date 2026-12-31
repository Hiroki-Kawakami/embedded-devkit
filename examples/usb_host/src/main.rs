/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Tells what is plugged in at the high-speed port. A serial port that sends back
 * what it gets, such as that of examples/usb, is tried out, what keyboards, mice
 * and the like report is logged, and the files at the root of drives are read. The
 * test of the simulator's USB uses it, too.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;

use devkit::device::block::BlockDevice;
use devkit::device::input::{Change, Input, Kind};
use devkit::device::usb::{Info, UsbPort};
use devkit::executor::block_on;
use devkit::hal::usb::Speed;
use devkit::{IoBuffer, info};
use devkit_fs::File;
use devkit_usb::host::{Device, Event, Host, Result};
use devkit_usb::{Setup, hid, msc};

const CDC_DATA: u8 = 0x0a;
const SET_LINE_CODING: u8 = 0x20;
const GET_LINE_CODING: u8 = 0x21;
/// 115200 bits per second, 1 stop bit, no parity, 8 data bits.
const LINE_CODING: [u8; 7] = [0x00, 0xc2, 0x01, 0x00, 0, 0, 8];

const LENGTHS: [usize; 7] = [1, 63, 64, 511, 512, 513, 2048];

devkit::entry!(main);

fn main() -> ! {
    let is_high_speed_host = |info: &Info| info.host.as_ref().is_some_and(|host| host.speed == Speed::High);
    let port = UsbPort::find(is_high_speed_host).next().expect("the board has no high-speed USB host");
    let host = Host::start(port.host().expect("the USB port cannot be used")).unwrap();
    let mut watch = host.watch();
    let _subscription = Input::subscribe(
        |info| info.kind != Kind::Touch,
        |report| match report.change {
            Change::Key { key, pressed } => info!("key {:x?} is {}", key.usage, if pressed { "held" } else { "released" }),
            Change::Axes(values) => values.iter().for_each(|(usage, value)| info!("axis {usage:x?}: {value}")),
            Change::Contacts(_) => {}
        },
    );
    block_on(async {
        loop {
            match watch.next().await {
                Event::Arrived(device) => {
                    show(&device);
                    for input in hid::host::register(&device).await {
                        info!("an input: {:?}", input.info());
                    }
                    for block in msc::host::register(&device).await {
                        info!("a drive: {:?}", block.media());
                        if let Err(error) = read_files(&block).await {
                            info!("the files cannot be read: {error:?}");
                        }
                    }
                    let result = echo(&device).await;
                    info!("the echo ended: {result:?}");
                }
                Event::Left(device) => info!("{} left", device.product()),
            }
        }
    })
}

fn show(device: &Device) {
    let descriptor = device.descriptor();
    info!(
        "{:04x}:{:04x} {} at {:?} speed",
        descriptor.vendor_id,
        descriptor.product_id,
        device.product(),
        device.speed()
    );
    for interface in device.configuration().interfaces() {
        info!("interface {}, alternate {}, class {:#04x}", interface.number, interface.alternate, interface.class);
    }
}

async fn read_files(block: &BlockDevice) -> devkit_fs::Result<()> {
    let mount = devkit_fs::mount("/usb", devkit_fs::block::open_async(block.open()?).await?)?;
    let result = async {
        let mut buffer = IoBuffer::new(16 * 1024).map_err(|_| devkit_fs::Error::NoMemory)?;
        let mut entries = devkit_fs::read_dir_async("/usb").await?;
        while let Some(entry) = entries.next_async().await {
            let entry = entry?;
            if entry.metadata().is_dir() {
                info!("{}/", entry.file_name());
                continue;
            }
            let mut file = File::open_async(&format!("/usb/{}", entry.file_name())).await?;
            let mut length = 0;
            loop {
                let len = file.read_io_async(&mut buffer).await?;
                if len == 0 {
                    break;
                }
                length += len;
            }
            info!("{}: {length} bytes", entry.file_name());
        }
        Ok(())
    };
    let result = result.await;
    let unmounted = mount.unmount_async().await;
    result.and(unmounted)
}

/// Goes on until the device is unplugged. The interface for the data of a CDC
/// device comes after the one for its requests.
async fn echo(device: &Device) -> Result<()> {
    let Some(data) = device.configuration().interfaces().find(|interface| interface.class == CDC_DATA) else {
        return Ok(());
    };
    let control = u16::from(data.number) - 1;
    let mut sent = IoBuffer::new(2048)?;
    let mut received = IoBuffer::new(4096)?;

    let request = |request_type, request| Setup { request_type, request, value: 0, index: control, length: 7 };
    sent[..7].copy_from_slice(&LINE_CODING);
    device.control_out(&request(0x21, SET_LINE_CODING), sent.slice(..7)).await?;
    device.control_in(&request(0xa1, GET_LINE_CODING), received.slice_mut(..7)).await?;
    assert_eq!(received[..7], LINE_CODING);

    let mut interface = device.claim(data.number)?;
    interface.set_alternate(data.alternate).await?;
    let mut endpoints = data.endpoints();
    let [Some(a), Some(b)] = [endpoints.next(), endpoints.next()] else { return Ok(()) };
    let (output, input) = if a.is_in() { (b, a) } else { (a, b) };
    let output = interface.endpoint(output.address).unwrap();
    let input = interface.endpoint(input.address).unwrap();
    for (round, length) in LENGTHS.into_iter().enumerate() {
        for (at, byte) in sent[..length].iter_mut().enumerate() {
            *byte = (at * 7 + at / 256 + round) as u8;
        }
        output.write(sent.slice(..length)).await?;
        let mut done = 0;
        while done < length {
            let len = input.read(&mut received).await?;
            assert_eq!(received[..len], sent[done..done + len]);
            done += len;
        }
    }
    info!("{} bytes came back", LENGTHS.iter().sum::<usize>());
    input.read(&mut received).await.map(|_| ())
}
