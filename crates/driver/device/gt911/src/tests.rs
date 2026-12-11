/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::HashMap;
use std::sync::{Arc as StdArc, Mutex as StdMutex};

use devkit_core::executor::block_on;
use devkit_core::hal::i2c::{Config, Operation, SharedBus};

use super::*;

/// Registers from consecutive addresses.
#[derive(Default)]
struct Chip(HashMap<u16, u8>);

impl Chip {
    fn set(&mut self, register: u16, values: &[u8]) {
        for (i, &value) in values.iter().enumerate() {
            self.0.insert(register + i as u16, value);
        }
    }

    fn get(&self, register: u16) -> u8 {
        self.0.get(&register).copied().unwrap_or(0)
    }
}

struct FakeBus(StdArc<StdMutex<Chip>>);

impl Bus for FakeBus {
    async fn transaction(&mut self, config: &Config, operations: &mut [Operation<'_>]) -> Result<()> {
        assert_eq!(config.address, ADDRESS_HIGH);
        let mut chip = self.0.lock().unwrap();
        match operations {
            [Operation::Write([high, low, values @ ..])] => chip.set(u16::from_be_bytes([*high, *low]), values),
            [Operation::Write([high, low]), Operation::Read(data)] => {
                let register = u16::from_be_bytes([*high, *low]);
                for (i, byte) in data.iter_mut().enumerate() {
                    *byte = chip.get(register + i as u16);
                }
            }
            _ => panic!("unexpected transaction"),
        }
        Ok(())
    }
}

fn chip(config: &[u8]) -> (Gt911<FakeBus>, StdArc<StdMutex<Chip>>) {
    let state = StdArc::new(StdMutex::new(Chip::default()));
    state.lock().unwrap().set(CONFIG, config);
    state.lock().unwrap().set(PRODUCT_ID, b"911\0\x60\x10");
    let bus = SharedBus::new(FakeBus(StdArc::clone(&state)));
    let device = Device::new(bus, Config { address: ADDRESS_HIGH, frequency_hz: MAX_FREQUENCY_HZ });
    (block_on(Gt911::new(device, None)).unwrap(), state)
}

const TAB5: [u8; 7] = [0x41, 0xd0, 0x02, 0x00, 0x05, 0x05, 0x0d];

#[test]
fn the_configuration_gives_the_size_and_int() {
    let (gt911, _) = chip(&TAB5);
    assert_eq!(gt911.info.size, Size::new(720, 1280));
    assert_eq!(gt911.info.max_contacts, 5);
    assert_eq!(gt911.trigger, Trigger::Falling);
    let (gt911, _) = chip(&[0, 0, 0, 0, 0, 0x0a, 0x02]);
    assert_eq!(gt911.info.max_contacts, 5);
    assert_eq!(gt911.trigger, Trigger::Low);
}

#[test]
fn a_ready_sample_is_read_and_cleared() {
    let (gt911, state) = chip(&TAB5);
    let mut contacts = [Contact::default(); MAX_CONTACTS];
    assert_eq!(block_on(gt911.sample(&mut contacts)), Ok(None));

    let mut points = [0; 16];
    points[..5].copy_from_slice(&[3, 0x10, 0x02, 0x20, 0x04]);
    points[8..13].copy_from_slice(&[4, 0x01, 0x00, 0x02, 0x00]);
    state.lock().unwrap().set(POINTS, &points);
    state.lock().unwrap().set(STATUS, &[READY | 2]);
    assert_eq!(block_on(gt911.sample(&mut contacts)), Ok(Some(2)));
    assert_eq!(contacts[..2], [Contact { x: 0x210, y: 0x420, id: 3 }, Contact { x: 1, y: 2, id: 4 }]);
    assert_eq!(state.lock().unwrap().get(STATUS), 0);

    state.lock().unwrap().set(STATUS, &[READY]);
    assert_eq!(block_on(gt911.sample(&mut contacts)), Ok(Some(0)));
    assert_eq!(state.lock().unwrap().get(STATUS), 0);
}
