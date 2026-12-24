/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Which way up a display is held, from what an accelerometer measures.
 */

use alloc::sync::Arc;

use devkit::device::sensor::{Info, Kind, Request, Sample, Sensor, Subscription, has};
use devkit::device::{DeviceId, Mount};
use devkit::sync::Mutex;
use devkit::time::{Duration, Instant};
use devkit_gfx::Rotation;
use devkit_nvs::Key;

use crate::app::Input;
use crate::plugin::{Plugin, PluginContext, PluginInit, Store};

const KEY_ROTATION: Key<u8> = Key::new("rotation");
const KEY_LOCKED: Key<u8> = Key::new("locked");

const REQUEST: Request = Request::every(Duration::from_millis(100));
const STABLE: Duration = Duration::from_millis(300);
const ACCELERATION: [Kind; 3] = [Kind::AccelerationX, Kind::AccelerationY, Kind::AccelerationZ];
/// Squares of g, between which it is held still enough to tell.
const STILL: core::ops::RangeInclusive<f32> = 0.25..=2.25;
/// Squares of the cosines, in thousandths, of the 35 and 45 degrees from
/// lying flat to enter and to leave `Flat`.
const FLAT_ENTER: i64 = 671;
const FLAT_LEAVE: i64 = 500;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pose {
    /// Upright when the picture is turned by this much.
    Upright(Rotation),
    Flat,
}

/// `up` points up, in the axes of the display, `scale` in g.
fn classify(up: [i32; 3], scale: f32, current: Option<Pose>) -> Option<Pose> {
    let [x, y, z] = up.map(i64::from);
    let across = x * x + y * y;
    let all = across + z * z;
    if !STILL.contains(&(all as f32 * scale * scale)) {
        return None;
    }
    let limit = if current == Some(Pose::Flat) { FLAT_LEAVE } else { FLAT_ENTER };
    if z * z * 1000 > all * limit {
        return Some(Pose::Flat);
    }
    let along = |rotation| match rotation {
        Rotation::R0 => -y,
        Rotation::R90 => -x,
        Rotation::R180 => y,
        Rotation::R270 => x,
    };
    // Stays within 60 degrees, whose cosine is a half.
    if let Some(Pose::Upright(rotation)) = current
        && along(rotation) > 0
        && 4 * along(rotation) * along(rotation) >= across
    {
        return current;
    }
    [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270].into_iter().max_by_key(|&r| along(r)).map(Pose::Upright)
}

#[derive(Default)]
struct Tracker {
    pose: Option<Pose>,
    candidate: Option<(Option<Pose>, Instant)>,
}

impl Tracker {
    /// The pose, once it is another and stayed so for `STABLE`.
    fn update(&mut self, up: [i32; 3], scale: f32, time: Instant) -> Option<Pose> {
        let next = classify(up, scale, self.pose);
        let since = match self.candidate {
            Some((candidate, since)) if candidate == next => since,
            _ => {
                self.candidate = Some((next, time));
                time
            }
        };
        if next.is_none() || next == self.pose || time.duration_since(since) < STABLE {
            return None;
        }
        self.pose = next;
        next
    }
}

fn code(rotation: Rotation) -> u8 {
    match rotation {
        Rotation::R0 => 0,
        Rotation::R90 => 1,
        Rotation::R180 => 2,
        Rotation::R270 => 3,
    }
}

fn from_code(code: u8) -> Rotation {
    match code {
        1 => Rotation::R90,
        2 => Rotation::R180,
        3 => Rotation::R270,
        _ => Rotation::R0,
    }
}

struct State {
    rotation: Rotation,
    locked: bool,
    context: Option<(Store, Input, Option<Mount>)>,
}

struct Inner {
    state: Mutex<State>,
    /// Held while it is made or dropped, which waits for the callback, so the
    /// callback must not take it.
    subscription: Mutex<Option<Subscription>>,
}

