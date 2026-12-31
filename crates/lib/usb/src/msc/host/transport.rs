/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands to the units of an interface, one at a time.
 */

use devkit::executor::timeout;
use devkit::time::Duration;
use devkit::{IoBuffer, IoSlice, IoSliceMut};

use super::super::scsi::{REQUEST_SENSE, SENSE_BYTES, Sense};
use super::*;
use crate::Setup;
use crate::host::{Endpoint, Interface};
use crate::request::*;

/// A disk may have to start turning.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    Usb(Error),
    /// The unit refused the command.
    Sense(Sense),
}

impl From<Error> for Fault {
    fn from(error: Error) -> Self {
        Self::Usb(error)
    }
}

pub enum Data<'a> {
    None,
    In(IoSliceMut<'a>),
    Out(IoSlice<'a>),
}

impl Data<'_> {
    fn len(&self) -> usize {
        match self {
            Self::None => 0,
            Self::In(buffer) => buffer.len(),
            Self::Out(data) => data.len(),
        }
    }
}

pub struct Transport {
    interface: Interface,
    input: Endpoint,
    output: Endpoint,
    command: IoBuffer,
    /// Has room for a packet, since the device can only send whole ones.
    status: IoBuffer,
    tag: u32,
    /// Where the device is in a transfer is not known: it failed, or its future
    /// was dropped.
    is_unsure: bool,
}

impl Transport {
    pub fn claim(device: &Device, number: u8) -> Result<Self> {
        let interface = device.claim(number)?;
        let configuration = device.configuration();
        let descriptor = configuration.interface(number, 0).ok_or(Error::NotFound)?;
        let endpoint = |is_in| {
            let descriptor =
                descriptor.endpoints().find(|e| e.is_in() == is_in && e.kind() == crate::EndpointType::Bulk);
            descriptor.and_then(|e| interface.endpoint(e.address)).ok_or(Error::InvalidResponse)
        };
        let (input, output) = (endpoint(true)?, endpoint(false)?);
        let packet = usize::from(input.descriptor().max_packet).max(STATUS_BYTES);
        Ok(Self {
            input,
            output,
            interface,
            command: IoBuffer::new(COMMAND_BYTES)?,
            status: IoBuffer::new(packet)?,
            tag: 0,
            is_unsure: false,
        })
    }

    fn request(&self, request_type: u8, request: u8, length: u16) -> Setup {
        let request_type = request_type | REQ_TYPE_CLASS | REQ_RECIPIENT_INTERFACE;
        Setup { request_type, request, value: 0, index: self.interface.number().into(), length }
    }

    /// The number of the last unit.
    pub async fn last_unit(&mut self) -> Result<u8> {
        let get = self.request(REQ_TYPE_IN, REQ_GET_MAX_LUN, 1);
        let device = self.interface.device().clone();
        match timeout(REQUEST_TIMEOUT, device.control_in(&get, self.status.slice_mut(..1))).await {
            Ok(Ok(1)) => Ok(self.status[0].min(15)),
            Ok(Err(Error::NoDevice)) => Err(Error::NoDevice),
            // One with a single unit need not answer.
            _ => Ok(0),
        }
    }

    /// Runs a command, and returns how much of `data` was moved.
    pub async fn run(&mut self, unit: u8, block: &[u8], data: Data<'_>) -> core::result::Result<usize, Fault> {
        let (status, moved) = self.transfer(unit, block, data).await?;
        match status.result {
            CommandResult::Passed => Ok(moved),
            _ => Err(Fault::Sense(self.sense(unit).await?)),
        }
    }

    async fn sense(&mut self, unit: u8) -> Result<Sense> {
        let mut buffer = IoBuffer::new(SENSE_BYTES)?;
        let block = [REQUEST_SENSE, 0, 0, 0, SENSE_BYTES as u8, 0];
        let (_, moved) = self.transfer(unit, &block, Data::In(buffer.slice_mut(..))).await?;
        Sense::parse(&buffer[..moved]).ok_or(Error::InvalidResponse)
    }

    async fn transfer(&mut self, unit: u8, block: &[u8], data: Data<'_>) -> Result<(Status, usize)> {
        if self.is_unsure {
            timeout(REQUEST_TIMEOUT, self.reset()).await.map_err(|_| Error::Timeout)??;
        }
        self.is_unsure = true;
        let result = timeout(COMMAND_TIMEOUT, self.stages(unit, block, data)).await.map_err(|_| Error::Timeout)??;
        self.is_unsure = false;
        Ok(result)
    }

    async fn stages(&mut self, unit: u8, block: &[u8], data: Data<'_>) -> Result<(Status, usize)> {
        self.tag = self.tag.wrapping_add(1);
        let length = data.len();
        let mut command = Command {
            tag: self.tag,
            length: length as u32,
            is_in: matches!(data, Data::In(_)),
            lun: unit,
            block: [0; 16],
            block_len: block.len() as u8,
        };
        command.block[..block.len()].copy_from_slice(block);
        self.command.copy_from_slice(&command.to_bytes());
        self.output.write(&self.command).await?;

        // A device that has less, or takes less, halts the endpoint. How much
        // was moved until then is only in the status.
        let moved = match data {
            Data::None => 0,
            Data::In(buffer) => match self.input.read(buffer).await {
                Err(Error::Stall) => {
                    self.input.clear_halt().await?;
                    length
                }
                result => result?,
            },
            Data::Out(data) => {
                match self.output.write(data).await {
                    Err(Error::Stall) => self.output.clear_halt().await?,
                    result => result?,
                }
                length
            }
        };
        let status = self.status().await?;
        if status.residue > command.length || status.result == CommandResult::PhaseError {
            return Err(Error::InvalidResponse);
        }
        Ok((status, moved.min(length - status.residue as usize)))
    }

    async fn status(&mut self) -> Result<Status> {
        let mut result = self.input.read(&mut self.status).await;
        if result == Err(Error::Stall) {
            self.input.clear_halt().await?;
        }
        // The data may also have ended with an empty packet.
        if matches!(result, Err(Error::Stall) | Ok(0)) {
            result = self.input.read(&mut self.status).await;
        }
        let status = Status::parse(&self.status[..result?]).ok_or(Error::InvalidResponse)?;
        if status.tag == self.tag { Ok(status) } else { Err(Error::InvalidResponse) }
    }

    async fn reset(&self) -> Result<()> {
        let device = self.interface.device();
        device.control_none(&self.request(0, REQ_RESET, 0)).await?;
        self.input.clear_halt().await?;
        self.output.clear_halt().await
    }
}
