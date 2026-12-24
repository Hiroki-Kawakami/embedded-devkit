/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::mpsc;
use std::sync::{Arc as StdArc, Mutex as StdMutex, Once};

use devkit::device::sensor::{Request, Sensor, has};
use devkit::executor::block_on;
use devkit::hal::i2c::{Config, SharedBus};

use super::*;

const LONG: Duration = Duration::from_secs(5);

struct Chip {
    registers: [u8; 128],
    config: Vec<u8>,
    loads: usize,
    dead: bool,
}

impl Chip {
    fn write(&mut self, register: u8, values: &[u8]) {
        match register {
            INIT_DATA => {
                let word = usize::from(self.registers[usize::from(INIT_ADDR)]) | usize::from(self.registers[usize::from(INIT_ADDR) + 1]) << 4;
                assert_eq!(word * 2, self.config.len(), "the parts come in order");
                self.config.extend_from_slice(values);
            }
            CMD => {
                assert_eq!(values, [SOFT_RESET]);
                self.registers = [0; 128];
                self.registers[usize::from(CHIP_ID)] = ID;
                self.registers[usize::from(PWR_CONF)] = POWER_SAVE;
                self.config.clear();
            }
            INIT_CTRL if values == [1] => {
                assert_eq!(self.registers[usize::from(PWR_CONF)], 0);
                self.loads += 1;
                self.registers[usize::from(INTERNAL_STATUS)] = if self.config == CONFIG { INITIALIZED } else { 2 };
            }
            _ => self.registers[usize::from(register)..][..values.len()].copy_from_slice(values),
        }
    }
}

struct FakeBus(StdArc<StdMutex<Chip>>);

impl Bus for FakeBus {
    async fn transaction(&mut self, config: &Config, operations: &mut [Operation<'_>]) -> Result<()> {
        assert_eq!(config.address, ADDRESS_LOW);
        let mut chip = self.0.lock().unwrap();
        if chip.dead {
            return Err(Error::AddressNack);
        }
        match operations {
            [Operation::Write([register, values @ ..])] => chip.write(*register, values),
            [Operation::Write([register]), Operation::Write(values)] => chip.write(*register, values),
            [Operation::Write([register]), Operation::Read(data)] => {
                let start = usize::from(*register);
                data.copy_from_slice(&chip.registers[start..start + data.len()]);
                if *register == STATUS && chip.registers[usize::from(PWR_CTRL)] == 0 {
                    data[0] = 0;
                }
            }
            _ => panic!("unexpected transaction"),
        }
        Ok(())
    }
}

fn chip(id: u8) -> (Result<Bmi270<FakeBus>>, StdArc<StdMutex<Chip>>) {
    let mut registers = [0; 128];
    registers[usize::from(CHIP_ID)] = id;
    let state = StdArc::new(StdMutex::new(Chip { registers, config: Vec::new(), loads: 0, dead: false }));
    let bus = SharedBus::new(FakeBus(StdArc::clone(&state)));
    let device = Device::new(bus, Config { address: ADDRESS_LOW, frequency_hz: 400_000 });
    (block_on(Bmi270::new(device, None)), state)
}

fn until(state: &StdMutex<Chip>, done: impl Fn(&Chip) -> bool) {
    let start = Instant::now();
    while !done(&state.lock().unwrap()) {
        assert!(start.elapsed() < LONG);
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn another_chip_is_refused() {
    assert_eq!(chip(0x43).0.err(), Some(Error::Unsupported));
}

#[test]
fn rates_and_ranges_reach_what_is_asked_for() {
    assert_eq!(rate(Duration::from_millis(100)).0, 25);
    assert_eq!(rate(Duration::from_millis(40)).0, 25);
    assert_eq!(rate(Duration::from_millis(39)).0, 50);
    assert_eq!(rate(Duration::ZERO).0, 1600);
    assert_eq!(range(&ACCELERATIONS, 2.0), (2.0, 0));
    assert_eq!(range(&ACCELERATIONS, 2.5), (4.0, 1));
    assert_eq!(range(&ACCELERATIONS, 100.0), (16.0, 3));
}

#[test]
fn it_loads_once_measures_and_rests() {
    static START: Once = Once::new();
    START.call_once(|| devkit::device::start(devkit::device::Config::default()).unwrap());
    let (driver, state) = chip(ID);
    let sensor = Sensor::register(driver.unwrap()).unwrap();
    let sample = |state: &StdMutex<Chip>| {
        let mut chip = state.lock().unwrap();
        chip.registers[usize::from(STATUS)] = READY_ACC | READY_GYR;
        chip.registers[usize::from(ACC_DATA)..][..6].copy_from_slice(&[0, 0x20, 0, 0xe0, 1, 0]);
        chip.registers[usize::from(GYR_DATA)..][..6].copy_from_slice(&[0, 0x40, 0, 0, 0, 0]);
    };
    let subscribe = |ranges| {
        let (tx, rx) = mpsc::channel();
        let request = Request { period: Duration::from_millis(5), ranges };
        let subscription = Sensor::subscribe(has(ACC_KINDS), request, move |sample| {
            let _ = tx.send((ACC_KINDS.map(|kind| sample.measure(kind).unwrap()), sample.measure(Kind::AngularRateX)));
        });
        (subscription, rx)
    };

    let (subscription, rx) = subscribe(&[(Kind::AccelerationY, 4.0), (Kind::AngularRateZ, 250.0)]);
    until(&state, |chip| chip.registers[usize::from(PWR_CTRL)] != 0);
    sample(&state);
    assert_eq!(rx.recv_timeout(LONG).unwrap(), ([1.0, -1.0, 4.0 / 32768.0], Some(125.0)));
    assert_eq!(sensor.settings().unwrap().period, Duration::from_millis(5));
    drop(subscription);
    until(&state, |chip| chip.registers[usize::from(PWR_CONF)] == POWER_SAVE);
    assert_eq!(sensor.settings(), None);

    let (_subscription, rx) = subscribe(&[]);
    until(&state, |chip| chip.registers[usize::from(PWR_CTRL)] != 0);
    sample(&state);
    assert_eq!(rx.recv_timeout(LONG).unwrap().0[0], 2.0);
    assert_eq!(state.lock().unwrap().loads, 1);

    state.lock().unwrap().dead = true;
    std::thread::sleep(Duration::from_millis(50));
    state.lock().unwrap().dead = false;
    until(&state, |chip| chip.loads == 2 && chip.registers[usize::from(PWR_CTRL)] != 0);
    rx.try_iter().for_each(drop);
    sample(&state);
    rx.recv_timeout(LONG).unwrap();
}
