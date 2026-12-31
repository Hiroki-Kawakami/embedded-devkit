/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;
use std::vec::Vec;

use super::*;

#[derive(Clone, PartialEq, Debug)]
enum Call {
    Clock(u32),
    StopClock,
    Start(u8),
    Stop(u8),
    Receive(u8),
    StopReceiving(u8),
}

struct FakeBus {
    calls: Arc<StdMutex<Vec<Call>>>,
    fail: bool,
}

impl Bus for FakeBus {
    type Line = u8;
    type Output = u8;

    fn formats(&self) -> Formats {
        Formats { rates: 8000..=48_000, bits: &[16], channels: &[1, 2] }
    }

    fn attach(&mut self, line: u8) -> Result<u8> {
        if line < 2 { Ok(line) } else { Err(Error::InUse) }
    }

    fn start_clock(&mut self, rate: u32) -> Result<()> {
        self.calls.lock().unwrap().push(Call::Clock(rate));
        Ok(())
    }

    fn stop_clock(&mut self) {
        self.calls.lock().unwrap().push(Call::StopClock);
    }

    fn start(&mut self, output: &mut u8, _ring: Arc<Ring>) -> Result<()> {
        if self.fail {
            return Err(Error::Bus);
        }
        self.calls.lock().unwrap().push(Call::Start(*output));
        Ok(())
    }

    fn stop(&mut self, output: &mut u8) {
        self.calls.lock().unwrap().push(Call::Stop(*output));
    }
}

impl ReceiveBus for FakeBus {
    type Input = u8;

    fn receive_formats(&self) -> Formats {
        Formats { rates: 8000..=48_000, bits: &[16], channels: &[4] }
    }

    fn attach_input(&mut self, line: u8) -> Result<u8> {
        Ok(line)
    }

    fn start_input(&mut self, input: &mut u8, _ring: Arc<ReceiveRing>) -> Result<()> {
        self.calls.lock().unwrap().push(Call::Receive(*input));
        Ok(())
    }

    fn stop_input(&mut self, input: &mut u8) {
        self.calls.lock().unwrap().push(Call::StopReceiving(*input));
    }
}

fn fake(fail: bool) -> (Arc<SharedBus<FakeBus>>, Arc<StdMutex<Vec<Call>>>) {
    let calls = Arc::default();
    (SharedBus::new(FakeBus { calls: Arc::clone(&calls), fail }), calls)
}

fn at(rate: u32) -> Arc<Ring> {
    Arc::new(Ring::new(&Format { rate, bits: 16, channels: 1 }, 4, 2).unwrap())
}

#[test]
fn lines_share_the_clocks_at_one_rate() {
    let (bus, calls) = fake(false);
    let mut a = Transmitter::new(&bus, 0).unwrap();
    let mut b = Transmitter::new(&bus, 1).unwrap();
    assert_eq!(Transmitter::new(&bus, 2).err(), Some(Error::InUse));
    a.start(&at(48_000)).unwrap();
    assert_eq!(b.start(&at(44_100)), Err(Error::InUse));
    b.start(&at(48_000)).unwrap();
    a.stop();
    a.stop();
    b.start(&at(44_100)).unwrap();
    drop(b);
    assert_eq!(*calls.lock().unwrap(), [
        Call::Clock(48_000),
        Call::Start(0),
        Call::Start(1),
        Call::Stop(0),
        Call::Stop(1),
        Call::StopClock,
        Call::Clock(44_100),
        Call::Start(1),
        Call::Stop(1),
        Call::StopClock,
    ]);
}

#[test]
fn a_line_that_does_not_start_lets_go_of_the_clocks() {
    let (bus, calls) = fake(true);
    let mut line = Transmitter::new(&bus, 0).unwrap();
    assert_eq!(line.start(&at(96_000)), Err(Error::Unsupported));
    assert_eq!(line.start(&at(8000)), Err(Error::Bus));
    drop(line);
    assert_eq!(*calls.lock().unwrap(), [Call::Clock(8000), Call::StopClock]);
}

#[test]
fn lines_that_send_and_receive_share_the_clocks() {
    let (bus, calls) = fake(false);
    let mut sender = Transmitter::new(&bus, 0).unwrap();
    let mut receiver = Receiver::new(&bus, 7).unwrap();
    let ring = |rate| Arc::new(ReceiveRing::new(&Format { rate, bits: 16, channels: 4 }, 4, 2).unwrap());
    assert_eq!(bus.rate(), None);
    receiver.start(&ring(48_000)).unwrap();
    assert_eq!(bus.rate(), Some(48_000));
    assert_eq!(sender.start(&at(44_100)), Err(Error::InUse));
    sender.start(&at(48_000)).unwrap();
    receiver.stop();
    assert_eq!(receiver.start(&ring(44_100)), Err(Error::InUse));
    assert_eq!(receiver.start(&ring(96_000)), Err(Error::Unsupported));
    sender.stop();
    assert_eq!(bus.rate(), None);
    assert_eq!(*calls.lock().unwrap(), [
        Call::Clock(48_000),
        Call::Receive(7),
        Call::Start(0),
        Call::StopReceiving(7),
        Call::Stop(0),
        Call::StopClock,
    ]);
}
