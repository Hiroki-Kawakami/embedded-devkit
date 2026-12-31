/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * USB ports, each taken for a role that it can have.
 */

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use core::any::Any;
use core::future::Future;
use core::pin::Pin;

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, Error, Result};
use crate::hal;
use crate::hal::usb::{DeviceController, EndpointType, Event, Speed};

mod host;

pub use host::{AnyHostController, HostPort, HostRole};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Info {
    /// What the port is as a device to a host, if it can be one.
    pub device: Option<DeviceRole>,
    /// What it is as a host to devices, if it can be one.
    pub host: Option<HostRole>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DeviceRole {
    /// The fastest it runs at.
    pub speed: Speed,
    /// Whether it can tell that a host is attached or gone. If not, a host that
    /// is gone looks as one that suspended the device.
    pub detects_attach: bool,
}

/// What a device tells the host about itself.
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

pub trait Driver: Any + Send + Sync {
    fn info(&self) -> &Info;

    /// Takes the port as a device, not connected yet, until the controller is
    /// dropped. `InUse` while it is taken. From a thread.
    fn device(&self) -> hal::Result<DevicePort> {
        Err(hal::Error::Unsupported)
    }

    /// Takes the port as a host, not started yet, in the same way. If the port
    /// powers its devices, that is from the start of the controller to its stop.
    fn host(&self) -> hal::Result<HostPort> {
        Err(hal::Error::Unsupported)
    }
}

/// A port that was taken as a device.
pub struct DevicePort {
    pub controller: Controller,
    /// That of the board, which an application may change.
    pub info: DeviceInfo,
}

/// A device controller of any type. Clones are of the same one, which is
/// dropped with the last of them.
#[derive(Clone)]
pub struct Controller(Arc<dyn DynController>);

type Operation<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

trait DynController: Send + Sync {
    fn speed(&self) -> Speed;
    fn connect(&self);
    fn disconnect(&self);
    fn is_attached(&self) -> Option<bool>;
    fn event(&self) -> Operation<'_, Event>;
    fn control_in<'a>(&'a self, data: &'a [u8], zlp: bool) -> Operation<'a, hal::Result<()>>;
    fn control_out<'a>(&'a self, buffer: &'a mut [u8]) -> Operation<'a, hal::Result<usize>>;
    fn control_ack(&self);
    fn control_stall(&self);
    fn set_address(&self, address: u8);
    fn open(&self, address: u8, kind: EndpointType, max_packet: u16, interval: u8) -> hal::Result<()>;
    fn close(&self, address: u8);
    fn set_stall(&self, address: u8, stall: bool);
    fn is_stalled(&self, address: u8) -> bool;
    fn write<'a>(&'a self, address: u8, data: &'a [u8], zlp: bool) -> Operation<'a, hal::Result<()>>;
    fn read<'a>(&'a self, address: u8, buffer: &'a mut [u8]) -> Operation<'a, hal::Result<usize>>;
}

struct Bound<C>(C);

impl<C: DeviceController> DynController for Bound<C> {
    fn speed(&self) -> Speed {
        C::SPEED
    }

    fn connect(&self) {
        self.0.connect();
    }

    fn disconnect(&self) {
        self.0.disconnect();
    }

    fn is_attached(&self) -> Option<bool> {
        self.0.is_attached()
    }

    fn event(&self) -> Operation<'_, Event> {
        Box::pin(self.0.event())
    }

    fn control_in<'a>(&'a self, data: &'a [u8], zlp: bool) -> Operation<'a, hal::Result<()>> {
        Box::pin(self.0.control_in(data, zlp))
    }

    fn control_out<'a>(&'a self, buffer: &'a mut [u8]) -> Operation<'a, hal::Result<usize>> {
        Box::pin(self.0.control_out(buffer))
    }

    fn control_ack(&self) {
        self.0.control_ack();
    }

    fn control_stall(&self) {
        self.0.control_stall();
    }

    fn set_address(&self, address: u8) {
        self.0.set_address(address);
    }

    fn open(&self, address: u8, kind: EndpointType, max_packet: u16, interval: u8) -> hal::Result<()> {
        self.0.open(address, kind, max_packet, interval)
    }

    fn close(&self, address: u8) {
        self.0.close(address);
    }

    fn set_stall(&self, address: u8, stall: bool) {
        self.0.set_stall(address, stall);
    }

    fn is_stalled(&self, address: u8) -> bool {
        self.0.is_stalled(address)
    }

    fn write<'a>(&'a self, address: u8, data: &'a [u8], zlp: bool) -> Operation<'a, hal::Result<()>> {
        Box::pin(self.0.write(address, data, zlp))
    }

    fn read<'a>(&'a self, address: u8, buffer: &'a mut [u8]) -> Operation<'a, hal::Result<usize>> {
        Box::pin(self.0.read(address, buffer))
    }
}

