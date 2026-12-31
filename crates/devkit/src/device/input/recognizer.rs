/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The gestures of keys, told apart from their presses and releases or by the
 * device itself.
 */

mod judge;

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::time::Duration;

use super::links::Links;
use super::reports::Sink;
use super::{Action, Change, Element, Gestures, Info, Input, Key, Report, Source, Usage};
use crate::device::service::spawn_task;
use crate::device::{DeviceId, Position};
use crate::executor::{JoinHandle, timeout};
use crate::sync::{Mutex, Signal};
use crate::time::Instant;
use judge::Judge;

/// For the durations that a `Recognizer` leaves to the device.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Timing {
    pub double_click: Duration,
    pub long_press: Duration,
}

impl Timing {
    pub const DEFAULT: Self =
        Self { double_click: Duration::from_millis(300), long_press: Duration::from_millis(800) };
}

/// Who tells the gestures of a device's keys apart.
#[derive(Clone, Copy)]
pub enum Recognition<'a> {
    Standard(Timing),
    Driver(&'a dyn KeyRecognizer),
}

/// Of a driver whose device tells gestures apart, which it reports with
/// `Reports::recognized`.
pub trait KeyRecognizer {
    /// Called at the registration and whenever a `Recognizer` comes or goes.
    /// The gestures of the keys that it does not `take` are told apart from
    /// their presses and releases, if the device reports those.
    fn configure(&self, wanted: &mut Wanted<'_>);

    fn timing(&self) -> Timing {
        Timing::DEFAULT
    }
}

/// What the `Recognizer`s want of a device.
pub struct Wanted<'a> {
    info: Info<'a>,
    sinks: Vec<Arc<dyn Sink>>,
    taken: Vec<Key>,
}

impl Wanted<'_> {
    /// Of each `Recognizer` that wants something of `key`.
    pub fn of(&self, key: &Key) -> Vec<Gestures> {
        self.sinks.iter().filter_map(|sink| sink.wanted(self.info, key)).collect()
    }

    /// The driver tells all gestures of `key` apart. Presses and releases stay
    /// those that it reports, if it does.
    pub fn take(&mut self, key: Key) {
        self.taken.push(key);
    }
}

