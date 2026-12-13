/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::{DeviceController, DeviceInfo, Endpoint, EndpointType, Function, Speed};

pub(crate) const DESC_DEVICE: u8 = 0x01;
pub(crate) const DESC_CONFIG: u8 = 0x02;
pub(crate) const DESC_STRING: u8 = 0x03;
const DESC_INTERFACE: u8 = 0x04;
const DESC_ENDPOINT: u8 = 0x05;
pub(crate) const DESC_DEVICE_QUALIFIER: u8 = 0x06;
pub(crate) const DESC_OTHER_SPEED_CONFIG: u8 = 0x07;
const DESC_INTERFACE_ASSOCIATION: u8 = 0x0b;

pub(crate) const EP0_MAX_PACKET: u8 = 64;
const BCD_USB: u16 = 0x0200;
const MAX_ENDPOINT_NUMBER: u8 = 15;
const INTERFACE_DESC_BYTES: usize = 9;
const CONFIG_DESC_BYTES: usize = 9;
const IAD_BYTES: usize = 8;
const STRING_DESC_MAX_BYTES: usize = 254;
const CLASS_MISC: u8 = 0xef;
const SUBCLASS_COMMON: u8 = 0x02;
const PROTOCOL_IAD: u8 = 0x01;
const CONFIG_ATTR_RESERVED: u8 = 0x80;
const CONFIG_ATTR_SELF_POWERED: u8 = 0x40;
const LANG_ID_ENGLISH_US: u16 = 0x0409;

#[derive(Clone, Copy)]
pub(crate) struct EndpointInfo {
    pub address: u8,
    pub kind: EndpointType,
    pub max_packet: u16,
    pub interval: u8,
    pub interface: u8,
    pub alternate: u8,
}

/// The configuration at one speed, after the header.
#[derive(Default)]
pub(crate) struct SpeedConfig {
    pub bytes: Vec<u8>,
    pub endpoints: Vec<EndpointInfo>,
    pub interfaces: u8,
    next_in: u8,
    next_out: u8,
    interface_offset: usize,
    interface: u8,
    alternate: u8,
    association: Option<[u8; 3]>,
    error: bool,
}

/// What a function declares in `describe`. Interfaces, endpoints and strings
/// are numbered here, and lengths and counts filled in. A function with more
/// than one interface gets an interface association in front.
pub struct ConfigBuilder<'a, C> {
    speed: Speed,
    config: &'a mut SpeedConfig,
    strings: &'a mut Vec<String>,
    controller: &'a Arc<C>,
}

impl<C: DeviceController> ConfigBuilder<'_, C> {
    pub fn speed(&self) -> Speed {
        self.speed
    }

    /// Opens alternate 0 of a new interface, and returns its number.
    pub fn interface(&mut self, class: u8, subclass: u8, protocol: u8, name: &str) -> u8 {
        let number = self.config.interfaces;
        self.config.interfaces += 1;
        let name = self.string(name);
        self.put_interface(number, 0, [class, subclass, protocol], name);
        number
    }

    /// Endpoints that follow belong to this alternate.
    pub fn alternate(&mut self, interface: u8, alternate: u8, class: u8, subclass: u8, protocol: u8, name: &str) {
        if interface >= self.config.interfaces {
            devkit::error!("alternate of interface {interface}, which is not declared");
            self.config.error = true;
            return;
        }
        let name = self.string(name);
        self.put_interface(interface, alternate, [class, subclass, protocol], name);
    }

    /// An endpoint of the alternate declared last, with the next free number.
    pub fn endpoint(&mut self, kind: EndpointType, input: bool, max_packet: u16, interval: u8) -> Endpoint<C> {
        let config = &mut *self.config;
        let next = if input { &mut config.next_in } else { &mut config.next_out };
        if config.interfaces == 0 || *next > MAX_ENDPOINT_NUMBER {
            devkit::error!("an endpoint without an interface, or beyond {MAX_ENDPOINT_NUMBER}");
            config.error = true;
            return Endpoint { controller: self.controller.clone(), address: 0 };
        }
        let address = *next | if input { 0x80 } else { 0 };
        *next += 1;
        let [low, high] = max_packet.to_le_bytes();
        config.bytes.extend_from_slice(&[7, DESC_ENDPOINT, address, kind as u8, low, high, interval]);
        config.bytes[config.interface_offset + 4] += 1;
        config.endpoints.push(EndpointInfo {
            address,
            kind,
            max_packet,
            interval,
            interface: config.interface,
            alternate: config.alternate,
        });
        Endpoint { controller: self.controller.clone(), address }
    }

    /// The class that the interface association names, when it is not that of
    /// the function's first interface.
    pub fn association(&mut self, class: u8, subclass: u8, protocol: u8) {
        self.config.association = Some([class, subclass, protocol]);
    }

    /// Bytes of a descriptor of the function's own, such as a class-specific one.
    pub fn append(&mut self, data: &[u8]) {
        self.config.bytes.extend_from_slice(data);
    }

    /// The index of a string descriptor of `text`, or 0 for an empty one.
    pub fn string(&mut self, text: &str) -> u8 {
        intern(self.strings, text)
    }

    fn put_interface(&mut self, number: u8, alternate: u8, class: [u8; 3], name: u8) {
        let config = &mut *self.config;
        config.interface_offset = config.bytes.len();
        config.interface = number;
        config.alternate = alternate;
        config.bytes.extend_from_slice(&[
            INTERFACE_DESC_BYTES as u8,
            DESC_INTERFACE,
            number,
            alternate,
            0,
            class[0],
            class[1],
            class[2],
            name,
        ]);
    }
}

