/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::HashMap;
use std::sync::{Arc as StdArc, Mutex as StdMutex};

use devkit_core::executor::block_on;
use devkit_core::hal::i2c::{Config, Operation, SharedBus};

use super::*;

#[derive(Default)]
struct Chip(HashMap<u16, u8>);

impl Chip {
    fn set(&mut self, register: u16, values: &[u8]) {
        for (i, &value) in values.iter().enumerate() {
            self.0.insert(register + i as u16, value);
        }
    }
}

struct FakeBus(StdArc<StdMutex<Chip>>);

impl Bus for FakeBus {
    async fn transaction(&mut self, config: &Config, operations: &mut [Operation<'_>]) -> Result<()> {
        assert_eq!(config.address, ADDRESS);
        let chip = self.0.lock().unwrap();
        match operations {
            [Operation::Write([high, low]), Operation::Read(data)] => {
                let register = u16::from_be_bytes([*high, *low]);
                for (i, byte) in data.iter_mut().enumerate() {
                    *byte = chip.0.get(&(register + i as u16)).copied().unwrap_or(0);
                }
            }
            _ => panic!("unexpected transaction"),
        }
        Ok(())
    }
}

fn at(x: u16, y: u16) -> Contact {
    Contact { x, y, id: 0 }
}

fn ids(tracks: &mut Tracks, frame: u16, points: &[(u16, u16)]) -> Vec<u8> {
    let mut contacts: Vec<_> = points.iter().map(|&(x, y)| at(x, y)).collect();
    tracks.assign(&mut contacts, frame);
    contacts.iter().map(|c| c.id).collect()
}

#[test]
fn valid_reports_are_read() {
    let state = StdArc::new(StdMutex::new(Chip::default()));
    let mut coordinates = [0; 3 * POINT_SIZE];
    coordinates[..4].copy_from_slice(&[VALID | 0x02, 0xd0, 0x05, 0x00]);
    coordinates[POINT_SIZE..POINT_SIZE + 4].copy_from_slice(&[0x01, 0x02, 0x03, 0x04]);
    coordinates[2 * POINT_SIZE..2 * POINT_SIZE + 4].copy_from_slice(&[VALID, 0x10, 0x00, 0x20]);
    state.lock().unwrap().set(COORDINATES, &coordinates);
    state.lock().unwrap().set(VERSION, &[3, 0, 0, 0, 0, 0x02, 0xd0, 0x05, 0x00, 3]);
    let bus = SharedBus::new(FakeBus(StdArc::clone(&state)));
    let device = Device::new(bus, Config { address: ADDRESS, frequency_hz: MAX_FREQUENCY_HZ });
    let touch = block_on(St712xTouch::new(device, None)).unwrap();
    assert_eq!(touch.info.size, Size::new(720, 1280));
    assert_eq!(touch.info.max_contacts, 3);
    let mut tracks = Tracks::new(3);
    let mut contacts = [Contact::default(); MAX_CONTACTS];

    assert_eq!(block_on(touch.sample(&mut tracks, &mut contacts)), Ok(None));
    state.lock().unwrap().set(ADVANCED_INFO, &[WITH_COORDINATES]);
    assert_eq!(block_on(touch.sample(&mut tracks, &mut contacts)), Ok(Some(2)));
    assert_eq!((contacts[0].x, contacts[0].y, contacts[0].id), (0x2d0, 0x500, 0));
    assert_eq!((contacts[1].x, contacts[1].y, contacts[1].id), (0x10, 0x20, 1));
}

#[test]
fn fingers_keep_their_ids_as_they_move() {
    let mut tracks = Tracks::new(10);
    assert_eq!(ids(&mut tracks, 1, &[(100, 100), (500, 900)]), [0, 1]);
    assert_eq!(ids(&mut tracks, 2, &[(520, 880), (110, 100)]), [1, 0]);
    assert_eq!(ids(&mut tracks, 3, &[(540, 860)]), [1]);
}

#[test]
fn a_fast_finger_is_followed_by_its_motion() {
    let mut tracks = Tracks::new(10);
    assert_eq!(ids(&mut tracks, 1, &[(0, 600)]), [0]);
    assert_eq!(ids(&mut tracks, 2, &[(150, 600)]), [0]);
    assert_eq!(ids(&mut tracks, 3, &[(450, 600)]), [0]);
}

#[test]
fn new_fingers_take_the_next_free_ids_round_while_others_touch() {
    let mut tracks = Tracks::new(3);
    assert_eq!(ids(&mut tracks, 1, &[(100, 100), (500, 900)]), [0, 1]);
    assert_eq!(ids(&mut tracks, 2, &[(100, 100), (700, 100)]), [0, 2]);
    assert_eq!(ids(&mut tracks, 3, &[(100, 100), (300, 1200)]), [0, 1]);
    assert_eq!(ids(&mut tracks, 4, &[(100, 100), (300, 1200), (700, 600)]), [0, 1, 2]);
    assert_eq!(ids(&mut tracks, 5, &[(300, 1200), (700, 600)]), [1, 2]);
    assert_eq!(ids(&mut tracks, 6, &[(300, 1200), (700, 600), (100, 100)]), [1, 2, 0]);
}

#[test]
fn ids_start_from_0_once_no_finger_touches() {
    let mut tracks = Tracks::new(10);
    assert_eq!(ids(&mut tracks, 1, &[(100, 100), (500, 900)]), [0, 1]);
    assert_eq!(ids(&mut tracks, 2, &[(500, 900), (700, 100)]), [1, 2]);
    assert_eq!(ids(&mut tracks, 3, &[]), []);
    assert_eq!(ids(&mut tracks, 4, &[(700, 100)]), [0]);
}
