/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The standard descriptors, of chapter 9 of USB 2.0.
 */

use alloc::string::String;

use crate::EndpointType;

pub const DESC_DEVICE: u8 = 0x01;
pub const DESC_CONFIG: u8 = 0x02;
pub const DESC_STRING: u8 = 0x03;
pub const DESC_INTERFACE: u8 = 0x04;
pub const DESC_ENDPOINT: u8 = 0x05;
pub const DESC_DEVICE_QUALIFIER: u8 = 0x06;
pub const DESC_OTHER_SPEED_CONFIG: u8 = 0x07;
pub const DESC_INTERFACE_ASSOCIATION: u8 = 0x0b;

pub const DEVICE_DESC_BYTES: usize = 18;
pub const CONFIG_DESC_BYTES: usize = 9;
pub const INTERFACE_DESC_BYTES: usize = 9;
pub const ENDPOINT_DESC_BYTES: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeviceDescriptor {
    /// In BCD, as `bcd_device`.
    pub usb_version: u16,
    pub class: u8,
    pub subclass: u8,
    pub protocol: u8,
    /// Of the endpoint 0.
    pub max_packet: u8,
    pub vendor_id: u16,
    pub product_id: u16,
    pub bcd_device: u16,
    /// The index of a string, or 0, as the next two.
    pub manufacturer: u8,
    pub product: u8,
    pub serial: u8,
    pub configurations: u8,
}

impl DeviceDescriptor {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let bytes: &[u8; DEVICE_DESC_BYTES] = bytes.first_chunk()?;
        let half = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        (bytes[1] == DESC_DEVICE).then(|| Self {
            usb_version: half(2),
            class: bytes[4],
            subclass: bytes[5],
            protocol: bytes[6],
            max_packet: bytes[7],
            vendor_id: half(8),
            product_id: half(10),
            bcd_device: half(12),
            manufacturer: bytes[14],
            product: bytes[15],
            serial: bytes[16],
            configurations: bytes[17],
        })
    }
}

/// Each descriptor of some that follow one another, from its length on. Ends at
/// the first whose length is wrong.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Descriptors<'a>(&'a [u8]);

impl<'a> Descriptors<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }
}

impl<'a> Iterator for Descriptors<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<&'a [u8]> {
        let len = usize::from(*self.0.first()?);
        let (descriptor, rest) = self.0.split_at_checked(len).filter(|_| len >= 2)?;
        self.0 = rest;
        Some(descriptor)
    }
}

/// A configuration with all its interfaces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Configuration<'a>(&'a [u8]);

impl<'a> Configuration<'a> {
    /// `None` without all that belongs to it.
    pub fn parse(bytes: &'a [u8]) -> Option<Self> {
        let start: &[u8; CONFIG_DESC_BYTES] = bytes.first_chunk()?;
        let total = u16::from_le_bytes([start[2], start[3]]).into();
        let is_valid = usize::from(start[0]) >= CONFIG_DESC_BYTES && start[1] == DESC_CONFIG && total >= start[0].into();
        bytes.get(..total).filter(|_| is_valid).map(Self)
    }

    pub fn bytes(&self) -> &'a [u8] {
        self.0
    }

    pub fn interface_count(&self) -> u8 {
        self.0[4]
    }

    /// What selects it.
    pub fn value(&self) -> u8 {
        self.0[5]
    }

    pub fn attributes(&self) -> u8 {
        self.0[7]
    }

    pub fn max_power_ma(&self) -> u16 {
        u16::from(self.0[8]) * 2
    }

    /// All after that of the configuration itself.
    pub fn descriptors(&self) -> Descriptors<'a> {
        Descriptors(&self.0[self.0[0].into()..])
    }

    /// Each alternate of each interface.
    pub fn interfaces(&self) -> impl Iterator<Item = InterfaceDescriptor<'a>> + use<'a> {
        let mut rest = self.descriptors();
        core::iter::from_fn(move || {
            loop {
                let descriptor = rest.next()?;
                if let Some(interface) = InterfaceDescriptor::parse(descriptor, rest.0) {
                    return Some(interface);
                }
            }
        })
    }

    pub fn interface(&self, number: u8, alternate: u8) -> Option<InterfaceDescriptor<'a>> {
        self.interfaces().find(|interface| (interface.number, interface.alternate) == (number, alternate))
    }
}

/// An alternate of an interface.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InterfaceDescriptor<'a> {
    pub number: u8,
    pub alternate: u8,
    pub class: u8,
    pub subclass: u8,
    pub protocol: u8,
    /// The index of its name, or 0.
    pub string: u8,
    rest: &'a [u8],
}

impl<'a> InterfaceDescriptor<'a> {
    fn parse(bytes: &[u8], rest: &'a [u8]) -> Option<Self> {
        let bytes: &[u8; INTERFACE_DESC_BYTES] = bytes.first_chunk()?;
        (bytes[1] == DESC_INTERFACE).then(|| Self {
            number: bytes[2],
            alternate: bytes[3],
            class: bytes[5],
            subclass: bytes[6],
            protocol: bytes[7],
            string: bytes[8],
            rest,
        })
    }

    /// Those that belong to it: of its class, and its endpoints.
    pub fn descriptors(&self) -> impl Iterator<Item = &'a [u8]> + use<'a> {
        Descriptors(self.rest).take_while(|d| !matches!(d[1], DESC_INTERFACE | DESC_INTERFACE_ASSOCIATION))
    }

    pub fn endpoints(&self) -> impl Iterator<Item = EndpointDescriptor> + use<'a> {
        self.descriptors().filter_map(EndpointDescriptor::parse)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EndpointDescriptor {
    /// With bit 7 set for IN.
    pub address: u8,
    pub attributes: u8,
    /// With the additional packets per microframe in bits 11 and 12.
    pub max_packet: u16,
    pub interval: u8,
}

impl EndpointDescriptor {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let bytes: &[u8; ENDPOINT_DESC_BYTES] = bytes.first_chunk()?;
        (bytes[1] == DESC_ENDPOINT).then(|| Self {
            address: bytes[2],
            attributes: bytes[3],
            max_packet: u16::from_le_bytes([bytes[4], bytes[5]]),
            interval: bytes[6],
        })
    }

    pub fn is_in(&self) -> bool {
        self.address & 0x80 != 0
    }

    pub fn kind(&self) -> EndpointType {
        match self.attributes & 3 {
            0 => EndpointType::Control,
            1 => EndpointType::Isochronous,
            2 => EndpointType::Bulk,
            _ => EndpointType::Interrupt,
        }
    }

    pub fn packet_bytes(&self) -> u16 {
        self.max_packet & 0x7ff
    }

    /// Per microframe, of a periodic endpoint at high speed.
    pub fn packets(&self) -> u8 {
        (self.max_packet >> 11 & 3) as u8 + 1
    }
}

/// The text of a string descriptor, without spaces and zeros at its end. Empty
/// if it is none.
pub fn string(descriptor: &[u8]) -> String {
    let [len, DESC_STRING, ..] = *descriptor else { return String::new() };
    let text = &descriptor[2..usize::from(len).clamp(2, descriptor.len())];
    let units = text.as_chunks().0.iter().map(|unit| u16::from_le_bytes(*unit));
    let text: String = char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect();
    text.trim_end_matches([' ', '\0']).into()
}

#[cfg(test)]
mod tests;
