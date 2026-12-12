/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::time::Duration;
use std::sync::mpsc;
use std::sync::Mutex as StdMutex;

use crate::sync::{Receiver, Sender, channel};

use super::*;

const QUIET: Duration = Duration::from_millis(50);

struct Fake {
    info: Info,
    commands: Receiver<Vec<Contact>>,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, samples: &Samples) {
        while let Some(contacts) = self.commands.recv_async().await {
            samples.emit(&contacts, Instant::now());
        }
    }
}

/// The tests share the devices, so each tells its own apart by the width.
fn info(width: u16) -> Info {
    Info { size: Size::new(width, 100), max_contacts: 2, display: None }
}

fn fake(width: u16) -> (Touch, Sender<Vec<Contact>>) {
    crate::device::started();
    let (tx, commands) = channel(16);
    (Touch::register(Fake { info: info(width), commands }).unwrap(), tx)
}

fn subscribe(width: u16) -> (Subscription, Log) {
    crate::device::started();
    let (tx, rx) = mpsc::channel();
    let tx = StdMutex::new(tx);
    let subscription = Touch::subscribe(
        move |info| info.size.width == width,
        move |sample| tx.lock().unwrap().send(sample.contacts.to_vec()).unwrap(),
    );
    (subscription, Log(rx))
}

struct Log(mpsc::Receiver<Vec<Contact>>);

impl Log {
    /// The next `n`, then nothing more for a while.
    fn take(&self, n: usize) -> Vec<Vec<Contact>> {
        let got = (0..n).map(|_| self.0.recv_timeout(Duration::from_secs(2)).expect("too few")).collect();
        assert_eq!(self.0.recv_timeout(QUIET).ok(), None, "too many");
        got
    }
}

fn at(x: u16, y: u16, id: u8) -> Contact {
    Contact { x, y, id }
}

#[test]
fn subscriptions_get_samples_of_devices_before_and_after_them() {
    let (_, early) = fake(1);
    let (subscription, log) = subscribe(1);
    let (_, late) = fake(1);
    early.send(vec![at(1, 2, 0)]).unwrap();
    late.send(vec![at(3, 4, 7), at(5, 6, 8)]).unwrap();
    let got = log.take(2);
    assert!(got.contains(&vec![at(1, 2, 0)]), "{got:?}");
    assert!(got.contains(&vec![at(3, 4, 7), at(5, 6, 8)]), "{got:?}");
    drop(subscription);
    early.send(vec![at(1, 2, 0)]).unwrap();
    log.take(0);
}

#[test]
fn only_the_first_release_is_passed_on() {
    let (_, tx) = fake(2);
    let (_subscription, log) = subscribe(2);
    tx.send(vec![]).unwrap();
    tx.send(vec![at(1, 1, 0)]).unwrap();
    tx.send(vec![]).unwrap();
    tx.send(vec![]).unwrap();
    assert_eq!(log.take(2), [vec![at(1, 1, 0)], vec![]]);
}

#[test]
fn contacts_are_those_of_the_latest_sample() {
    let (touch, tx) = fake(3);
    let (_subscription, log) = subscribe(3);
    let mut out = [Contact::default(); 3];
    assert_eq!(touch.contacts(&mut out), 0);
    tx.send(vec![at(1, 1, 0), at(2, 2, 1), at(3, 3, 2)]).unwrap();
    assert_eq!(log.take(1), [vec![at(1, 1, 0), at(2, 2, 1)]]);
    assert_eq!(touch.contacts(&mut out), 2);
    assert_eq!(out[..2], [at(1, 1, 0), at(2, 2, 1)]);
    assert_eq!(touch.contacts(&mut out[..1]), 1);
    tx.send(vec![]).unwrap();
    log.take(1);
    assert_eq!(touch.contacts(&mut out), 0);
}

#[test]
fn mappings_are_checked() {
    crate::device::started();
    let display = fake(4).0.id();
    let axis = |from, edges| Axis { from, edges };
    let mapping = |x, y| Some(Mapping { display, x, y });
    let register = |max_contacts, display| {
        let (_, commands) = channel(1);
        Touch::register(Fake { info: Info { size: Size::new(4, 100), max_contacts, display }, commands }).map(|_| ())
    };
    assert_eq!(register(2, mapping(axis(ChipAxis::X, (0, 4)), axis(ChipAxis::Y, (0, 100)))), Ok(()));
    assert_eq!(register(2, mapping(axis(ChipAxis::Y, (100, 0)), axis(ChipAxis::X, (4, 0)))), Ok(()));
    assert_eq!(register(0, None), Err(Error::InvalidArgument));
    assert_eq!(register(2, mapping(axis(ChipAxis::X, (0, 4)), axis(ChipAxis::X, (0, 4)))), Err(Error::InvalidArgument));
    assert_eq!(register(2, mapping(axis(ChipAxis::X, (2, 2)), axis(ChipAxis::Y, (0, 100)))), Err(Error::InvalidArgument));
    assert_eq!(register(2, mapping(axis(ChipAxis::X, (0, 5)), axis(ChipAxis::Y, (0, 100)))), Err(Error::InvalidArgument));
}
