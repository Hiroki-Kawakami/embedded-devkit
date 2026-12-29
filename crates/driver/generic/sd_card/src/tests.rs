/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::HashMap;
use std::sync::{Mutex as StdMutex, MutexGuard, Once};

use devkit::IoBuffer;
use devkit::device::block::BlockDevice;
use devkit::executor::block_on;
use devkit::hal::gpio::InputPin;
use devkit::hal::sdmmc::{self, Bytes, Command, Data, Response, Width};
use devkit::heap::{Caps, HeapRegion, add_region};

use super::card::*;
use super::*;

const CONFIG: Config = Config { slot: 0, width: Width::Four, frequency_hz: 40_000_000 };
const HIGH_CAPACITY: [u32; 4] = [0, 99 << 16, 0, 1 << 30];
/// (1023 + 1) * 2^(7 + 2) * 2^9 bytes.
const STANDARD_CAPACITY: [u32; 4] = [1 << 12, 7 << 15 | (1023 & 3) << 30, 1023 >> 2 | 9 << 16, 0];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Idle,
    Identified,
    Transfer,
    Data,
}

/// A card, which is not there if it is not `present`.
struct Fake {
    present: bool,
    version2: bool,
    csd: [u32; 4],
    high_speed: bool,
    /// Data fails above this frequency.
    max_hz: u32,
    /// How many of the next transfers fail.
    faults: usize,
    /// How many times it is still busy when asked, after each write.
    busy: usize,

    state: State,
    op_conds: usize,
    app: bool,
    errors: u32,
    pending: usize,
    width: Width,
    blocks: HashMap<u32, Vec<u8>>,
    log: Vec<(Config, u8, u32)>,
}

impl Fake {
    fn new() -> Self {
        Self {
            present: true,
            version2: true,
            csd: HIGH_CAPACITY,
            high_speed: true,
            max_hz: u32::MAX,
            faults: 0,
            busy: 0,
            state: State::Idle,
            op_conds: 0,
            app: false,
            errors: 0,
            pending: 0,
            width: Width::One,
            blocks: HashMap::new(),
            log: Vec::new(),
        }
    }

    fn indices(&self) -> Vec<u8> {
        self.log.iter().map(|&(_, index, _)| index).collect()
    }

    fn status(&mut self) -> u32 {
        let ready = match self.pending {
            0 => R1_READY_FOR_DATA,
            _ => {
                self.pending -= 1;
                0
            }
        };
        let state = if self.state == State::Transfer { R1_TRANSFER } else { 0 };
        core::mem::take(&mut self.errors) | ready | state
    }

    fn command(&mut self, config: &Config, command: &Command) -> hal::Result<[u32; 4]> {
        self.log.push((*config, command.index, command.argument));
        if !self.present {
            return if command.response == Response::None { Ok([0; 4]) } else { Err(hal::Error::Timeout) };
        }
        let app = core::mem::take(&mut self.app);
        let response = match command.index {
            GO_IDLE_STATE => {
                (self.state, self.width, self.op_conds, self.errors) = (State::Idle, Width::One, 0, 0);
                0
            }
            SEND_IF_COND if self.version2 => command.argument,
            APP_CMD => {
                self.app = true;
                self.status()
            }
            SD_SEND_OP_COND if app => {
                assert_eq!(command.argument & OCR_HIGH_CAPACITY != 0, self.version2);
                self.op_conds += 1;
                let capacity = if self.csd[3] >> 30 == 1 { OCR_HIGH_CAPACITY } else { 0 };
                if self.op_conds > 2 { OCR_READY | capacity } else { 0 }
            }
            ALL_SEND_CID => 0,
            SEND_RELATIVE_ADDR => {
                self.state = State::Identified;
                0x1234_0000 | 0x500
            }
            SEND_CSD => return Ok(self.csd),
            SELECT_CARD => {
                self.state = State::Transfer;
                0
            }
            SEND_STATUS if self.state >= State::Transfer && command.argument == 0x1234_0000 => self.status(),
            SET_BLOCKLEN => self.status(),
            SET_BUS_WIDTH if app => {
                self.width = Width::Four;
                self.status()
            }
            STOP_TRANSMISSION if self.state == State::Data => {
                self.state = State::Transfer;
                self.status() | R1_OUT_OF_RANGE
            }
            _ => {
                self.errors |= R1_ILLEGAL_COMMAND;
                return Err(hal::Error::Timeout);
            }
        };
        Ok([response, 0, 0, 0])
    }

