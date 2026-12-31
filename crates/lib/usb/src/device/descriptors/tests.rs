/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::future::pending;
use std::string::String;
use std::vec::Vec;

use super::*;
use crate::Setup;
use crate::cdc::device::{Buffers, Cdc};
use crate::descriptor::Configuration;
use crate::hid::device::{BootProtocol, Hid};
use crate::tests::use_heap;
use devkit::hal::Result;
use devkit::hal::usb::{DeviceController, Event};
use devkit::time::Duration;

struct Fake<const HIGH: bool>;

impl<const HIGH: bool> DeviceController for Fake<HIGH> {
    const SPEED: Speed = if HIGH { Speed::High } else { Speed::Full };

    fn connect(&self) {}
    fn disconnect(&self) {}
    async fn event(&self) -> Event {
        pending().await
    }
    async fn control_in(&self, _data: &[u8], _zlp: bool) -> Result<()> {
        pending().await
    }
    async fn control_out(&self, _buffer: &mut [u8]) -> Result<usize> {
        pending().await
    }
    fn control_ack(&self) {}
    fn control_stall(&self) {}
    fn set_address(&self, _address: u8) {}
    fn open(&self, _address: u8, _kind: EndpointType, _max_packet: u16, _interval: u8) -> Result<()> {
        Ok(())
    }
    fn close(&self, _address: u8) {}
    fn set_stall(&self, _address: u8, _stall: bool) {}
    fn is_stalled(&self, _address: u8) -> bool {
        false
    }
    async fn write(&self, _address: u8, _data: &[u8], _zlp: bool) -> Result<()> {
        pending().await
    }
    async fn read(&self, _address: u8, _buffer: &mut [u8]) -> Result<usize> {
        pending().await
    }
}

/// One vendor interface with a bulk IN endpoint.
struct Vendor;

impl Function for Vendor {
    fn describe(&mut self, config: &mut ConfigBuilder<'_>) {
        config.interface(0xff, 0x00, 0x01, "Reset");
        config.endpoint(EndpointType::Bulk, true, 64, 0);
    }
}

fn info() -> DeviceInfo {
    DeviceInfo {
        vendor_id: 0x1234,
        product_id: 0x5678,
        bcd_device: 0x0100,
        manufacturer: String::from("Maker"),
        product: String::from("Thing"),
        ..DeviceInfo::default()
    }
}

fn cdc() -> Cdc {
    use_heap();
    Cdc::new(Buffers { tx: 16, rx: 16 }).unwrap()
}

#[test]
fn single_interface_without_association() {
    let controller = Controller::new(Fake::<false>);
    let mut descriptors = Descriptors::new(info());
    assert!(descriptors.describe(&mut Vendor, 0, &controller));

    assert_eq!(
        descriptors.device(),
        [18, 1, 0x00, 0x02, 0, 0, 0, 64, 0x34, 0x12, 0x78, 0x56, 0x00, 0x01, 1, 2, 0, 1]
    );
    assert_eq!(
        descriptors.config(Speed::Full, DESC_CONFIG),
        [
            9, 2, 25, 0, 1, 1, 0, 0x80, 50, //
            9, 4, 0, 0, 1, 0xff, 0x00, 0x01, 3, //
            7, 5, 0x81, 2, 64, 0, 0,
        ]
    );
    assert_eq!(descriptors.owners, [0]);
}

#[test]
fn cdc_after_another_function_gets_an_association() {
    let controller = Controller::new(Fake::<false>);
    let mut descriptors = Descriptors::new(info());
    assert!(descriptors.describe(&mut cdc(), 0, &controller));
    assert!(descriptors.describe(&mut Vendor, 1, &controller));

    let config = descriptors.config(Speed::Full, DESC_CONFIG);
    assert_eq!(&config[..4], [9, 2, config.len() as u8, 0]);
    assert_eq!(config[4], 3);
    assert_eq!(&config[9..17], [8, 0x0b, 0, 2, 0x02, 0x02, 0, 0]);
    let endpoints: Vec<u8> = descriptors.configs[0].endpoints.iter().map(|e| e.address).collect();
    assert_eq!(endpoints, [0x81, 0x01, 0x82, 0x83]);
    assert_eq!(descriptors.owners, [0, 0, 1]);
    assert_eq!(&descriptors.device()[4..7], [0xef, 0x02, 0x01]);
    assert!(has_alternate(&descriptors.configs[0], 2, 0));
    assert!(!has_alternate(&descriptors.configs[0], 2, 1));
}

