/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use super::{Action, Contact, Gestures, Info, Input, Key, Usage};
use crate::device::DeviceId;
use crate::sync::{Mutex, Spinlock};
use crate::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change<'a> {
    Key { key: Key, pressed: bool },
    /// Of one report, in the order of the elements; those that stayed the same
    /// may be left out.
    Axes(&'a [(Usage, i32)]),
    /// All fingers on the device at a time; none once they all left.
    Contacts(&'a [Contact]),
}

/// What a device told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Report<'a> {
    pub change: Change<'a>,
    /// Of a press or release, its first edge, before any debouncing. Of others,
    /// when they were read.
    pub time: Instant,
    pub device: DeviceId,
}

/// Where the reports of devices go.
pub(super) trait Sink: Send + Sync {
    fn accepts(&self, info: Info<'_>) -> bool;

    fn report(&self, input: &Input, report: &Report<'_>);

    /// A gesture that the device told apart.
    fn recognized(&self, input: &Input, key: Key, action: Action, time: Instant) {
        let _ = (input, key, action, time);
    }

    fn wanted(&self, info: Info<'_>, key: &Key) -> Option<Gestures> {
        let _ = (info, key);
        None
    }

    /// Before the releases of what is held as `input` goes.
    fn removed(&self, input: &Input) {
        let _ = input;
    }
}

/// What a driver reports through, given to its `run`. The callbacks run before
/// a call returns.
pub struct Reports {
    held: Mutex<Vec<Key>>,
    contacts: Spinlock<Latest>,
    /// Those whose gestures the driver tells apart.
    taken: Mutex<Vec<Key>>,
    inner: Mutex<Inner>,
}

struct Latest {
    contacts: Vec<Contact>,
    count: usize,
}

struct Inner {
    /// From the registration to the removal.
    input: Option<Input>,
    sinks: Vec<Arc<dyn Sink>>,
}

impl Reports {
    pub(super) fn new(info: Info<'_>) -> Self {
        let contacts = vec![Contact::default(); info.surface.map_or(0, |surface| surface.max_contacts.into())];
        Self {
            held: Mutex::new(Vec::new()),
            contacts: Spinlock::new(Latest { contacts, count: 0 }),
            taken: Mutex::new(Vec::new()),
            inner: Mutex::new(Inner { input: None, sinks: Vec::new() }),
        }
    }

    /// A press of a key that is held, or a release of one that is not, is not
    /// passed on.
    pub fn key(&self, key: Key, pressed: bool, time: Instant) {
        {
            let mut held = self.held.lock();
            match (held.iter().position(|k| *k == key), pressed) {
                (None, true) => held.push(key),
                (Some(at), false) => {
                    held.swap_remove(at);
                }
                _ => return,
            }
        }
        self.report(Change::Key { key, pressed }, time);
    }

    /// The axes of one report.
    pub fn axes(&self, values: &[(Usage, i32)], time: Instant) {
        if !values.is_empty() {
            self.report(Change::Axes(values), time);
        }
    }

    /// The fingers read at `time`, at most `max_contacts`; none if they all
    /// left. None again after none is not passed on.
    pub fn contacts(&self, contacts: &[Contact], time: Instant) {
        let (count, was_released) = self.contacts.with(|latest| {
            let count = contacts.len().min(latest.contacts.len());
            let was_released = latest.count == 0;
            latest.contacts[..count].copy_from_slice(&contacts[..count]);
            latest.count = count;
            (count, was_released)
        });
        if count > 0 || !was_released {
            self.report(Change::Contacts(&contacts[..count]), time);
        }
    }

    /// A gesture of a key that the driver tells apart itself.
    pub fn recognized(&self, key: Key, action: Action, time: Instant) {
        let inner = self.inner.lock();
        let Some(input) = &inner.input else { return };
        for sink in &inner.sinks {
            sink.recognized(input, key, action, time);
        }
    }

    fn report(&self, change: Change<'_>, time: Instant) {
        let inner = self.inner.lock();
        if let Some(input) = &inner.input {
            inner.report(input, change, time);
        }
    }

    pub(super) fn is_held(&self, matches: impl Fn(&Key) -> bool) -> bool {
        self.held.lock().iter().any(matches)
    }

    pub(super) fn latest_contacts(&self, out: &mut [Contact]) -> usize {
        self.contacts.with(|latest| {
            let count = latest.count.min(out.len());
            out[..count].copy_from_slice(&latest.contacts[..count]);
            count
        })
    }

    pub(super) fn is_taken(&self, key: &Key) -> bool {
        self.taken.lock().contains(key)
    }

    pub(super) fn set_taken(&self, keys: Vec<Key>) {
        *self.taken.lock() = keys;
    }

    pub(super) fn bind(&self, input: Input) {
        self.inner.lock().input = Some(input);
    }

    /// Releases what is held. Nothing is passed on after.
    pub(super) fn close(&self) {
        let mut inner = self.inner.lock();
        let Some(input) = inner.input.take() else { return };
        for sink in &inner.sinks {
            sink.removed(&input);
        }
        let time = Instant::now();
        let held = core::mem::take(&mut *self.held.lock());
        for key in held {
            inner.report(&input, Change::Key { key, pressed: false }, time);
        }
        if self.contacts.with(|latest| core::mem::take(&mut latest.count)) > 0 {
            inner.report(&input, Change::Contacts(&[]), time);
        }
    }

    pub(super) fn attach(&self, sink: &Arc<dyn Sink>) {
        self.inner.lock().sinks.push(sink.clone());
    }

    pub(super) fn detach(&self, sink: &Arc<dyn Sink>) {
        self.inner.lock().sinks.retain(|s| !Arc::ptr_eq(s, sink));
    }

    pub(super) fn sinks(&self) -> Vec<Arc<dyn Sink>> {
        self.inner.lock().sinks.clone()
    }
}

impl Inner {
    fn report(&self, input: &Input, change: Change<'_>, time: Instant) {
        let report = Report { change, time, device: input.id() };
        for sink in &self.sinks {
            sink.report(input, &report);
        }
    }
}
