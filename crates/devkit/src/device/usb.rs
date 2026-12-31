/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * USB ports, each taken for a role that it can have.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::any::Any;
use core::future::Future;
use core::pin::Pin;

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, Error, Result};
use crate::hal;

mod device;
mod host;

pub use device::{Controller, DeviceInfo, DevicePort, DeviceRole};
pub use host::{AnyHostController, HostPort, HostRole};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Info {
    /// What the port is as a device to a host, if it can be one.
    pub device: Option<DeviceRole>,
    /// What it is as a host to devices, if it can be one.
    pub host: Option<HostRole>,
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

type Operation<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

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