/// See `DeviceController` for what these do.
impl Controller {
    pub fn new<C: DeviceController>(controller: C) -> Self {
        Self(Arc::new(Bound(controller)))
    }

    pub fn speed(&self) -> Speed {
        self.0.speed()
    }

    pub fn connect(&self) {
        self.0.connect();
    }

    pub fn disconnect(&self) {
        self.0.disconnect();
    }

    pub fn is_attached(&self) -> Option<bool> {
        self.0.is_attached()
    }

    pub async fn event(&self) -> Event {
        self.0.event().await
    }

    pub async fn control_in(&self, data: &[u8], zlp: bool) -> hal::Result<()> {
        self.0.control_in(data, zlp).await
    }

    pub async fn control_out(&self, buffer: &mut [u8]) -> hal::Result<usize> {
        self.0.control_out(buffer).await
    }

    pub fn control_ack(&self) {
        self.0.control_ack();
    }

    pub fn control_stall(&self) {
        self.0.control_stall();
    }

    pub fn set_address(&self, address: u8) {
        self.0.set_address(address);
    }

    pub fn open(&self, address: u8, kind: EndpointType, max_packet: u16, interval: u8) -> hal::Result<()> {
        self.0.open(address, kind, max_packet, interval)
    }

    pub fn close(&self, address: u8) {
        self.0.close(address);
    }

    pub fn set_stall(&self, address: u8, stall: bool) {
        self.0.set_stall(address, stall);
    }

    pub fn is_stalled(&self, address: u8) -> bool {
        self.0.is_stalled(address)
    }

    pub async fn write(&self, address: u8, data: &[u8], zlp: bool) -> hal::Result<()> {
        self.0.write(address, data, zlp).await
    }

    pub async fn read(&self, address: u8, buffer: &mut [u8]) -> hal::Result<usize> {
        self.0.read(address, buffer).await
    }
}

pub enum UsbClass {}

impl DeviceClass for UsbClass {
    type Dyn = dyn Driver;
    type Info<'a> = &'a Info;

    fn info(driver: &Self::Dyn) -> &Info {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver
    }
}

impl<T: Driver> Cast<T> for UsbClass {
    fn cast(entry: Arc<Entry<Self, T>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(_entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async {})
    }
}

pub type UsbPort = Device<UsbClass>;

impl UsbPort {
    pub fn register<T: Driver>(driver: T) -> Self {
        registry::register(driver, |_| {})
    }

    /// Takes the port as a device to a host, until what is returned is dropped.
    /// The hardware is not touched before. `InUse` while it is taken,
    /// `Unsupported` if it cannot be one. From a thread.
    pub fn device(&self) -> Result<DevicePort> {
        self.live()?.device().map_err(taking)
    }

    /// Takes the port as a host to devices, as `device` does.
    pub fn host(&self) -> Result<HostPort> {
        self.live()?.host().map_err(taking)
    }
}

fn taking(error: hal::Error) -> Error {
    match error {
        hal::Error::InUse => Error::InUse,
        hal::Error::Unsupported => Error::Unsupported,
        error => error.into(),
    }
}

#[cfg(test)]
mod tests;
