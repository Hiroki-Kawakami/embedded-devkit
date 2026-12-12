/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec;
use core::time::Duration;
use std::sync::mpsc;
use std::sync::{Arc as StdArc, Mutex as StdMutex};

use crate::sync::{Receiver, Sender, channel};

use super::*;

const TIMING: Timing = Timing { double_click: Duration::from_millis(300), long_press: Duration::from_millis(800) };
const QUIET: Duration = Duration::from_millis(50);

type Configured = StdArc<StdMutex<Vec<Vec<Vec<Gestures>>>>>;

/// Emits what it is sent. The tests share the devices, so each uses keys of a
/// page of its own.
struct Fake {
    info: Info,
    commands: Receiver<(usize, Action, Instant)>,
    configured: Configured,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, events: &Events) {
        while let Some((key, action, time)) = self.commands.recv_async().await {
            events.emit(key, action, time);
        }
    }

    fn configure(&self, wanted: &[Vec<Gestures>]) {
        self.configured.lock().unwrap().push(wanted.to_vec());
    }
}

fn fake(page: u16, buttons: u16, report: Report) -> (Input, Sender<(usize, Action, Instant)>, Configured) {
    crate::device::started();
    let keys = (1..=buttons).map(|id| Key { usage: Some(Usage::new(page, id)), position: None }).collect();
    let (tx, commands) = channel(16);
    let configured = Configured::default();
    let fake = Fake { info: Info { keys, grid: None, report }, commands, configured: configured.clone() };
    (Input::register(fake), tx, configured)
}

fn subscribe(page: u16, select: impl Fn(u16) -> Option<Gestures> + Send + Sync + 'static) -> (Subscription, Log) {
    crate::device::started();
    let (tx, rx) = mpsc::channel();
    let tx = StdMutex::new(tx);
    let subscription = Input::subscribe(
        move |_, key| key.usage.filter(|u| u.page == page).and_then(|u| select(u.id)),
        move |event| tx.lock().unwrap().send((event.usage.unwrap().id, event.action)).unwrap(),
    );
    (subscription, Log(rx))
}

struct Log(mpsc::Receiver<(u16, Action)>);

impl Log {
    /// The next `n`, then nothing more for a while.
    fn take(&self, n: usize) -> Vec<(u16, Action)> {
        let got = (0..n).map(|_| self.0.recv_timeout(Duration::from_secs(2)).expect("too few")).collect();
        assert_eq!(self.0.recv_timeout(QUIET).ok(), None, "too many");
        got
    }
}

fn press(tx: &Sender<(usize, Action, Instant)>, key: usize, down: bool, time: Instant) {
    tx.send((key, if down { Action::Down } else { Action::Up }, time)).unwrap();
}

#[test]
fn each_key_gets_the_gestures_selected_for_it() {
    let (_input, tx, _) = fake(0xff01, 2, Report::Levels(TIMING));
    let (_subscription, log) = subscribe(0xff01, |id| match id {
        1 => gestures![Click],
        _ => gestures![Down, Up],
    });
    let now = Instant::now();
    press(&tx, 0, true, now);
    press(&tx, 0, false, now);
    press(&tx, 1, true, now);
    press(&tx, 1, false, now);
    assert_eq!(log.take(3), [(1, Action::Click), (2, Action::Down), (2, Action::Up)]);
}

#[test]
fn devices_registered_later_are_subscribed_to() {
    let (_subscription, log) = subscribe(0xff02, |_| gestures![Down]);
    let (_input, tx, configured) = fake(0xff02, 1, Report::Levels(TIMING));
    assert_eq!(configured.lock().unwrap().last().unwrap()[0].len(), 1);
    press(&tx, 0, true, Instant::now());
    assert_eq!(log.take(1), [(1, Action::Down)]);
}

