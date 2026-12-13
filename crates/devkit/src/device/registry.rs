/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::any::Any;
use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;

use crate::sync::{Mutex, Spinlock};

/// A kind of device. Its values are never made.
pub trait DeviceClass: Sized + 'static {
    /// What a handle calls the driver through.
    type Dyn: ?Sized + Send + Sync + 'static;
    type Info: 'static;

    fn info(driver: &Self::Dyn) -> &Self::Info;

    /// The driver as it was registered.
    fn as_any(driver: &Self::Dyn) -> &dyn Any;
}

pub(crate) type Task = Pin<Box<dyn Future<Output = ()> + Send>>;

pub(crate) trait Cast<T>: DeviceClass {
    fn cast(entry: Arc<Entry<Self, T>>) -> Arc<Entry<Self, Self::Dyn>>;

    /// What runs on the drivers' thread while the device is registered.
    fn run(entry: Arc<Entry<Self, Self::Dyn>>) -> Task;
}

/// Given at registration, and not to another device after.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceId(u16);

#[cfg(test)]
impl DeviceId {
    pub(crate) fn for_test(id: u16) -> Self {
        Self(id)
    }
}

pub(crate) struct Entry<C, T: ?Sized> {
    id: DeviceId,
    _class: PhantomData<fn() -> C>,
    pub(crate) driver: T,
}

trait AnyEntry: Send + Sync {
    /// Into `out` if it is an `Option<Device<C>>` of this entry's class.
    fn cast_into(self: Arc<Self>, out: &mut dyn Any);
}

impl<C: Cast<T>, T: Send + Sync + 'static> AnyEntry for Entry<C, T> {
    fn cast_into(self: Arc<Self>, out: &mut dyn Any) {
        if let Some(out) = out.downcast_mut::<Option<Device<C>>>() {
            *out = Some(Device(C::cast(self)));
        }
    }
}

static DEVICES: Mutex<Vec<Arc<dyn AnyEntry>>> = Mutex::new(Vec::new());
static NEXT_ID: Spinlock<u16> = Spinlock::new(0);

/// Calls `setup` before the driver runs.
pub(crate) fn register<C: Cast<T>, T: Send + Sync + 'static>(driver: T, setup: impl FnOnce(&Device<C>)) -> Device<C> {
    let id = NEXT_ID.with(|next| {
        let id = *next;
        *next = next.wrapping_add(1);
        DeviceId(id)
    });
    let entry = Arc::new(Entry { id, _class: PhantomData, driver });
    DEVICES.lock().push(entry.clone() as Arc<dyn AnyEntry>);
    let device = Device(<C as Cast<T>>::cast(entry));
    setup(&device);
    super::spawn(<C as Cast<T>>::run(device.0.clone()));
    device
}

/// A registered device of class `C`. Clones refer to the same one.
pub struct Device<C: DeviceClass>(Arc<Entry<C, C::Dyn>>);

impl<C: DeviceClass> Clone for Device<C> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<C: DeviceClass> Device<C> {
    /// Those for which `cond` is true, in the order of registration.
    pub fn find<F: Fn(&C::Info) -> bool>(cond: F) -> impl Iterator<Item = Self> {
        let entries = DEVICES.lock().clone();
        entries.into_iter().filter_map(move |entry| {
            let mut out = None::<Self>;
            entry.cast_into(&mut out);
            out.filter(|device| cond(device.info()))
        })
    }

    /// The first one registered.
    pub fn first() -> Option<Self> {
        Self::find(|_| true).next()
    }

    pub fn id(&self) -> DeviceId {
        self.0.id
    }

    pub fn info(&self) -> &C::Info {
        C::info(&self.0.driver)
    }

    /// The driver, if it is a `T`: for what only that driver has.
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        C::as_any(&self.0.driver).downcast_ref()
    }

    pub(crate) fn driver(&self) -> &C::Dyn {
        &self.0.driver
    }
}
