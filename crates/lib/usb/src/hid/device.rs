/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * An interface that sends reports to the host, and takes those it sends.
 */

mod controls;
mod keyboard;
mod mouse;

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU8, Ordering};

use devkit::hal::{Error, Result};
use devkit::sync::{Mutex, Signal};
use devkit::time::Duration;

use super::report::{ReportKind, Reports};
use super::*;
use crate::device::{ConfigBuilder, Endpoint, Function, Task};
use crate::request::*;
use crate::{EndpointType, Setup, Speed};
pub use keyboard::Keyboard;
pub use mouse::Mouse;

const MAX_PACKET: usize = 64;
const MAX_BOOT_REPORT: usize = 8;
const MICROFRAME: Duration = Duration::from_micros(125);
const VERSION: [u8; 2] = [0x11, 0x01];

type Receive = dyn Fn(ReportKind, &[u8]) + Send + Sync;
type Feature = dyn Fn(u8, &mut [u8]) -> Option<usize> + Send + Sync;

/// The reports of hosts that read no report descriptors, which are in the
/// specification. The numbers are those of the interface descriptor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BootProtocol {
    Keyboard = 1,
    Mouse = 2,
}

impl BootProtocol {
    /// Of a report, at least. That of a mouse may have more at its end.
    fn length(self) -> usize {
        match self {
            Self::Keyboard => 8,
            Self::Mouse => 3,
        }
    }
}

/// Any device with a report descriptor. Reports start with their ID, if they
/// have any.
pub struct Hid {
    descriptor: Cow<'static, [u8]>,
    reports: Reports,
    boot_protocol: Option<BootProtocol>,
    interval: Duration,
    receive: Option<Box<Receive>>,
    feature: Option<Box<Feature>>,
    input: Option<Endpoint>,
    output: Option<Endpoint>,
    protocol: AtomicU8,
    /// One report is sent at a time.
    sending: Mutex<()>,
    /// The last one of each ID, for a host that asks for it.
    sent: Mutex<Vec<(u8, Vec<u8>)>>,
    configured: Signal<()>,
}

impl Hid {
    /// `None` if the descriptor is malformed. The host gets no more than 1024
    /// bytes of it.
    pub fn new(descriptor: impl Into<Cow<'static, [u8]>>) -> Option<Self> {
        let descriptor = descriptor.into();
        let reports = Reports::parse(&descriptor)?;
        Some(Self {
            descriptor,
            reports,
            boot_protocol: None,
            interval: Duration::from_millis(1),
            receive: None,
            feature: None,
            input: None,
            output: None,
            protocol: AtomicU8::new(PROTOCOL_REPORT),
            sending: Mutex::new(()),
            sent: Mutex::new(Vec::new()),
            configured: Signal::new(),
        })
    }

    /// Has the device take part in the boot protocol. While `is_boot`, `send`
    /// takes the reports of that, without an ID.
    pub fn boot_protocol(mut self, protocol: BootProtocol) -> Self {
        self.boot_protocol = Some(protocol);
        self
    }

    /// How often the host asks for an input report, 1 ms if not set. It is the
    /// next shorter one that there is, of 1 to 255 ms at full speed and of
    /// 125 us times a power of 2 at high speed.
    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }

    /// Whether the host selected the boot protocol.
    pub fn is_boot(&self) -> bool {
        self.protocol.load(Ordering::Relaxed) != PROTOCOL_REPORT
    }

    /// Calls `receive` with the output and feature reports from the host, on
    /// the device's thread.
    pub fn on_receive(mut self, receive: impl Fn(ReportKind, &[u8]) + Send + Sync + 'static) -> Self {
        self.receive = Some(Box::new(receive));
        self
    }

    /// Calls `feature` for the feature report with this ID, or 0, that the host
    /// asks for, on the device's thread. It returns the length of the report,
    /// or `None` to stall.
    pub fn on_feature(mut self, feature: impl Fn(u8, &mut [u8]) -> Option<usize> + Send + Sync + 'static) -> Self {
        self.feature = Some(Box::new(feature));
        self
    }

    /// Sends an input report of the length that the descriptor says. Returns
    /// once the host has it, or with `Closed` if it has not configured the
    /// device.
    pub async fn send(&self, report: &[u8]) -> Result<()> {
        if let Some(protocol) = self.boot_protocol.filter(|_| self.is_boot()) {
            let is_valid = match protocol {
                BootProtocol::Keyboard => report.len() == protocol.length(),
                BootProtocol::Mouse => (protocol.length()..=MAX_BOOT_REPORT).contains(&report.len()),
            };
            return if is_valid { self.transmit(0, report, false).await } else { Err(Error::InvalidArgument) };
        }
        let (id, _) = self.reports.split(report).ok_or(Error::InvalidArgument)?;
        if self.reports.length(ReportKind::Input, id) != Some(report.len()) {
            return Err(Error::InvalidArgument);
        }
        // The host has room for the longest, and goes on until a packet is not
        // full.
        self.transmit(id, report, report.len() < self.reports.max_length(ReportKind::Input)).await
    }

    async fn transmit(&self, id: u8, report: &[u8], zlp: bool) -> Result<()> {
        let input = self.input.as_ref().ok_or(Error::Closed)?;
        let _sending = self.sending.lock_async().await;
        input.write(report, zlp).await?;
        let mut sent = self.sent.lock();
        sent.retain(|(i, _)| *i != id);
        sent.push((id, report.into()));
        Ok(())
    }

    fn descriptor(&self) -> [u8; 9] {
        let [low, high] = (self.descriptor.len() as u16).to_le_bytes();
        [9, DESC_HID, VERSION[0], VERSION[1], 0, 1, DESC_REPORT, low, high]
    }

    fn get_report(&self, kind: u8, id: u8, data: &mut [u8]) -> Option<usize> {
        if kind == ReportKind::Feature as u8 {
            return self.feature.as_ref()?(id, data);
        }
        if kind != ReportKind::Input as u8 {
            return None;
        }
        if let Some((_, last)) = self.sent.lock().iter().find(|(i, _)| *i == id) {
            return Some(reply(last, data));
        }
        let report = match self.boot_protocol.filter(|_| self.is_boot()) {
            Some(protocol) => vec![0; protocol.length()],
            None => self.reports.length(ReportKind::Input, id).map(|_| self.reports.compose(id, &[], &[]))?,
        };
        Some(reply(&report, data))
    }

    fn set_report(&self, kind: u8, data: &[u8]) -> Option<usize> {
        let kind = [ReportKind::Output, ReportKind::Feature].into_iter().find(|k| *k as u8 == kind)?;
        self.receive.as_ref()?(kind, data);
        Some(0)
    }
}