    fn transfer(&mut self, config: &Config, command: &Command, data: Data<'_>) -> hal::Result<[u32; 4]> {
        self.log.push((*config, command.index, command.argument));
        if !self.present || self.state != State::Transfer {
            return Err(hal::Error::Timeout);
        }
        assert_eq!(self.pending, 0, "a command while the card is busy");
        assert_eq!(config.width, self.width);
        assert_eq!(data.bytes.len() % data.block_size, 0);
        assert!(data.bytes.len() <= MAX_LEN);
        let response = self.status();
        let app = core::mem::take(&mut self.app);
        let block = |i: usize| command.argument + (i * if self.csd[3] >> 30 == 1 { 1 } else { BLOCK }) as u32;
        let memory = !matches!(command.index, SEND_SCR | SWITCH_FUNC);
        if memory && (config.frequency_hz > self.max_hz || self.faults > 0) {
            self.faults = self.faults.saturating_sub(1);
            self.state = State::Data;
            return Err(hal::Error::Bus);
        }
        let several = matches!(command.index, READ_MULTIPLE_BLOCK | WRITE_MULTIPLE_BLOCK);
        assert!(!memory || several == (data.bytes.len() > BLOCK));
        match data.bytes {
            Bytes::Read(mut out) => match command.index {
                SEND_SCR if app => out.copy_from_slice(&[2, 5, 0, 0, 0, 0, 0, 0]),
                SWITCH_FUNC => {
                    out.fill(0);
                    out[13] = 1 | u8::from(self.high_speed) << 1;
                    out[16] = u8::from(self.high_speed && command.argument == SWITCH_SET);
                }
                READ_SINGLE_BLOCK | READ_MULTIPLE_BLOCK => {
                    for (i, out) in out.chunks_mut(BLOCK).enumerate() {
                        match self.blocks.get(&block(i)) {
                            Some(bytes) => out.copy_from_slice(bytes),
                            None => out.fill(0),
                        }
                    }
                }
                index => panic!("CMD{index} with data to read"),
            },
            Bytes::Write(data) => {
                assert!(matches!(command.index, WRITE_BLOCK | WRITE_MULTIPLE_BLOCK));
                let written: Vec<_> = data.chunks(BLOCK).enumerate().map(|(i, data)| (block(i), data.to_vec())).collect();
                self.blocks.extend(written);
                self.pending = self.busy;
            }
        }
        if several {
            self.state = State::Data;
        }
        Ok([response, 0, 0, 0])
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        (*self as u8).partial_cmp(&(*other as u8))
    }
}

const MAX_LEN: usize = 4096;
const R1_ILLEGAL_COMMAND: u32 = 1 << 22;

#[derive(Clone)]
struct FakeHost(Arc<StdMutex<Fake>>);

impl FakeHost {
    fn new(fake: Fake) -> Self {
        Self(Arc::new(StdMutex::new(fake)))
    }

    fn fake(&self) -> MutexGuard<'_, Fake> {
        self.0.lock().unwrap()
    }
}

#[derive(Clone)]
struct NoInterrupt;

impl sdmmc::CardInterrupt for NoInterrupt {
    async fn wait(&self) -> hal::Result<()> {
        Ok(())
    }
}

impl Host for FakeHost {
    type CardInterrupt = NoInterrupt;

    fn max_len(&self) -> usize {
        MAX_LEN
    }

    async fn command(&mut self, config: &Config, command: &Command) -> hal::Result<[u32; 4]> {
        self.fake().command(config, command)
    }

    async fn transfer(&mut self, config: &Config, command: &Command, data: Data<'_>) -> hal::Result<[u32; 4]> {
        self.fake().transfer(config, command, data)
    }

    fn card_interrupt(&mut self, _slot: u8) -> hal::Result<NoInterrupt> {
        Err(hal::Error::Unsupported)
    }
}

fn buffer(len: usize) -> IoBuffer {
    static HEAP: Once = Once::new();
    HEAP.call_once(|| {
        let memory = Box::leak(vec![0u64; 32 * 1024].into_boxed_slice());
        let region = HeapRegion {
            start: memory.as_mut_ptr().cast(),
            len: memory.len() * 8,
            caps: Caps::DEFAULT | Caps::INTERNAL | Caps::DMA,
            cache_line: 1,
        };
        unsafe { add_region(region) }.unwrap();
    });
    IoBuffer::new(len).unwrap()
}

