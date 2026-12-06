/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use super::{Action, Event, Gestures, Info, Key, Recognizer, Report, Subscriber, Timing};
use crate::device::DeviceId;
use crate::executor::timeout;
use crate::sync::{Mutex, Signal, Spinlock};
use crate::time::Instant;

/// What a driver reports through, given to its `run`. Keys are given by their
/// index in `Info::keys`.
pub struct Events {
    keys: Vec<Key>,
    /// `None` for a device that reports gestures.
    timing: Option<Timing>,
    pressed: Spinlock<Vec<bool>>,
    changed: Signal<()>,
    inner: Mutex<Inner>,
}

struct Inner {
    device: Option<DeviceId>,
    attachments: Vec<Attachment>,
}

struct Attachment {
    subscriber: Arc<Subscriber>,
    gestures: Vec<Option<Gestures>>,
    recognizers: Vec<Option<Recognizer>>,
}

impl Events {
    pub(super) fn new(info: &Info) -> Self {
        let timing = match info.report {
            Report::Levels(timing) => Some(timing),
            Report::Gestures => None,
        };
        Self {
            keys: info.keys.clone(),
            timing,
            pressed: Spinlock::new(vec![false; info.keys.len()]),
            changed: Signal::new(),
            inner: Mutex::new(Inner { device: None, attachments: Vec::new() }),
        }
    }

    /// What happened to `key` at `time`. On a device that reports levels, a
    /// `Down` or `Up` goes through the recognizer of each subscription. The
    /// callbacks run before this returns.
    pub fn emit(&self, key: usize, action: Action, time: Instant) {
        let pressed = match action {
            Action::Down => true,
            Action::Up => false,
            _ => return self.deliver(key, action, time),
        };
        let Some(timing) = self.timing else {
            return self.deliver(key, action, time);
        };
        self.pressed.with(|levels| levels[key] = pressed);
        let mut inner = self.inner.lock();
        let Some(device) = inner.device else { return };
        for attachment in &mut inner.attachments {
            let Some(gestures) = attachment.gestures[key] else { continue };
            let recognizer = attachment.recognizers[key].get_or_insert_with(|| Recognizer::new(gestures, timing, time));
            let subscriber = &attachment.subscriber;
            recognizer.level(pressed, time, &mut |action, at| subscriber.call(self.event(key, device, action, at)));
        }
        drop(inner);
        self.changed.signal(());
    }

    fn deliver(&self, key: usize, action: Action, time: Instant) {
        let inner = self.inner.lock();
        let Some(device) = inner.device else { return };
        for attachment in &inner.attachments {
            if attachment.gestures[key].is_some_and(|g| g.contains(action)) {
                attachment.subscriber.call(self.event(key, device, action, time));
            }
        }
    }

    /// Gives what the recognizers have due, for as long as the device is.
    pub(super) async fn run(&self) {
        if self.timing.is_none() {
            return;
        }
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

    fn update(&self, now: Instant) -> Option<Instant> {
        let mut inner = self.inner.lock();
        let device = inner.device?;
        let mut next: Option<Instant> = None;
        for attachment in &mut inner.attachments {
            let subscriber = &attachment.subscriber;
            for (key, recognizer) in attachment.recognizers.iter_mut().enumerate() {
                let Some(recognizer) = recognizer else { continue };
                let due = recognizer.update(now, &mut |action, at| subscriber.call(self.event(key, device, action, at)));
                next = match (next, due) {
                    (Some(next), Some(due)) => Some(next.min(due)),
                    (next, due) => next.or(due),
                };
            }
        }
        next
    }

    pub(super) fn keys(&self) -> &[Key] {
        &self.keys
    }

    /// `None` for a device that reports gestures.
    pub(super) fn is_pressed(&self, key: usize) -> Option<bool> {
        self.timing.map(|_| self.pressed.with(|levels| levels[key]))
    }

    /// For each key, what each subscription wants of it.
    pub(super) fn wanted(&self) -> Vec<Vec<Gestures>> {
        let inner = self.inner.lock();
        (0..self.keys.len()).map(|key| inner.attachments.iter().filter_map(|a| a.gestures[key]).collect()).collect()
    }

    pub(super) fn bind(&self, device: DeviceId) {
        self.inner.lock().device = Some(device);
    }

    pub(super) fn attach(&self, subscriber: &Arc<Subscriber>, gestures: Vec<Option<Gestures>>) {
        let recognizers = vec![None; gestures.len()];
        let attachment = Attachment { subscriber: subscriber.clone(), gestures, recognizers };
        self.inner.lock().attachments.push(attachment);
    }

    pub(super) fn detach(&self, subscriber: &Arc<Subscriber>) {
        self.inner.lock().attachments.retain(|a| !Arc::ptr_eq(&a.subscriber, subscriber));
    }

    fn event(&self, key: usize, device: DeviceId, action: Action, time: Instant) -> Event {
        let Key { usage, position } = self.keys[key];
        Event { usage, position, action, time, device }
    }
}
