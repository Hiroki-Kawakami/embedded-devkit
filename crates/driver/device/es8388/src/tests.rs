/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::{Arc, Mutex};
use std::time::Instant;

use devkit::executor::block_on;
use devkit::hal::i2c::{Config, Operation, SharedBus};

use super::*;

struct Chip {
    registers: [u8; 64],
    written: Vec<(u8, u8)>,
}

impl Default for Chip {
    fn default() -> Self {
        Self { registers: [0; 64], written: Vec::new() }
    }
}

struct FakeBus(Arc<Mutex<Chip>>);

impl Bus for FakeBus {
    async fn transaction(&mut self, config: &Config, operations: &mut [Operation<'_>]) -> hal::Result<()> {
        assert_eq!(config.address, ADDRESS_LOW);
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

fn codec(chip: &Arc<Mutex<Chip>>) -> Es8388<FakeBus> {
    let bus = SharedBus::new(FakeBus(chip.clone()));
    let device = Device::new(&bus, Config { address: ADDRESS_LOW, frequency_hz: MAX_FREQUENCY_HZ });
    block_on(Es8388::new(device, LOUT1 | ROUT1)).unwrap()
}

fn position(chip: &Mutex<Chip>, write: (u8, u8)) -> usize {
    chip.lock().unwrap().written.iter().position(|&written| written == write).unwrap()
}

fn take(chip: &Mutex<Chip>) -> Vec<(u8, u8)> {
    std::mem::take(&mut chip.lock().unwrap().written)
}

#[test]
fn it_is_muted_first_and_charges_vmid_once() {
    let chip = Arc::default();
    let start = Instant::now();
    codec(&chip);
    assert!(start.elapsed() >= CHARGE_TIME + SETTLE_TIME);
    assert_eq!(position(&chip, (DAC_CONTROL3, SOFT_RAMP | MUTED)), 0);
    assert!(position(&chip, (DAC_POWER, OUTPUTS_OFF)) < position(&chip, (CONTROL1, VMID_CHARGE)));
    assert!(position(&chip, (CONTROL1, VMID_CHARGE)) < position(&chip, (CONTROL1, VMID_RUN)));
    assert_eq!(take(&chip).last(), Some(&(CHIP_POWER, DAC_ONLY)));

    codec(&chip);
    assert!(!take(&chip).contains(&(CONTROL1, VMID_CHARGE)));
}

#[test]
fn it_opens_and_closes() {
    let chip = Arc::default();
    let codec = codec(&chip);
    take(&chip);
    block_on(async {
        codec.configure(&Format { rate: 48_000, sample: Sample::S16, channels: 2 }).await.unwrap();
        codec.enable_output().await.unwrap();
        codec.set_gain(-6.0).await.unwrap();
        codec.set_mute(false).await.unwrap();
        codec.set_mute(true).await.unwrap();
        codec.disable_output().await.unwrap();
    });
    assert_eq!(take(&chip), [
        (DAC_CONTROL1, 0x18),
        (DAC_POWER, 0x30),
        (LEFT_DAC_VOLUME, 12),
        (RIGHT_DAC_VOLUME, 12),
        (DAC_CONTROL3, 0x32),
        (DAC_CONTROL3, 0x36),
        (DAC_POWER, 0xc0),
    ]);
}

#[test]
fn muting_waits_for_the_ramp() {
    let chip = Arc::default();
    let codec = codec(&chip);
    let start = Instant::now();
    block_on(codec.set_mute(true)).unwrap();
    assert!(start.elapsed() < Duration::from_millis(90));
    block_on(codec.configure(&Format { rate: 8000, sample: Sample::S24, channels: 1 })).unwrap();
    let start = Instant::now();
    block_on(codec.set_mute(true)).unwrap();
    assert!(start.elapsed() >= Duration::from_millis(96));
}

#[test]
fn the_ends_of_the_gain() {
    let chip = Arc::default();
    let codec = codec(&chip);
    block_on(codec.set_gain(GAIN.min_db)).unwrap();
    assert_eq!(chip.lock().unwrap().registers[usize::from(LEFT_DAC_VOLUME)], 192);
    block_on(codec.set_gain(GAIN.max_db)).unwrap();
    assert_eq!(chip.lock().unwrap().registers[usize::from(RIGHT_DAC_VOLUME)], 0);
}