fn init(host: &FakeHost) -> hal::Result<Option<Card<FakeHost>>> {
    drop(buffer(0));
    block_on(Card::init(&SharedHost::new(host.clone()), &CONFIG))
}

fn pattern(len: usize) -> IoBuffer {
    let mut buffer = buffer(len);
    buffer.iter_mut().enumerate().for_each(|(i, byte)| *byte = (i / BLOCK * 7 + i) as u8);
    buffer
}

#[test]
fn capacity_is_from_the_csd() {
    let info = media_info(&HIGH_CAPACITY).unwrap();
    assert_eq!((info.blocks, info.read_only), (100 * 1024, false));
    let info = media_info(&STANDARD_CAPACITY).unwrap();
    assert_eq!((info.blocks, info.read_only), (1024 * 512, true));
    // 2 GB, in blocks of 1024 bytes.
    let info = media_info(&[0, 7 << 15 | 3 << 30, 1023 | 10 << 16, 0]).unwrap();
    assert_eq!(info.blocks, 4 * 1024 * 1024);
    assert_eq!(media_info(&[0, 0, 0, 2 << 30]), Err(hal::Error::Unsupported));
}

#[test]
fn a_card_starts_slowly_and_ends_at_its_best() {
    let host = FakeHost::new(Fake::new());
    let card = init(&host).unwrap().unwrap();
    assert_eq!(card.media().blocks, 100 * 1024);
    let fake = host.fake();
    let slow = Config { slot: 0, width: Width::One, frequency_hz: 400_000 };
    assert!(fake.log.iter().take_while(|(_, index, _)| *index != SEND_SCR).all(|(config, _, _)| *config == slow));
    assert_eq!(fake.log.last().unwrap(), &(CONFIG, READ_SINGLE_BLOCK, 0));
    assert!(!fake.indices().contains(&SET_BLOCKLEN));
}

#[test]
fn old_cards_are_addressed_by_byte() {
    let host = FakeHost::new(Fake { version2: false, csd: STANDARD_CAPACITY, high_speed: false, ..Fake::new() });
    let mut card = init(&host).unwrap().unwrap();
    assert!(host.fake().indices().contains(&SET_BLOCKLEN));
    let mut out = buffer(BLOCK);
    block_on(card.read(3, (&mut out).into())).unwrap();
    let config = Config { frequency_hz: 25_000_000, ..CONFIG };
    assert_eq!(host.fake().log.last().unwrap(), &(config, READ_SINGLE_BLOCK, 3 * 512));
}

#[test]
fn a_card_that_fails_fast_is_slowed_down() {
    let host = FakeHost::new(Fake { max_hz: 25_000_000, ..Fake::new() });
    let mut card = init(&host).unwrap().unwrap();
    let mut out = buffer(BLOCK);
    block_on(card.read(0, (&mut out).into())).unwrap();
    assert_eq!(host.fake().log.last().unwrap().0.frequency_hz, 25_000_000);
}

#[test]
fn no_card_is_not_an_error() {
    let host = FakeHost::new(Fake { present: false, ..Fake::new() });
    assert!(init(&host).unwrap().is_none());
}

#[test]
fn long_data_goes_in_parts() {
    let host = FakeHost::new(Fake { busy: 2, ..Fake::new() });
    let mut card = init(&host).unwrap().unwrap();
    host.fake().log.clear();
    let data = pattern(2 * MAX_LEN + BLOCK);
    block_on(card.write(10, (&data).into())).unwrap();
    {
        let fake = host.fake();
        let starts: Vec<_> = fake.log.iter().filter(|(_, index, _)| matches!(*index, 24 | 25)).map(|l| (l.1, l.2)).collect();
        assert_eq!(starts, [(WRITE_MULTIPLE_BLOCK, 10), (WRITE_MULTIPLE_BLOCK, 18), (WRITE_BLOCK, 26)]);
        assert_eq!(fake.indices()[..5], [WRITE_MULTIPLE_BLOCK, STOP_TRANSMISSION, SEND_STATUS, SEND_STATUS, WRITE_MULTIPLE_BLOCK]);
    }
    let mut out = buffer(data.len());
    block_on(card.read(10, (&mut out).into())).unwrap();
    assert!(out[..] == data[..]);
}

