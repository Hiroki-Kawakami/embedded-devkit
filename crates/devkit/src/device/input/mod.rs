/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Keys and buttons. Keys are named by HID usages, by their place in a grid, or
 * both.
 */

mod events;
mod gesture;
mod recognizer;

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::any::Any;
use core::future::{Future, poll_fn};
use core::pin::{Pin, pin};
use core::task::Poll;

pub use crate::__gestures as gestures;
use crate::device::registry::{self, Cast, Entry, Task};
use crate::device::{self, Device, DeviceClass, DeviceId, Error, Grid, Position, Result, Watch};
use crate::sync::Mutex;
use crate::time::Instant;
pub use events::Events;
pub use gesture::{Gesture, Gestures};
pub use recognizer::{Recognizer, Timing};

/// The usage pages of HID that keys are named by.
pub mod page {
    pub const GENERIC_DESKTOP: u16 = 0x01;
    pub const KEYBOARD: u16 = 0x07;
    pub const BUTTON: u16 = 0x09;
    pub const CONSUMER: u16 = 0x0c;
}

/// A usage of HID: its page and its ID in the page.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Usage {
    pub page: u16,
    pub id: u16,
}

impl Usage {
    pub const fn new(page: u16, id: u16) -> Self {
        Self { page, id }
    }

    /// Button `n` of the button page, from 1.
    pub const fn button(n: u16) -> Self {
        Self::new(page::BUTTON, n)
    }
}

/// At least one of the two is there.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    pub usage: Option<Usage>,
    pub position: Option<Position>,
}

impl Key {
    /// Its number on the button page, if it has one.
    pub fn button(&self) -> Option<u16> {
        self.usage.filter(|u| u.page == page::BUTTON).map(|u| u.id)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    Down,
    Up,
    Click,
    DoubleClick,
    LongPress,
}

impl Action {
    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Event {
    pub usage: Option<Usage>,
    pub position: Option<Position>,
    pub action: Action,
    /// Of a press or release, its first edge, before any debouncing. Of a
    /// gesture, when it was told apart.
    pub time: Instant,
    pub device: DeviceId,
}

impl Event {
    pub fn key(&self) -> Key {
        Key { usage: self.usage, position: self.position }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Info {
    pub keys: Vec<Key>,
    /// Of the positions of the keys, if they have them.
    pub grid: Option<Grid>,
    pub report: Report,
}

/// What a driver emits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Report {
    /// `Down` and `Up`, of which each subscription gets the gestures it
    /// wants, with `Timing` for what it leaves to the device.
    Levels(Timing),
    /// Gestures, as from a chip that tells them apart itself.
    Gestures,
}

impl Info {
    pub fn provides(&self, page: u16) -> bool {
        self.keys.iter().any(|key| key.usage.is_some_and(|u| u.page == page))
    }
}

/// Those with keys on `page`.
pub fn provides(page: u16) -> impl Fn(&Info) -> bool {
    move |info| info.provides(page)
}

/// Those with keys in a grid.
pub fn grid() -> impl Fn(&Info) -> bool {
    |info| info.grid.is_some()
}

pub trait Driver: Send + Sync + 'static {
    fn info(&self) -> &Info;

    /// Runs on the drivers' thread while the device is registered, and
    /// reports through `events`.
    fn run(&self, events: &Events) -> impl Future<Output = ()> + Send {
        let _ = events;
        async {}
    }

    /// Called when the subscriptions change, with what each wants of each
    /// key, for a chip that tells gestures apart.
    fn configure(&self, wanted: &[Vec<Gestures>]) {
        let _ = wanted;
    }
}

pub trait DynDriver: Send + Sync {
    fn info(&self) -> &Info;

    fn as_any(&self) -> &dyn Any;

    fn events(&self) -> &Events;

    fn configure(&self);

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
}

struct Bound<T> {
    driver: T,
    events: Events,
}

impl<T: Driver> DynDriver for Bound<T> {
    fn info(&self) -> &Info {
        self.driver.info()
    }

    fn as_any(&self) -> &dyn Any {
        &self.driver
    }

    fn events(&self) -> &Events {
        &self.events
    }