pub(super) fn configure(input: &Input) {
    static CONFIGURING: Mutex<()> = Mutex::new(());
    let driver = input.driver();
    let Recognition::Driver(recognizer) = driver.recognition() else { return };
    let _configuring = CONFIGURING.lock();
    let mut wanted = Wanted { info: driver.info(), sinks: driver.reports().sinks(), taken: Vec::new() };
    recognizer.configure(&mut wanted);
    driver.reports().set_taken(wanted.taken);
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

type Select = dyn Fn(Info<'_>, &Key) -> Option<Gestures> + Send + Sync;
type Callback = dyn FnMut(Event) + Send;

struct Subscriber {
    select: Box<Select>,
    callback: Mutex<Option<Box<Callback>>>,
    /// The keys that are held or may be clicked again.
    active: Mutex<Vec<Active>>,
    changed: Signal<()>,
}

struct Active {
    device: DeviceId,
    key: Key,
    judge: Judge,
}

impl Subscriber {
    fn select(&self, info: Info<'_>, key: &Key) -> Option<Gestures> {
        (self.select)(info, key).filter(|gestures| !gestures.is_empty())
    }

    fn call(&self, device: DeviceId, key: Key, action: Action, time: Instant) {
        if let Some(callback) = &mut *self.callback.lock() {
            callback(Event { usage: key.usage, position: key.position, action, time, device });
        }
    }

    fn judge(&self, input: &Input, key: Key, now: Instant) -> Option<Judge> {
        let driver = input.driver();
        let mut gestures = self.select(driver.info(), &key)?;
        let timing = match driver.recognition() {
            Recognition::Standard(timing) => timing,
            Recognition::Driver(recognizer) => {
                if driver.reports().is_taken(&key) {
                    gestures = gestures.levels();
                }
                recognizer.timing()
            }
        };
        Some(Judge::new(gestures, timing, now))
    }

    async fn run(self: Arc<Self>) {
        loop {
            let now = Instant::now();
            match self.update(now) {
                Some(next) => {
                    let _ = timeout(next.duration_since(now), self.changed.wait_async()).await;
                }
                None => self.changed.wait_async().await,
            }
        }
    }

    /// Gives what fell due. Returns when the next does.
    fn update(&self, now: Instant) -> Option<Instant> {
        let mut next: Option<Instant> = None;
        self.active.lock().retain_mut(|active| {
            let (device, key) = (active.device, active.key);
            let due = active.judge.update(now, &mut |action, at| self.call(device, key, action, at));
            next = match (next, due) {
                (Some(next), Some(due)) => Some(next.min(due)),
                (next, due) => next.or(due),
            };
            !active.judge.is_idle()
        });
        next
    }
}

impl Sink for Subscriber {
    fn accepts(&self, info: Info<'_>) -> bool {
        info.elements(|element| {
            if let Element::Key { key, source: Source::Gestures(actions) } = element
                && let Some(gestures) = self.select(info, &key)
                && let Some(action) = Action::ALL.into_iter().find(|a| gestures.contains(*a) && !actions.contains(*a))
            {
                crate::warn!("input: the device does not tell {action:?} of {key:?}");
            }
        });
        info.has_keys()
    }

    fn report(&self, input: &Input, report: &Report<'_>) {
        let Change::Key { key, pressed } = report.change else { return };
        let device = input.id();
        let mut active = self.active.lock();
        let at = match active.iter().position(|a| a.device == device && a.key == key) {
            Some(at) => at,
            None if pressed => {
                let Some(judge) = self.judge(input, key, report.time) else { return };
                active.push(Active { device, key, judge });
                active.len() - 1
            }
            None => return,
        };
        let judge = &mut active[at].judge;
        judge.level(pressed, report.time, &mut |action, at| self.call(device, key, action, at));
        if judge.is_idle() {
            active.swap_remove(at);
        }
        drop(active);
        self.changed.signal(());
    }

    fn recognized(&self, input: &Input, key: Key, action: Action, time: Instant) {
        if self.select(input.driver().info(), &key).is_some_and(|gestures| gestures.contains(action)) {
            self.call(input.id(), key, action, time);
        }
    }

    fn wanted(&self, info: Info<'_>, key: &Key) -> Option<Gestures> {
        self.select(info, key)
    }

    /// A key that was held is released, but not clicked.
    fn removed(&self, input: &Input) {
        let now = Instant::now();
        self.active.lock().retain_mut(|active| {
            if active.device != input.id() {
                return true;
            }
            let (device, key) = (active.device, active.key);
            active.judge.cancel(now, &mut |action, at| self.call(device, key, action, at));
            false
        });
    }
}

/// Gives the gestures of keys until dropped. Once that returns, its callback is
/// not called any more.
#[must_use = "the callback is only called until this is dropped"]
pub struct Recognizer {
    subscriber: Arc<Subscriber>,
    _links: Links,
    task: Option<JoinHandle<()>>,
}

impl Recognizer {
    /// Calls `callback` with the gestures that `select` returns for each key of
    /// every device, also of those registered later. `select` is asked as a key
    /// is pressed. `callback` runs as that of `Input::subscribe`.
    pub fn subscribe(
        select: impl Fn(Info<'_>, &Key) -> Option<Gestures> + Send + Sync + 'static,
        callback: impl FnMut(Event) + Send + 'static,
    ) -> Self {
        let subscriber = Arc::new(Subscriber {
            select: Box::new(select),
            callback: Mutex::new(Some(Box::new(callback))),
            active: Mutex::new(Vec::new()),
            changed: Signal::new(),
        });
        let task = spawn_task(subscriber.clone().run());
        Self { _links: Links::new(subscriber.clone()), subscriber, task: Some(task) }
    }
}

impl Drop for Recognizer {
    fn drop(&mut self) {
        let callback = self.subscriber.callback.lock().take();
        drop(callback);
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}
