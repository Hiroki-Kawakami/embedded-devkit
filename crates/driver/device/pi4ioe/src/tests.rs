/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::{Arc as StdArc, Mutex as StdMutex};

use devkit_core::executor::block_on;
use devkit_core::hal::i2c::{Config, Operation, SharedBus};

use super::*;

const INPUTS: u8 = 0b1000_0000;

#[derive(Default)]
struct Chip {
    written: Vec<(u8, u8)>,
}

struct FakeBus(StdArc<StdMutex<Chip>>);

impl Bus for FakeBus {
    async fn transaction(&mut self, config: &Config, operations: &mut [Operation<'_>]) -> Result<()> {
        assert_eq!(config.address, ADDRESS_LOW);
        let mut chip = self.0.lock().unwrap();
        match operations {
            [Operation::Write([register, value])] => chip.written.push((*register, *value)),
            [Operation::Write([register]), Operation::Read(data)] => data[0] = if *register == INPUT { INPUTS } else { 0 },
            _ => panic!("unexpected transaction"),
        }
        Ok(())
    }
}

fn chip(modes: [Mode; 8]) -> (Arc<Pi4ioe<FakeBus>>, StdArc<StdMutex<Chip>>) {
    let state = StdArc::default();
    let bus = SharedBus::new(FakeBus(StdArc::clone(&state)));
    let device = Device::new(bus, Config { address: ADDRESS_LOW, frequency_hz: MAX_FREQUENCY_HZ });
    (block_on(Pi4ioe::new(device, modes)).unwrap(), state)
}

fn modes() -> [Mode; 8] {
    let mut modes = [Mode::default(); 8];
    modes[1] = Mode::Output { high: false };
    modes[4] = Mode::Output { high: true };
    modes[6] = Mode::Input(Pull::Up);
    modes[7] = Mode::Input(Pull::Down);
    modes
}

#[test]
fn outputs_have_their_levels_before_they_drive() {
    let (_, state) = chip(modes());
    assert_eq!(state.lock().unwrap().written, [
        (CONTROL, SOFTWARE_RESET),
        (OUTPUT, 0b0001_0000),
        (HIGH_IMPEDANCE, 0),
        (PULL_UP, 0b0100_0000),
        (PULL_ENABLE, 0b1100_0000),
        (INTERRUPT_MASK, 0xff),
        (DIRECTION, 0b0001_0010),
    ]);
}

#[test]
fn outputs_write_only_changes() {
    let (chip, state) = chip(modes());
    state.lock().unwrap().written.clear();
    let mut one = chip.output(1).unwrap();
    let mut four = chip.output(4).unwrap();
    block_on(async {
        one.set(true).await.unwrap();
        one.set(true).await.unwrap();
        four.set(false).await.unwrap();
    });
    assert_eq!(state.lock().unwrap().written, [(OUTPUT, 0b0001_0010), (OUTPUT, 0b0000_0010)]);
}

#[test]
fn inputs_read_their_bit() {
    let (chip, _) = chip(modes());
    let mut seven = chip.input(7).unwrap();
    let mut six = chip.input(6).unwrap();
    assert!(block_on(seven.get()).unwrap());
    assert!(!block_on(six.get()).unwrap());
}

#[test]
fn pins_are_taken_once_and_by_their_mode() {
    let (chip, _) = chip(modes());
    let one = chip.output(1).unwrap();
    assert!(matches!(chip.output(1), Err(Error::InUse)));
    drop(one);
    assert!(chip.output(1).is_ok());
    assert!(matches!(chip.input(1), Err(Error::InvalidArgument)));
    assert!(matches!(chip.output(6), Err(Error::InvalidArgument)));
    assert!(matches!(chip.output(8), Err(Error::InvalidArgument)));
}
