/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Sensors, which report what they measure, several quantities at a time.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::any::Any;
use core::future::Future;
use core::pin::Pin;

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, DeviceId, Error, Event, Mount, Result, Watch};
use crate::sync::{Mutex, Signal};
use crate::time::{Duration, Instant};

/// What is measured, and its unit. X, Y and Z are the axes of the chip.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[non_exhaustive]
pub enum Kind {
    /// In g. At rest, 1 g along the axis that points up.
    AccelerationX,
    AccelerationY,
    AccelerationZ,
    /// In degrees per second, positive for a turn that drives a right-handed
    /// screw along the axis.
    AngularRateX,
    AngularRateY,
    AngularRateZ,
    /// In degrees Celsius.
    Temperature,
}

/// How to read the values of a kind.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Channel {
    pub kind: Kind,
    /// A value times this is in the unit of `kind`.
    pub scale: f32,
    /// The least and the greatest value.
    pub range: (i32, i32),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Info {
    /// Each at most once.
    pub kinds: Vec<Kind>,
    /// Where the axes of the chip point. `None` if that is not known, or
    /// nothing depends on it.
    pub mount: Option<Mount>,
}

impl Info {
    fn check(&self) -> Result<()> {
        let repeated = self.kinds.iter().enumerate().any(|(i, kind)| self.kinds[..i].contains(kind));
        if self.kinds.is_empty() || repeated { Err(Error::InvalidArgument) } else { Ok(()) }
    }
}

/// Those that measure all of `kinds`.
pub fn has<const N: usize>(kinds: [Kind; N]) -> impl Fn(&Info) -> bool {
    move |info| kinds.iter().all(|kind| info.kinds.contains(kind))
}

/// What a subscription asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Request {
    /// The longest time between samples.
    pub period: Duration,
    /// How far, in the unit of the kind, the values have to reach. The driver
    /// decides for the other kinds.
    pub ranges: &'static [(Kind, f32)],
}

impl Request {
    pub const fn every(period: Duration) -> Self {
        Self { period, ranges: &[] }
    }
}

/// What a sensor was set to.
#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub period: Duration,
    /// In the order of the values.
    pub channels: Vec<Channel>,
}

/// What was measured at a time.
#[derive(Clone, Copy, Debug)]
pub struct Sample<'a> {
    /// `None` is one that is not valid, as from a sensor that still warms up.
    pub values: &'a [Option<i32>],
    /// Of `values`, in the same order.
    pub channels: &'a [Channel],
    pub time: Instant,
    pub device: DeviceId,
    pub info: &'a Info,
}

impl Sample<'_> {
    pub fn channel(&self, kind: Kind) -> Option<&Channel> {
        self.channels.iter().find(|channel| channel.kind == kind)
    }

    /// `None` if it is not measured, or not valid.
    pub fn get(&self, kind: Kind) -> Option<i32> {
        let index = self.channels.iter().position(|channel| channel.kind == kind)?;
        *self.values.get(index)?
    }

    /// In the unit of `kind`.
    pub fn measure(&self, kind: Kind) -> Option<f32> {
        Some(self.get(kind)? as f32 * self.channel(kind)?.scale)
    }
}

/// What the subscriptions of a sensor ask for together: the shortest period,
/// and the widest range of each kind.
#[derive(Clone, PartialEq, Debug)]
pub struct Demand {
    pub period: Duration,
    ranges: Vec<(Kind, f32)>,
}

impl Demand {
    /// The widest asked for of any of `kinds`, for those that share a range.
    pub fn range(&self, kinds: &[Kind]) -> Option<f32> {
        self.ranges.iter().filter(|(kind, _)| kinds.contains(kind)).map(|&(_, range)| range).reduce(f32::max)
    }

    fn of(requests: impl Iterator<Item = Request>) -> Option<Self> {
        let mut demand = None::<Self>;
        for request in requests {
            let demand = demand.get_or_insert_with(|| Self { period: request.period, ranges: Vec::new() });
            demand.period = demand.period.min(request.period);
            for &(kind, range) in request.ranges {
                match demand.ranges.iter_mut().find(|(other, _)| *other == kind) {
                    Some((_, widest)) => *widest = widest.max(range),
                    None => demand.ranges.push((kind, range)),
                }
            }
        }
        demand
    }
}

pub trait Driver: Send + Sync + 'static {
    fn info(&self) -> &Info;

    /// Runs on the drivers' thread while the device is registered. Measures
    /// what `samples` tells is wanted, and rests while nothing is.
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

/// What a driver hears of what is wanted, and reports through, given to its
/// `run`.
pub struct Samples {
    info: Info,
    changed: Signal<()>,
    demand: Mutex<Option<Demand>>,
    settings: Mutex<Option<Arc<Settings>>>,
    inner: Mutex<Inner>,
}

struct Inner {
    device: Option<DeviceId>,
    subscribers: Vec<Arc<Subscriber>>,
}

impl Samples {
    fn new(info: Info) -> Self {
        Self {
            info,
            changed: Signal::new(),
            demand: Mutex::new(None),
            settings: Mutex::new(None),
            inner: Mutex::new(Inner { device: None, subscribers: Vec::new() }),
        }
    }

