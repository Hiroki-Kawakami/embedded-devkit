/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The HID interfaces of a device that is plugged in: as `Input`s, or for
 * applications that know the reports.
 */

mod input;

use alloc::sync::Arc;


use devkit::executor::timeout;
use devkit::time::Duration;
use devkit::{IoBuffer, IoSlice, IoSliceMut};
pub use input::register;

use super::report::{ReportKind, Reports};
use super::*;
use crate::Setup;
use crate::descriptor::EndpointDescriptor;
use crate::host::{Device, Endpoint, Error, Interface, Result};
use crate::request::*;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(1);

/// A claimed HID interface. Reports start with their ID, if they have any.
pub struct Hid {
    interface: Interface,
    reports: Arc<Reports>,
    input: Endpoint,
    output: Option<Endpoint>,
}

impl Hid {
    /// `NotFound` if the interface is not HID, `InvalidResponse` if its
    /// descriptors make no sense.
    pub async fn claim(device: &Device, number: u8) -> Result<Self> {
        let configuration = device.configuration();
        let descriptor = configuration.interface(number, 0).filter(|i| i.class == CLASS_HID).ok_or(Error::NotFound)?;
        let is_boot = descriptor.subclass == SUBCLASS_BOOT;
        let len = descriptor.descriptors().find_map(report_descriptor_len).ok_or(Error::InvalidResponse)?;
        let endpoint = |is_in| descriptor.endpoints().find(|e: &EndpointDescriptor| e.is_in() == is_in);
        let (input, output) = (endpoint(true).ok_or(Error::InvalidResponse)?, endpoint(false));

        let interface = device.claim(number)?;
        let mut buffer = IoBuffer::new(len.into())?;
        let request_type = REQ_TYPE_IN | REQ_RECIPIENT_INTERFACE;
        let get = standard(request_type, REQ_GET_DESCRIPTOR, u16::from_be_bytes([DESC_REPORT, 0]), number.into(), len);
        let len = in_time(device.control_in(&get, &mut buffer)).await?;
        let reports = Reports::parse(&buffer[..len]).ok_or(Error::InvalidResponse)?;
        let hid = Self {
            reports: Arc::new(reports),
            input: interface.endpoint(input.address).ok_or(Error::InvalidResponse)?,
            output: output.and_then(|output| interface.endpoint(output.address)),
            interface,
        };
        // Some devices repeat reports until told not to, or refuse to be told.
        accept_stall(in_time(device.control_none(&hid.class(SET_IDLE, 0, 0))).await)?;
        if is_boot {
            accept_stall(in_time(device.control_none(&hid.class(SET_PROTOCOL, PROTOCOL_REPORT.into(), 0))).await)?;
        }
        Ok(hid)
    }

    pub fn device(&self) -> &Device {
        self.interface.device()
    }

    pub fn interface(&self) -> u8 {
        self.interface.number()
    }

    pub fn reports(&self) -> &Reports {
        &self.reports
    }

    /// One with room for any input report, for `read`.
    pub fn buffer(&self) -> Result<IoBuffer> {
        // Whole packets, as a device that sends more than it says would
        // overflow the buffer.
        let packet = usize::from(self.input.descriptor().packet_bytes()).max(1);
        let len = self.reports.max_length(ReportKind::Input).max(1).next_multiple_of(packet);
        Ok(IoBuffer::new(len)?)
    }

    /// Waits for an input report, and returns its length. `buffer` is one of
    /// `buffer`.
    pub async fn read(&self, buffer: impl Into<IoSliceMut<'_>>) -> Result<usize> {
        self.input.read(buffer).await
    }

    /// Has the device go on after a `Stall` of `read`.
    pub async fn clear_halt(&self) -> Result<()> {
        self.input.clear_halt().await
    }

    /// Sends an output report.
    pub async fn write(&self, report: impl Into<IoSlice<'_>>) -> Result<()> {
        let report = report.into();
        match &self.output {
            Some(output) if report.len() < self.reports.max_length(ReportKind::Output) => output.write_to_end(report).await,
            Some(output) => output.write(report).await,
            None => self.set_report(ReportKind::Output, report).await,
        }
    }

    /// Sends a report by a request, which is the only way for feature reports.
    pub async fn set_report(&self, kind: ReportKind, report: impl Into<IoSlice<'_>>) -> Result<()> {
        let report = report.into();
        let (id, _) = self.reports.split(&report).ok_or(Error::InvalidArgument)?;
        let len = report.len().try_into().map_err(|_| Error::InvalidArgument)?;
        let setup = self.class(SET_REPORT, u16::from_be_bytes([kind as u8, id]), len);
        in_time(self.device().control_out(&setup, report)).await
    }

    /// Asks for a report, which starts with `id` unless that is 0. Returns its
    /// length.
    pub async fn get_report(&self, kind: ReportKind, id: u8, buffer: impl Into<IoSliceMut<'_>>) -> Result<usize> {
        let buffer = buffer.into();
        let len = buffer.len().try_into().map_err(|_| Error::InvalidArgument)?;
        let mut setup = self.class(GET_REPORT, u16::from_be_bytes([kind as u8, id]), len);
        setup.request_type |= REQ_TYPE_IN;
        in_time(self.device().control_in(&setup, buffer)).await
    }

    fn class(&self, request: u8, value: u16, length: u16) -> Setup {
        let request_type = REQ_TYPE_CLASS | REQ_RECIPIENT_INTERFACE;
        Setup { request_type, request, value, index: self.interface().into(), length }
    }
}

/// From the HID descriptor, which lists those of the class.
fn report_descriptor_len(descriptor: &[u8]) -> Option<u16> {
    let lengths = descriptor.get(6..).filter(|_| descriptor[1] == DESC_HID)?;
    lengths.as_chunks::<3>().0.iter().find(|[kind, ..]| *kind == DESC_REPORT).map(|[_, low, high]| {
        u16::from_le_bytes([*low, *high])
    })
}

async fn in_time<T>(request: impl Future<Output = Result<T>>) -> Result<T> {
    timeout(REQUEST_TIMEOUT, request).await.map_err(|_| Error::Timeout)?
}

fn accept_stall(result: Result<()>) -> Result<()> {
    if result == Err(Error::Stall) { Ok(()) } else { result }
}
