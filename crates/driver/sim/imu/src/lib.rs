/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The accelerometer and gyroscope of the simulator.
 */

#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit::device::sensor::{Channel, Driver, Info, Kind, Samples, Settings};
use devkit::device::{Direction, Mount};
use devkit::executor::timeout;
use devkit::hal::{Error, Result};
use devkit::reg::{R, Reg, W};
use devkit::time::{Duration, Instant};

mod protocol;

const fn reg<A>(offset: usize) -> Reg<u32, A> {
    unsafe { Reg::new(protocol::ADDRESS + offset) }
}

const ENABLE: Reg<u32, W> = reg(protocol::ENABLE);
const MEASURE: Reg<u32, W> = reg(protocol::MEASURE);

/// Each with its register.
const ACCELERATIONS: [(Kind, usize); 3] = [
    (Kind::AccelerationX, protocol::ACCELERATION),
    (Kind::AccelerationY, protocol::ACCELERATION + 4),
    (Kind::AccelerationZ, protocol::ACCELERATION + 8),
];
const ANGULAR_RATES: [(Kind, usize); 3] = [
    (Kind::AngularRateX, protocol::ANGULAR_RATE),
    (Kind::AngularRateY, protocol::ANGULAR_RATE + 4),
    (Kind::AngularRateZ, protocol::ANGULAR_RATE + 8),
];
const MOUNT: Mount = Mount::new(Direction::Right, Direction::Up, Direction::Front);
const SHORTEST_PERIOD: Duration = Duration::from_micros(625);

static IN_USE: AtomicBool = AtomicBool::new(false);

pub struct SimImu {
    info: Info,
}

impl SimImu {
    /// `InUse` if there is one already.
    pub fn new() -> Result<Self> {
        if IN_USE.swap(true, Ordering::Relaxed) {
            return Err(Error::InUse);
        }
        ENABLE.write_value(1);
        let kinds = ACCELERATIONS.iter().chain(&ANGULAR_RATES).map(|&(kind, _)| kind).collect();
        Ok(Self { info: Info { kinds, mount: Some(MOUNT) } })
    }
}

impl Driver for SimImu {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, samples: &Samples) {
        let channel = |scale: f32, range: i32| move |&(kind, _): &_| Channel { kind, scale, range: (-range, range) };
        let accelerations = ACCELERATIONS.iter().map(channel(0.001, protocol::ACCELERATION_RANGE));
        let channels: Vec<_> =
            accelerations.chain(ANGULAR_RATES.iter().map(channel(0.1, protocol::ANGULAR_RATE_RANGE))).collect();
        loop {
            let period = samples.wanted().await.period.max(SHORTEST_PERIOD);
            samples.set(Some(Settings { period, channels: channels.clone() }));
            let mut next = Instant::now() + period;
            while timeout(next.duration_since(Instant::now()), samples.changed()).await.is_err() {
                let time = Instant::now();
                MEASURE.write_value(1);
                let mut values = [None; 6];
                for (value, &(_, register)) in values.iter_mut().zip(ACCELERATIONS.iter().chain(&ANGULAR_RATES)) {
                    *value = Some(reg::<R>(register).read() as i32);
                }
                samples.emit(&values, time);
                next = (next + period).max(time);
            }
            if samples.demand().is_none() {
                samples.set(None);
            }
        }
    }
}
