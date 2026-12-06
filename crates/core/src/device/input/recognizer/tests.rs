/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec::Vec;

use super::*;
use crate::device::input::Gesture;

const TIMING: Timing = Timing { double_click: Duration::from_millis(300), long_press: Duration::from_millis(800) };

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// Levels at times in ms, then updates every 10 ms until `end`.
fn run(levels: &[(u64, bool)], end: u64, gestures: &[Gesture]) -> Vec<(u64, Action)> {
    let start = Instant::now();
    let mut recognizer = Recognizer::new(Gestures::from(gestures), TIMING, start);
    let mut out = Vec::new();
    let mut emit = |action, at: Instant| out.push(((at - start).as_millis() as u64, action));
    let mut levels = levels.iter().peekable();
    for now in (0..=end).step_by(10) {
        while let Some(&&(time, pressed)) = levels.peek().filter(|(time, _)| *time <= now) {
            recognizer.level(pressed, start + ms(time), &mut emit);
            levels.next();
        }
        recognizer.update(start + ms(now), &mut emit);
    }
    out
}

const ALL: [Gesture; 5] = [Gesture::Down, Gesture::Up, Gesture::Click, Gesture::DoubleClick(None), Gesture::LongPress(None)];

#[test]
fn a_press_clicks_on_release() {
    let events = run(&[(0, true), (100, false)], 200, &[Gesture::Down, Gesture::Up, Gesture::Click]);
    assert_eq!(events, [(0, Action::Down), (100, Action::Up), (100, Action::Click)]);
}

#[test]
fn a_held_press_is_a_long_press_without_a_click() {
    let events = run(&[(0, true), (1000, false)], 1100, &ALL);
    assert_eq!(events, [(0, Action::Down), (800, Action::LongPress), (1000, Action::Up)]);
}

#[test]
fn a_release_before_the_long_press_clicks() {
    let events = run(&[(0, true), (500, false)], 1100, &[Gesture::Click, Gesture::LongPress(None)]);
    assert_eq!(events, [(500, Action::Click)]);
}

#[test]
fn with_double_clicks_a_click_waits_out_the_interval() {
    let events = run(&[(0, true), (100, false)], 500, &ALL);
    assert_eq!(events, [(0, Action::Down), (100, Action::Up), (400, Action::Click)]);
}

#[test]
fn a_second_press_within_the_interval_is_a_double_click() {
    let events = run(&[(0, true), (100, false), (200, true), (300, false)], 800, &ALL);
    assert_eq!(
        events,
        [(0, Action::Down), (100, Action::Up), (200, Action::Down), (200, Action::DoubleClick), (300, Action::Up)]
    );
}

#[test]
fn a_duration_of_its_own_replaces_the_timing() {
    let events = run(&[(0, true), (100, false)], 300, &[Gesture::LongPress(Some(ms(50)))]);
    assert_eq!(events, [(50, Action::LongPress)]);
}

#[test]
fn update_tells_when_it_is_due() {
    let start = Instant::now();
    let mut recognizer = Recognizer::new(Gestures::from(&ALL), TIMING, start);
    let mut emit = |_, _| {};
    assert_eq!(recognizer.update(start, &mut emit), None);
    recognizer.level(true, start, &mut emit);
    assert_eq!(recognizer.update(start + ms(10), &mut emit), Some(start + ms(800)));
    recognizer.level(false, start + ms(100), &mut emit);
    assert_eq!(recognizer.update(start + ms(110), &mut emit), Some(start + ms(400)));
    assert_eq!(recognizer.update(start + ms(400), &mut emit), None);
}
