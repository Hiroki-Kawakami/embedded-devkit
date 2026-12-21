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
use core::sync::atomic::{AtomicBool, Ordering};

use super::{Error, Result};
use crate::executor::JoinHandle;
use crate::sync::{Mutex, Spinlock};

/// A kind of device. Its values are never made.
pub trait DeviceClass: Sized + 'static {
    /// What a handle calls the driver through.
    type Dyn: ?Sized + Send + Sync + 'static;
    type Info: 'static;

    fn info(driver: &Self::Dyn) -> &Self::Info;

    /// The driver as it was registered.
    fn as_any(driver: &Self::Dyn) -> &dyn Any;

    /// Called once as the device is removed, after it left the list.
    fn removed(driver: &Self::Dyn) {
        let _ = driver;
    }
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
    removed: AtomicBool,
    task: Spinlock<Option<JoinHandle<()>>>,
    _class: PhantomData<fn() -> C>,
    pub(crate) driver: T,
}

trait AnyEntry: Send + Sync {
    fn id(&self) -> DeviceId;

    /// Into `out` if it is an `Option<Device<C>>` of this entry's class.
    fn cast_into(self: Arc<Self>, out: &mut dyn Any);
}

impl<C: Cast<T>, T: Send + Sync + 'static> AnyEntry for Entry<C, T> {
    fn id(&self) -> DeviceId {
        self.id
    }

    fn cast_into(self: Arc<Self>, out: &mut dyn Any) {
        if let Some(out) = out.downcast_mut::<Option<Device<C>>>() {
            *out = Some(Device(C::cast(self)));
        }
    }
}

fn cast<C: DeviceClass>(entry: &Arc<dyn AnyEntry>) -> Option<Device<C>> {
    let mut out = None::<Device<C>>;
    entry.clone().cast_into(&mut out);
    out
}

type Watcher = Box<dyn FnMut(&Arc<dyn AnyEntry>, bool) + Send>;

struct Registry {
    devices: Vec<Arc<dyn AnyEntry>>,
    watchers: Vec<(u32, Watcher)>,
    next_watcher: u32,
}

static REGISTRY: Mutex<Registry> = Mutex::new(Registry { devices: Vec::new(), watchers: Vec::new(), next_watcher: 0 });
static NEXT_ID: Spinlock<u16> = Spinlock::new(0);

/// Calls `setup` before the watchers hear of it and the driver runs.
pub(crate) fn register<C: Cast<T>, T: Send + Sync + 'static>(driver: T, setup: impl FnOnce(&Device<C>)) -> Device<C> {
    let id = NEXT_ID.with(|next| {
        let id = *next;
        *next = next.wrapping_add(1);
        DeviceId(id)
    });
    let entry = Arc::new(Entry {
        id,
        removed: AtomicBool::new(false),
        task: Spinlock::new(None),
        _class: PhantomData,
        driver,
    });
    let device = Device(<C as Cast<T>>::cast(entry.clone()));
    {
        let mut registry = REGISTRY.lock();
        let entry: Arc<dyn AnyEntry> = entry;
        registry.devices.push(entry.clone());
        setup(&device);
        for (_, watcher) in registry.watchers.iter_mut() {
            watcher(&entry, true);
        }
    }
    let task = super::service::spawn_task(<C as Cast<T>>::run(device.0.clone()));
    device.0.task.with(|slot| *slot = Some(task));
    if device.is_removed()
        && let Some(task) = device.0.task.with(|slot| slot.take())
    {
        task.abort();
    }
    device
}

/// A registered device of class `C`. Clones refer to the same one.
pub struct Device<C: DeviceClass>(Arc<Entry<C, C::Dyn>>);

impl<C: DeviceClass> Clone for Device<C> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// What `watch` hears.
pub enum Change<C: DeviceClass> {
    Added(Device<C>),
    Removed(Device<C>),
}

/// Stops the callback of `watch` when dropped. Once that returns, it is not
/// called any more.
pub struct Watch {
    id: u32,
}

impl Drop for Watch {
    fn drop(&mut self) {
        let watcher = {
            let mut registry = REGISTRY.lock();
            let index = registry.watchers.iter().position(|(id, _)| *id == self.id);
            index.map(|index| registry.watchers.remove(index))
        };
        drop(watcher);
    }
}

impl<C: DeviceClass> Device<C> {
    /// Those for which `cond` is true, in the order of registration.
    pub fn find<F: Fn(&C::Info) -> bool>(cond: F) -> impl Iterator<Item = Self> {
        let entries = REGISTRY.lock().devices.clone();
        entries.into_iter().filter_map(move |entry| cast::<C>(&entry).filter(|device| cond(device.info())))
    }

    /// The first one registered.
    pub fn first() -> Option<Self> {
        Self::find(|_| true).next()
    }

    /// Calls `callback` with each device there is as `Added`, before it
    /// returns, and then with each that is added or removed. It runs where the
    /// device is registered or removed, so it has to be short, and must not
    /// register, remove, find or watch devices, nor drop a `Watch`.
    pub fn watch(mut callback: impl FnMut(Change<C>) + Send + 'static) -> Watch {
        let mut registry = REGISTRY.lock();
        for entry in &registry.devices {
            if let Some(device) = cast::<C>(entry) {
                callback(Change::Added(device));
            }
        }
        let id = registry.next_watcher;
        registry.next_watcher = id.wrapping_add(1);
        registry.watchers.push((
            id,
            Box::new(move |entry, added| {
                if let Some(device) = cast::<C>(entry) {
                    callback(if added { Change::Added(device) } else { Change::Removed(device) });
                }
            }),
        ));
        Watch { id }
    }

    /// Takes the device out of the list and stops its driver's `run`. Calls on
    /// its handles return `Removed` from then on, where they return errors.
    pub fn remove(&self) {
        if self.0.removed.swap(true, Ordering::AcqRel) {
            return;
        }
        {
            let mut registry = REGISTRY.lock();
            let Some(index) = registry.devices.iter().position(|entry| entry.id() == self.id()) else { return };
            let entry = registry.devices.remove(index);
            C::removed(&self.0.driver);
            for (_, watcher) in registry.watchers.iter_mut() {
                watcher(&entry, false);
            }
        }
        if let Some(task) = self.0.task.with(|slot| slot.take()) {
            task.abort();
        }
    }

    pub fn is_removed(&self) -> bool {
        self.0.removed.load(Ordering::Acquire)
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

    /// `Removed` once the device is.
    pub(crate) fn live(&self) -> Result<&C::Dyn> {
        if self.is_removed() { Err(Error::Removed) } else { Ok(&self.0.driver) }
    }
}
