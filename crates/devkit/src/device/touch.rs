/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Touch panels and pads, which report where fingers are.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::any::Any;
use core::future::Future;
use core::pin::Pin;

use super::display::Size;
use super::registry::{self, Cast, Entry, Task};
use super::{Change, Device, DeviceClass, DeviceId, Error, Result, Watch};
use crate::sync::{Mutex, Spinlock};
use crate::time::Instant;

/// A finger, where the chip saw it. `id` stays the same while it touches.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub struct Contact {
    pub x: u16,
    pub y: u16,
    pub id: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ChipAxis {
    X,
    Y,
}

/// An axis of the display, from an axis of the chip.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Axis {
    pub from: ChipAxis,
    /// The chip's coordinates of the display's edge at 0 and of its far edge
    /// on this axis, the greater first if the axis is mirrored.
    pub edges: (u16, u16),
}

/// Where a touch panel is on a display, before the display's picture is
/// turned.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Mapping {
    pub display: DeviceId,
    pub x: Axis,
    pub y: Axis,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Info {
    /// The chip reports `0..size.width` and `0..size.height`.
    pub size: Size,
    pub max_contacts: u8,
    /// `None` for a pad that is on no display.
    pub display: Option<Mapping>,
}

impl Info {
    fn check(&self) -> Result<()> {
        if self.max_contacts == 0 {
            return Err(Error::InvalidArgument);
        }
        let Some(mapping) = self.display else { return Ok(()) };
        if mapping.x.from == mapping.y.from {
            return Err(Error::InvalidArgument);
        }
        for axis in [mapping.x, mapping.y] {
            let length = match axis.from {
                ChipAxis::X => self.size.width,
                ChipAxis::Y => self.size.height,
            };
            let (a, b) = axis.edges;
            if a == b || a.max(b) > length {
                return Err(Error::InvalidArgument);
            }
        }
        Ok(())
    }
}

/// Those on a display.
pub fn on_display() -> impl Fn(&Info) -> bool {
    |info| info.display.is_some()
}

/// The fingers on a device at a time; none once they all left.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sample<'a> {
    pub contacts: &'a [Contact],
    /// When the chip was read.
    pub time: Instant,
    pub device: DeviceId,
}

pub trait Driver: Send + Sync + 'static {
    fn info(&self) -> &Info;

    /// Runs on the drivers' thread while the device is registered, and
    /// reports through `samples`.
    fn run(&self, samples: &Samples) -> impl Future<Output = ()> + Send;
}

pub trait DynDriver: Send + Sync {
    fn info(&self) -> &Info;

    fn as_any(&self) -> &dyn Any;

    fn samples(&self) -> &Samples;

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
}

struct Bound<T> {
    driver: T,
    samples: Samples,
}

impl<T: Driver> DynDriver for Bound<T> {
    fn info(&self) -> &Info {
        self.driver.info()
    }

    fn as_any(&self) -> &dyn Any {
        &self.driver
    }

    fn samples(&self) -> &Samples {
        &self.samples
    }

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(self.driver.run(&self.samples))
    }
}

/// What a driver reports through, given to its `run`.
pub struct Samples {
    latest: Spinlock<Latest>,
    inner: Mutex<Inner>,
}

struct Latest {
    contacts: Vec<Contact>,
    count: usize,
}

struct Inner {
    device: Option<DeviceId>,
    subscribers: Vec<Arc<Subscriber>>,
}

impl Samples {
    fn new(max_contacts: u8) -> Self {
        let contacts = vec![Contact::default(); usize::from(max_contacts)];
        Self {
            latest: Spinlock::new(Latest { contacts, count: 0 }),
            inner: Mutex::new(Inner { device: None, subscribers: Vec::new() }),
        }
    }

    /// The fingers read at `time`, at most `max_contacts`; none if they all
    /// left. None again after none is not passed on. The callbacks run before
    /// this returns.
    pub fn emit(&self, contacts: &[Contact], time: Instant) {
        let (count, was_released) = self.latest.with(|latest| {
            let count = contacts.len().min(latest.contacts.len());
            let was_released = latest.count == 0;
            latest.contacts[..count].copy_from_slice(&contacts[..count]);
            latest.count = count;
            (count, was_released)
        });
        if count == 0 && was_released {
            return;
        }
        let inner = self.inner.lock();
        let Some(device) = inner.device else { return };
        let sample = Sample { contacts: &contacts[..count], time, device };
        for subscriber in &inner.subscribers {
            (subscriber.callback.lock())(&sample);
        }
    }

