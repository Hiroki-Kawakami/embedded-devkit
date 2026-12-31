/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Keys, axes and touch, as the devices report them, and the gestures of keys.
 */

mod gesture;
mod info;
mod links;
mod recognizer;
mod reports;
mod surface;

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::any::Any;
use core::future::Future;
use core::pin::Pin;

pub use crate::__gestures as gestures;
use crate::device::registry::{self, Cast, Entry, Task};
use crate::device::{Device, DeviceClass, Error, Position, Result, Watch};
use crate::sync::Mutex;
use crate::time::Instant;
pub use gesture::{Action, Gesture, Gestures};
pub use info::{Actions, Axis, Element, Elements, Info, Key, Kind, Range, Source, Usage, page};
use links::Links;
pub use recognizer::{Event, KeyRecognizer, Recognition, Recognizer, Timing, Wanted};
use reports::Sink;
pub use reports::{Change, Report, Reports};
pub use surface::{ChipAxis, Contact, Mapping, MappingAxis, Surface, on_display};

pub trait Driver: Send + Sync + 'static {
    fn info(&self) -> Info<'_>;

    /// Runs on the drivers' thread while the device is registered.
    fn run(&self, reports: &Reports) -> impl Future<Output = ()> + Send;

    fn recognition(&self) -> Recognition<'_> {
        Recognition::Standard(Timing::DEFAULT)
    }
}

pub trait DynDriver: Send + Sync {
    fn info(&self) -> Info<'_>;

    fn as_any(&self) -> &dyn Any;

    fn reports(&self) -> &Reports;

    fn recognition(&self) -> Recognition<'_>;

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
}

struct Bound<T> {
    driver: T,
    reports: Reports,
}

impl<T: Driver> DynDriver for Bound<T> {
    fn info(&self) -> Info<'_> {
        self.driver.info()
    }

    fn as_any(&self) -> &dyn Any {
        &self.driver
    }

    fn reports(&self) -> &Reports {
        &self.reports
    }

    fn recognition(&self) -> Recognition<'_> {
        self.driver.recognition()
    }

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(self.driver.run(&self.reports))
    }
}

pub enum InputClass {}

impl DeviceClass for InputClass {
    type Dyn = dyn DynDriver;
    type Info<'a> = Info<'a>;

    fn info(driver: &Self::Dyn) -> Info<'_> {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
    }

    fn removed(driver: &Self::Dyn) {
        driver.reports().close();
    }
}

impl<T: Driver> Cast<Bound<T>> for InputClass {
    fn cast(entry: Arc<Entry<Self, Bound<T>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async move { entry.driver.run().await })
    }
}

pub type Input = Device<InputClass>;

type Select = dyn Fn(Info<'_>) -> bool + Send + Sync;
type Callback = dyn FnMut(&Report<'_>) + Send;

struct Subscriber {
    select: Box<Select>,
    callback: Mutex<Box<Callback>>,
}

impl Sink for Subscriber {
    fn accepts(&self, info: Info<'_>) -> bool {
        (self.select)(info)
    }

    fn report(&self, _input: &Input, report: &Report<'_>) {
        (self.callback.lock())(report);
    }
}

/// Stops the callback when dropped. Once that returns, it is not called any
/// more.
#[must_use = "the callback is only called until this is dropped"]
pub struct Subscription {
    _links: Links,
}

impl Input {
    /// `InvalidArgument` if a key has neither a usage nor a position, or for a
    /// surface without contacts or whose mapping takes both axes from one of
    /// the chip, or has edges that are the same or past the chip's size.
    /// Subscriptions that are there already get it, too.
    pub fn register<T: Driver>(driver: T) -> Result<Self> {
        let info = driver.info();
        info.check()?;
        let reports = Reports::new(info);
        Ok(registry::register(Bound { driver, reports }, |input: &Self| {
            input.driver().reports().bind(input.clone());
            recognizer::configure(input);
        }))
    }

    /// Calls `callback` with each report of the devices `select` is true for,
    /// also of those registered later. It runs on the thread of the drivers, or
    /// on the one that removes a device, so it has to be short, must not wait,
    /// and must not subscribe or drop a subscription.
    pub fn subscribe(
        select: impl Fn(Info<'_>) -> bool + Send + Sync + 'static,
        callback: impl FnMut(&Report<'_>) + Send + 'static,
    ) -> Subscription {
        let subscriber = Subscriber { select: Box::new(select), callback: Mutex::new(Box::new(callback)) };
        Subscription { _links: Links::new(Arc::new(subscriber)) }
    }

    /// Whether a key of `usage` is held. `InvalidArgument` if there is none,
    /// `Unsupported` if the device only tells its gestures.
    pub fn is_pressed(&self, usage: Usage) -> Result<bool> {
        self.pressed(self.info().source(usage), |key| key.usage == Some(usage))
    }

    /// As `is_pressed`, for the key at `position`.
    pub fn is_pressed_at(&self, position: Position) -> Result<bool> {
        self.pressed(self.info().source_at(position), |key| key.position == Some(position))
    }

    fn pressed(&self, source: Option<Source>, matches: impl Fn(&Key) -> bool) -> Result<bool> {
        match source {
            Some(Source::Raw) => Ok(self.driver().reports().is_held(matches)),
            Some(Source::Gestures(_)) => Err(Error::Unsupported),
            None => Err(Error::InvalidArgument),
        }
    }

    /// The fingers of the latest report, as many as `contacts` takes.
    pub fn contacts(&self, contacts: &mut [Contact]) -> usize {
        self.driver().reports().latest_contacts(contacts)
    }

    /// As if the driver had reported `change`, for tests. To be called on the
    /// thread of the drivers, as it runs the callbacks.
    pub fn pretend(&self, change: Change<'_>) {
        let (reports, now) = (self.driver().reports(), Instant::now());
        match change {
            Change::Key { key, pressed } => reports.key(key, pressed, now),
            Change::Axes(values) => reports.axes(values, now),
            Change::Contacts(contacts) => reports.contacts(contacts, now),
        }
    }
}

#[cfg(test)]
mod tests;