#[test]
fn a_dropped_subscription_gets_nothing_more() {
    let (input, tx, configured) = fake(0xff03, 1, Report::Levels(TIMING));
    let (subscription, log) = subscribe(0xff03, |_| gestures![Down]);
    let found = Input::find(provides(0xff03)).next().unwrap();
    assert_eq!(found.id(), input.id());
    drop(subscription);
    assert_eq!(configured.lock().unwrap().last().unwrap(), &[Vec::<Gestures>::new()]);
    press(&tx, 0, true, Instant::now());
    log.take(0);
}

#[test]
fn drivers_hear_what_the_subscriptions_want() {
    let (_input, _tx, configured) = fake(0xff04, 1, Report::Gestures);
    let (a, _) = subscribe(0xff04, |_| gestures![Click]);
    let (_b, _) = subscribe(0xff04, |_| gestures![LongPress(None)]);
    let (_c, _) = subscribe(0xff04, |_| None);
    drop(a);
    let click = Gestures::of(&[Gesture::Click]);
    let long = Gestures::of(&[Gesture::LongPress(None)]);
    assert_eq!(*configured.lock().unwrap(), [vec![vec![]], vec![vec![click]], vec![vec![click, long]], vec![vec![long]]]);
}

#[test]
fn subscriptions_with_different_gestures_click_at_different_times() {
    let (_input, tx, _) = fake(0xff05, 1, Report::Levels(TIMING));
    let (_fast, fast) = subscribe(0xff05, |_| gestures![Click]);
    let (_slow, slow) = subscribe(0xff05, |_| gestures![Click, DoubleClick(None)]);
    let start = Instant::now();
    press(&tx, 0, true, start);
    press(&tx, 0, false, start);
    assert_eq!(fast.take(1), [(1, Action::Click)]);
    assert!(start.elapsed() < Duration::from_millis(300));
    assert_eq!(slow.take(1), [(1, Action::Click)]);
    assert!(start.elapsed() >= Duration::from_millis(300));
}

#[test]
fn judged_gestures_go_to_those_that_want_them() {
    let (_input, tx, _) = fake(0xff07, 1, Report::Gestures);
    let (_click, clicks) = subscribe(0xff07, |_| gestures![Click]);
    let (_long, longs) = subscribe(0xff07, |_| gestures![LongPress(None)]);
    tx.send((0, Action::Click, Instant::now())).unwrap();
    assert_eq!(clicks.take(1), [(1, Action::Click)]);
    longs.take(0);
}

#[test]
fn presses_are_told_by_usage_or_position() {
    let (input, tx, _) = fake(0xff08, 2, Report::Levels(TIMING));
    let (_subscription, log) = subscribe(0xff08, |_| gestures![Down]);
    assert_eq!(input.is_pressed(Usage::new(0xff08, 2)), Ok(false));
    press(&tx, 1, true, Instant::now());
    log.take(1);
    assert_eq!(input.is_pressed(Usage::new(0xff08, 2)), Ok(true));
    assert_eq!(input.is_pressed(Usage::new(0xff08, 3)), Err(Error::InvalidArgument));
    assert_eq!(input.is_pressed_at(Position { row: 0, col: 0 }), Err(Error::InvalidArgument));
    let (judged, _, _) = fake(0xff09, 1, Report::Gestures);
    assert_eq!(judged.is_pressed(Usage::new(0xff09, 1)), Err(Error::Unsupported));
}

#[test]
fn gestures_of_a_list_take_the_last_of_a_kind() {
    let gestures = Gestures::from(&[Gesture::DoubleClick(Some(Duration::from_millis(1))), Gesture::DoubleClick(None)]);
    assert_eq!(gestures.double_click(), Some(None));
    assert!(gestures.contains(Action::DoubleClick) && !gestures.contains(Action::Click));
    assert_eq!(gestures![Click, Down], Some(Gestures::from(&[Gesture::Down, Gesture::Click])));
    assert!(Gestures::from(&[]).is_empty());
}

#[test]
#[should_panic(expected = "twice")]
fn a_gesture_twice_panics() {
    let list = vec![Gesture::Click, Gesture::Click];
    Gestures::of(&list);
}
