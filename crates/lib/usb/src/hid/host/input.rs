/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * HID interfaces as `Input`s, one for each application of the reports.
 */

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::future::poll_fn;
use core::pin::pin;
use core::sync::atomic::{AtomicUsize, Ordering};
use core::task::Poll;

use devkit::IoBuffer;
use devkit::device::input::{self, Axis, Element, Elements, Info, Input, Kind, Range, Source, Usage, page};
use devkit::executor::{sleep, timeout};
use devkit::sync::{Mutex, Signal};
use devkit::time::{Duration, Instant};

use super::Hid;
use crate::hid::CLASS_HID;
use crate::hid::report::{Field, ReportKind, Reports};
use crate::host::{Device, Error, Result};

const RETRY: Duration = Duration::from_millis(20);
const MAX_FAILURES: u32 = 10;
/// How often it is checked whether an `Input` that is to take a report is gone.
const PATIENCE: Duration = Duration::from_millis(100);

const FIRST_VENDOR_PAGE: u16 = 0xff00;
/// The errors of a keyboard, in place of its keys, such as too many of them.
const LAST_KEYBOARD_ERROR: u16 = 0x03;

/// Claims the HID interfaces of `device` whose reports have keys or axes, and
/// registers them as `Input`s, more than one for an interface that is several
/// devices at once. They are removed as the device is unplugged. An interface
/// that fails is logged and left out, such as one that is claimed.
pub async fn register(device: &Device) -> Vec<Input> {
    let mut inputs = Vec::new();
    for interface in device.configuration().interfaces().filter(|i| (i.class, i.alternate) == (CLASS_HID, 0)) {
        match register_interface(device, interface.number).await {
            Ok(registered) => inputs.extend(registered),
            Err(error) => devkit::error!("HID interface {}: {error:?}", interface.number),
        }
    }
    inputs
}

async fn register_interface(device: &Device, number: u8) -> Result<Vec<Input>> {
    let hid = Hid::claim(device, number).await?;
    let buffer = hid.buffer()?;
    let reports = hid.reports.clone();
    let applications = 0..reports.applications().len() as u8;
    let applications: Vec<_> = applications.filter(|&a| fields(&reports, a).next().is_some()).collect();
    if applications.is_empty() {
        return Ok(Vec::new());
    }
    let shared = Arc::new(Shared { reports, running: AtomicUsize::new(applications.len()), ended: Signal::new() });
    let mut parts = Vec::new();
    for application in applications {
        let feed = Arc::new(Feed { report: Mutex::new(Vec::new()), ready: Signal::new(), taken: Signal::new() });
        let driver = Driver { shared: shared.clone(), application, feed: feed.clone() };
        match Input::register(driver) {
            Ok(input) => parts.push(Part { application, feed, input }),
            Err(error) => {
                devkit::error!("HID interface {number}, application {application}: {error:?}");
                drop(Running(&shared));
            }
        }
    }
    let inputs = parts.iter().map(|part| part.input.clone()).collect();
    devkit::device::spawn(async move {
        // Lets go of the interface before the `Input`s are removed.
        let result = read(hid, &shared, buffer, &parts).await;
        if let Err(error) = result
            && error != Error::NoDevice
        {
            devkit::error!("HID interface {number} is given up: {error:?}");
        }
        parts.iter().for_each(|part| part.input.remove());
    });
    Ok(inputs)
}

/// Those that an `Input` tells of.
fn fields(reports: &Reports, application: u8) -> impl Iterator<Item = &Field> {
    reports.fields().iter().filter(move |field| {
        (field.kind, field.application) == (ReportKind::Input, application)
            && (1..FIRST_VENDOR_PAGE).contains(&field.usage.page)
    })
}

fn is_keys(field: &Field) -> bool {
    field.is_array || field.size == 1 && !field.is_relative
}

/// What the `Input`s have for as long as an application has them, so not the
/// interface.
struct Shared {
    reports: Arc<Reports>,
    /// How many of the drivers' `run`s have not ended.
    running: AtomicUsize,
    /// None of them is left.
    ended: Signal<()>,
}

/// An `Input`, as the task that reads the reports knows it.
struct Part {
    application: u8,
    feed: Arc<Feed>,
    input: Input,
}

/// A report on its way to the driver whose `run` tells of it.
struct Feed {
    report: Mutex<Vec<u8>>,
    ready: Signal<Instant>,
    taken: Signal<()>,
}

/// Until the device or all `Input`s are gone, or it only gives errors.
async fn read(hid: Hid, shared: &Shared, mut buffer: IoBuffer, parts: &[Part]) -> Result<()> {
    let mut failures = 0;
    while !parts.iter().all(|part| part.input.is_removed()) {
        let result = {
            let (mut reading, mut ended) = (pin!(hid.read(&mut buffer)), pin!(shared.ended.wait_async()));
            poll_fn(|cx| match ended.as_mut().poll(cx) {
                Poll::Ready(()) => Poll::Ready(None),
                Poll::Pending => reading.as_mut().poll(cx).map(Some),
            })
            .await
        };
        let time = Instant::now();
        match result {
            None => break,
            Some(Ok(len)) => {
                failures = 0;
                pass_on(hid.reports(), &buffer[..len], parts, time).await;
            }
            Some(Err(Error::NoDevice)) => return Err(Error::NoDevice),
            Some(Err(error)) => {
                failures += 1;
                if failures == MAX_FAILURES {
                    return Err(error);
                }
                sleep(RETRY).await;
                if error == Error::Stall {
                    // Reading fails again if this does.
                    let _ = hid.clear_halt().await;
                }
            }
        }
    }
    Ok(())
}