/// Turns the UI with the display, by an accelerometer on the same body, and
/// remembers the turn and a lock, as a `Plugin`.
#[derive(Clone)]
pub struct AutoRotation(Arc<Inner>);

impl AutoRotation {
    pub fn new() -> Self {
        let state = State { rotation: Rotation::R0, locked: false, context: None };
        Self(Arc::new(Inner { state: Mutex::new(state), subscription: Mutex::new(None) }))
    }

    /// The turn it remembers and has asked for.
    pub fn rotation(&self) -> Rotation {
        self.0.state.lock().rotation
    }

    /// Asks for a turn, also while locked, and remembers it. It stays until
    /// the display is held another way.
    pub fn set_rotation(&self, rotation: Rotation) {
        self.0.state.lock().turn(rotation);
    }

    pub fn locked(&self) -> bool {
        self.0.state.lock().locked
    }

    /// While locked the turn stays as it is, and the sensor may rest.
    pub fn set_locked(&self, locked: bool) {
        let mut state = self.0.state.lock();
        state.locked = locked;
        if let Some((store, ..)) = &state.context {
            store.set(KEY_LOCKED, &u8::from(locked));
        }
        drop(state);
        self.0.follow();
    }
}

impl Default for AutoRotation {
    fn default() -> Self {
        Self::new()
    }
}

impl Plugin for AutoRotation {
    fn init(&mut self, init: &mut PluginInit<'_>) {
        let saved = init.store().get(KEY_ROTATION);
        let mut state = self.0.state.lock();
        state.rotation = saved.map_or(init.rotation, from_code);
        state.locked = init.store().get(KEY_LOCKED) == Some(1);
        init.set_rotation(state.rotation);
    }

    fn start(&mut self, context: &PluginContext) {
        let mount = context.display().info().mount;
        if mount.is_none() {
            devkit::warn!("ui: how the display is on the body is not known, so it does not turn");
        } else if Sensor::find(follows).next().is_none() {
            devkit::warn!("ui: there is no accelerometer to turn by");
        }
        self.0.state.lock().context = Some((context.store().clone(), context.input().clone(), mount));
        self.0.follow();
    }
}

fn follows(info: &Info) -> bool {
    has(ACCELERATION)(info) && info.mount.is_some()
}

impl Inner {
    /// Subscribes to the sensor, or lets go of it, as the lock is now.
    fn follow(self: &Arc<Self>) {
        let mut subscription = self.subscription.lock();
        let display = {
            let state = self.state.lock();
            if state.locked { None } else { state.context.as_ref().and_then(|&(.., mount)| mount) }
        };
        let Some(display) = display else {
            *subscription = None;
            return;
        };
        if subscription.is_some() {
            return;
        }
        let inner = self.clone();
        let mut tracker = Tracker::default();
        let mut device = None::<DeviceId>;
        let callback = move |sample: &Sample<'_>| {
            if *device.get_or_insert(sample.device) != sample.device {
                return;
            }
            let Some((up, scale)) = up(sample, &display) else { return };
            if let Some(Pose::Upright(rotation)) = tracker.update(up, scale, sample.time) {
                let mut state = inner.state.lock();
                if !state.locked {
                    state.turn(rotation);
                }
            }
        };
        *subscription = Some(Sensor::subscribe(follows, REQUEST, callback));
    }
}

impl State {
    fn turn(&mut self, rotation: Rotation) {
        let changed = self.rotation != rotation;
        self.rotation = rotation;
        if let Some((store, input, _)) = &self.context {
            if !input.set_rotation(rotation) {
                devkit::warn!("ui: a turn was dropped, as the queue is full");
            }
            if changed {
                store.set(KEY_ROTATION, &code(rotation));
            }
        }
    }
}