fn intern(strings: &mut Vec<String>, text: &str) -> u8 {
    if text.is_empty() {
        return 0;
    }
    if let Some(i) = strings.iter().position(|s| s == text) {
        return (i + 1) as u8;
    }
    if strings.len() >= 255 {
        devkit::error!("more than 255 strings");
        return 0;
    }
    strings.push(String::from(text));
    strings.len() as u8
}

pub(crate) struct Descriptors {
    pub info: DeviceInfo,
    /// By `Speed`; the high-speed one only for controllers that run at it.
    pub configs: [SpeedConfig; 2],
    pub strings: Vec<String>,
    /// By interface: the index of its function.
    pub owners: Vec<usize>,
    pub has_association: bool,
}

pub(crate) fn speeds<C: DeviceController>() -> &'static [Speed] {
    match C::SPEED {
        Speed::Full => &[Speed::Full],
        Speed::High => &[Speed::Full, Speed::High],
    }
}

impl Descriptors {
    pub fn new(info: DeviceInfo) -> Self {
        let mut strings = Vec::new();
        for text in [&info.manufacturer, &info.product, &info.serial] {
            intern(&mut strings, text);
        }
        let config = || SpeedConfig { next_in: 1, next_out: 1, ..SpeedConfig::default() };
        Self { info, configs: [config(), config()], strings, owners: Vec::new(), has_association: false }
    }

    /// Has `function`, the one of index `owner`, declare itself at each speed.
    /// `false` if it declared something wrong.
    pub fn describe<C: DeviceController>(
        &mut self,
        function: &mut dyn Function<C>,
        owner: usize,
        controller: &Arc<C>,
    ) -> bool {
        let mut counts = [0; 2];
        for &speed in speeds::<C>() {
            let config = &mut self.configs[speed as usize];
            let start = config.bytes.len();
            let first = config.interfaces;
            config.association = None;
            let mut builder = ConfigBuilder { speed, config, strings: &mut self.strings, controller };
            function.describe(&mut builder);
            let config = &mut self.configs[speed as usize];
            if config.error {
                return false;
            }
            let count = config.interfaces - first;
            counts[speed as usize] = count;
            if count < 2 {
                continue;
            }
            let Some(class) = config.association.or_else(|| first_interface_class(&config.bytes[start..])) else {
                return false;
            };
            let iad = [IAD_BYTES as u8, DESC_INTERFACE_ASSOCIATION, first, count, class[0], class[1], class[2], 0];
            config.bytes.splice(start..start, iad);
            self.has_association = true;
        }
        if C::SPEED == Speed::High && counts[0] != counts[1] {
            devkit::error!("a function declared different interfaces at each speed");
            return false;
        }
        self.owners.resize(self.owners.len() + counts[0] as usize, owner);
        true
    }