fn reply(bytes: &[u8], data: &mut [u8]) -> usize {
    let len = bytes.len().min(data.len());
    data[..len].copy_from_slice(&bytes[..len]);
    len
}

impl Function for Hid {
    fn describe(&mut self, config: &mut ConfigBuilder<'_>) {
        // In frames at full speed and in 2^(n - 1) microframes at high.
        let interval = if config.speed() == Speed::High {
            let microframes = self.interval.as_micros() / MICROFRAME.as_micros();
            microframes.clamp(1, 1 << 15).ilog2() as u8 + 1
        } else {
            self.interval.as_millis().clamp(1, 255) as u8
        };
        let [subclass, protocol] = self.boot_protocol.map_or([0, 0], |protocol| [SUBCLASS_BOOT, protocol as u8]);
        config.interface(CLASS_HID, subclass, protocol, "");
        config.append(&self.descriptor());
        let packet = |len: usize| len.clamp(1, MAX_PACKET) as u16;
        let longest = self.reports.max_length(ReportKind::Input).max(self.boot_protocol.map_or(0, |_| MAX_BOOT_REPORT));
        self.input = Some(config.endpoint(EndpointType::Interrupt, true, packet(longest), interval));
        let longest = self.reports.max_length(ReportKind::Output);
        if longest > 0 {
            self.output = Some(config.endpoint(EndpointType::Interrupt, false, packet(longest), interval));
        }
    }

    fn run(self: Arc<Self>) -> Option<Task> {
        self.output.as_ref()?;
        Some(Box::pin(async move {
            let output = self.output.as_ref().unwrap();
            let len = self.reports.max_length(ReportKind::Output);
            let mut report = vec![0; len.next_multiple_of(len.min(MAX_PACKET))];
            loop {
                match output.read(&mut report).await {
                    Ok(len) => {
                        if let Some(receive) = &self.receive {
                            receive(ReportKind::Output, &report[..len]);
                        }
                    }
                    // The endpoint closes before `unconfigured`, which would
                    // never run if this tried again at once.
                    Err(_) => self.configured.wait_async().await,
                }
            }
        }))
    }

    fn configured(&self) {
        self.configured.signal(());
    }

    fn unconfigured(&self) {
        self.protocol.store(PROTOCOL_REPORT, Ordering::Relaxed);
        self.sent.lock().clear();
    }

    fn set_alternate(&self, _interface: u8, alternate: u8) -> bool {
        self.configured.signal(());
        alternate == 0
    }

    fn control(&self, request: &Setup, data: &mut [u8]) -> Option<usize> {
        let [kind, id] = request.value.to_be_bytes();
        match (request.request_type & REQ_TYPE_MASK, request.request) {
            (REQ_TYPE_STANDARD, REQ_GET_DESCRIPTOR) => match kind {
                DESC_REPORT => Some(reply(&self.descriptor, data)),
                DESC_HID => Some(reply(&self.descriptor(), data)),
                _ => None,
            },
            (REQ_TYPE_CLASS, GET_REPORT) => self.get_report(kind, id, data),
            (REQ_TYPE_CLASS, SET_REPORT) => self.set_report(kind, data),
            // Reports are only sent when there is something new.
            (REQ_TYPE_CLASS, SET_IDLE) => (kind == 0).then_some(0),
            (REQ_TYPE_CLASS, GET_IDLE) => Some(reply(&[0], data)),
            (REQ_TYPE_CLASS, GET_PROTOCOL) => {
                self.boot_protocol.map(|_| reply(&[self.protocol.load(Ordering::Relaxed)], data))
            }
            (REQ_TYPE_CLASS, SET_PROTOCOL) if self.boot_protocol.is_some() && request.value <= 1 => {
                self.protocol.store(id, Ordering::Relaxed);
                self.sent.lock().clear();
                Some(0)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
