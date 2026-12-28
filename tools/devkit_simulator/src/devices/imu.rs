/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The accelerometer and gyroscope of driver_sim_imu, and how the user holds the
 * board that has it.
 */

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::imu_protocol as protocol;
use crate::bus::Device;
use crate::part::{Board, Part};

const ENABLE: u32 = protocol::ENABLE as u32;
const MEASURE: u32 = protocol::MEASURE as u32;
const ACCELERATION: u32 = protocol::ACCELERATION as u32;
const ACCELERATION_END: u32 = ACCELERATION + 8;
const ANGULAR_RATE: u32 = protocol::ANGULAR_RATE as u32;
const ANGULAR_RATE_END: u32 = ANGULAR_RATE + 8;

/// In seconds, for a turn of any size.
const TURN: f32 = 0.25;
const SHAKE: f32 = 0.8;
const SHAKE_HZ: f32 = 6.0;
/// In g.
const SHAKE_STRENGTH: f32 = 2.5;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Lies {
    #[default]
    Upright,
    FaceUp,
    FaceDown,
}

impl Lies {
    /// How far the front leans back from upright, in degrees.
    fn lean(self) -> f32 {
        match self {
            Self::Upright => 0.0,
            Self::FaceUp => 90.0,
            Self::FaceDown => -90.0,
        }
    }
}

/// An angle in degrees that goes to another one evenly.
#[derive(Clone, Copy)]
struct Angle {
    from: f32,
    to: f32,
    since: Option<Instant>,
}

impl Angle {
    const fn at(degrees: f32) -> Self {
        Self { from: degrees, to: degrees, since: None }
    }

    /// Where it is, and how fast it goes in degrees per second.
    fn now(&self, now: Instant) -> (f32, f32) {
        let part = self.since.map_or(1.0, |since| now.duration_since(since).as_secs_f32() / TURN);
        let whole = self.to - self.from;
        if part >= 1.0 { (self.to, 0.0) } else { (self.from + whole * part, whole / TURN) }
    }

    fn turn(&mut self, to: f32, now: Instant) {
        if self.to != to {
            *self = Self { from: self.now(now).0, to, since: Some(now) };
        }
    }
}

struct Hold {
    /// Clockwise, as seen from the front.
    turn: Angle,
    lean: Angle,
    shaken: Option<Instant>,
}

impl Hold {
    /// The acceleration in g, and the angular rate in degrees per second, to the
    /// right, up and to the front of the board.
    fn measure(&self, now: Instant) -> ([f32; 3], [f32; 3]) {
        let ((turn, turning), (lean, leaning)) = (self.turn.now(now), self.lean.now(now));
        let ((turn_sin, turn_cos), (lean_sin, lean_cos)) = (turn.to_radians().sin_cos(), lean.to_radians().sin_cos());
        let mut acceleration = [-turn_sin * lean_cos, turn_cos * lean_cos, lean_sin];
        let shaking = self.shaken.map(|since| now.duration_since(since).as_secs_f32()).filter(|time| *time < SHAKE);
        if let Some(time) = shaking {
            acceleration[0] += SHAKE_STRENGTH * (1.0 - time / SHAKE) * (TAU * SHAKE_HZ * time).sin();
        }
        (acceleration, [-leaning * turn_cos, -leaning * turn_sin, -turning])
    }
}

/// How the board is held. That stays so across resets.
pub struct Imu {
    hold: Arc<Mutex<Hold>>,
    sensor: Mutex<Option<Arc<Sensor>>>,
}

impl Default for Imu {
    fn default() -> Self {
        let hold = Hold { turn: Angle::at(0.0), lean: Angle::at(0.0), shaken: None };
        Self { hold: Arc::new(Mutex::new(hold)), sensor: Mutex::default() }
    }
}

impl Imu {
    /// Clockwise, as seen from the front, in degrees from how it is normally
    /// held. It may go on past a whole turn.
    pub fn turn(&self, degrees: f32) {
        self.hold.lock().unwrap().turn.turn(degrees, Instant::now());
    }

    pub fn lay(&self, lies: Lies) {
        self.hold.lock().unwrap().lean.turn(lies.lean(), Instant::now());
    }

    pub fn shake(&self) {
        self.hold.lock().unwrap().shaken = Some(Instant::now());
    }

    /// Whether the last program that started has set it up.
    pub fn is_used(&self) -> bool {
        self.sensor.lock().unwrap().as_ref().is_some_and(|sensor| sensor.state.lock().unwrap().is_enabled)
    }
}

