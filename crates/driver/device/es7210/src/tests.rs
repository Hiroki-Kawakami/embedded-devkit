/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::{Arc, Mutex};
use std::time::Instant;

use devkit::device::audio::Sample;
use devkit::executor::block_on;
use devkit::hal::i2c::{Config, Operation, SharedBus};

use super::*;

struct Chip {
    registers: [u8; 256],
    written: Vec<(u8, u8)>,
}

impl Default for Chip {
    fn default() -> Self {
        Self { registers: [0xff; 256], written: Vec::new() }
    }
}

struct FakeBus(Arc<Mutex<Chip>>);

impl Bus for FakeBus {
    async fn transaction(&mut self, config: &Config, operations: &mut [Operation<'_>]) -> hal::Result<()> {
        assert_eq!(config.address, ADDRESSES[0]);
        let mut chip = self.0.lock().unwrap();
        match operations {
            [Operation::Write([register, value])] => {
                chip.registers[usize::from(*register)] = *value;
                chip.written.push((*register, *value));
            }
            [Operation::Write([register]), Operation::Read(data)] => data[0] = chip.registers[usize::from(*register)],
            _ => panic!("unexpected transaction"),
        }
        Ok(())
    }
}

const FORMAT: Format = Format { rate: 48_000, sample: Sample::S16, channels: 2 };

fn codec(chip: &Arc<Mutex<Chip>>) -> Es7210<FakeBus> {
    let bus = SharedBus::new(FakeBus(chip.clone()));
    let device = Device::new(&bus, Config { address: ADDRESSES[0], frequency_hz: MAX_FREQUENCY_HZ });
    block_on(Es7210::new(device)).unwrap()
}

fn registers<const N: usize>(chip: &Mutex<Chip>, first: u8) -> [u8; N] {
    core::array::from_fn(|n| chip.lock().unwrap().registers[usize::from(first) + n])
}

fn take(chip: &Mutex<Chip>) -> Vec<(u8, u8)> {
    std::mem::take(&mut chip.lock().unwrap().written)
}

#[test]
fn it_is_a_slave_and_off_after_new() {
    let chip = Arc::default();
    codec(&chip);
    assert_eq!(take(&chip)[0], (RESET, RESET_ALL));
    assert_eq!(registers(&chip, MODE), [0xfe]);
    assert_eq!(registers(&chip, INTERFACE1), [PHILIPS_16, TDM]);
    assert_eq!(registers(&chip, INPUT_POWER), [OFF; 6]);
    assert_eq!(registers(&chip, ANALOG), [ANALOG_OFF]);
    assert_eq!(registers(&chip, CLOCK_OFF), [CLOCKS_OFF]);
}

#[test]
fn only_what_is_recorded_is_on() {
    let chip = Arc::default();
    let codec = codec(&chip);
    let mut inputs = Inputs::default();
    inputs.add(MIC1, 24.0);
    inputs.add(MIC3, 0.0);
    block_on(codec.configure(&FORMAT, &inputs)).unwrap();
    assert_eq!(registers(&chip, INPUT_POWER), [INPUT_ON, OFF, INPUT_ON, OFF]);
    assert_eq!(registers(&chip, GAIN), [0x18, 0, 0x10, 0]);
    assert_eq!(registers(&chip, POWER12), [ON, ON]);
    assert_eq!(registers(&chip, CLOCK_OFF), [0x20]);

    let mut inputs = Inputs::default();
    inputs.add(MIC4, 0.0);
    block_on(codec.configure(&FORMAT, &inputs)).unwrap();
    assert_eq!(registers(&chip, POWER12), [OFF, ON]);
    assert_eq!(registers(&chip, CLOCK_OFF), [0x2a]);

    block_on(codec.power_off()).unwrap();
    assert_eq!(registers(&chip, INPUT_POWER), [OFF; 6]);
}

#[test]
fn it_waits_for_the_bias() {
    let chip = Arc::default();
    let codec = codec(&chip);
    let start = Instant::now();
    block_on(codec.enable_input()).unwrap();
    assert!(start.elapsed() >= SETTLE_TIME);
}

#[test]
fn the_steps_of_the_gain() {
    for (db, code) in [(-3.0, 0x10), (0.0, 0x10), (3.0, 0x11), (4.4, 0x11), (24.0, 0x18), (33.0, 0x1b), (36.0, 0x1d)] {
        assert_eq!(gain(db), code, "{db}");
    }
    let chip = Arc::default();
    let codec = codec(&chip);
    block_on(codec.set_gain(MIC2, 30.0)).unwrap();
    assert_eq!(registers(&chip, GAIN + MIC2), [0x1a]);
    assert_eq!(block_on(codec.set_gain(4, 0.0)), Err(Error::InvalidArgument));
}