    fn latest(&self, out: &mut [Contact]) -> usize {
        self.latest.with(|latest| {
            let count = latest.count.min(out.len());
            out[..count].copy_from_slice(&latest.contacts[..count]);
            count
        })
    }
}

pub enum TouchClass {}

impl DeviceClass for TouchClass {
    type Dyn = dyn DynDriver;
    type Info = Info;

    fn info(driver: &Self::Dyn) -> &Info {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
    }
}

impl<T: Driver> Cast<Bound<T>> for TouchClass {
    fn cast(entry: Arc<Entry<Self, Bound<T>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async move { entry.driver.run().await })
    }
}

pub type Touch = Device<TouchClass>;

type Callback = dyn FnMut(&Sample<'_>) + Send;

struct Subscriber {
    select: Box<dyn Fn(&Info) -> bool + Send + Sync>,
    callback: Mutex<Box<Callback>>,
    devices: Mutex<Vec<Touch>>,
}

/// Stops the callback when dropped. Once that returns, it is not called any
/// more.
pub struct Subscription {
    subscriber: Arc<Subscriber>,
    watch: Option<Watch>,
}

impl Touch {
    /// `InvalidArgument` if `info` has no contacts, or a mapping takes both
    /// axes from one of the chip, or has edges that are the same or past the
    /// chip's size. Subscriptions that are there already get it, too.
    pub fn register<T: Driver>(driver: T) -> Result<Self> {
        let info = driver.info();
        info.check()?;
        let samples = Samples::new(info.max_contacts);
        Ok(registry::register(Bound { driver, samples }, |touch: &Self| {
            touch.driver().samples().inner.lock().device = Some(touch.id());
        }))
    }

    /// Calls `callback` with each sample of the devices `select` is true for,
    /// also of those registered later. It runs on the thread of the drivers,
    /// so it has to be short, must not wait, and must not subscribe or drop a
    /// subscription.
    pub fn subscribe(
        select: impl Fn(&Info) -> bool + Send + Sync + 'static,
        callback: impl FnMut(&Sample<'_>) + Send + 'static,
    ) -> Subscription {
        let subscriber = Arc::new(Subscriber {
            select: Box::new(select),
            callback: Mutex::new(Box::new(callback)),
            devices: Mutex::new(Vec::new()),
        });
        let watched = subscriber.clone();
        let watch = Self::watch(move |change| match change {
            Change::Added(touch) => attach(&watched, &touch),
            Change::Removed(touch) => {
                watched.devices.lock().retain(|device| device.id() != touch.id());
                detach(&watched, &touch);
            }
        });
        Subscription { subscriber, watch: Some(watch) }
    }

    /// As if the driver had read `contacts`. On the thread of the drivers, where
    /// callbacks run.
    #[cfg(devkit_console_format = "packet")]
    pub(crate) fn pretend(&self, contacts: &[Contact]) {
        self.driver().samples().emit(contacts, Instant::now());
    }

    /// The fingers of the latest sample, as many as `contacts` takes.
    pub fn contacts(&self, contacts: &mut [Contact]) -> usize {
        self.driver().samples().latest(contacts)
    }
}

fn attach(subscriber: &Arc<Subscriber>, touch: &Touch) {
    if !(subscriber.select)(touch.info()) {
        return;
    }
    touch.driver().samples().inner.lock().subscribers.push(subscriber.clone());
    subscriber.devices.lock().push(touch.clone());
}

fn detach(subscriber: &Arc<Subscriber>, touch: &Touch) {
    touch.driver().samples().inner.lock().subscribers.retain(|s| !Arc::ptr_eq(s, subscriber));
}

impl Drop for Subscription {
    fn drop(&mut self) {
        drop(self.watch.take());
        let devices = core::mem::take(&mut *self.subscriber.devices.lock());
        for touch in devices {
            detach(&self.subscriber, &touch);
        }
    }
}

#[cfg(test)]
mod tests;