#[test]
fn high_speed_controllers_have_both_configurations() {
    let controller = Controller::new(Fake::<true>);
    let mut descriptors = Descriptors::new(info());
    assert!(descriptors.describe(&mut cdc(), 0, &controller));

    let bulk = |speed: Speed| {
        descriptors.at(speed).endpoints.iter().find(|e| e.address == 0x82).unwrap().max_packet
    };
    assert_eq!((bulk(Speed::Full), bulk(Speed::High)), (64, 512));
    let other = descriptors.config(Speed::High, DESC_OTHER_SPEED_CONFIG);
    assert_eq!(other[1], DESC_OTHER_SPEED_CONFIG);
    assert_eq!(descriptors.qualifier()[..8], [10, 6, 0x00, 0x02, 0xef, 0x02, 0x01, 64]);
}

#[test]
fn strings_are_utf16_and_shared() {
    let controller = Controller::new(Fake::<false>);
    let mut info = info();
    info.serial = String::from("é😀");
    let mut descriptors = Descriptors::new(info);
    assert!(descriptors.describe(&mut Vendor, 0, &controller));

    let mut out = [0; 64];
    assert_eq!(descriptors.string(0, &mut out), 4);
    assert_eq!(out[..4], [4, 3, 0x09, 0x04]);
    let length = descriptors.string(3, &mut out);
    assert_eq!(out[..length], [8, 3, 0xe9, 0x00, 0x3d, 0xd8, 0x00, 0xde]);
    assert_eq!(descriptors.string(5, &mut out), 0);
    assert_eq!(descriptors.device()[16], 3);
}

#[test]
fn a_hid_interface_has_its_boot_protocol_and_interval() {
    let at = |micros, speed| {
        let hid = Hid::new([].as_slice()).unwrap().boot_protocol(BootProtocol::Mouse);
        let mut hid = hid.interval(Duration::from_micros(micros));
        let mut descriptors = Descriptors::new(info());
        assert!(descriptors.describe(&mut hid, 0, &Controller::new(Fake::<true>)));
        let bytes = descriptors.config(speed, DESC_CONFIG);
        let interface = Configuration::parse(&bytes).unwrap().interface(0, 0).unwrap();
        let input = interface.endpoints().next().unwrap();
        (interface.subclass, interface.protocol, input.max_packet, input.interval)
    };
    assert_eq!(at(1000, Speed::Full), (1, 2, 8, 1));
    assert_eq!([0, 10_500, 1_000_000].map(|micros| at(micros, Speed::Full).3), [1, 10, 255]);
    let intervals = [0, 125, 1000, 1999, 10_000, 9_000_000].map(|micros| at(micros, Speed::High).3);
    assert_eq!(intervals, [1, 1, 4, 4, 7, 16]);
}

#[test]
fn endpoints_without_an_interface_are_refused() {
    struct Broken;
    impl Function for Broken {
        fn describe(&mut self, config: &mut ConfigBuilder<'_>) {
            config.endpoint(EndpointType::Bulk, true, 64, 0);
        }
    }
    let controller = Controller::new(Fake::<false>);
    let mut descriptors = Descriptors::new(info());
    assert!(!descriptors.describe(&mut Broken, 0, &controller));
}

#[test]
fn setup_packets_are_little_endian() {
    let setup = Setup::from_bytes([0x80, 6, 0x00, 0x01, 0x09, 0x04, 0x12, 0x00]);
    assert_eq!((setup.value, setup.index, setup.length), (0x0100, 0x0409, 18));
    assert!(setup.is_in());
}
