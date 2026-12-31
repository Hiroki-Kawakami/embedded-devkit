/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec;
use alloc::vec::Vec;
use core::time::Duration;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc as StdArc, Mutex as StdMutex};

use super::*;
use crate::device::display::Size;
use crate::sync::{Receiver, Sender, channel};

const TIMING: Timing = Timing { double_click: Duration::from_millis(300), long_press: Duration::from_millis(800) };
const QUIET: Duration = Duration::from_millis(50);
const LONG: Duration = Duration::from_millis(25);

type Configured = StdArc<StdMutex<Vec<Vec<Gestures>>>>;

enum Command {
    Key(u16, bool, Instant),
    Recognized(u16, Action),
    Axes(Vec<(Usage, i32)>),
    Contacts(Vec<Contact>),
}

/// Reports what it is sent. The tests share the devices, so each uses keys of a
/// page of its own, or a surface of its own width.
struct Fake {
    page: u16,
    elements: Vec<Element>,
    surface: Option<Surface>,
    commands: Receiver<Command>,
    chip: Option<Chip>,
}

/// Tells the gestures of key 1 apart, but only while one `Recognizer` wants
/// some.
struct Chip {
    page: u16,
    configured: Configured,
}

impl KeyRecognizer for Chip {
    fn configure(&self, wanted: &mut Wanted<'_>) {
        let key = Usage::new(self.page, 1).into();
        let of = wanted.of(&key);
        if of.len() == 1 {
            wanted.take(key);
        }
        // The recognizers of other tests have it configured as well.
        let mut configured = self.configured.lock().unwrap();
        if configured.last() != Some(&of) {
            configured.push(of);
        }
    }

    fn timing(&self) -> Timing {
        TIMING
    }
}

impl Elements for Fake {
    fn each(&self, visit: &mut dyn FnMut(Element)) {
        self.elements.iter().copied().for_each(visit);
    }
}

impl Driver for Fake {
    fn info(&self) -> Info<'_> {
        Info { kind: Kind::Other, surface: self.surface, grid: None, elements: self }
    }

    async fn run(&self, reports: &Reports) {
        while let Some(command) = self.commands.recv_async().await {
            let now = Instant::now();
            match command {
                Command::Key(id, pressed, time) => reports.key(Usage::new(self.page, id).into(), pressed, time),
                Command::Recognized(id, action) => reports.recognized(Usage::new(self.page, id).into(), action, now),
                Command::Axes(values) => reports.axes(&values, now),
                Command::Contacts(contacts) => reports.contacts(&contacts, now),
            }
        }
    }

    fn recognition(&self) -> Recognition<'_> {
        match &self.chip {
            Some(chip) => Recognition::Driver(chip),
            None => Recognition::Standard(TIMING),
        }
    }
}

fn register(page: u16, elements: Vec<Element>, chip: bool) -> (Input, Sender<Command>, Configured) {
    crate::device::started();
    let (tx, commands) = channel(16);
    let configured = Configured::default();
    let chip = chip.then(|| Chip { page, configured: configured.clone() });
    (Input::register(Fake { page, elements, surface: None, commands, chip }).unwrap(), tx, configured)
}

fn key(page: u16, id: u16, source: Source) -> Element {
    Element::Key { key: Usage::new(page, id).into(), source }
}

fn buttons(page: u16, count: u16) -> (Input, Sender<Command>) {
    let (input, tx, _) = register(page, (1..=count).map(|id| key(page, id, Source::Raw)).collect(), false);
    (input, tx)
}

fn recognize(page: u16, select: impl Fn(u16) -> Option<Gestures> + Send + Sync + 'static) -> (Recognizer, Log<(u16, Action)>) {
    crate::device::started();
    let (tx, log) = log();
    let recognizer = Recognizer::subscribe(
        move |_, key| key.usage.filter(|u| u.page == page).and_then(|u| select(u.id)),
        move |event| tx.lock().unwrap().send((event.usage.unwrap().id, event.action)).unwrap(),
    );
    (recognizer, log)
}

struct Log<T>(mpsc::Receiver<T>);

fn log<T>() -> (StdMutex<mpsc::Sender<T>>, Log<T>) {
    let (tx, rx) = mpsc::channel();
    (StdMutex::new(tx), Log(rx))
}

impl<T: PartialEq + core::fmt::Debug> Log<T> {
    /// The next `n`, then nothing more for a while.
    fn take(&self, n: usize) -> Vec<T> {
        let got = (0..n).map(|_| self.0.recv_timeout(Duration::from_secs(2)).expect("too few")).collect();
        assert_eq!(self.0.recv_timeout(QUIET).ok(), None, "too many");
        got
    }
}

