/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Radio modules and chips, with the wireless protocols that each has.
 */

pub mod wifi;

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::any::Any;

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Info {
    pub wifi: Option<wifi::Info>,
}

/// Those with Wi-Fi.
pub fn has_wifi() -> impl Fn(&Info) -> bool {
    |info| info.wifi.is_some()
}

pub trait Driver: Any + Send + Sync {
    fn info(&self) -> &Info;

    /// `Some` if `info` has Wi-Fi.
    fn wifi(&self) -> Option<&dyn wifi::Driver> {
        None
    }
}

pub struct Module<T: ?Sized> {
    wifi: Option<Arc<wifi::Radio>>,
    driver: T,
}

pub enum WirelessClass {}

impl DeviceClass for WirelessClass {
    type Dyn = Module<dyn Driver>;
    type Info = Info;

    fn info(module: &Self::Dyn) -> &Info {
        module.driver.info()
    }

    fn as_any(module: &Self::Dyn) -> &dyn Any {
        &module.driver
    }
}

impl<T: Driver> Cast<Module<T>> for WirelessClass {
    fn cast(entry: Arc<Entry<Self, Module<T>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(_entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async {})
    }
}

pub type Wireless = Device<WirelessClass>;

impl Wireless {
    pub fn register<T: Driver>(driver: T) -> Self {
        let wifi = driver.info().wifi.map(|_| wifi::Radio::new());
        let subscribers = wifi::subscribers();
        registry::register(Module { wifi, driver }, |wireless: &Self| {
            let module = wireless.driver();
            if let (Some(radio), Some(driver)) = (&module.wifi, module.driver.wifi()) {
                radio.bind(wireless.id());
                driver.attach(wifi::Events::new(radio.clone()));
                for subscriber in subscribers.iter() {
                    wifi::attach(subscriber, wireless);
                }
            }
        })
    }

    pub fn wifi(&self) -> Option<wifi::Wifi> {
        self.driver().wifi.as_ref().map(|_| wifi::Wifi::new(self.clone()))
    }

    fn radio(&self) -> Option<&Arc<wifi::Radio>> {
        self.driver().wifi.as_ref()
    }

    fn wifi_driver(&self) -> Option<&dyn wifi::Driver> {
        self.driver().driver.wifi()
    }
}

#[cfg(test)]
mod tests;
