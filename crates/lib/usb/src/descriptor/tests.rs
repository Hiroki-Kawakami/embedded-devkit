/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use super::*;

const DEVICE: [u8; 18] = [18, 1, 0x00, 0x02, 0, 0, 0, 64, 0x09, 0x12, 0x01, 0x00, 0x00, 0x01, 1, 2, 3, 1];

/// An association, an interface with a descriptor of its class and two
/// endpoints, and one with two alternates, whose endpoint is cut off.
#[rustfmt::skip]
const CONFIG: [u8; 66] = [
    9, 2, 66, 0, 2, 1, 0, 0x80, 50,
    8, 0x0b, 0, 1, 0xff, 0, 0, 0,
    9, 4, 0, 0, 2, 0xff, 0x42, 0x01, 4,
    4, 0x24, 0xaa, 0xbb,
    7, 5, 0x81, 2, 0x00, 0x02, 0,
    7, 5, 0x02, 2, 0x00, 0x02, 0,
    9, 4, 1, 0, 0, 0x01, 0x02, 0, 0,
    9, 4, 1, 1, 1, 0x01, 0x02, 0, 0,
    4, 5, 0x83, 1,
];

#[test]
fn a_device_is_parsed() {
    let device = DeviceDescriptor::parse(&DEVICE).unwrap();
    assert_eq!((device.usb_version, device.max_packet), (0x0200, 64));
    assert_eq!((device.vendor_id, device.product_id, device.bcd_device), (0x1209, 0x0001, 0x0100));
    assert_eq!((device.manufacturer, device.product, device.serial, device.configurations), (1, 2, 3, 1));
    assert_eq!(DeviceDescriptor::parse(&DEVICE[..17]), None);
}

#[test]
fn the_interfaces_of_a_configuration_have_what_follows_them() {
    let config = Configuration::parse(&CONFIG).unwrap();
    assert_eq!((config.value(), config.interface_count(), config.max_power_ma()), (1, 2, 100));
    let interfaces: Vec<_> = config.interfaces().map(|i| (i.number, i.alternate, i.class)).collect();
    assert_eq!(interfaces, [(0, 0, 0xff), (1, 0, 0x01), (1, 1, 0x01)]);

    let vendor = config.interface(0, 0).unwrap();
    assert_eq!((vendor.subclass, vendor.protocol, vendor.string), (0x42, 0x01, 4));
    let kinds: Vec<u8> = vendor.descriptors().map(|descriptor| descriptor[1]).collect();
    assert_eq!(kinds, [0x24, DESC_ENDPOINT, DESC_ENDPOINT]);
    let endpoints: Vec<_> = vendor.endpoints().map(|e| (e.address, e.is_in(), e.kind(), e.packet_bytes())).collect();
    assert_eq!(endpoints, [(0x81, true, EndpointType::Bulk, 512), (0x02, false, EndpointType::Bulk, 512)]);

    assert_eq!(config.interface(1, 0).unwrap().descriptors().count(), 0);
    let cut_off = config.interface(1, 1).unwrap();
    assert_eq!((cut_off.descriptors().count(), cut_off.endpoints().count()), (1, 0));
    assert_eq!(config.interface(2, 0), None);
}

#[test]
fn a_configuration_that_is_cut_off_is_refused() {
    assert_eq!(Configuration::parse(&CONFIG[..65]), None);
    assert_eq!(Configuration::parse(&CONFIG[..8]), None);
    // A length of 0 inside ends it.
    let mut broken = CONFIG;
    broken[17] = 0;
    assert_eq!(Configuration::parse(&broken).unwrap().interfaces().count(), 0);
}

#[test]
fn a_periodic_endpoint_has_several_packets_per_microframe() {
    let endpoint = EndpointDescriptor::parse(&[7, 5, 0x81, 1, 0x00, 0x14, 1]).unwrap();
    assert_eq!((endpoint.kind(), endpoint.packet_bytes(), endpoint.packets()), (EndpointType::Isochronous, 1024, 3));
}

#[test]
fn a_string_is_utf_16() {
    assert_eq!(string(&[10, 3, b'A', 0, b'B', 0, b' ', 0, 0, 0]), "AB");
    assert_eq!(string(&[8, 3, 0x3d, 0xd8, 0x00, 0xde, b'x', 0]), "\u{1f600}x");
    assert_eq!(string(&[200, 3, b'A', 0]), "A");
    assert_eq!(string(&[4, 2, b'A', 0]), "");
    assert_eq!(string(&[]), "");
}
