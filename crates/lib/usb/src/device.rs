/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A port as a device: functions composed into one configuration, run by a
 * thread of their own.
 */

mod descriptors;
mod stack;

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::future::Future;
use core::pin::Pin;

pub use descriptors::ConfigBuilder;
use descriptors::{EndpointInfo, Opened};
use devkit::device::usb::Controller;
pub use devkit::device::usb::DeviceInfo;
pub use stack::{Device, Running};

use crate::Setup;

pub type Task = Pin<Box<dyn Future<Output = ()>>>;

/// A part of the device with interfaces of its own. Everything but `describe`
/// runs on the device's thread.
pub trait Function: Send + Sync + 'static {
    /// Called once for each speed the controller runs at, before the function
    /// is shared, so it must declare the same interfaces and endpoints in the
    /// same order every time.
    fn describe(&mut self, config: &mut ConfigBuilder<'_>);

    /// Runs on the device's thread from `start` until the device stops.
    fn run(self: Arc<Self>) -> Option<Task> {
        None
    }

    /// The endpoints of the active alternates are open by then.
    fn configured(&self) {}

    fn unconfigured(&self) {}

    /// The bus has idled for 3 ms while configured: the host suspended it, or
    /// is gone if the port cannot tell. Followed by `resumed` or
    /// `unconfigured`.
    fn suspended(&self) {}

    fn resumed(&self) {}

    /// `false` stalls the SET_INTERFACE.
    fn set_alternate(&self, _interface: u8, alternate: u8) -> bool {
        alternate == 0
    }

    /// The host had this endpoint go on after a stall. `set_stall` stalls it
    /// again before the host sends anything else.
    fn halt_cleared(&self, _address: u8) {}

    /// Class and vendor requests to the function's interfaces or endpoints,
    /// those to the device that no function before took, and standard
    /// GET_DESCRIPTOR to its interfaces. For a request from the host, `data`
    /// has what it sent; for one to it, `data` is the room for the reply.
    /// Returns the length of the reply, which is ignored for a request from
    /// the host, or `None` to stall.
    fn control(&self, _request: &Setup, _data: &mut [u8]) -> Option<usize> {
        None
    }
}

/// An endpoint of a function, for one transfer at a time. Transfers fail with
/// `Closed` while it is not in the active configuration.
pub struct Endpoint {
    controller: Controller,
    address: u8,
    opened: Opened,
}

impl Endpoint {
    /// With bit 7 set for IN.
    pub fn address(&self) -> u8 {
        self.address
    }

    /// See `hal::usb::DeviceController::write`.
    pub async fn write(&self, data: &[u8], zlp: bool) -> devkit::hal::Result<()> {
        self.controller.write(self.address, data, zlp).await
    }

    /// See `hal::usb::DeviceController::read`.
    pub async fn read(&self, buffer: &mut [u8]) -> devkit::hal::Result<usize> {
        self.controller.read(self.address, buffer).await
    }

    pub fn set_stall(&self, stall: bool) {
        self.controller.set_stall(self.address, stall);
    }

    /// At the speed of the bus, or 0 while transfers fail with `Closed`.
    pub fn max_packet(&self) -> usize {
        self.info().map_or(0, |info| info.max_packet.into())
    }

    /// Ends a transfer with `Closed`, also one whose future was dropped, and
    /// starts with DATA0 and without a stall. For the device's thread.
    pub fn restart(&self) {
        let Some(info) = self.info() else { return };
        self.controller.close(self.address);
        if let Err(error) = self.controller.open(self.address, info.kind, info.max_packet, info.interval) {
            devkit::error!("endpoint {:#04x}: {error:?}", self.address);
        }
    }

    fn info(&self) -> Option<EndpointInfo> {
        self.opened.lock().iter().find(|info| info.address == self.address).copied()
    }
}
