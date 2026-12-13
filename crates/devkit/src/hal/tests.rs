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

mod spi {
    use std::pin::pin;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::task::Poll;
    use std::vec::Vec;

    use super::super::gpio::SyncOutputPin;
    use super::super::spi::{Bus, Config, Device, Mode, Operation, SharedBus};
    use super::super::{Error, Result};
    use super::poll_once;

    #[derive(Clone, Default)]
    struct Select(Arc<AtomicBool>);

    impl SyncOutputPin for Select {
        fn set(&self, high: bool) {
            self.0.store(high, Ordering::SeqCst);
        }
    }

    /// Records whether the device was selected, and finishes once `open` is
    /// set.
    struct FakeBus {
        select: Select,
        selected: Arc<Mutex<Vec<bool>>>,
        open: Arc<AtomicBool>,
    }

    impl Bus for FakeBus {
        async fn transaction(&mut self, _: &Config, operations: &mut [Operation<'_>]) -> Result<()> {
            self.selected.lock().unwrap().push(!self.select.0.load(Ordering::SeqCst));
            std::future::poll_fn(|_| if self.open.load(Ordering::SeqCst) { Poll::Ready(()) } else { Poll::Pending })
                .await;
            for operation in operations.iter_mut() {
                if let Operation::Read(data) = operation {
                    data.fill(0x5a);
                }
                if let Operation::Transfer { read, write } = operation
                    && read.len() != write.len()
                {
                    return Err(Error::InvalidArgument);
                }
            }
            Ok(())
        }
    }

    const CONFIG: Config = Config { frequency_hz: 1_000_000, mode: Mode::Mode0 };

    fn device() -> (Device<FakeBus, Select>, Select, Arc<Mutex<Vec<bool>>>, Arc<AtomicBool>) {
        let select = Select::default();
        let selected = Arc::new(Mutex::new(Vec::new()));
        let open = Arc::new(AtomicBool::new(false));
        let bus = FakeBus { select: select.clone(), selected: selected.clone(), open: open.clone() };
        (Device::new(SharedBus::new(bus), CONFIG, select.clone()), select, selected, open)
    }

    #[test]
    fn a_device_is_selected_only_during_its_transactions() {
        let (device, select, selected, open) = device();
        assert!(select.0.load(Ordering::SeqCst));
        open.store(true, Ordering::SeqCst);
        let mut read = [0; 2];
        assert_eq!(poll_once(pin!(device.write_read(&[1], &mut read))), Poll::Ready(Ok(())));
        assert_eq!(read, [0x5a, 0x5a]);
        assert_eq!(*selected.lock().unwrap(), [true]);
        assert!(select.0.load(Ordering::SeqCst));
    }

    #[test]
    fn a_dropped_transaction_deselects_the_device() {
        let (device, select, _, open) = device();
        {
            let future = pin!(device.write(&[1]));
            assert!(poll_once(future).is_pending());
            assert!(!select.0.load(Ordering::SeqCst));
        }
        assert!(select.0.load(Ordering::SeqCst));
        open.store(true, Ordering::SeqCst);
        assert!(poll_once(pin!(device.write(&[2]))).is_ready());
    }
}