#[test]
fn errors_on_the_bus_are_tried_again() {
    let host = FakeHost::new(Fake::new());
    let mut card = init(&host).unwrap().unwrap();
    let data = pattern(MAX_LEN);
    for len in [BLOCK, MAX_LEN] {
        let mut out = buffer(len);
        host.fake().faults = 2;
        block_on(card.write(0, data.slice(..len))).unwrap();
        host.fake().faults = 2;
        block_on(card.read(0, (&mut out).into())).unwrap();
        assert!(out[..] == data[..len]);
        host.fake().faults = 3;
        assert_eq!(block_on(card.read(0, (&mut out).into())), Err(hal::Error::Bus));
        block_on(card.read(0, (&mut out).into())).unwrap();
    }
}

struct Bench {
    device: BlockDevice,
    host: FakeHost,
}

impl Bench {
    fn new(fake: Fake, register: impl FnOnce(SdCard<FakeHost>) -> BlockDevice) -> Self {
        static START: Once = Once::new();
        START.call_once(|| devkit::device::start().unwrap());
        drop(buffer(0));
        let host = FakeHost::new(fake);
        Self { device: register(SdCard::new(&SharedHost::new(host.clone()), CONFIG)), host }
    }

    /// Waits until there is a medium, or none.
    fn wait(&self, inserted: bool) {
        let changed = Arc::new(Signal::new());
        let signal = changed.clone();
        let _watch = BlockDevice::watch(move |_, _| signal.signal(()));
        while self.device.media().is_some() != inserted {
            changed.wait();
        }
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        self.device.remove();
    }
}

#[test]
fn a_card_is_found_and_missed_by_asking() {
    let bench = Bench::new(Fake { present: false, ..Fake::new() }, BlockDevice::register);
    assert_eq!(bench.device.media(), None);
    bench.host.fake().present = true;
    bench.wait(true);
    let session = bench.device.open().unwrap();
    let mut out = buffer(BLOCK);
    block_on(session.read(0, &mut out)).unwrap();
    bench.host.fake().present = false;
    bench.wait(false);

    bench.host.fake().present = true;
    bench.wait(true);
    let session = bench.device.open().unwrap();
    bench.host.fake().present = false;
    assert_eq!(block_on(session.read(0, &mut out)), Err(Error::Removed));
    assert_eq!(bench.device.open().err(), Some(Error::NoMedia));
}

#[test]
fn another_card_in_place_of_one_is_a_new_medium() {
    let bench = Bench::new(Fake::new(), BlockDevice::register);
    bench.wait(true);
    let session = bench.device.open().unwrap();
    *bench.host.fake() = Fake::new();
    let mut out = buffer(BLOCK);
    assert_eq!(block_on(session.read(0, &mut out)), Err(Error::Removed));
    bench.wait(true);
    assert_eq!(block_on(session.read(0, &mut out)), Err(Error::Removed));
    let next = bench.device.open().unwrap();
    block_on(next.read(0, &mut out)).unwrap();
}

/// Low while a card is in the slot.
#[derive(Clone)]
struct DetectPin(Arc<(StdMutex<bool>, Signal<()>)>);

impl DetectPin {
    fn set(&self, high: bool) {
        *self.0.0.lock().unwrap() = high;
        self.0.1.signal(());
    }
}

impl InputPin for DetectPin {
    async fn get(&mut self) -> hal::Result<bool> {
        Ok(*self.0.0.lock().unwrap())
    }
}

impl WaitPin for DetectPin {
    async fn wait(&mut self, trigger: Trigger) -> hal::Result<()> {
        while self.get().await? != (trigger == Trigger::High) {
            self.0.1.wait_async().await;
        }
        Ok(())
    }
}

#[test]
fn a_detection_pin_tells_of_the_card() {
    let pin = DetectPin(Arc::new((StdMutex::new(true), Signal::new())));
    let driven = pin.clone();
    let bench = Bench::new(Fake::new(), |card| BlockDevice::register(card.with_detect(driven, false)));
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert!(bench.host.fake().log.is_empty());
    pin.set(false);
    bench.wait(true);
    let _session = bench.device.open().unwrap();
    pin.set(true);
    bench.wait(false);
}