impl Part for Imu {
    fn start(&self, _: Board) -> Result<Arc<dyn Device>, String> {
        let sensor = Arc::new(Sensor { hold: self.hold.clone(), state: Mutex::default() });
        *self.sensor.lock().unwrap() = Some(sensor.clone());
        Ok(sensor)
    }
}

#[derive(Default)]
struct State {
    is_enabled: bool,
    acceleration: [i32; 3],
    angular_rate: [i32; 3],
}

struct Sensor {
    hold: Arc<Mutex<Hold>>,
    state: Mutex<State>,
}

fn counts(values: [f32; 3], per_unit: f32, range: i32) -> [i32; 3] {
    values.map(|value| ((value * per_unit).round() as i32).clamp(-range, range))
}

impl Device for Sensor {
    fn read(&self, offset: u32) -> Option<u32> {
        let state = self.state.lock().unwrap();
        let axis = |values: &[i32; 3], first| values.get(((offset - first) / 4) as usize).map(|value| *value as u32);
        match offset {
            ACCELERATION..=ACCELERATION_END => axis(&state.acceleration, ACCELERATION),
            ANGULAR_RATE..=ANGULAR_RATE_END => axis(&state.angular_rate, ANGULAR_RATE),
            _ => None,
        }
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        let mut state = self.state.lock().unwrap();
        match offset {
            ENABLE => state.is_enabled = value & 1 != 0,
            MEASURE => {
                let (acceleration, angular_rate) = self.hold.lock().unwrap().measure(Instant::now());
                state.acceleration = counts(acceleration, 1000.0, protocol::ACCELERATION_RANGE);
                state.angular_rate = counts(angular_rate, 10.0, protocol::ANGULAR_RATE_RANGE);
            }
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn near(values: [f32; 3], expected: [f32; 3]) -> bool {
        values.iter().zip(expected).all(|(value, expected)| (value - expected).abs() < 0.01)
    }

    #[test]
    fn what_points_up_is_measured() {
        let start = Instant::now();
        for (turn, lies, expected) in [
            (0.0, Lies::Upright, [0.0, 1.0, 0.0]),
            (90.0, Lies::Upright, [-1.0, 0.0, 0.0]),
            (-90.0, Lies::Upright, [1.0, 0.0, 0.0]),
            (450.0, Lies::Upright, [-1.0, 0.0, 0.0]),
            (90.0, Lies::FaceUp, [0.0, 0.0, 1.0]),
            (0.0, Lies::FaceDown, [0.0, 0.0, -1.0]),
        ] {
            let hold = Hold { turn: Angle::at(turn), lean: Angle::at(lies.lean()), shaken: None };
            let (acceleration, angular_rate) = hold.measure(start);
            assert!(near(acceleration, expected), "{turn} {lies:?}: {acceleration:?}");
            assert!(near(angular_rate, [0.0; 3]));
        }
    }

    #[test]
    fn the_angular_rate_is_that_of_what_points_up() {
        let start = Instant::now();
        for lean_to in [0.0, 60.0] {
            let mut hold = Hold { turn: Angle::at(20.0), lean: Angle::at(0.0), shaken: None };
            hold.turn.turn(110.0, start);
            hold.lean.turn(lean_to, start);
            let at = |ms| hold.measure(start + Duration::from_micros(ms));
            let ((before, _), (up, rate), (after, _)) = (at(99_000), at(100_000), at(101_000));
            let rate = rate.map(f32::to_radians);
            // A vector that stays where it is turns the other way for the board.
            let turned = [
                up[1] * rate[2] - up[2] * rate[1],
                up[2] * rate[0] - up[0] * rate[2],
                up[0] * rate[1] - up[1] * rate[0],
            ];
            let changed = [0, 1, 2].map(|i| (after[i] - before[i]) / 0.002);
            assert!(turned.iter().zip(changed).all(|(a, b)| (a - b).abs() < 0.05), "{turned:?} {changed:?}");
        }
    }

    #[test]
    fn a_turn_and_a_shake_end() {
        let start = Instant::now();
        let mut hold = Hold { turn: Angle::at(0.0), lean: Angle::at(0.0), shaken: Some(start) };
        hold.turn.turn(90.0, start);
        assert!(hold.measure(start + Duration::from_millis(40)).0[0] > 1.0);
        let (acceleration, angular_rate) = hold.measure(start + Duration::from_secs(1));
        assert!(near(acceleration, [-1.0, 0.0, 0.0]) && near(angular_rate, [0.0; 3]));
    }
}