fn press(tx: &Sender<Command>, id: u16, pressed: bool, time: Instant) {
    assert!(tx.send(Command::Key(id, pressed, time)).is_ok());
}

fn send(tx: &Sender<Command>, command: Command) {
    assert!(tx.send(command).is_ok());
}

#[test]
fn each_key_gets_the_gestures_selected_for_it() {
    let (_input, tx) = buttons(0xff01, 2);
    let (_recognizer, log) = recognize(0xff01, |id| match id {
        1 => gestures![Click],
        _ => gestures![Down, Up],
    });
    let now = Instant::now();
    for (id, pressed) in [(1, true), (1, false), (2, true), (2, false)] {
        press(&tx, id, pressed, now);
    }
    assert_eq!(log.take(3), [(1, Action::Click), (2, Action::Down), (2, Action::Up)]);
}

#[test]
fn devices_registered_later_are_subscribed_to() {
    let (_recognizer, log) = recognize(0xff02, |_| gestures![Down]);
    let (_input, tx) = buttons(0xff02, 1);
    press(&tx, 1, true, Instant::now());
    assert_eq!(log.take(1), [(1, Action::Down)]);
}

#[test]
fn a_dropped_recognizer_gives_nothing_more() {
    let (input, tx) = buttons(0xff03, 1);
    let (recognizer, log) = recognize(0xff03, |_| gestures![Down, LongPress(Some(LONG))]);
    let found = Input::find(|info| info.has_key(Usage::new(0xff03, 1))).next().unwrap();
    assert_eq!(found.id(), input.id());
    press(&tx, 1, true, Instant::now());
    assert_eq!(log.0.recv_timeout(Duration::from_secs(2)), Ok((1, Action::Down)));
    drop(recognizer);
    press(&tx, 1, false, Instant::now());
    press(&tx, 1, true, Instant::now());
    log.0.try_iter().for_each(drop);
    assert!(log.0.recv_timeout(QUIET).is_err());
}

#[test]
fn recognizers_with_different_gestures_click_at_different_times() {
    let (_input, tx) = buttons(0xff05, 1);
    let (_fast, fast) = recognize(0xff05, |_| gestures![Click]);
    let (_slow, slow) = recognize(0xff05, |_| gestures![Click, DoubleClick(None)]);
    let start = Instant::now();
    press(&tx, 1, true, start);
    press(&tx, 1, false, start);
    assert_eq!(fast.take(1), [(1, Action::Click)]);
    assert!(start.elapsed() < Duration::from_millis(300));
    assert_eq!(slow.take(1), [(1, Action::Click)]);
    assert!(start.elapsed() >= Duration::from_millis(300));
}

#[test]
fn a_keyboard_is_asked_only_for_the_keys_pressed() {
    static ASKED: AtomicUsize = AtomicUsize::new(0);
    let (input, tx, _) = register(0xff06, vec![Element::Keys { page: 0xff06, first: 0, last: 0xff }], false);
    let (_recognizer, log) = recognize(0xff06, |_| {
        ASKED.fetch_add(1, Ordering::Relaxed);
        gestures![Click]
    });
    assert_eq!(ASKED.load(Ordering::Relaxed), 0);
    let now = Instant::now();
    for (id, pressed) in [(4, true), (0xe1, true), (4, false), (0xe1, false)] {
        press(&tx, id, pressed, now);
    }
    assert_eq!(log.take(2), [(4, Action::Click), (0xe1, Action::Click)]);
    assert_eq!(ASKED.load(Ordering::Relaxed), 2);
    assert_eq!(input.info().source(Usage::new(0xff06, 0xff)), Some(Source::Raw));
    assert_eq!(input.info().source(Usage::new(0xff06, 0x100)), None);
}

#[test]
fn a_driver_that_takes_a_key_tells_its_gestures() {
    let (_input, tx, configured) = register(0xff07, vec![key(0xff07, 1, Source::Raw), key(0xff07, 2, Source::Raw)], true);
    let (_clicks, clicks) = recognize(0xff07, |_| gestures![Down, Click]);
    let click = |tx: &Sender<Command>, id| {
        press(tx, id, true, Instant::now());
        press(tx, id, false, Instant::now());
    };
    click(&tx, 1);
    assert_eq!(clicks.take(1), [(1, Action::Down)]);
    send(&tx, Command::Recognized(1, Action::Click));
    send(&tx, Command::Recognized(1, Action::LongPress));
    assert_eq!(clicks.take(1), [(1, Action::Click)]);
    click(&tx, 2);
    assert_eq!(clicks.take(2), [(2, Action::Down), (2, Action::Click)]);

    let (long, _) = recognize(0xff07, |_| gestures![LongPress(None)]);
    click(&tx, 1);
    assert_eq!(clicks.take(2), [(1, Action::Down), (1, Action::Click)]);
    drop(long);
    let click = Gestures::of(&[Gesture::Down, Gesture::Click]);
    let long = Gestures::of(&[Gesture::LongPress(None)]);
    assert_eq!(*configured.lock().unwrap(), [vec![], vec![click], vec![click, long], vec![click]]);
}