    fn configure(&self) {
        self.driver.configure(&self.events.wanted());
    }

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(join(self.driver.run(&self.events), self.events.run()))
    }
}

async fn join(a: impl Future<Output = ()>, b: impl Future<Output = ()>) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut a_done, mut b_done) = (false, false);
    poll_fn(|cx| {
        a_done = a_done || a.as_mut().poll(cx).is_ready();
        b_done = b_done || b.as_mut().poll(cx).is_ready();
        if a_done && b_done { Poll::Ready(()) } else { Poll::Pending }
    })
    .await
}

pub enum InputClass {}

impl DeviceClass for InputClass {
    type Dyn = dyn DynDriver;
    type Info = Info;

    fn info(driver: &Self::Dyn) -> &Info {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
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

type Select = dyn Fn(&Info, &Key) -> Option<Gestures> + Send + Sync;

struct Subscriber {
    select: Box<Select>,
    callback: Mutex<Box<dyn FnMut(Event) + Send>>,
    devices: Mutex<Vec<Input>>,
}

impl Subscriber {
    fn call(&self, event: Event) {
        (self.callback.lock())(event);
    }
}

/// Stops the callback when dropped. Once that returns, it is not called any
/// more.
pub struct Subscription {
    subscriber: Arc<Subscriber>,
    watch: Option<Watch>,
}

impl Input {
    /// Subscriptions that are there already get it, too.
    pub fn register<T: Driver>(driver: T) -> Self {
        let events = Events::new(driver.info());
        registry::register(Bound { driver, events }, |input: &Self| {
            input.driver().events().bind(input.id());
            input.driver().configure();
        })
    }

    /// Calls `callback` with the gestures that `select` returns for each key
    /// of every device, also of those registered later. It runs on the thread
    /// of the drivers, so it has to be short, must not wait, and must not
    /// subscribe or drop a subscription.
    pub fn subscribe(
        select: impl Fn(&Info, &Key) -> Option<Gestures> + Send + Sync + 'static,
        callback: impl FnMut(Event) + Send + 'static,
    ) -> Subscription {
        let subscriber = Arc::new(Subscriber {
            select: Box::new(select),
            callback: Mutex::new(Box::new(callback)),
            devices: Mutex::new(Vec::new()),
        });
        let watched = subscriber.clone();
        let watch = Self::watch(move |input, event| match event {
            device::Event::DeviceAdded => {
                if attach(&watched, input) {
                    input.driver().configure();
                }
            }
            device::Event::DeviceRemoved => {
                watched.devices.lock().retain(|device| device.id() != input.id());
                input.driver().events().detach(&watched);
            }
            _ => {}
        });
        Subscription { subscriber, watch: Some(watch) }
    }

    /// Whether a key of `usage` is held. `InvalidArgument` if there is none,
    /// `Unsupported` if the device reports no levels.
    pub fn is_pressed(&self, usage: Usage) -> Result<bool> {
        self.pressed(|key| key.usage == Some(usage))
    }

    /// As `is_pressed`, for the key at `position`.
    pub fn is_pressed_at(&self, position: Position) -> Result<bool> {
        self.pressed(|key| key.position == Some(position))
    }

    fn pressed(&self, matches: impl Fn(&Key) -> bool) -> Result<bool> {
        let events = self.driver().events();
        let mut found = None;
        for (index, _) in events.keys().iter().enumerate().filter(|(_, key)| matches(key)) {
            let pressed = events.is_pressed(index).ok_or(Error::Unsupported)?;
            found = Some(found.unwrap_or(false) || pressed);
        }
        found.ok_or(Error::InvalidArgument)
    }
}

/// Whether `input` has a key that `subscriber` wants.
fn attach(subscriber: &Arc<Subscriber>, input: &Input) -> bool {
    let info = input.info();
    let gestures: Vec<_> = info.keys.iter().map(|key| (subscriber.select)(info, key).filter(|g| !g.is_empty())).collect();
    if gestures.iter().all(Option::is_none) {
        return false;
    }
    input.driver().events().attach(subscriber, gestures);
    subscriber.devices.lock().push(input.clone());
    true
}

impl Drop for Subscription {
    fn drop(&mut self) {
        drop(self.watch.take());
        let devices = core::mem::take(&mut *self.subscriber.devices.lock());
        for input in devices {
            input.driver().events().detach(&self.subscriber);
            input.driver().configure();
        }
    }
}

#[cfg(test)]
mod tests;
