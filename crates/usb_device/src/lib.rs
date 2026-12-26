/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A USB device stack on the controllers of the HAL: functions composed into
 * one configuration, run by a thread of their own.
 */

#![cfg_attr(target_os = "none", no_std)]

extern crate alloc;

pub mod cdc;
mod descriptors;
mod device;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use core::future::Future;
use core::pin::Pin;

pub use descriptors::ConfigBuilder;
pub use devkit::hal::usb::{DeviceController, EndpointType, Setup, Speed};
pub use device::{Device, Running};

#[derive(Clone, Debug)]
pub struct DeviceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub bcd_device: u16,
    pub manufacturer: String,
    pub product: String,
    pub serial: String,
    pub max_power_ma: u16,
    pub self_powered: bool,
}

impl Default for DeviceInfo {
    fn default() -> Self {
        Self {
            vendor_id: 0,
            product_id: 0,
            bcd_device: 0,
            manufacturer: String::new(),
            product: String::new(),
            serial: String::new(),
            max_power_ma: 100,
            self_powered: false,
        }
    }
}

/// Of the thread that runs the device.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub priority: u32,
    pub stack_size: usize,
    pub core: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Self { priority: 6, stack_size: devkit_config::usb_device::STACK_SIZE as usize, core: None }
    }
}

pub type Task = Pin<Box<dyn Future<Output = ()>>>;

/// A part of the device with interfaces of its own. Everything but `describe`
/// runs on the device's thread.
pub trait Function<C: DeviceController>: Send + Sync + 'static {
    /// Called once for each speed the controller runs at, before the function
    /// is shared, so it must declare the same interfaces and endpoints in the
    /// same order every time.
    fn describe(&mut self, config: &mut ConfigBuilder<'_, C>);

    /// Runs on the device's thread from `start` until the device stops.
    fn run(self: Arc<Self>) -> Option<Task> {
        None
    }

    /// The endpoints of the active alternates are open by then.
    fn configured(&self) {}

    fn unconfigured(&self) {}

    /// The bus has idled for 3 ms while configured: the host suspended it or
    /// the cable is gone, which look the same. Followed by `resumed` or
    /// `unconfigured`.
    fn suspended(&self) {}

    fn resumed(&self) {}

    /// `false` stalls the SET_INTERFACE.
    fn set_alternate(&self, _interface: u8, alternate: u8) -> bool {
        alternate == 0
    }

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
pub struct Endpoint<C> {
    controller: Arc<C>,
    address: u8,
}

impl<C: DeviceController> Endpoint<C> {
    /// With bit 7 set for IN.
    pub fn address(&self) -> u8 {
        self.address
    }

    /// See `DeviceController::write`.
    pub async fn write(&self, data: &[u8], zlp: bool) -> devkit::hal::Result<()> {
        self.controller.write(self.address, data, zlp).await
    }

    /// See `DeviceController::read`.
    pub async fn read(&self, buffer: &mut [u8]) -> devkit::hal::Result<usize> {
        self.controller.read(self.address, buffer).await
    }

    pub fn set_stall(&self, stall: bool) {
        self.controller.set_stall(self.address, stall);
    }
}
