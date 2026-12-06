/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex, Once};
use std::thread;

use devkit_core::hal;
use devkit_core::sync::Signal;
use devkit_core::device;
use devkit_core::device::input::{Action, Input, Subscription, Usage, gestures};

use super::*;

#[derive(Clone, Default)]
struct Level(Arc<(AtomicBool, Signal<()>)>);

impl Level {
    fn set(&self, high: bool) {
        self.0.0.store(high, Ordering::Release);
        self.0.1.signal(());
    }
}

impl InputPin for Level {
    async fn get(&mut self) -> hal::Result<bool> {
        Ok(self.0.0.load(Ordering::Acquire))
    }
}

impl WaitPin for Level {
    async fn wait(&mut self, trigger: Trigger) -> hal::Result<()> {
        let start = self.0.0.load(Ordering::Acquire);
        loop {
            let high = self.0.0.load(Ordering::Acquire);
            let done = match trigger {
                Trigger::High => high,
                Trigger::Low => !high,
                Trigger::Rising | Trigger::Falling | Trigger::AnyEdge => high != start,
            };
            if done {
                return Ok(());
            }
            self.0.1.wait_async().await;
        }
    }
}

fn button(page: u16, pin: Level) -> Button<Level> {
    let key = Key { usage: Some(Usage::new(page, 1)), position: None };
    Button { pin, key, active_low: true }
}

type Log = Arc<StdMutex<Vec<Action>>>;

fn subscribe(page: u16) -> (Subscription, Log) {
    let log = Log::default();
    let sink = log.clone();
    let subscription = Input::subscribe(
        move |_, key| key.usage.filter(|u| u.page == page).and(gestures![Down, Up, Click]),
        move |event| sink.lock().unwrap().push(event.action),
    );
    (subscription, log)
}

fn started() {
    static START: Once = Once::new();
    START.call_once(|| device::start(device::Config::default()).unwrap());
}

/// A press of 100 ms and one of 5 ms, which is a bounce.
fn run(page: u16, driver: impl Driver, pin: &Level) -> Vec<Action> {
    started();
    let (_subscription, log) = subscribe(page);
    let input = Input::register(driver);
    let usage = Usage::new(page, 1);
    for held in [100, 5] {
        thread::sleep(Duration::from_millis(50));
        pin.set(false);
        thread::sleep(Duration::from_millis(held));
        if held > 50 {
            assert_eq!(input.is_pressed(usage), Ok(true));
        }
        pin.set(true);
    }
    thread::sleep(Duration::from_millis(50));
    assert_eq!(input.is_pressed(usage), Ok(false));
    log.lock().unwrap().clone()
}

#[test]
fn waits_for_presses_and_ignores_bounces() {
    let pin = Level::default();
    pin.set(true);
    let buttons = GpioButtons::new(vec![button(0xfe01, pin.clone())]);
    assert_eq!(run(0xfe01, buttons, &pin), [Action::Down, Action::Up, Action::Click]);
}

#[test]
fn polls_for_presses_and_ignores_bounces() {
    let pin = Level::default();
    pin.set(true);
    let buttons = GpioButtons::polled(vec![button(0xfe02, pin.clone())], Duration::from_millis(2));
    assert_eq!(run(0xfe02, buttons, &pin), [Action::Down, Action::Up, Action::Click]);
}