    pub fn device(&self) -> [u8; 18] {
        let info = &self.info;
        let [class, subclass, protocol] = self.device_class();
        let mut d = [0; 18];
        d[0] = 18;
        d[1] = DESC_DEVICE;
        d[2..4].copy_from_slice(&BCD_USB.to_le_bytes());
        d[4..8].copy_from_slice(&[class, subclass, protocol, EP0_MAX_PACKET]);
        d[8..10].copy_from_slice(&info.vendor_id.to_le_bytes());
        d[10..12].copy_from_slice(&info.product_id.to_le_bytes());
        d[12..14].copy_from_slice(&info.bcd_device.to_le_bytes());
        d[14..18].copy_from_slice(&[self.index(&info.manufacturer), self.index(&info.product), self.index(&info.serial), 1]);
        d
    }

    pub fn qualifier(&self) -> [u8; 10] {
        let [class, subclass, protocol] = self.device_class();
        let [low, high] = BCD_USB.to_le_bytes();
        [10, DESC_DEVICE_QUALIFIER, low, high, class, subclass, protocol, EP0_MAX_PACKET, 1, 0]
    }

    pub fn config(&self, speed: Speed, kind: u8) -> Vec<u8> {
        let config = &self.configs[speed as usize];
        let total = CONFIG_DESC_BYTES + config.bytes.len();
        let mut attributes = CONFIG_ATTR_RESERVED;
        if self.info.self_powered {
            attributes |= CONFIG_ATTR_SELF_POWERED;
        }
        let mut bytes = Vec::with_capacity(total);
        bytes.extend_from_slice(&[CONFIG_DESC_BYTES as u8, kind]);
        bytes.extend_from_slice(&(total as u16).to_le_bytes());
        bytes.extend_from_slice(&[config.interfaces, 1, 0, attributes, (self.info.max_power_ma / 2).min(250) as u8]);
        bytes.extend_from_slice(&config.bytes);
        bytes
    }

    pub fn largest(&self) -> usize {
        let configs = self.configs.iter().map(|c| CONFIG_DESC_BYTES + c.bytes.len());
        configs.fold(STRING_DESC_MAX_BYTES, usize::max)
    }

    /// String descriptor `index`, 0 being the list of languages, into `out`.
    /// Returns its length, or 0 if there is no such string.
    pub fn string(&self, index: u8, out: &mut [u8]) -> usize {
        if out.len() < 4 {
            return 0;
        }
        if index == 0 {
            let [low, high] = LANG_ID_ENGLISH_US.to_le_bytes();
            out[..4].copy_from_slice(&[4, DESC_STRING, low, high]);
            return 4;
        }
        let Some(text) = self.strings.get(index as usize - 1) else {
            return 0;
        };
        let limit = out.len().min(STRING_DESC_MAX_BYTES);
        let mut length = 2;
        let mut units = [0; 2];
        for c in text.chars() {
            let units = c.encode_utf16(&mut units);
            if length + units.len() * 2 > limit {
                break;
            }
            for unit in units {
                out[length..length + 2].copy_from_slice(&unit.to_le_bytes());
                length += 2;
            }
        }
        out[0] = length as u8;
        out[1] = DESC_STRING;
        length
    }

    fn index(&self, text: &str) -> u8 {
        match self.strings.iter().position(|s| s == text) {
            Some(i) if !text.is_empty() => (i + 1) as u8,
            _ => 0,
        }
    }

    fn device_class(&self) -> [u8; 3] {
        if self.has_association { [CLASS_MISC, SUBCLASS_COMMON, PROTOCOL_IAD] } else { [0; 3] }
    }
}

fn first_interface_class(bytes: &[u8]) -> Option<[u8; 3]> {
    let mut pos = 0;
    while pos + INTERFACE_DESC_BYTES <= bytes.len() && bytes[pos] > 0 {
        if bytes[pos + 1] == DESC_INTERFACE {
            return Some([bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]);
        }
        pos += bytes[pos] as usize;
    }
    None
}

pub(crate) fn has_alternate(config: &SpeedConfig, interface: u8, alternate: u8) -> bool {
    let bytes = &config.bytes;
    let mut pos = 0;
    while pos + 4 <= bytes.len() && bytes[pos] > 0 {
        if bytes[pos + 1] == DESC_INTERFACE && bytes[pos + 2] == interface && bytes[pos + 3] == alternate {
            return true;
        }
        pos += bytes[pos] as usize;
    }
    false
}

#[cfg(test)]
mod tests;