#[test]
fn a_key_without_levels_only_has_gestures() {
    let source = Source::Gestures(Actions::of(&[Action::Click]));
    let (input, tx, _) = register(0xff08, vec![key(0xff08, 1, source)], true);
    let (_recognizer, log) = recognize(0xff08, |_| gestures![Click]);
    send(&tx, Command::Recognized(1, Action::Click));
    assert_eq!(log.take(1), [(1, Action::Click)]);
    assert_eq!(input.is_pressed(Usage::new(0xff08, 1)), Err(Error::Unsupported));
    assert_eq!(input.info().source(Usage::new(0xff08, 1)), Some(source));
}

#[test]
fn presses_are_told_by_usage_or_position() {
    let at = Position { row: 1, col: 2 };
    let both = Key { usage: Some(Usage::new(0xff09, 2)), position: Some(at) };
    let elements = vec![key(0xff09, 1, Source::Raw), Element::Key { key: both, source: Source::Raw }];
    let (input, _tx, _) = register(0xff09, elements, false);
    assert_eq!(input.is_pressed(Usage::new(0xff09, 2)), Ok(false));
    input.pretend(Change::Key { key: both, pressed: true });
    assert_eq!(input.is_pressed(Usage::new(0xff09, 2)), Ok(true));
    assert_eq!(input.is_pressed_at(at), Ok(true));
    assert_eq!(input.is_pressed(Usage::new(0xff09, 1)), Ok(false));
    assert_eq!(input.is_pressed(Usage::new(0xff09, 3)), Err(Error::InvalidArgument));
    assert_eq!(input.is_pressed_at(Position { row: 0, col: 0 }), Err(Error::InvalidArgument));
}

#[derive(PartialEq, Debug)]
enum Got {
    Key(u16, bool),
    Axes(Vec<(Usage, i32)>),
    Contacts(Vec<Contact>),
}

