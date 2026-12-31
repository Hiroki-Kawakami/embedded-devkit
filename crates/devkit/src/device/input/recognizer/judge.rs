/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::time::Duration;

use super::Timing;
use crate::device::input::{Action, Gestures};
use crate::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Idle,
    Pressed,
    PressedLong,
    WaitDouble,
    PressedAgain,
}

/// Tells the gestures of one key apart from its presses and releases, and
/// gives those of `Gestures`.
#[derive(Clone, Copy, Debug)]
pub struct Judge {
    gestures: Gestures,
    double_click: Option<Duration>,
    long_press: Option<Duration>,
    state: State,
    pressed_at: Instant,
    released_at: Instant,
}

impl Judge {
    /// Durations that `gestures` leaves open are those of `timing`.
    pub fn new(gestures: Gestures, timing: Timing, now: Instant) -> Self {
        Self {
            gestures,
            double_click: gestures.double_click().map(|d| d.unwrap_or(timing.double_click)),
            long_press: gestures.long_press().map(|d| d.unwrap_or(timing.long_press)),
            state: State::Idle,
            pressed_at: now,
            released_at: now,
        }
    }

    /// Whether nothing comes before the next press.
    pub fn is_idle(&self) -> bool {
        self.state == State::Idle
    }

    /// A press or release at `time`.
    pub fn level(&mut self, pressed: bool, time: Instant, emit: &mut impl FnMut(Action, Instant)) {
        let gestures = self.gestures;
        let mut emit = |action, at| {
            if gestures.contains(action) {
                emit(action, at);
            }
        };
        if pressed {
            emit(Action::Down, time);
            self.pressed_at = time;
            self.state = if self.state == State::WaitDouble {
                emit(Action::DoubleClick, time);
                State::PressedAgain
            } else {
                State::Pressed
            };
        } else {
            emit(Action::Up, time);
            self.state = match self.state {
                State::Pressed if self.double_click.is_some() => {
                    self.released_at = time;
                    State::WaitDouble
                }
                State::Pressed => {
                    emit(Action::Click, time);
                    State::Idle
                }
                _ => State::Idle,
            };
        }
    }

    /// Gives what fell due by `now`. Returns when it has to be called again,
    /// if it does.
    pub fn update(&mut self, now: Instant, emit: &mut impl FnMut(Action, Instant)) -> Option<Instant> {
        let (due, action, after) = match (self.state, self.long_press, self.double_click) {
            (State::Pressed, Some(long), _) => (self.pressed_at + long, Action::LongPress, State::PressedLong),
            (State::WaitDouble, _, Some(double)) => (self.released_at + double, Action::Click, State::Idle),
            _ => return None,
        };
        if now < due {
            return Some(due);
        }
        if self.gestures.contains(action) {
            emit(action, due);
        }
        self.state = after;
        None
    }

    /// The key goes: one that is held is released without a click, and a click
    /// does not wait for a second one.
    pub fn cancel(&mut self, now: Instant, emit: &mut impl FnMut(Action, Instant)) {
        let action = match self.state {
            State::Idle => return,
            State::WaitDouble => Action::Click,
            _ => Action::Up,
        };
        if self.gestures.contains(action) {
            emit(action, now);
        }
        self.state = State::Idle;
    }
}

#[cfg(test)]
mod tests;