    /// `None` while there are no subscriptions.
    pub fn demand(&self) -> Option<Demand> {
        self.demand.lock().clone()
    }

    /// Waits until there are subscriptions.
    pub async fn wanted(&self) -> Demand {
        loop {
            // Before the demand is read, so that `changed` does not hear of
            // what this returns.
            self.changed.try_take();
            if let Some(demand) = self.demand() {
                return demand;
            }
            self.changed.wait_async().await;
        }
    }

    /// Waits until the demand is another than `wanted` returned.
    pub async fn changed(&self) {
        self.changed.wait_async().await;
    }

    /// What the samples from now on are like, or `None` as the sensor rests.
    pub fn set(&self, settings: Option<Settings>) {
        *self.settings.lock() = settings.map(Arc::new);
    }

    /// `values` are of the channels given to `set`, and measured at `time`.
    /// The callbacks run before this returns.
    pub fn emit(&self, values: &[Option<i32>], time: Instant) {
        let Some(settings) = self.settings.lock().clone() else { return };
        let inner = self.inner.lock();
        let Some(device) = inner.device else { return };
        let sample = Sample { values, channels: &settings.channels, time, device, info: &self.info };
        for subscriber in &inner.subscribers {
            (subscriber.callback.lock())(&sample);
        }
    }

    fn update(&self, change: impl FnOnce(&mut Vec<Arc<Subscriber>>)) {
        let mut inner = self.inner.lock();
        change(&mut inner.subscribers);
        let demand = Demand::of(inner.subscribers.iter().map(|subscriber| subscriber.request));
        let mut current = self.demand.lock();
        if *current != demand {
            *current = demand;
            drop(current);
            self.changed.signal(());
        }
    }
}

pub enum SensorClass {}

impl DeviceClass for SensorClass {
    type Dyn = dyn DynDriver;
    type Info<'a> = &'a Info;

    fn info(driver: &Self::Dyn) -> &Info {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
    }
}

impl<T: Driver> Cast<Bound<T>> for SensorClass {
    fn cast(entry: Arc<Entry<Self, Bound<T>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async move { entry.driver.run().await })
    }
}

pub type Sensor = Device<SensorClass>;

type Callback = dyn FnMut(&Sample<'_>) + Send;

struct Subscriber {
    select: Box<dyn Fn(&Info) -> bool + Send + Sync>,
    request: Request,
    callback: Mutex<Box<Callback>>,
    devices: Mutex<Vec<Sensor>>,
}

/// Stops the callback when dropped. Once that returns, it is not called any
/// more.
pub struct Subscription {
    subscriber: Arc<Subscriber>,
    watch: Option<Watch>,
}

impl Sensor {
    /// `InvalidArgument` if `info` has no kinds, or one twice. Subscriptions
    /// that are there already get it, too.
    pub fn register<T: Driver>(driver: T) -> Result<Self> {
        let info = driver.info();
        info.check()?;
        let samples = Samples::new(info.clone());
        Ok(registry::register(Bound { driver, samples }, |sensor: &Self| {
            sensor.driver().samples().inner.lock().device = Some(sensor.id());
        }))
    }

    /// Calls `callback` with each sample of the devices `select` is true for,
    /// also of those registered later. They may come more often than `request`
    /// asks for, as other subscriptions do. It runs on the thread of the
    /// drivers, so it has to be short, must not wait, and must not subscribe or
    /// drop a subscription.
    pub fn subscribe(
        select: impl Fn(&Info) -> bool + Send + Sync + 'static,
        request: Request,
        callback: impl FnMut(&Sample<'_>) + Send + 'static,
    ) -> Subscription {
        let subscriber = Arc::new(Subscriber {
            select: Box::new(select),
            request,
            callback: Mutex::new(Box::new(callback)),
            devices: Mutex::new(Vec::new()),
        });
        let watched = subscriber.clone();
        let watch = Self::watch(move |sensor, event| match event {
            Event::DeviceAdded => attach(&watched, sensor),
            Event::DeviceRemoved => {
                watched.devices.lock().retain(|device| device.id() != sensor.id());
                detach(&watched, sensor);
            }
            _ => {}
        });
        Subscription { subscriber, watch: Some(watch) }
    }

    /// What it is set to, or `None` while it rests.
    pub fn settings(&self) -> Option<Arc<Settings>> {
        self.driver().samples().settings.lock().clone()
    }
}

fn attach(subscriber: &Arc<Subscriber>, sensor: &Sensor) {
    if !(subscriber.select)(sensor.info()) {
        return;
    }
    sensor.driver().samples().update(|subscribers| subscribers.push(subscriber.clone()));
    subscriber.devices.lock().push(sensor.clone());
}

fn detach(subscriber: &Arc<Subscriber>, sensor: &Sensor) {
    sensor.driver().samples().update(|subscribers| subscribers.retain(|s| !Arc::ptr_eq(s, subscriber)));
}

impl Drop for Subscription {
    fn drop(&mut self) {
        drop(self.watch.take());
        let devices = core::mem::take(&mut *self.subscriber.devices.lock());
        for sensor in devices {
            detach(&self.subscriber, &sensor);
        }
    }
}

#[cfg(test)]
mod tests;