async fn pass_on(reports: &Reports, report: &[u8], parts: &[Part], time: Instant) {
    let Some((id, _)) = reports.split(report) else { return };
    for part in parts.iter().filter(|part| fields(reports, part.application).any(|field| field.report == id)) {
        {
            let mut copy = part.feed.report.lock();
            copy.clear();
            copy.extend_from_slice(report);
        }
        part.feed.ready.signal(time);
        while !part.input.is_removed() && timeout(PATIENCE, part.feed.taken.wait_async()).await.is_err() {}
    }
}

struct Driver {
    shared: Arc<Shared>,
    application: u8,
    feed: Arc<Feed>,
}

impl Driver {
    fn fields(&self) -> impl Iterator<Item = &Field> {
        fields(&self.shared.reports, self.application)
    }
}

impl Elements for Driver {
    fn each(&self, visit: &mut dyn FnMut(Element)) {
        for field in self.fields() {
            let Usage { page, id } = field.usage;
            // Of the usages, as many as there are values.
            let last = if field.is_array { field.last } else { field.usage_at(field.count - 1).id };
            if !is_keys(field) {
                let range = if field.is_relative { Range::Relative } else { Range::Absolute { min: field.min, max: field.max } };
                (id..=last).for_each(|id| visit(Element::Axis(Axis { usage: Usage::new(page, id), range })));
            } else if id == last {
                visit(Element::Key { key: field.usage.into(), source: Source::Raw });
            } else {
                visit(Element::Keys { page, first: id.max(1), last });
            }
        }
    }
}

impl input::Driver for Driver {
    fn info(&self) -> Info<'_> {
        let usage = self.shared.reports.applications()[usize::from(self.application)];
        let kind = match (usage.page, usage.id) {
            (page::GENERIC_DESKTOP, 0x01 | 0x02) => Kind::Mouse,
            (page::GENERIC_DESKTOP, 0x04 | 0x05 | 0x08) => Kind::Gamepad,
            (page::GENERIC_DESKTOP, 0x06 | 0x07) => Kind::Keyboard,
            _ => Kind::Other,
        };
        Info { kind, surface: None, grid: None, elements: self }
    }

    async fn run(&self, reports: &input::Reports) {
        let _running = Running(&self.shared);
        let mut decoder = Decoder::default();
        loop {
            let time = self.feed.ready.wait_async().await;
            if let Some((id, report)) = self.shared.reports.split(&self.feed.report.lock()) {
                decoder.decode(|| self.fields().filter(move |field| field.report == id), id, report);
                decoder.tell(reports, time);
            }
            self.feed.taken.signal(());
        }
    }
}

struct Running<'a>(&'a Shared);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if self.0.running.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.0.ended.signal(());
        }
    }
}

/// Turns reports, which have the state of all keys, into what changed.
#[derive(Default)]
struct Decoder {
    /// With the ID of the report that has them.
    held: Vec<(u8, Usage)>,
    now: Vec<(u8, Usage)>,
    axes: Vec<(Usage, i32)>,
    /// The ID of the report whose keys are in `now`.
    report: u8,
}

impl Decoder {
    /// `fields` are those of the report.
    fn decode<'a, F: Iterator<Item = &'a Field>>(&mut self, fields: impl Fn() -> F, id: u8, report: &[u8]) {
        self.report = id;
        self.now.clear();
        self.axes.clear();
        for field in fields() {
            if field.is_array {
                self.select(field, id, report);
            } else if is_keys(field) {
                let on = field.values(report).enumerate().filter(|(_, value)| *value != 0);
                self.now.extend(on.map(|(index, _)| (id, field.usage_at(index as u16))));
            } else {
                let values = field.values(report).enumerate().filter(|(_, value)| !field.is_relative || *value != 0);
                self.axes.extend(values.map(|(index, value)| (field.usage_at(index as u16), value)));
            }
        }
    }

    fn select(&mut self, field: &Field, id: u8, report: &[u8]) {
        let is_error = |usage: Usage| usage.page == page::KEYBOARD && (1..=LAST_KEYBOARD_ERROR).contains(&usage.id);
        if field.selected(report).any(is_error) {
            // The keys are unknown, so they stay as they were.
            let kept = |(i, usage): &&(u8, Usage)| {
                *i == id && usage.page == field.usage.page && (field.usage.id..=field.last).contains(&usage.id)
            };
            self.now.extend(self.held.iter().filter(kept));
        } else {
            self.now.extend(field.selected(report).filter(|usage| usage.id != 0).map(|usage| (id, usage)));
        }
    }

    /// First where the axes are, as buttons change there.
    fn tell(&mut self, reports: &input::Reports, time: Instant) {
        reports.axes(&self.axes, time);
        let Self { held, now, report, .. } = self;
        held.retain(|key| {
            let is_held = key.0 != *report || now.contains(key);
            if !is_held {
                reports.key(key.1.into(), false, time);
            }
            is_held
        });
        for key in now {
            if !held.contains(key) {
                held.push(*key);
                reports.key(key.1.into(), true, time);
            }
        }
    }
}

#[cfg(test)]
mod tests;
