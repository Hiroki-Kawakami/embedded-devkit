/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::vec::Vec;

use super::i2c::{Address, Bus, Config, Device, Operation, SharedBus};
use super::{Error, Result};

#[derive(Debug, PartialEq, Eq)]
enum Recorded {
    Write(Vec<u8>),
    Read(usize),
}

type Log = Arc<Mutex<Vec<(Config, Vec<Recorded>)>>>;

/// Fills reads with 0xa0, 0xa1 and so on, and finishes once `open` is set.
#[derive(Default)]
struct FakeBus {
    log: Log,
    open: Arc<AtomicBool>,
}

impl Bus for FakeBus {
    async fn transaction(&mut self, config: &Config, operations: &mut [Operation<'_>]) -> Result<()> {
        poll_fn(|_| if self.open.load(Ordering::SeqCst) { Poll::Ready(()) } else { Poll::Pending }).await;
        let mut recorded = Vec::new();
        for operation in operations.iter_mut() {
            match operation {
                Operation::Write(data) => recorded.push(Recorded::Write(data.to_vec())),
                Operation::Read(data) => {
                    for (i, byte) in data.iter_mut().enumerate() {
                        *byte = 0xa0 + i as u8;
                    }
                    recorded.push(Recorded::Read(data.len()));
                }
            }
        }
        self.log.lock().unwrap().push((*config, recorded));
        Ok(())
    }
}

fn poll_once<F: Future>(future: std::pin::Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

fn config(address: u8) -> Config {
    Config { address: Address::seven(address), frequency_hz: 400_000 }
}

fn assert_send<T: Send>(_: &T) {}

#[test]
fn a_device_passes_its_config_and_operations() {
    let bus = FakeBus::default();
    let (log, open) = (bus.log.clone(), bus.open.clone());
    open.store(true, Ordering::SeqCst);
    let device = Device::new(SharedBus::new(bus), config(0x38));

    let mut read = [0; 3];
    assert!(poll_once(pin!(device.write_read(&[0x02], &mut read))).is_ready());
    assert_eq!(read, [0xa0, 0xa1, 0xa2]);
    assert_eq!(
        *log.lock().unwrap(),
        [(config(0x38), Vec::from([Recorded::Write(Vec::from([0x02])), Recorded::Read(3)]))]
    );
}

#[test]
fn devices_on_one_bus_keep_their_own_config() {
    let bus = FakeBus::default();
    let (log, open) = (bus.log.clone(), bus.open.clone());
    open.store(true, Ordering::SeqCst);
    let bus = SharedBus::new(bus);
    let first = Device::new(bus.clone(), config(0x10));
    let second = Device::new(bus, Config { address: Address::ten(0x2a0), frequency_hz: 100_000 });

    assert!(poll_once(pin!(first.write(&[1]))).is_ready());
    assert!(poll_once(pin!(second.write(&[2]))).is_ready());
    let configs: Vec<Config> = log.lock().unwrap().iter().map(|(config, _)| *config).collect();
    assert_eq!(configs, [config(0x10), Config { address: Address::ten(0x2a0), frequency_hz: 100_000 }]);
}

#[test]
fn a_transaction_keeps_the_bus_until_it_is_done() {
    let bus = FakeBus::default();
    let (log, open) = (bus.log.clone(), bus.open.clone());
    let bus = SharedBus::new(bus);
    let first = Device::new(bus.clone(), config(0x10));
    let second = Device::new(bus, config(0x20));

    let mut a = pin!(first.write(&[1]));
    let mut b = pin!(second.write(&[2]));
    assert!(poll_once(a.as_mut()).is_pending());
    assert!(poll_once(b.as_mut()).is_pending());
    open.store(true, Ordering::SeqCst);
    assert!(poll_once(a.as_mut()).is_ready());
    assert!(poll_once(b.as_mut()).is_ready());
    let addresses: Vec<Address> = log.lock().unwrap().iter().map(|(config, _)| config.address).collect();
    assert_eq!(addresses, [Address::seven(0x10), Address::seven(0x20)]);
}

#[test]
fn dropping_a_transaction_frees_the_bus() {
    let bus = FakeBus::default();
    let (log, open) = (bus.log.clone(), bus.open.clone());
    let bus = SharedBus::new(bus);
    let first = Device::new(bus.clone(), config(0x10));
    let second = Device::new(bus, config(0x20));

    {
        let a = pin!(first.write(&[1]));
        assert!(poll_once(a).is_pending());
    }
    open.store(true, Ordering::SeqCst);
    assert!(poll_once(pin!(second.write(&[2]))).is_ready());
    assert_eq!(log.lock().unwrap().len(), 1);
}

#[test]
fn addresses_from_run_time_are_checked() {
    assert_eq!(Address::try_seven(0x7f).map(Address::value), Ok(0x7f));
    assert_eq!(Address::try_seven(0x80), Err(Error::InvalidArgument));
    assert_eq!(Address::try_ten(0x3ff).map(|a| (a.value(), a.is_ten_bit())), Ok((0x3ff, true)));
    assert_eq!(Address::try_ten(0x400), Err(Error::InvalidArgument));
}

#[test]
#[should_panic(expected = "beyond 0x7f")]
fn a_constant_beyond_its_width_panics() {
    let _ = Address::seven(0x80);
}

#[test]
fn transactions_are_send() {
    let bus = FakeBus::default();
    let device = Device::new(SharedBus::new(bus), config(0x10));
    let mut read = [0; 1];
    assert_send(&device.write_read(&[0], &mut read));
    assert_send(&device.bus().lock());
}
