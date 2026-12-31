/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::any::{Any, TypeId};
use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use super::{Error, Event, Result};
use crate::executor::JoinHandle;
use crate::sync::{Mutex, Spinlock};

/// A kind of device. Its values are never made.
pub trait DeviceClass: Sized + 'static {
    /// What a handle calls the driver through.
    type Dyn: ?Sized + Send + Sync + 'static;
    /// What does not change while the device is registered: a reference to what
    /// the driver keeps, or a value that asks the driver.
    type Info<'a>;

    fn info(driver: &Self::Dyn) -> Self::Info<'_>;

    /// The driver as it was registered.
    fn as_any(driver: &Self::Dyn) -> &dyn Any;

    /// What can be connected to a device and go again, up to 8: the event of
    /// either. Classes `report` them by their index.
    const CONNECTIONS: &'static [(Event, Event)] = &[];

    /// Called once as the device is removed, after it left the list. Must not
    /// `report`: the watchers hear that what was connected went.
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
    /// A bit for each of `CONNECTIONS`, as the watchers heard last. Changed
    /// with `WATCHERS` locked.
    connected: AtomicU8,
    task: Spinlock<Option<JoinHandle<()>>>,
    _class: PhantomData<fn() -> C>,
    pub(crate) driver: T,
}

trait AnyEntry: Send + Sync {
    fn id(&self) -> DeviceId;

    /// The `TypeId` of the class.
    fn class(&self) -> TypeId;

    fn connections(&self) -> &'static [(Event, Event)];

    fn connected(&self) -> &AtomicU8;

    /// Into `out` if it is an `Option<Device<C>>` of this entry's class.
    fn cast_into(self: Arc<Self>, out: &mut dyn Any);
}

impl<C: Cast<T>, T: Send + Sync + 'static> AnyEntry for Entry<C, T> {
    fn id(&self) -> DeviceId {
        self.id
    }

    fn class(&self) -> TypeId {
        TypeId::of::<C>()
    }

    fn connections(&self) -> &'static [(Event, Event)] {
        C::CONNECTIONS
    }

    fn connected(&self) -> &AtomicU8 {
        &self.connected
    }

    fn cast_into(self: Arc<Self>, out: &mut dyn Any) {
        if let Some(out) = out.downcast_mut::<Option<Device<C>>>() {
            *out = Some(Device(C::cast(self)));
        }
    }
}

fn cast<C: DeviceClass>(entry: &Arc<dyn AnyEntry>) -> Option<Device<C>> {
    if entry.class() != TypeId::of::<C>() {
        return None;
    }
    let mut out = None::<Device<C>>;
    entry.clone().cast_into(&mut out);
    out
}

type Watcher = Box<dyn FnMut(&Arc<dyn AnyEntry>, Event) + Send>;

struct Watchers {
    list: Vec<(u32, Watcher)>,
    next: u32,
}

impl Watchers {
    fn tell(&mut self, entry: &Arc<dyn AnyEntry>, event: Event) {
        for (_, watcher) in self.list.iter_mut() {
            watcher(entry, event);
        }
    }

    fn connect(&mut self, entry: &Arc<dyn AnyEntry>, index: usize, on: bool) {
        let bits = entry.connected().load(Ordering::Relaxed);
        let new = if on { bits | 1 << index } else { bits & !(1 << index) };
        if new != bits {
            entry.connected().store(new, Ordering::Relaxed);
            let (connected, gone) = entry.connections()[index];
            self.tell(entry, if on { connected } else { gone });
        }
    }
}

/// Locked only to look at the list or to change it, the latter with `WATCHERS`
/// locked.
static DEVICES: Mutex<Vec<Arc<dyn AnyEntry>>> = Mutex::new(Vec::new());
/// Locked while the watchers are called, which keeps the events in order.
static WATCHERS: Mutex<Watchers> = Mutex::new(Watchers { list: Vec::new(), next: 0 });
static NEXT_ID: Spinlock<u16> = Spinlock::new(0);

/// Tells the watchers what changed of what is connected to `id`, if it is in the
/// list. `now` passes on the index of each of `CONNECTIONS` and whether it is
/// there, which it has to look up itself, as another report may have run first.
/// Not with a lock that a callback of `watch` may take.
pub(crate) fn report(id: DeviceId, now: impl FnOnce(&mut dyn FnMut(usize, bool))) {
    let mut watchers = WATCHERS.lock();
    let entry = DEVICES.lock().iter().find(|entry| entry.id() == id).cloned();
    if let Some(entry) = entry {
        now(&mut |index, on| watchers.connect(&entry, index, on));
    }
}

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
        connected: AtomicU8::new(0),
        task: Spinlock::new(None),
        _class: PhantomData,
        driver,
    });
    let device = Device(<C as Cast<T>>::cast(entry.clone()));
    setup(&device);
    {
        let mut watchers = WATCHERS.lock();
        let entry: Arc<dyn AnyEntry> = entry;
        DEVICES.lock().push(entry.clone());
        watchers.tell(&entry, Event::DeviceAdded);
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

/// Stops the callback of `watch` when dropped. Once that returns, it is not
/// called any more.
#[must_use = "the callback is only called until this is dropped"]
pub struct Watch {
    id: u32,
}

impl Drop for Watch {
    fn drop(&mut self) {
        let watcher = {
            let mut watchers = WATCHERS.lock();
            let index = watchers.list.iter().position(|(id, _)| *id == self.id);
            index.map(|index| watchers.list.remove(index))
        };
        drop(watcher);
    }
}

impl<C: DeviceClass> Device<C> {
    /// Those for which `cond` is true, in the order of registration.
    pub fn find<F: Fn(C::Info<'_>) -> bool>(cond: F) -> impl Iterator<Item = Self> {
        let entries = DEVICES.lock().clone();
        entries.into_iter().filter_map(move |entry| cast::<C>(&entry).filter(|device| cond(device.info())))
    }

    /// The first one registered.
    pub fn first() -> Option<Self> {
        Self::find(|_| true).next()
    }

    /// Calls `callback` with `DeviceAdded` for each device there is, and with
    /// what is connected to it, before it returns, and then with each event. It
    /// runs on the thread that an event comes from, so it has to be short, and
    /// must not register, remove or watch devices, nor drop a `Watch`.
    pub fn watch(mut callback: impl FnMut(&Self, Event) + Send + 'static) -> Watch {
        let mut watchers = WATCHERS.lock();
        let entries = DEVICES.lock().clone();
        for entry in entries {
            let Some(device) = cast::<C>(&entry) else { continue };
            callback(&device, Event::DeviceAdded);
            let bits = entry.connected().load(Ordering::Relaxed);
            for (index, (connected, _)) in C::CONNECTIONS.iter().enumerate() {
                if bits & 1 << index != 0 {
                    callback(&device, *connected);
                }
            }
        }
        let id = watchers.next;
        watchers.next = id.wrapping_add(1);
        watchers.list.push((
            id,
            Box::new(move |entry, event| {
                if let Some(device) = cast::<C>(entry) {
                    callback(&device, event);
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
            let mut watchers = WATCHERS.lock();
            let entry = {
                let mut devices = DEVICES.lock();
                let Some(index) = devices.iter().position(|entry| entry.id() == self.id()) else { return };
                devices.remove(index)
            };
            C::removed(&self.0.driver);
            for index in 0..C::CONNECTIONS.len() {
                watchers.connect(&entry, index, false);
            }
            watchers.tell(&entry, Event::DeviceRemoved);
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

    pub fn info(&self) -> C::Info<'_> {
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
