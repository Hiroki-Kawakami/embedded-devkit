/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::string::String;

use devkit::device::usb::AnyHostController;
use devkit::hal::usb::PipeConfig;
use devkit::time::Duration;
use devkit::{IoBuffer, executor, warn};

use super::device::{ControlPipe, Device, Identity};
use super::{Error, Result};
use crate::descriptor::*;
use crate::request::*;
use crate::{EndpointType, Speed};

const ATTEMPTS: usize = 3;
const RETRY_DELAY: Duration = Duration::from_millis(100);
/// For the device to answer at its address. USB 2.0 has 2 ms.
const ADDRESS_RECOVERY: Duration = Duration::from_millis(10);
const MAX_ADDRESS: u8 = 127;
const BUFFER: usize = 4096;
const STRING_BYTES: u16 = 255;
/// How much of the device descriptor tells the packets of the endpoint 0.
const DEVICE_START_BYTES: u16 = 8;

pub(super) struct Enumerator {
    controller: AnyHostController,
    last_address: u8,
}

impl Enumerator {
    pub fn new(controller: AnyHostController) -> Self {
        Self { controller, last_address: 0 }
    }

    pub async fn enumerate(&mut self) -> Result<Device> {
        let mut attempt = 1;
        loop {
            // Some devices need a second reset before SET_ADDRESS, and some never
            // answer after one.
            match self.attempt(attempt == 2).await {
                Err(error) if error != Error::NoDevice && attempt < ATTEMPTS => {
                    warn!("usb: attempt {attempt} to enumerate a device failed: {error:?}");
                    executor::sleep(RETRY_DELAY).await;
                    attempt += 1;
                }
                result => return result,
            }
        }
    }

    fn open(&self, address: u8, speed: Speed, max_packet: u16) -> Result<ControlPipe> {
        let config = PipeConfig {
            address,
            speed,
            split: None,
            endpoint: 0,
            kind: EndpointType::Control,
            max_packet,
            interval: 0,
        };
        Ok(ControlPipe::new(self.controller.clone(), self.controller.open(&config)?))
    }

    async fn attempt(&mut self, resets_twice: bool) -> Result<Device> {
        let mut buffer = IoBuffer::new(BUFFER)?;
        let mut speed = self.controller.reset().await?;
        let pipe = self.open(0, speed, if speed == Speed::Low { 8 } else { 64 })?;
        let start = pipe.descriptor(&mut buffer, DESC_DEVICE, 0, 0, DEVICE_START_BYTES).await?;
        let max_packet = match *start {
            [_, DESC_DEVICE, _, _, _, _, _, size @ (8 | 16 | 32 | 64)] => size.into(),
            _ => return Err(Error::InvalidResponse),
        };
        drop(pipe);
        if resets_twice {
            speed = self.controller.reset().await?;
        }

        let pipe = self.open(0, speed, max_packet)?;
        self.last_address = self.last_address % MAX_ADDRESS + 1;
        let address = self.last_address;
        pipe.request(standard(REQ_RECIPIENT_DEVICE, REQ_SET_ADDRESS, address.into(), 0, 0)).await?;
        drop(pipe);
        executor::sleep(ADDRESS_RECOVERY).await;

        let pipe = self.open(address, speed, max_packet)?;
        let bytes = pipe.descriptor(&mut buffer, DESC_DEVICE, 0, 0, DEVICE_DESC_BYTES as u16).await?;
        let descriptor = DeviceDescriptor::parse(bytes).ok_or(Error::InvalidResponse)?;
        let start = pipe.descriptor(&mut buffer, DESC_CONFIG, 0, 0, CONFIG_DESC_BYTES as u16).await?;
        let total = match *start {
            [_, _, low, high, ..] => u16::from_le_bytes([low, high]),
            _ => return Err(Error::InvalidResponse),
        };
        if usize::from(total) > BUFFER {
            warn!("usb: the configuration of a device has {total} bytes");
            return Err(Error::InvalidResponse);
        }
        let bytes = pipe.descriptor(&mut buffer, DESC_CONFIG, 0, 0, total).await?;
        let configuration = Configuration::parse(bytes).ok_or(Error::InvalidResponse)?;
        let (value, configuration) = (configuration.value(), configuration.bytes().to_vec());

        let strings = [descriptor.manufacturer, descriptor.product, descriptor.serial];
        let [manufacturer, product, serial] = strings_of(&pipe, &mut buffer, strings).await?;
        pipe.request(standard(REQ_RECIPIENT_DEVICE, REQ_SET_CONFIGURATION, value.into(), 0, 0)).await?;
        let identity = Identity { address, speed, descriptor, configuration, manufacturer, product, serial };
        Ok(Device::new(identity, pipe))
    }
}

/// Empty where the device has none, or does not give it.
async fn strings_of(pipe: &ControlPipe, buffer: &mut IoBuffer, indices: [u8; 3]) -> Result<[String; 3]> {
    let mut strings = [const { String::new() }; 3];
    if indices == [0; 3] {
        return Ok(strings);
    }
    let language = match optional(pipe.descriptor(buffer, DESC_STRING, 0, 0, STRING_BYTES).await)? {
        Some([_, DESC_STRING, low, high, ..]) => u16::from_le_bytes([*low, *high]),
        _ => return Ok(strings),
    };
    for (out, index) in strings.iter_mut().zip(indices) {
        if index != 0
            && let Some(bytes) = optional(pipe.descriptor(buffer, DESC_STRING, index, language, STRING_BYTES).await)?
        {
            *out = string(bytes);
        }
    }
    Ok(strings)
}

fn optional<T>(result: Result<T>) -> Result<Option<T>> {
    match result {
        Err(Error::NoDevice) => Err(Error::NoDevice),
        result => Ok(result.ok()),
    }
}