/// Where up is in the axes of the display, and what times it is in g.
fn up(sample: &Sample<'_>, display: &Mount) -> Option<([i32; 3], f32)> {
    let [x, y, z] = ACCELERATION.map(|kind| sample.get(kind));
    let up = sample.info.mount?.to_body([x?, y?, z?]);
    Some((display.to_device(up), sample.channel(Kind::AccelerationX)?.scale))
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: i32 = 4096;
    const SCALE: f32 = 1.0 / 4096.0;

    /// Leaning by `deg` from upright toward the turn of R90.
    fn leaning(deg: f32) -> [i32; 3] {
        let (sin, cos) = deg.to_radians().sin_cos();
        [(-sin * G as f32) as i32, (-cos * G as f32) as i32, 0]
    }

    /// `deg` from lying on its back.
    fn lying(deg: f32) -> [i32; 3] {
        let (sin, cos) = deg.to_radians().sin_cos();
        [0, (-sin * G as f32) as i32, (-cos * G as f32) as i32]
    }

    #[test]
    fn poses_at_rest() {
        let at = |up| classify(up, SCALE, None);
        assert_eq!(at([0, -G, 0]), Some(Pose::Upright(Rotation::R0)));
        assert_eq!(at([-G, 0, 0]), Some(Pose::Upright(Rotation::R90)));
        assert_eq!(at([0, G, 0]), Some(Pose::Upright(Rotation::R180)));
        assert_eq!(at([G, 0, 0]), Some(Pose::Upright(Rotation::R270)));
        assert_eq!(at([0, 0, -G]), Some(Pose::Flat));
        assert_eq!(at([0, 0, G]), Some(Pose::Flat));
    }

    #[test]
    fn free_fall_and_shocks_have_no_pose() {
        assert_eq!(classify([0, -G / 5, 0], SCALE, None), None);
        assert_eq!(classify([0, -2 * G, 0], SCALE, None), None);
    }

    #[test]
    fn a_turn_holds_until_it_leans_far() {
        let current = Some(Pose::Upright(Rotation::R0));
        let turned = Some(Pose::Upright(Rotation::R90));
        assert_eq!(classify(leaning(55.0), SCALE, None), turned);
        assert_eq!(classify(leaning(55.0), SCALE, current), current);
        assert_eq!(classify(leaning(-55.0), SCALE, current), current);
        assert_eq!(classify(leaning(65.0), SCALE, current), turned);
    }

    #[test]
    fn flat_holds_until_it_leans_far() {
        let upright = Some(Pose::Upright(Rotation::R0));
        assert_eq!(classify(lying(30.0), SCALE, None), Some(Pose::Flat));
        assert_eq!(classify(lying(40.0), SCALE, None), upright);
        assert_eq!(classify(lying(40.0), SCALE, Some(Pose::Flat)), Some(Pose::Flat));
        assert_eq!(classify(lying(50.0), SCALE, Some(Pose::Flat)), upright);
    }

    #[test]
    fn a_pose_settles_once_it_holds() {
        let start = Instant::now();
        let mut tracker = Tracker::default();
        let mut at = |ms, up| tracker.update(up, SCALE, start + Duration::from_millis(ms));
        assert_eq!(at(0, [0, -G, 0]), None);
        assert_eq!(at(200, [0, -G, 0]), None);
        assert_eq!(at(300, [0, -G, 0]), Some(Pose::Upright(Rotation::R0)));
        assert_eq!(at(700, [0, -G, 0]), None);
        assert_eq!(at(800, [-G, 0, 0]), None);
        assert_eq!(at(1000, [0, 0, 0]), None);
        assert_eq!(at(1200, [-G, 0, 0]), None);
        assert_eq!(at(1400, [-G, 0, 0]), None);
        assert_eq!(at(1500, [-G, 0, 0]), Some(Pose::Upright(Rotation::R90)));
        assert_eq!(at(2500, [0, 0, 0]), None);
        assert_eq!(at(3500, [0, 0, 0]), None);
    }
}
