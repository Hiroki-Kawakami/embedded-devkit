/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::vec;
use std::sync::Mutex as StdMutex;
use std::sync::mpsc;

use super::Kind::*;
use super::*;
use crate::executor::timeout;

const QUIET: Duration = Duration::from_millis(50);
const LONG: Duration = Duration::from_secs(2);

/// Tells each demand that it hears of, and measures at the period asked for.
struct Fake {
    info: Info,
    demands: StdMutex<mpsc::Sender<Option<Demand>>>,
}

impl Fake {
    /// The test may be over. A panic here would end the thread of all drivers.
    fn tell(&self, demand: Option<Demand>) {
        let _ = self.demands.lock().unwrap().send(demand);
    }
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, samples: &Samples) {
        loop {
            let demand = samples.wanted().await;
            self.tell(Some(demand.clone()));
            let scale = demand.range(&self.info.kinds).unwrap_or(1.0);
            let channel = |&kind| Channel { kind, scale, range: (-1, 1) };
            samples.set(Some(Settings { period: demand.period, channels: self.info.kinds.iter().map(channel).collect() }));
            let mut values = vec![Some(1); self.info.kinds.len()];
            values[0] = None;
            while timeout(demand.period, samples.changed()).await.is_err() {
                samples.emit(&values, Instant::now());
            }
            samples.set(None);
            if samples.demand().is_none() {
                self.tell(None);
            }
        }
    }
}

struct Demands(mpsc::Receiver<Option<Demand>>);

impl Demands {
    fn next(&self) -> Option<Demand> {
        self.0.recv_timeout(LONG).expect("the driver heard nothing")
    }
}

/// The tests share the devices, so each has kinds of its own.
fn fake(kinds: &[Kind]) -> (Sensor, Demands) {
    crate::device::started();
    let (tx, rx) = mpsc::channel();
    let info = Info { kinds: kinds.to_vec(), mount: None };
    (Sensor::register(Fake { info, demands: StdMutex::new(tx) }).unwrap(), Demands(rx))
}

#[test]
fn a_sensor_measures_while_it_is_wanted() {
    let kinds = [Temperature, AccelerationX];
    let (sensor, demands) = fake(&kinds);
    assert!(demands.0.recv_timeout(QUIET).is_err());
    assert_eq!(sensor.settings(), None);

    let (tx, rx) = mpsc::channel();
    let period = Duration::from_millis(5);
    let subscription = Sensor::subscribe(has(kinds), Request { period, ranges: &[(AccelerationX, 4.0)] }, move |sample| {
        let _ = tx.send((sample.get(Temperature), sample.measure(AccelerationX), sample.get(AccelerationY), sample.info.kinds.len()));
    });
    assert_eq!(demands.next().unwrap().period, period);
    assert_eq!(rx.recv_timeout(LONG).unwrap(), (None, Some(4.0), None, 2));
    assert_eq!(sensor.settings().unwrap().period, period);

    drop(subscription);
    assert_eq!(demands.next(), None);
    assert_eq!(sensor.settings(), None);
    rx.try_iter().for_each(drop);
    assert!(rx.recv_timeout(QUIET).is_err());
}

#[test]
fn subscriptions_are_met_together() {
    let kinds = [AngularRateX, AngularRateY];
    let slow = Request { period: Duration::from_millis(200), ranges: &[(AngularRateX, 500.0)] };
    let fast = Request { period: Duration::from_millis(100), ranges: &[(AngularRateX, 250.0), (AngularRateY, 125.0)] };
    crate::device::started();
    let _slow = Sensor::subscribe(has(kinds), slow, |_| {});
    let (_, demands) = fake(&kinds);
    let alone = demands.next().unwrap();
    assert_eq!((alone.period, alone.range(&kinds)), (slow.period, Some(500.0)));

    let fast = Sensor::subscribe(has(kinds), fast, |_| {});
    let both = demands.next().unwrap();
    assert_eq!(both.period, Duration::from_millis(100));
    assert_eq!((both.range(&kinds), both.range(&[AngularRateY]), both.range(&[Temperature])), (Some(500.0), Some(125.0), None));

    let same = Sensor::subscribe(has(kinds), slow, |_| {});
    assert!(demands.0.recv_timeout(QUIET).is_err());
    drop(same);
    drop(fast);
    assert_eq!(demands.next().unwrap(), alone);
}

#[test]
fn kinds_are_checked() {
    let register = |kinds: &[Kind]| {
        crate::device::started();
        let info = Info { kinds: kinds.to_vec(), mount: None };
        Sensor::register(Fake { info, demands: StdMutex::new(mpsc::channel().0) }).map(|_| ())
    };
    assert_eq!(register(&[]), Err(Error::InvalidArgument));
    assert_eq!(register(&[AccelerationZ, AccelerationY, AccelerationZ]), Err(Error::InvalidArgument));
}