fn subscribe(select: impl Fn(Info<'_>) -> bool + Send + Sync + 'static) -> (Subscription, Log<Got>) {
    crate::device::started();
    let (tx, log) = log();
    let subscription = Input::subscribe(select, move |report| {
        let got = match report.change {
            Change::Key { key, pressed } => Got::Key(key.usage.unwrap().id, pressed),
            Change::Axes(values) => Got::Axes(values.to_vec()),
            Change::Contacts(contacts) => Got::Contacts(contacts.to_vec()),
        };
        tx.lock().unwrap().send(got).unwrap();
    });
    (subscription, log)
}

#[test]
fn reports_are_passed_on_as_they_are() {
    let axis = |usage| Element::Axis(Axis { usage, range: Range::Relative });
    let elements = vec![key(0xff0a, 1, Source::Raw), axis(Usage::X), axis(Usage::Y)];
    let (_input, tx, _) = register(0xff0a, elements, false);
    let (subscription, log) = subscribe(|info| info.has_key(Usage::new(0xff0a, 1)));
    let now = Instant::now();
    press(&tx, 1, true, now);
    press(&tx, 1, true, now);
    send(&tx, Command::Axes(vec![(Usage::X, 3), (Usage::Y, -4)]));
    send(&tx, Command::Axes(vec![]));
    press(&tx, 1, false, now);
    press(&tx, 1, false, now);
    let moved = Got::Axes(vec![(Usage::X, 3), (Usage::Y, -4)]);
    assert_eq!(log.take(3), [Got::Key(1, true), moved, Got::Key(1, false)]);
    drop(subscription);
    press(&tx, 1, true, now);
    assert!(log.0.recv_timeout(QUIET).is_err());
}

#[test]
fn what_is_held_is_released_as_the_device_goes() {
    let (input, tx) = buttons(0xff0b, 2);
    let (_recognizer, gestures) = recognize(0xff0b, |_| gestures![Down, Up, Click, DoubleClick(None)]);
    let (_subscription, reports) = subscribe(|info| info.has_key(Usage::new(0xff0b, 1)));
    let now = Instant::now();
    for (id, pressed) in [(1, true), (1, false), (2, true)] {
        press(&tx, id, pressed, now);
    }
    gestures.take(3);
    reports.take(3);
    input.remove();
    let mut left = gestures.take(2);
    left.sort_by_key(|(id, _)| *id);
    assert_eq!(left, [(1, Action::Click), (2, Action::Up)]);
    assert_eq!(reports.take(1), [Got::Key(2, false)]);
}

fn at(x: u16, y: u16, id: u8) -> Contact {
    Contact { x, y, id }
}

fn panel(width: u16, max_contacts: u8, display: Option<Mapping>) -> Result<(Input, Sender<Command>)> {
    crate::device::started();
    let (tx, commands) = channel(16);
    let surface = Some(Surface { size: Size::new(width, 100), max_contacts, display });
    Input::register(Fake { page: 0, elements: vec![], surface, commands, chip: None }).map(|input| (input, tx))
}

fn width(width: u16) -> impl Fn(Info<'_>) -> bool + Send + Sync + 'static {
    move |info| info.surface.is_some_and(|surface| surface.size.width == width)
}

#[test]
fn subscriptions_get_contacts_of_devices_before_and_after_them() {
    let (_, early) = panel(1, 2, None).unwrap();
    let (_subscription, log) = subscribe(width(1));
    let (_, late) = panel(1, 2, None).unwrap();
    send(&early, Command::Contacts(vec![at(1, 2, 0)]));
    send(&late, Command::Contacts(vec![at(3, 4, 7), at(5, 6, 8)]));
    let got = log.take(2);
    assert!(got.contains(&Got::Contacts(vec![at(1, 2, 0)])), "{got:?}");
    assert!(got.contains(&Got::Contacts(vec![at(3, 4, 7), at(5, 6, 8)])), "{got:?}");
}

#[test]
fn only_the_first_release_is_passed_on() {
    let (_, tx) = panel(2, 2, None).unwrap();
    let (_subscription, log) = subscribe(width(2));
    for contacts in [vec![], vec![at(1, 1, 0)], vec![], vec![]] {
        send(&tx, Command::Contacts(contacts));
    }
    assert_eq!(log.take(2), [Got::Contacts(vec![at(1, 1, 0)]), Got::Contacts(vec![])]);
}

#[test]
fn contacts_are_those_of_the_latest_report() {
    let (input, tx) = panel(3, 2, None).unwrap();
    let (_subscription, log) = subscribe(width(3));
    let mut out = [Contact::default(); 3];
    assert_eq!(input.contacts(&mut out), 0);
    send(&tx, Command::Contacts(vec![at(1, 1, 0), at(2, 2, 1), at(3, 3, 2)]));
    assert_eq!(log.take(1), [Got::Contacts(vec![at(1, 1, 0), at(2, 2, 1)])]);
    assert_eq!(input.contacts(&mut out), 2);
    assert_eq!(out[..2], [at(1, 1, 0), at(2, 2, 1)]);
    assert_eq!(input.contacts(&mut out[..1]), 1);
    input.remove();
    assert_eq!(log.take(1), [Got::Contacts(vec![])]);
    assert_eq!(input.contacts(&mut out), 0);
}

#[test]
fn what_makes_no_sense_is_not_registered() {
    let display = panel(4, 1, None).unwrap().0.id();
    let axis = |from, edges| MappingAxis { from, edges };
    let mapping = |x, y| Some(Mapping { display, x, y });
    let register = |max_contacts, display| panel(4, max_contacts, display).map(|_| ());
    let y = axis(ChipAxis::Y, (0, 100));
    assert_eq!(register(2, mapping(axis(ChipAxis::X, (0, 4)), y)), Ok(()));
    assert_eq!(register(2, mapping(axis(ChipAxis::Y, (100, 0)), axis(ChipAxis::X, (4, 0)))), Ok(()));
    assert_eq!(register(0, None), Err(Error::InvalidArgument));
    assert_eq!(register(2, mapping(axis(ChipAxis::X, (0, 4)), axis(ChipAxis::X, (0, 4)))), Err(Error::InvalidArgument));
    assert_eq!(register(2, mapping(axis(ChipAxis::X, (2, 2)), y)), Err(Error::InvalidArgument));
    assert_eq!(register(2, mapping(axis(ChipAxis::X, (0, 5)), y)), Err(Error::InvalidArgument));
    let (_, commands) = channel(1);
    let elements = vec![Element::Key { key: Key { usage: None, position: None }, source: Source::Raw }];
    let nameless = Fake { page: 0, elements, surface: None, commands, chip: None };
    assert_eq!(Input::register(nameless).map(|_| ()), Err(Error::InvalidArgument));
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
